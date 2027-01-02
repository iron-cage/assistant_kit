//! Full pty relay for interactive `claude`: the operator's real terminal on this end, the
//! child on a fresh pty on the other, every byte copied across in both directions (BUG-674).
//!
//! # Why a relay
//!
//! Interactive claude prints its resume rejection ("No conversation found to continue") to
//! stdout. With inherited stdio `clr` never sees stdout, and piping it would show claude a
//! non-terminal stdout and change how it runs. A pty is the one intercept point that is still
//! a terminal to the child: `clr` holds the master, so everything the child prints passes
//! through here on its way to the real terminal, and is scanned on the way.
//!
//! # Shape
//!
//! - **This end** goes into raw mode for the duration of an attempt ([`RawModeGuard`]), so
//!   keystrokes reach the child's pty verbatim and its output is not post-processed twice.
//! - **Output:** one thread per attempt copies the master to stdout, flushing every chunk,
//!   and scans it for the marker on the way.
//! - **Input:** one thread for the whole run reads stdin and hands chunks to whichever attempt
//!   is current. A read blocked on a terminal cannot be cancelled without unsafe code, so a
//!   reader per attempt would leave the previous one behind, still blocked, to swallow the
//!   first keystroke meant for the retry.
//! - **Size** is polled every tick and forwarded on change — no `SIGWINCH` handler, so no
//!   signal machinery and no interrupted reads.
//! - **Suspend:** the child leads its own session on the pty, so its process group is
//!   orphaned and the kernel discards the `SIGTSTP` claude sends itself on `Ctrl-Z`. claude
//!   hands the terminal back and waits for a resume that never comes, while the shell still
//!   waits on `clr`. The relay does what job control would have done: once claude's suspend
//!   notice has gone past and its pty has turned canonical, it stops claude, restores the real
//!   terminal and stops its own job; when continued (`fg`), it re-enters raw mode and resumes
//!   claude, which redraws.

use core::sync::atomic::{ AtomicBool, Ordering };
use core::time::Duration;
use std::io::{ Read, Write };
use std::os::fd::{ AsRawFd, RawFd };
use std::process::ExitStatus;
use std::sync::mpsc::{ self, Receiver, RecvTimeoutError };
use std::sync::Arc;
use std::time::Instant;

use claude_pty_core::{ real_terminal_size, suspend_own_job, PtySession, RawModeGuard, WinSize };
use claude_runner_core::ClaudeCommand;

/// How often the relay checks for the child's exit and for a resized terminal while no input
/// is arriving. Input itself is forwarded the moment it arrives, never on the tick.
const TICK : Duration = Duration::from_millis( 50 );

/// How long, after the child exits, the output thread gets to copy what the child printed
/// last. The slave closes with the child, so this normally ends at once; the bound matters
/// only when something the child left behind still holds the slave open.
const DRAIN_LIMIT : Duration = Duration::from_secs( 2 );

/// What claude prints on `Ctrl-Z` once it has handed the terminal back: "Claude Code has been
/// suspended. Run `fg` to bring Claude Code back."
const SUSPEND_MARKER : &str = "has been suspended";

/// How long after its notice the child's pty may take to turn canonical for the notice to
/// count. The same words inside a conversation go past a TUI that stays in raw mode.
const SUSPEND_CONFIRM_WINDOW : Duration = Duration::from_secs( 1 );

/// What the output thread has seen go past, for the relay loop to act on.
#[ derive( Default ) ]
struct Watch
{
  /// The resume-rejection marker, anywhere in the attempt.
  rejected : AtomicBool,
  /// A suspend notice, since the relay loop last took it.
  suspended : AtomicBool,
}

/// Start the one stdin reader for the whole run; every relay attempt draws from the returned
/// receiver. The thread is never joined — it ends with the process, or at stdin's end.
pub( super ) fn spawn_key_pump() -> Receiver< Vec< u8 > >
{
  let ( tx, rx ) = mpsc::channel();
  std::thread::spawn( move ||
  {
    let mut buf = [ 0_u8; 4096 ];
    while let Ok( n ) = std::io::stdin().read( &mut buf )
    {
      if n == 0 || tx.send( buf[ ..n ].to_vec() ).is_err()
      {
        break;
      }
    }
  } );
  rx
}

/// Run one interactive attempt through the relay, returning the child's exit status and
/// whether its output carried `marker`.
///
/// The real terminal is back in its original mode by the time this returns, on every path —
/// so a caller's own diagnostics print normally.
///
/// # Errors
///
/// Fails if the real terminal cannot enter raw mode, if `claude` cannot be spawned on a pty
/// (a missing binary keeps its `NotFound` kind), or if waiting on the child fails.
pub( super ) fn run_relayed( builder : &ClaudeCommand, keys : &Receiver< Vec< u8 > >, marker : &'static str )
  -> std::io::Result< ( ExitStatus, bool ) >
{
  let stdin_fd = std::io::stdin().as_raw_fd();
  let stdout_fd = std::io::stdout().as_raw_fd();
  let mut raw = Some( RawModeGuard::enter( stdin_fd ).map_err( std::io::Error::other )? );
  let mut size = real_terminal_size( stdout_fd ).unwrap_or_default();
  let mut session = builder.spawn_pty( size )?;
  let reader = session.take_reader().expect( "a freshly spawned session still holds its reader" );

  let watch = Arc::new( Watch::default() );
  let drained = spawn_output_copier( reader, marker, Arc::clone( &watch ) );
  let mut suspend_pending = None;

  let status = loop
  {
    match keys.recv_timeout( TICK )
    {
      // A child that has stopped reading stdin refuses the write (`WriterFull`); dropping the
      // keystroke beats stalling the relay, whose output still has to flow.
      Ok( bytes ) => { let _ = session.write( &bytes ); }
      Err( RecvTimeoutError::Timeout ) => {}
      // stdin has ended — nothing more will be typed, but the child's output still flows.
      Err( RecvTimeoutError::Disconnected ) => std::thread::sleep( TICK ),
    }
    if let Some( status ) = session.try_wait().map_err( std::io::Error::other )?
    {
      break status;
    }
    sync_size( &session, stdout_fd, &mut size );
    if suspend_confirmed( &watch, &mut suspend_pending, &session )
    {
      suspend( &mut session, &mut raw, stdin_fd, stdout_fd, &mut size );
    }
  };

  // Everything the child printed before exiting reaches the terminal before this returns, so
  // a caller's next line never lands in the middle of it.
  let _ = drained.recv_timeout( DRAIN_LIMIT );
  // Already reaped by `try_wait`, so this only closes the master — it cannot block.
  let _ = session.shutdown();
  Ok( ( status, watch.rejected.load( Ordering::Relaxed ) ) )
}

/// Pass the real terminal's size on to the child's pty if it differs from `size`.
fn sync_size( session : &PtySession, stdout_fd : RawFd, size : &mut WinSize )
{
  if let Ok( now ) = real_terminal_size( stdout_fd )
  {
    if now != *size
    {
      let _ = session.resize( now );
      *size = now;
    }
  }
}

/// Whether the child has just suspended itself: its notice went past at most
/// [`SUSPEND_CONFIRM_WINDOW`] ago, and its pty is canonical now. `pending` carries a notice
/// still awaiting that confirmation — when it stops counting — from one tick to the next.
fn suspend_confirmed( watch : &Watch, pending : &mut Option< Instant >, session : &PtySession ) -> bool
{
  if watch.suspended.swap( false, Ordering::Relaxed )
  {
    *pending = Some( Instant::now() + SUSPEND_CONFIRM_WINDOW );
  }
  let Some( deadline ) = *pending else { return false };
  if session.child_is_canonical().unwrap_or( false )
  {
    *pending = None;
    return true;
  }
  if Instant::now() >= deadline
  {
    *pending = None;
  }
  false
}

/// Do for the child what job control would have done on its `Ctrl-Z`, and bring it back after.
///
/// The child is stopped so it does no work while suspended, as under real job control; the
/// real terminal goes back to its original mode, since the shell takes it over as left; then
/// this process stops its own job. Once continued — at once, when nothing does job control for
/// it — raw mode comes back, a resize made meanwhile is passed on, and the child resumes and
/// redraws. Every step is best effort: the relay carries on regardless, and the worst outcome
/// is the child back at once or, without raw mode, a line-buffered relay.
fn suspend( session : &mut PtySession, raw : &mut Option< RawModeGuard >, stdin_fd : RawFd, stdout_fd : RawFd, size : &mut WinSize )
{
  let _ = session.stop_child();
  *raw = None;
  let _ = suspend_own_job();
  *raw = RawModeGuard::enter( stdin_fd ).ok();
  sync_size( session, stdout_fd, size );
  let _ = session.continue_child_group();
}

/// Copy everything the child prints to the real stdout, flushed chunk by chunk, recording in
/// `watch` whether `marker` went past and each suspend notice. The returned receiver yields
/// once the child's side of the pty has closed and every byte has been copied.
fn spawn_output_copier( mut reader : std::fs::File, marker : &'static str, watch : Arc< Watch > ) -> Receiver< () >
{
  let ( copied_all, drained ) = mpsc::channel();
  std::thread::spawn( move ||
  {
    let mut rejection = MarkerScan::new( marker.as_bytes() );
    let mut suspension = MarkerScan::new( SUSPEND_MARKER.as_bytes() );
    let mut buf = [ 0_u8; 8192 ];
    // A pty master reports the slave's last close as `EIO` rather than a zero-length read;
    // both mean the child is gone.
    while let Ok( n ) = reader.read( &mut buf )
    {
      if n == 0
      {
        break;
      }
      let chunk = &buf[ ..n ];
      if !watch.rejected.load( Ordering::Relaxed ) && rejection.feed( chunk )
      {
        watch.rejected.store( true, Ordering::Relaxed );
      }
      let suspended = suspension.feed( chunk );
      let mut out = std::io::stdout().lock();
      if out.write_all( chunk ).and_then( | () | out.flush() ).is_err()
      {
        break;
      }
      // Raised only once the notice is on the real terminal, so the relay never suspends
      // ahead of it.
      if suspended
      {
        watch.suspended.store( true, Ordering::Relaxed );
      }
    }
    let _ = copied_all.send( () );
  } );
  drained
}

/// Incremental search for one byte string across a stream of chunks.
///
/// A read returns whatever the pty holds at that moment, so the marker can straddle two
/// chunks; the last `marker.len() - 1` bytes of each are carried into the next search, too few
/// to hold a whole marker, so each occurrence is reported once. Real claude prints both
/// markers as contiguous text — the rejection inside color codes
/// (`ESC[38;5;211mNo conversation found to continue ESC[39m`), the suspend notice plain — so no
/// escape-sequence stripping is needed.
struct MarkerScan
{
  marker : &'static [ u8 ],
  carry : Vec< u8 >,
}

impl MarkerScan
{
  fn new( marker : &'static [ u8 ] ) -> Self
  {
    Self { marker, carry : Vec::new() }
  }

  /// Feed the next chunk; `true` when a marker ends inside it.
  fn feed( &mut self, chunk : &[ u8 ] ) -> bool
  {
    self.carry.extend_from_slice( chunk );
    let found = self.carry.windows( self.marker.len() ).any( | window | window == self.marker );
    let keep = self.marker.len().saturating_sub( 1 ).min( self.carry.len() );
    self.carry.drain( ..self.carry.len() - keep );
    found
  }
}
