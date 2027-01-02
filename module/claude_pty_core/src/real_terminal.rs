//! Raw-mode control and size queries for the *caller's own* real terminal —
//! distinct from [`crate::Pty`], which manages a *child's* pseudo-terminal.
//!
//! A full relay (real terminal ⇄ child pty, both directions) needs both ends
//! addressed by name: [`crate::Pty`]/[`crate::PtySession`] already cover the
//! child's end; this module covers the caller's.

use std::os::unix::io::RawFd;

use crate::error::Result;
use crate::ffi::{ self, SavedTermios };
use crate::pty::WinSize;

/// Query the current size of the terminal behind `fd`.
///
/// # Errors
///
/// Returns [`crate::Error::Os`] if the underlying `TIOCGWINSZ` request fails —
/// typically because `fd` is not a terminal at all.
#[ inline ]
pub fn real_terminal_size( fd : RawFd ) -> Result< WinSize >
{
  let ( rows, cols ) = ffi::get_win_size( fd )?;
  Ok( WinSize::new( rows, cols ) )
}

/// Suspend the caller's own job, as `Ctrl-Z` at its terminal would: `SIGTSTP`
/// to every process in the caller's process group, so a job-control shell takes
/// the terminal back. Returns once the job is continued (`fg`/`bg`).
///
/// A relay calls this on its child's behalf: the child leads its own session on
/// a pty, so its own `Ctrl-Z` never reaches the operator's shell. Leave raw mode
/// first — the shell gets the terminal in whatever mode it is left in.
///
/// The rest of the group is stopped first, then the caller itself. The rest
/// matters when the caller runs under a wrapper (`npx`, a shell script): the
/// shell watches the wrapper, its own child, and takes the terminal back only
/// once that stops too. The caller goes last, through a thread-directed signal,
/// so the stop lands before this returns on whichever thread calls it.
///
/// If nothing does job control for the caller, its process group is orphaned,
/// the kernel discards every one of these stops, and this returns at once.
///
/// # Errors
///
/// Returns [`crate::Error::Os`] if stopping the caller fails. Other members are
/// best effort: one that exits meanwhile has nothing left to stop, and without a
/// readable `/proc` the caller is the only member found.
#[ inline ]
pub fn suspend_own_job() -> Result< () >
{
  let me = std::process::id();
  for pid in own_group_members().into_iter().filter( | pid | *pid != me )
  {
    let _ = ffi::terminal_stop( pid );
  }
  ffi::terminal_stop_self()
}

/// Every process in the caller's own process group, read from `/proc` — empty
/// when `/proc` cannot be read.
fn own_group_members() -> Vec< u32 >
{
  let Some( group ) = std::fs::read_to_string( "/proc/self/stat" ).ok().as_deref().and_then( process_group_of )
  else
  {
    return Vec::new();
  };
  let Ok( entries ) = std::fs::read_dir( "/proc" ) else { return Vec::new() };
  entries
    .filter_map( core::result::Result::ok )
    .filter_map( | entry |
    {
      let pid = entry.file_name().to_str()?.parse::< u32 >().ok()?;
      // Gone between listing and reading: not a member left to stop.
      let stat = std::fs::read_to_string( entry.path().join( "stat" ) ).ok()?;
      ( process_group_of( &stat ) == Some( group ) ).then_some( pid )
    } )
    .collect()
}

/// The process group in a `/proc/<pid>/stat` line: the third field after the
/// parenthesised command name (state, ppid, pgrp). Split at the *last* `)`,
/// since the command name itself may contain one.
fn process_group_of( stat : &str ) -> Option< u32 >
{
  stat.rsplit_once( ')' )?.1.split_whitespace().nth( 2 )?.parse().ok()
}

/// RAII guard: puts `fd`'s terminal into raw mode on construction, restores
/// the original attributes on drop.
///
/// Raw mode disables canonical line buffering and local echo, so every byte
/// the operator types reaches a relay verbatim instead of being line-edited or
/// echoed by this process's own terminal driver — necessary once something
/// else (a child's pty slave) is going to do its own line discipline on the
/// far end of the relay.
#[ derive( Debug ) ]
pub struct RawModeGuard
{
  fd : RawFd,
  saved : SavedTermios,
}

impl RawModeGuard
{
  /// Enter raw mode on `fd`, saving the previous attributes for restoration.
  ///
  /// # Errors
  ///
  /// Returns [`crate::Error::Os`] if `tcgetattr`/`tcsetattr` fails — typically
  /// because `fd` is not a terminal at all.
  #[ inline ]
  pub fn enter( fd : RawFd ) -> Result< Self >
  {
    let saved = ffi::enter_raw_mode( fd )?;
    Ok( Self { fd, saved } )
  }
}

impl Drop for RawModeGuard
{
  /// Best-effort restore — a failing `tcsetattr` here has no caller left to
  /// report to, and a panicking `Drop` would abort the process mid-cleanup,
  /// exactly when restoring the operator's own shell matters most.
  #[ inline ]
  fn drop( &mut self )
  {
    let _ = ffi::restore_termios( self.fd, self.saved );
  }
}
