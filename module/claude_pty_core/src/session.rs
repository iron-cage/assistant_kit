//! A child process running on a pty, with a non-blocking write path.

use std::ffi::OsString;
use std::fs::File;
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;
use std::process::{ Child, Command, Stdio };

use crate::env_scrub::{ self, CHILD_TERM };
use crate::error::{ Error, Result };
use crate::ffi;
use crate::pty::{ Pty, WinSize };
use crate::writer::{ WriterHandle, DEFAULT_QUEUE_CAPACITY };

/// How to spawn a child on a fresh pty.
#[ derive( Debug, Clone ) ]
pub struct SessionConfig
{
  program : OsString,
  args : Vec< OsString >,
  envs : Vec< ( OsString, OsString ) >,
  cwd : Option< PathBuf >,
  win_size : WinSize,
  queue_capacity : usize,
}

impl SessionConfig
{
  /// Start a configuration for `program`.
  #[ inline ]
  #[ must_use ]
  pub fn new( program : impl Into< OsString > ) -> Self
  {
    Self
    {
      program : program.into(),
      args : Vec::new(),
      envs : Vec::new(),
      cwd : None,
      win_size : WinSize::default(),
      queue_capacity : DEFAULT_QUEUE_CAPACITY,
    }
  }

  /// Append one argument.
  #[ inline ]
  #[ must_use ]
  pub fn arg( mut self, arg : impl Into< OsString > ) -> Self
  {
    self.args.push( arg.into() );
    self
  }

  /// Set an environment variable on the child.
  ///
  /// Applied *after* scrubbing, so this is also how a caller deliberately
  /// restores a variable the scrub list would otherwise remove.
  #[ inline ]
  #[ must_use ]
  pub fn env( mut self, key : impl Into< OsString >, value : impl Into< OsString > ) -> Self
  {
    self.envs.push( ( key.into(), value.into() ) );
    self
  }

  /// Set the child's working directory.
  #[ inline ]
  #[ must_use ]
  pub fn cwd( mut self, dir : impl Into< PathBuf > ) -> Self
  {
    self.cwd = Some( dir.into() );
    self
  }

  /// Set the initial terminal size.
  #[ inline ]
  #[ must_use ]
  pub const fn win_size( mut self, size : WinSize ) -> Self
  {
    self.win_size = size;
    self
  }

  /// Set the writer queue depth.
  #[ inline ]
  #[ must_use ]
  pub const fn queue_capacity( mut self, capacity : usize ) -> Self
  {
    self.queue_capacity = capacity;
    self
  }
}

/// A live child process attached to a pty.
///
/// Writes go through a bounded queue drained by a dedicated thread, so
/// [`PtySession::write`] never blocks on an unresponsive child.
#[ derive( Debug ) ]
pub struct PtySession
{
  /// `None` after [`PtySession::shutdown`] — dropping the `Pty` is what closes
  /// the master, and closing the master is what hangs the child up.
  pty : Option< Pty >,
  /// Cached from `pty`, so the slave path stays reportable after shutdown.
  slave_path : String,
  child : Child,
  writer : WriterHandle,
  reader : Option< File >,
}

impl PtySession
{
  /// Allocate a pty and spawn `config`'s program attached to it.
  ///
  /// The child leads a new session with the pty slave as its controlling
  /// terminal, and its environment is scrubbed per
  /// [`crate::env_scrub`] before `config`'s own overrides are applied.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Os`] if pty allocation fails, or [`Error::Spawn`] if the
  /// child cannot be started.
  #[ inline ]
  pub fn spawn( config : &SessionConfig ) -> Result< Self >
  {
    let mut cmd = Command::new( &config.program );
    cmd.args( &config.args );
    if let Some( dir ) = config.cwd.as_ref()
    {
      cmd.current_dir( dir );
    }

    for name in env_scrub::scrub_list( std::env::vars().map( | ( k, _ ) | k ).collect::< Vec< _ > >().iter().map( String::as_str ) )
    {
      cmd.env_remove( name );
    }
    cmd.env( "TERM", CHILD_TERM );
    for ( key, value ) in &config.envs
    {
      cmd.env( key, value );
    }

    Self::attach( cmd, config.win_size, config.queue_capacity )
  }

  /// Allocate a pty and spawn an already-built `cmd` attached to it, verbatim.
  ///
  /// Unlike [`PtySession::spawn`], nothing in `cmd`'s environment is touched —
  /// no scrub, no `TERM` replacement. The caller owns that policy. This is the
  /// entry point for a relay fronting the operator's *own* terminal: there the
  /// child is the operator's foreground program rather than a contained agent,
  /// and the terminal identity the scrub would remove describes exactly the
  /// terminal every byte of the child's output is forwarded to.
  ///
  /// Only stdio and the controlling terminal are set, replacing whatever `cmd`
  /// already had for them. The writer queue gets [`DEFAULT_QUEUE_CAPACITY`].
  ///
  /// # Errors
  ///
  /// Returns [`Error::Os`] if pty allocation fails, or [`Error::Spawn`] if the
  /// child cannot be started.
  #[ inline ]
  pub fn spawn_command( cmd : Command, win_size : WinSize ) -> Result< Self >
  {
    Self::attach( cmd, win_size, DEFAULT_QUEUE_CAPACITY )
  }

  /// Shared tail of both spawn paths: allocate and size the pty, put `cmd`'s
  /// stdio and controlling terminal on its slave, start it, and wire the writer.
  fn attach( mut cmd : Command, win_size : WinSize, queue_capacity : usize ) -> Result< Self >
  {
    let pty = Pty::open()?;
    pty.resize( win_size )?;

    // Three independent descriptors: the child dup2's each onto one of its
    // standard streams, and a single shared descriptor would make closing one
    // close all three.
    let slave_in = pty.open_slave()?;
    let slave_out = pty.open_slave()?;
    let slave_err = pty.open_slave()?;

    cmd.stdin( Stdio::from( slave_in ) );
    cmd.stdout( Stdio::from( slave_out ) );
    cmd.stderr( Stdio::from( slave_err ) );
    ffi::attach_controlling_terminal( &mut cmd );

    let child = cmd.spawn().map_err( Error::Spawn )?;

    // Every slave descriptor was moved into `Stdio` above and is closed in the
    // parent by `spawn`. That matters: while the parent holds any slave open,
    // reads from the master never reach EOF, so an exited child is
    // indistinguishable from a live one.

    let write_end = File::from(
      pty.master().try_clone().map_err( | source | Error::Os { op : "dup(master)", source } )?
    );
    let read_end = File::from(
      pty.master().try_clone().map_err( | source | Error::Os { op : "dup(master)", source } )?
    );

    Ok( Self
    {
      slave_path : pty.slave_path().to_string(),
      pty : Some( pty ),
      child,
      writer : WriterHandle::spawn( write_end, queue_capacity ),
      reader : Some( read_end ),
    })
  }

  /// Queue `bytes` for delivery to the child's stdin.
  ///
  /// Never blocks — see [`crate::writer`] for why.
  ///
  /// # Errors
  ///
  /// - [`Error::WriterFull`] — the child has stopped reading stdin.
  /// - [`Error::WriterGone`] — the writer thread has exited.
  #[ inline ]
  pub fn write( &self, bytes : &[ u8 ] ) -> Result< () >
  {
    self.writer.send( bytes )
  }

  /// Change the terminal size, raising `SIGWINCH` in the child.
  ///
  /// # Errors
  ///
  /// - [`Error::SessionClosed`] — [`PtySession::shutdown`] has already run.
  /// - [`Error::Os`] — the `TIOCSWINSZ` request failed.
  #[ inline ]
  pub fn resize( &self, size : WinSize ) -> Result< () >
  {
    self.pty.as_ref().ok_or( Error::SessionClosed )?.resize( size )
  }

  /// Take the read side of the pty master.
  ///
  /// Returns `None` on any call after the first — the reader is owned by
  /// whoever took it, so ownership cannot be handed out twice.
  #[ inline ]
  pub fn take_reader( &mut self ) -> Option< File >
  {
    self.reader.take()
  }

  /// The child's process id.
  #[ inline ]
  #[ must_use ]
  pub fn pid( &self ) -> u32
  {
    self.child.id()
  }

  /// Path of the slave device, e.g. `/dev/pts/7`.
  ///
  /// Remains readable after [`PtySession::shutdown`]: the path is what a log line
  /// or an error message names, and losing it exactly when the session ends would
  /// make the shutdown itself the hardest event to attribute.
  #[ inline ]
  #[ must_use ]
  pub fn slave_path( &self ) -> &str
  {
    &self.slave_path
  }

  /// Check whether the child has exited, without blocking.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Os`] if the underlying `waitpid` fails.
  #[ inline ]
  pub fn try_wait( &mut self ) -> Result< Option< std::process::ExitStatus > >
  {
    self.child.try_wait().map_err( | source | Error::Os { op : "waitpid", source } )
  }

  /// Whether the child's side of the pty is in canonical mode — line-buffered,
  /// the state an interactive program leaves its terminal in whenever it is not
  /// driving it itself: before it starts, after it exits, and while it waits to
  /// be resumed after handing the terminal back on `Ctrl-Z`.
  ///
  /// # Errors
  ///
  /// - [`Error::SessionClosed`] — [`PtySession::shutdown`] has already run.
  /// - [`Error::Os`] — `tcgetattr` on the master failed.
  #[ inline ]
  pub fn child_is_canonical( &self ) -> Result< bool >
  {
    let pty = self.pty.as_ref().ok_or( Error::SessionClosed )?;
    ffi::is_canonical( pty.master().as_raw_fd() )
  }

  /// Stop the child itself with `SIGSTOP`, leaving the rest of its process
  /// group running.
  ///
  /// `SIGSTOP` because the child leads its own session, so its process group is
  /// orphaned, and the kernel discards the `SIGTSTP` a program sends itself on
  /// `Ctrl-Z` — this is the stop that still lands. The child alone because of
  /// what happens if this end dies first: the hangup on the pty continues the
  /// child, as its session's leader, but nothing would ever continue the rest of
  /// a stopped group. A no-op for a child already reaped: its pid may name some
  /// other process by now.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Os`] if checking on the child or signalling it fails.
  #[ inline ]
  pub fn stop_child( &mut self ) -> Result< () >
  {
    if self.try_wait()?.is_some()
    {
      return Ok( () );
    }
    ffi::stop_process( self.pid() )
  }

  /// Resume the child's whole process group with `SIGCONT` — the counterpart of
  /// [`PtySession::stop_child`], with the same no-op for a reaped child.
  ///
  /// The whole group, because the program waiting to be resumed after `Ctrl-Z`
  /// need not be the child itself — behind a wrapper script it is the child's
  /// own child. A member that is not stopped carries on as before, unless it
  /// handles the signal, as that waiting program does.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Os`] if checking on the child or signalling its group fails.
  #[ inline ]
  pub fn continue_child_group( &mut self ) -> Result< () >
  {
    if self.try_wait()?.is_some()
    {
      return Ok( () );
    }
    ffi::continue_group( self.pid() )
  }

  /// Kill the child outright with `SIGKILL`.
  ///
  /// The escalation path for a child that will not end on its own. Prefer
  /// [`PtySession::shutdown`]: closing the terminal lets a child exit through its
  /// own shutdown path, and an interactive program generally has one worth taking
  /// — flushing a transcript, releasing a lock. `SIGKILL` takes none of it.
  ///
  /// Where a reader from [`PtySession::take_reader`] is still held elsewhere,
  /// this is also the only way out of the deadlock that reader creates: it is a
  /// master descriptor `shutdown` cannot reach, so the child never sees the
  /// hangup, and whoever holds the reader is blocked waiting for output that will
  /// never come. Killing the child closes the slave from the other side, which
  /// ends that read.
  ///
  /// Returns `Ok( () )` for an already-exited child rather than an error — a
  /// child that is gone satisfies the caller's intent.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Os`] if the signal cannot be delivered for any reason other
  /// than the child having already exited.
  #[ inline ]
  // `core::io::ErrorKind` needs the unstable `core_io` feature (rust-lang/rust#154046) —
  // not available on stable, so clippy's std->core suggestion here does not compile (BUG-596).
  #[ allow( clippy::std_instead_of_core ) ]
  pub fn kill( &mut self ) -> Result< () >
  {
    match self.child.kill()
    {
      Ok( () ) => Ok( () ),
      // `Child::kill` reports `InvalidInput` for a child it has already reaped.
      Err( source ) if source.kind() == std::io::ErrorKind::InvalidInput => Ok( () ),
      Err( source ) => Err( Error::Os { op : "kill", source } ),
    }
  }

  /// Close every master descriptor and reap the child.
  ///
  /// Does not signal the child. Closing the last master descriptor is what ends
  /// the session: the child's reads from the slave see `EOF` and the kernel
  /// delivers `SIGHUP` to its process group. Killing outright is
  /// [`PtySession::kill`], and a separate decision.
  ///
  /// All three master descriptors must go, in order — the writer thread's clone,
  /// this session's read clone, and the `Pty`'s own. Leaving any one open leaves
  /// the child's stdin apparently connected, so a child blocked on a read never
  /// returns and this call waits forever.
  ///
  /// A reader handed out by [`PtySession::take_reader`] is the caller's to drop:
  /// while it is alive it is a fourth master descriptor, and this call blocks.
  ///
  /// Idempotent — a second call returns the exit status recorded by the first.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Os`] if reaping the child fails.
  #[ inline ]
  pub fn shutdown( &mut self ) -> Result< std::process::ExitStatus >
  {
    self.writer.shutdown();
    self.reader = None;
    self.pty = None;
    self.child.wait().map_err( | source | Error::Os { op : "waitpid", source } )
  }
}
