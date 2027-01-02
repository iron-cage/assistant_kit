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
