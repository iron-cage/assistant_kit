//! Every `extern "C"` declaration and `unsafe` block in this crate.
//!
//! # Containment
//!
//! The workspace sets `unsafe-code = "deny"` globally. This module is the single
//! documented exception, following the same idiom as
//! `claude_profile_core::account::store::lock_store` — an `extern "C"` block and
//! its `unsafe` call sites confined to one scope, each with a `SAFETY:`
//! justification. No other module in this crate contains the token `unsafe`;
//! `tests/unsafe_containment_test.rs` enforces that mechanically.
//!
//! Every function here returns a safe Rust type, so callers never handle a raw
//! fd or a nullable pointer.
//!
//! # Platform
//!
//! The `TIOC*` request numbers below are Linux values. The workspace is already
//! Linux-only in practice (`claude_session_core`'s liveness reads `/proc`), so
//! this crate does not attempt to abstract them.
#![ allow( unsafe_code ) ]

use core::ffi::{ c_char, c_int, c_uchar, c_uint, c_ulong, c_ushort };
use std::os::unix::io::{ FromRawFd, OwnedFd, RawFd };
use std::process::Command;

use crate::error::{ Error, Result };

// ──────────────────────────────── constants ────────────────────────────────

/// `O_RDWR` — open the pty master for both reading and writing.
const O_RDWR : c_int = 2;
/// `O_NOCTTY` — do not make the master our controlling terminal.
///
/// The *child* claims the slave as its controlling terminal; the parent must not
/// claim the master, or a `Ctrl-C` in the operator's own shell would be delivered
/// to the wrong process group.
const O_NOCTTY : c_int = 0o400;
/// `O_CLOEXEC` — do not let the master survive into an `exec`ed child.
///
/// Not a hygiene nicety. A descriptor opened without it is inherited by every
/// child spawned afterwards, so the pty's own child ends up holding a copy of the
/// master to its own terminal. Closing every descriptor the parent holds then
/// never produces `EOF` on the slave — the child is keeping its own terminal
/// alive — so a child blocked reading stdin never exits and `shutdown` waits
/// forever. `try_clone` already uses `F_DUPFD_CLOEXEC`, so only this original
/// needs the flag; the slave descriptors are meant to reach the child and get
/// there through `dup2`, which clears it by design.
const O_CLOEXEC : c_int = 0o2_000_000;
/// `TIOCSWINSZ` — set the terminal window size (Linux).
const TIOCSWINSZ : c_ulong = 0x5414;
/// `TIOCGWINSZ` — get the terminal window size (Linux).
const TIOCGWINSZ : c_ulong = 0x5413;
/// Number of control-character slots in glibc's `struct termios` (Linux).
const NCCS : usize = 32;
/// `TCSANOW` — apply a `tcsetattr` change immediately, per `<termios.h>`.
const TCSANOW : c_int = 0;
/// `TIOCSCTTY` — claim this terminal as the controlling terminal (Linux).
const TIOCSCTTY : c_ulong = 0x540E;
/// `TIOCSCTTY`'s only argument: whether to steal the terminal from its current
/// owning session. Always zero here — a freshly allocated pty has no owner, and
/// stealing would be a bug rather than a fallback. Typed as `c_int` because a
/// variadic call carries no signature to coerce an untyped literal against.
const CTTY_STEAL_NO : c_int = 0;
/// Upper bound for a `ptsname_r` result — `/dev/pts/<n>` is far shorter.
const PTSNAME_MAX : usize = 128;
/// `ICANON` — canonical (line-buffered) input, a `c_lflag` bit (Linux).
const ICANON : c_uint = 0o000_002;
/// `SIGCONT` (Linux).
const SIGCONT : c_int = 18;
/// `SIGSTOP` (Linux).
const SIGSTOP : c_int = 19;
/// `SIGTSTP` (Linux) — the stop `Ctrl-Z` raises at a terminal.
const SIGTSTP : c_int = 20;
/// `EINVAL` (Linux) — reported for a process or group id `kill` must not be given.
const EINVAL : i32 = 22;

extern "C"
{
  fn posix_openpt( flags : c_int ) -> c_int;
  fn grantpt( fd : c_int ) -> c_int;
  fn unlockpt( fd : c_int ) -> c_int;
  fn ptsname_r( fd : c_int, buf : *mut c_char, buflen : usize ) -> c_int;
  fn ioctl( fd : c_int, request : c_ulong, ... ) -> c_int;
  fn setsid() -> c_int;
  fn tcgetattr( fd : c_int, termios_p : *mut TermiosRaw ) -> c_int;
  fn tcsetattr( fd : c_int, optional_actions : c_int, termios_p : *const TermiosRaw ) -> c_int;
  fn cfmakeraw( termios_p : *mut TermiosRaw );
  fn kill( pid : c_int, sig : c_int ) -> c_int;
  fn raise( sig : c_int ) -> c_int;
}

// ─────────────────────────────── raw structs ───────────────────────────────

/// Kernel `struct winsize`, as consumed by `TIOCSWINSZ`.
///
/// Field names mirror `<termios.h>` verbatim, `ws_` prefix included. Renaming
/// them would not change the layout, but it would break the one property that
/// makes an FFI mirror struct auditable: that a reader can diff it against the
/// kernel header line for line.
#[ repr( C ) ]
#[ derive( Debug, Clone, Copy ) ]
#[ allow( clippy::struct_field_names ) ]
struct WinSizeRaw
{
  ws_row : c_ushort,
  ws_col : c_ushort,
  ws_xpixel : c_ushort,
  ws_ypixel : c_ushort,
}

/// Kernel/glibc `struct termios` (Linux, all architectures using glibc's
/// generic layout), as consumed by `tcgetattr`/`tcsetattr`/`cfmakeraw`.
///
/// Field names and order mirror `<bits/termios.h>` verbatim, for the same
/// auditability reason [`WinSizeRaw`] does.
#[ repr( C ) ]
#[ derive( Debug, Clone, Copy ) ]
#[ allow( clippy::struct_field_names ) ]
pub( crate ) struct TermiosRaw
{
  c_iflag : c_uint,
  c_oflag : c_uint,
  c_cflag : c_uint,
  c_lflag : c_uint,
  c_line : c_uchar,
  c_cc : [ c_uchar; NCCS ],
  c_ispeed : c_uint,
  c_ospeed : c_uint,
}

/// Opaque, previously-captured terminal attributes — the only way to obtain one
/// is [`enter_raw_mode`], and the only use for one is [`restore_termios`].
#[ derive( Debug, Clone, Copy ) ]
pub struct SavedTermios( TermiosRaw );

// ──────────────────────────────── operations ───────────────────────────────

/// Allocate a pty master and return it as an owned file descriptor.
///
/// Performs the full POSIX unlock sequence: `posix_openpt`, `grantpt`,
/// `unlockpt`. The returned [`OwnedFd`] closes the master on drop.
///
/// # Errors
///
/// Returns [`Error::Os`] naming whichever step of the sequence failed.
#[ inline ]
pub fn open_master() -> Result< OwnedFd >
{
  // SAFETY: posix_openpt takes only an integer flag set and returns a new fd or
  // -1; no pointers cross the boundary.
  let raw = unsafe { posix_openpt( O_RDWR | O_NOCTTY | O_CLOEXEC ) };
  if raw < 0
  {
    return Err( Error::last_os( "posix_openpt" ) );
  }

  // SAFETY: `raw` is a fresh fd returned by posix_openpt above and is not owned
  // anywhere else, so this transfer of ownership is unique. Constructed before
  // the grantpt/unlockpt checks so an early return still closes it.
  let owned = unsafe { OwnedFd::from_raw_fd( raw ) };

  // SAFETY: grantpt takes only the owned master fd; no pointers cross.
  if unsafe { grantpt( raw ) } != 0
  {
    return Err( Error::last_os( "grantpt" ) );
  }
  // SAFETY: unlockpt takes only the owned master fd; no pointers cross.
  if unsafe { unlockpt( raw ) } != 0
  {
    return Err( Error::last_os( "unlockpt" ) );
  }
  Ok( owned )
}

/// Return the filesystem path of the slave device paired with `master`.
///
/// # Errors
///
/// Returns [`Error::Os`] if `ptsname_r` fails, or [`Error::NonUtf8SlavePath`] if
/// the kernel reports a path that is not valid UTF-8.
#[ inline ]
pub fn slave_path( master : RawFd ) -> Result< String >
{
  let mut buf = [ 0_u8; PTSNAME_MAX ];
  // SAFETY: `buf` is a live, uniquely-borrowed stack array of exactly
  // PTSNAME_MAX bytes, and that same length is passed as `buflen`, so
  // ptsname_r cannot write out of bounds. It NUL-terminates within that bound.
  let rc = unsafe { ptsname_r( master, buf.as_mut_ptr().cast::< c_char >(), PTSNAME_MAX ) };
  if rc != 0
  {
    return Err( Error::last_os( "ptsname_r" ) );
  }
  let end = buf.iter().position( | b | *b == 0 ).unwrap_or( PTSNAME_MAX );
  core::str::from_utf8( &buf[ ..end ] )
    .map( str::to_string )
    .map_err( | _ | Error::NonUtf8SlavePath )
}

/// Set the window size of the terminal behind `fd`.
///
/// Pixel dimensions are reported as zero — the kernel accepts that, and no
/// consumer of this crate renders in pixel units.
///
/// # Errors
///
/// Returns [`Error::Os`] if the `TIOCSWINSZ` request fails.
#[ inline ]
pub fn set_win_size( fd : RawFd, rows : u16, cols : u16 ) -> Result< () >
{
  let size = WinSizeRaw { ws_row : rows, ws_col : cols, ws_xpixel : 0, ws_ypixel : 0 };
  // SAFETY: TIOCSWINSZ reads exactly one `struct winsize` through the pointer.
  // `size` is a live, correctly-typed `#[repr(C)]` local that outlives the call,
  // and the pointer is not retained by the kernel past it.
  let rc = unsafe { ioctl( fd, TIOCSWINSZ, core::ptr::addr_of!( size ) ) };
  if rc != 0
  {
    return Err( Error::last_os( "ioctl(TIOCSWINSZ)" ) );
  }
  Ok( () )
}

/// Query the current window size of the terminal behind `fd`.
///
/// The read-side counterpart of [`set_win_size`] — used to capture the real
/// terminal's own size before forwarding it to a child's pty, and again on
/// every `SIGWINCH` to keep the two in sync.
///
/// # Errors
///
/// Returns [`Error::Os`] if the `TIOCGWINSZ` request fails — typically because
/// `fd` is not a terminal at all.
#[ inline ]
pub fn get_win_size( fd : RawFd ) -> Result< ( u16, u16 ) >
{
  let mut size = WinSizeRaw { ws_row : 0, ws_col : 0, ws_xpixel : 0, ws_ypixel : 0 };
  // SAFETY: TIOCGWINSZ writes exactly one `struct winsize` through the pointer.
  // `size` is a live, correctly-typed `#[repr(C)]` local that outlives the call.
  let rc = unsafe { ioctl( fd, TIOCGWINSZ, core::ptr::addr_of_mut!( size ) ) };
  if rc != 0
  {
    return Err( Error::last_os( "ioctl(TIOCGWINSZ)" ) );
  }
  Ok( ( size.ws_row, size.ws_col ) )
}

/// Put the terminal behind `fd` into raw mode, returning the attributes it had
/// before — the only way to undo this later is [`restore_termios`] with the
/// value returned here.
///
/// Raw mode (`cfmakeraw`) disables canonical line buffering, local echo, and
/// most input/output translation, so every byte the operator types or the
/// kernel delivers passes through untouched. Required once a caller takes over
/// relaying a child's pty output byte-for-byte: the operator's own terminal
/// driver must stop editing/echoing input itself, since the child's pty slave
/// already does its own line discipline on the far end.
///
/// # Errors
///
/// Returns [`Error::Os`] if `tcgetattr`/`tcsetattr` fails — typically because
/// `fd` is not a terminal at all.
#[ inline ]
pub fn enter_raw_mode( fd : RawFd ) -> Result< SavedTermios >
{
  let mut original = core::mem::MaybeUninit::< TermiosRaw >::uninit();
  // SAFETY: tcgetattr, on success, fully initializes the `TermiosRaw` behind a
  // valid, uniquely-borrowed pointer of the correct size; the call's own return
  // code is checked before the value is ever treated as initialized.
  let rc = unsafe { tcgetattr( fd, original.as_mut_ptr() ) };
  if rc != 0
  {
    return Err( Error::last_os( "tcgetattr" ) );
  }
  // SAFETY: tcgetattr returned success immediately above, which is glibc's own
  // contract for having fully written every field.
  let original = unsafe { original.assume_init() };
  let mut raw = original;
  // SAFETY: cfmakeraw only mutates the struct behind a valid, live, uniquely
  // borrowed pointer; it has no failure mode to report.
  unsafe { cfmakeraw( core::ptr::addr_of_mut!( raw ) ); }
  // SAFETY: `raw` is a fully-initialized, live local that outlives the call;
  // tcsetattr reads it exactly once and does not retain the pointer.
  let rc = unsafe { tcsetattr( fd, TCSANOW, core::ptr::addr_of!( raw ) ) };
  if rc != 0
  {
    return Err( Error::last_os( "tcsetattr" ) );
  }
  Ok( SavedTermios( original ) )
}

/// Restore `fd`'s terminal to the attributes captured by [`enter_raw_mode`].
///
/// # Errors
///
/// Returns [`Error::Os`] if `tcsetattr` fails.
#[ inline ]
pub fn restore_termios( fd : RawFd, saved : SavedTermios ) -> Result< () >
{
  // SAFETY: `saved.0` is a live local holding a previously-valid `TermiosRaw`
  // (the only way to construct one is a prior successful `tcgetattr`);
  // tcsetattr reads it exactly once and does not retain the pointer.
  let rc = unsafe { tcsetattr( fd, TCSANOW, core::ptr::addr_of!( saved.0 ) ) };
  if rc != 0
  {
    return Err( Error::last_os( "tcsetattr" ) );
  }
  Ok( () )
}

/// Whether the terminal behind `fd` is in canonical mode — line-buffered, the
/// state a program leaves its terminal in whenever it is not driving it itself.
///
/// On a pty master, Linux answers for the slave: `TCGETS` on a master is
/// redirected to its peer, so this reports the mode the child left its own side
/// of the pty in.
///
/// # Errors
///
/// Returns [`Error::Os`] if `tcgetattr` fails — typically because `fd` is not a
/// terminal at all.
#[ inline ]
pub fn is_canonical( fd : RawFd ) -> Result< bool >
{
  let mut attrs = core::mem::MaybeUninit::< TermiosRaw >::uninit();
  // SAFETY: tcgetattr, on success, fully initializes the `TermiosRaw` behind a
  // valid, uniquely-borrowed pointer of the correct size; the call's own return
  // code is checked before the value is ever treated as initialized.
  let rc = unsafe { tcgetattr( fd, attrs.as_mut_ptr() ) };
  if rc != 0
  {
    return Err( Error::last_os( "tcgetattr" ) );
  }
  // SAFETY: tcgetattr returned success immediately above, which is glibc's own
  // contract for having fully written every field.
  let attrs = unsafe { attrs.assume_init() };
  Ok( attrs.c_lflag & ICANON != 0 )
}

/// Stop the process `pid` with `SIGSTOP`, the one stop the kernel never
/// discards — unlike `SIGTSTP`, which it drops for an orphaned process group,
/// as a child leading its own session on a pty is in.
///
/// # Errors
///
/// Returns [`Error::Os`] if `pid` cannot name a single process (0 or 1, which
/// `kill` would read as "the caller's group" or "every process"), or if `kill`
/// fails.
#[ inline ]
pub fn stop_process( pid : u32 ) -> Result< () >
{
  signal_process( pid, SIGSTOP, "kill(SIGSTOP)" )
}

/// Resume every process in the process group `pgid` with `SIGCONT`.
///
/// # Errors
///
/// Returns [`Error::Os`] if `pgid` cannot name a process group (0 or 1), or if
/// `kill` fails.
#[ inline ]
pub fn continue_group( pgid : u32 ) -> Result< () >
{
  signal_group( pgid, SIGCONT, "kill(SIGCONT)" )
}

/// Stop the process `pid` with `SIGTSTP`, the stop `Ctrl-Z` raises at a
/// terminal — which the kernel discards if `pid`'s process group is orphaned.
///
/// # Errors
///
/// As [`stop_process`].
#[ inline ]
pub fn terminal_stop( pid : u32 ) -> Result< () >
{
  signal_process( pid, SIGTSTP, "kill(SIGTSTP)" )
}

/// Stop the calling process with `SIGTSTP`, returning once it is continued —
/// or at once, if its process group is orphaned and the kernel discards the stop.
///
/// `raise` directs the signal at the calling thread, so the stop is acted on
/// before this returns whichever thread calls it. `kill` on the caller's own
/// process would not: the kernel hands a process-wide signal to the main thread,
/// and any other calling thread runs on until the stop reaches it.
///
/// # Errors
///
/// Returns [`Error::Os`] if `raise` fails.
#[ inline ]
pub fn terminal_stop_self() -> Result< () >
{
  // SAFETY: raise takes one integer and no pointers.
  if unsafe { raise( SIGTSTP ) } != 0
  {
    return Err( Error::last_os( "raise(SIGTSTP)" ) );
  }
  Ok( () )
}

/// Send `sig` to the one process `pid` (`kill(pid, sig)`).
fn signal_process( pid : u32, sig : c_int, op : &'static str ) -> Result< () >
{
  let pid = checked_id( pid, op )?;
  // SAFETY: kill takes two integers and no pointers; a positive pid addresses
  // exactly one process, checked above to be a real process id.
  if unsafe { kill( pid, sig ) } != 0
  {
    return Err( Error::last_os( op ) );
  }
  Ok( () )
}

/// Send `sig` to every process in the process group `pgid` (`kill(-pgid, sig)`).
fn signal_group( pgid : u32, sig : c_int, op : &'static str ) -> Result< () >
{
  let pgid = checked_id( pgid, op )?;
  // SAFETY: kill takes two integers and no pointers; a negative pid addresses
  // the process group `pgid`, checked above to be a real group id.
  if unsafe { kill( -pgid, sig ) } != 0
  {
    return Err( Error::last_os( op ) );
  }
  Ok( () )
}

/// `id` as a `kill` argument, refusing the two values that do not name one
/// process or group: `kill(0)` is the caller's own group and `kill(±1)` is
/// every process the caller may signal.
fn checked_id( id : u32, op : &'static str ) -> Result< c_int >
{
  match c_int::try_from( id )
  {
    Ok( id ) if id > 1 => Ok( id ),
    _ => Err( Error::Os { op, source : std::io::Error::from_raw_os_error( EINVAL ) } ),
  }
}

/// Arrange for the spawned child to lead a new session whose controlling
/// terminal is `slave`.
///
/// Registers a `pre_exec` hook that runs in the forked child between `fork` and
/// `exec`. Both calls it makes are async-signal-safe, which is the binding
/// constraint on anything executed in that window.
///
/// Without this, the child has no controlling terminal: job control, `Ctrl-C`
/// delivery, and `SIGWINCH` on resize all fail silently.
///
/// The terminal is claimed through descriptor 0 rather than the parent's own
/// slave descriptor, because `std`'s child-side setup performs its stdio `dup2`
/// calls *before* running any `pre_exec` closure — by the time this hook runs,
/// descriptor 0 already refers to the slave. Using it avoids depending on the
/// parent's copy still being open at that point.
#[ inline ]
pub fn attach_controlling_terminal( cmd : &mut Command )
{
  /// The child's stdin, already redirected to the pty slave when `pre_exec` runs.
  const CHILD_STDIN_FD : RawFd = 0;

  use std::os::unix::process::CommandExt as _;

  // SAFETY: `pre_exec` requires the closure to be async-signal-safe, because it
  // runs after fork(2) in a process that may hold locks from arbitrary parent
  // threads. `setsid` and `ioctl` are both on the POSIX async-signal-safe list;
  // the closure allocates nothing, takes no locks, and touches no shared state.
  unsafe
  {
    cmd.pre_exec( move ||
    {
      if setsid() < 0
      {
        return Err( std::io::Error::last_os_error() );
      }
      if ioctl( CHILD_STDIN_FD, TIOCSCTTY, CTTY_STEAL_NO ) != 0
      {
        return Err( std::io::Error::last_os_error() );
      }
      Ok( () )
    });
  }
}
