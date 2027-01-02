//! Caller-side terminal primitives, exercised against a real terminal device.
//!
//! A pty slave is a genuine terminal to the kernel — `tcgetattr`, `tcsetattr`,
//! and `TIOCGWINSZ` behave on it exactly as on the terminal a relay fronts — so
//! it stands in for the operator's own terminal here. Observation goes through
//! `stty` on a second, independent slave descriptor: terminal attributes belong
//! to the device, not to a descriptor, so a change made through one is visible
//! through the other.
//!
//! ## Specification References
//!
//! - `docs/feature/004_real_terminal.md` — raw-mode guard and size query
//!
//! ## Coverage
//!
//! | TC | Scenario | Expected |
//! |----|----------|----------|
//! | rt01 | `real_terminal_size` on a resized terminal | Reports the configured size |
//! | rt02 | `real_terminal_size` on a non-terminal | `Error::Os` naming `ioctl(TIOCGWINSZ)` |
//! | rt03 | `RawModeGuard::enter` | `stty -a` shows `-icanon` and `-echo` |
//! | rt04 | Dropping the guard | `stty -g` matches the pre-guard settings exactly |
//! | rt05 | `RawModeGuard::enter` on a non-terminal | `Error::Os` naming `tcgetattr` |

use std::os::fd::AsRawFd;
use std::process::Command;

use claude_pty_core::{ real_terminal_size, Error, Pty, RawModeGuard, WinSize };

/// Run `stty <args>` against `pty`'s slave, on a descriptor of its own.
fn stty( pty : &Pty, args : &[ &str ] ) -> String
{
  let slave = pty.open_slave().expect( "open_slave for stty failed" );
  let output = Command::new( "stty" )
    .args( args )
    .stdin( slave )
    .output()
    .expect( "cannot run stty — is it on PATH?" );
  assert!( output.status.success(), "stty {args:?} failed: {output:?}" );
  String::from_utf8_lossy( &output.stdout ).trim().to_string()
}

/// rt01: the size query reads back what the terminal was last told.
///
/// The read-side counterpart of `Pty::resize` — what a relay calls on its own
/// terminal before forwarding the size to a child's pty, and again on every
/// resize.
#[ test ]
fn rt01_size_reads_back_the_configured_size()
{
  let pty = Pty::open().expect( "pty allocation failed" );
  pty.resize( WinSize::new( 37, 121 ) ).expect( "resize failed" );
  let slave = pty.open_slave().expect( "open_slave failed" );

  let size = real_terminal_size( slave.as_raw_fd() ).expect( "size query on a real terminal failed" );

  assert_eq!( size, WinSize::new( 37, 121 ), "size query disagrees with the size just set" );
}

/// rt02: the size query fails loudly on something that is not a terminal.
///
/// A relay must be able to tell "not a terminal" apart from "a terminal of size
/// zero" — the latter would render the child into a zero-cell window.
#[ test ]
fn rt02_size_on_a_non_terminal_is_an_os_error()
{
  let null = std::fs::File::open( "/dev/null" ).expect( "cannot open /dev/null" );

  let result = real_terminal_size( null.as_raw_fd() );

  assert!(
    matches!( result, Err( Error::Os { op : "ioctl(TIOCGWINSZ)", .. } ) ),
    "expected Os error naming ioctl(TIOCGWINSZ), got {result:?}",
  );
}

/// rt03: raw mode turns off canonical line editing and local echo.
///
/// Both matter for a relay: with either still on, the caller's own terminal
/// driver would edit or echo the operator's keystrokes before the child ever saw
/// them — on top of whatever the child's pty does on the far end. Tokens are
/// matched whole, so `-echoe`/`-echok` cannot satisfy the `-echo` check.
#[ test ]
fn rt03_guard_enters_raw_mode()
{
  let pty = Pty::open().expect( "pty allocation failed" );
  let slave = pty.open_slave().expect( "open_slave failed" );

  let _guard = RawModeGuard::enter( slave.as_raw_fd() ).expect( "entering raw mode failed" );
  let during = stty( &pty, &[ "-a" ] );
  let tokens : Vec< &str > = during.split_whitespace().collect();

  assert!( tokens.contains( &"-icanon" ), "canonical mode still on under the guard: {during}" );
  assert!( tokens.contains( &"-echo" ), "local echo still on under the guard: {during}" );
}

/// rt04: dropping the guard restores every attribute, not just the two rt03 checks.
///
/// `stty -g` serializes the complete settings, so equality here means the
/// operator's shell gets back exactly the terminal it handed over — the failure
/// this guard exists to prevent is a shell left echoing nothing after the relay
/// ends.
#[ test ]
fn rt04_drop_restores_the_original_settings()
{
  let pty = Pty::open().expect( "pty allocation failed" );
  let slave = pty.open_slave().expect( "open_slave failed" );
  let before = stty( &pty, &[ "-g" ] );

  let guard = RawModeGuard::enter( slave.as_raw_fd() ).expect( "entering raw mode failed" );
  let during = stty( &pty, &[ "-g" ] );
  drop( guard );
  let after = stty( &pty, &[ "-g" ] );

  assert_ne!( during, before, "entering raw mode changed nothing — rt04 would pass vacuously" );
  assert_eq!( after, before, "settings after the guard dropped differ from before it was taken" );
}

/// rt05: entering raw mode fails loudly on something that is not a terminal.
///
/// The guard must never be constructed at all when there was nothing to save —
/// a guard without a saved state would "restore" garbage on drop.
#[ test ]
fn rt05_guard_on_a_non_terminal_is_an_os_error()
{
  let null = std::fs::File::open( "/dev/null" ).expect( "cannot open /dev/null" );

  let result = RawModeGuard::enter( null.as_raw_fd() );

  assert!(
    matches!( result, Err( Error::Os { op : "tcgetattr", .. } ) ),
    "expected Os error naming tcgetattr, got {result:?}",
  );
}
