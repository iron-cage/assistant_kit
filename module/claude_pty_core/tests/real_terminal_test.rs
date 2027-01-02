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
//! - `docs/feature/004_real_terminal.md` — raw-mode guard, size query, job suspension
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
//! | rt06 | `suspend_own_job` in a job of a job-control shell | The job stops (`$?` 148) and returns only after `fg` |
//! | rt07 | `suspend_own_job` with nothing doing job control | Returns at once — the kernel discards the stop |
//! | rt08 | `suspend_own_job` in a job whose leader is a wrapper `sh` | The wrapper stops too, so the shell sees the job stop |

use core::time::Duration;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::process::Command;

use claude_pty_core::{ real_terminal_size, suspend_own_job, Error, Pty, PtySession, RawModeGuard, SessionConfig, WinSize };

/// Set in the copy of this test binary that rt06/rt07 run as their subject.
const SUSPEND_PROBE : &str = "PTY_CORE_SUSPEND_PROBE";

/// Longest a probe session may take, start to exit.
const RUN_TIMEOUT : Duration = Duration::from_secs( 20 );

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

/// The subject half of rt06/rt07. `suspend_own_job` stops the calling process, so it cannot run
/// inside the test itself: each test re-runs this binary as the probe, where this suspends and
/// reports. Returns whether this process is the probe.
fn run_as_suspend_probe() -> bool
{
  if std::env::var_os( SUSPEND_PROBE ).is_none()
  {
    return false;
  }
  suspend_own_job().expect( "suspend_own_job failed" );
  println!( "RESUMED" );
  true
}

/// Run `config` on a fresh pty to exit, returning everything it printed and its exit status,
/// bounded by [`RUN_TIMEOUT`].
fn run_on_pty( config : &SessionConfig ) -> ( String, std::process::ExitStatus )
{
  let mut session = PtySession::spawn( config ).expect( "spawn failed" );
  let mut reader = session.take_reader().expect( "reader already taken" );
  let ( tx, rx ) = std::sync::mpsc::channel();
  std::thread::spawn( move ||
  {
    // The master reports the slave's last close as `EIO`; what was read before it is kept.
    let mut out = Vec::new();
    let _ = reader.read_to_end( &mut out );
    let _ = tx.send( out );
  } );
  let out = rx.recv_timeout( RUN_TIMEOUT ).expect( "the probe session did not finish in time" );
  let status = session.shutdown().expect( "shutdown failed" );
  ( String::from_utf8_lossy( &out ).into_owned(), status )
}

/// rt06: `suspend_own_job` stops the caller's job and returns only once the job is continued.
///
/// `set -m` gives the shell job control, so the probe runs as a job in its own process group
/// whose parent, the shell, shares its session — not orphaned, so `SIGTSTP` lands. The shell
/// then reports the stop (`$?` is 128 + `SIGTSTP`) and continues the job with `fg`; the probe's
/// `RESUMED` must come after that report, never before it.
#[ test ]
fn rt06_suspend_own_job_stops_the_job_until_fg()
{
  if run_as_suspend_probe()
  {
    return;
  }
  let exe = std::env::current_exe().expect( "current_exe failed" );
  let script = "set -m; \"$PROBE_EXE\" --exact rt06_suspend_own_job_stops_the_job_until_fg --nocapture; \
    echo \"STOPPED_WITH=$?\"; fg >/dev/null; echo \"EXITED_WITH=$?\"";
  let config = SessionConfig::new( "bash" ).arg( "-c" ).arg( script ).env( "PROBE_EXE", exe ).env( SUSPEND_PROBE, "1" );
  let ( out, status ) = run_on_pty( &config );

  assert!( status.success(), "the shell around the probe failed: {out:?}" );
  let stopped = out.find( "STOPPED_WITH=148" )
    .unwrap_or_else( || panic!( "the probe's job never stopped on SIGTSTP: {out:?}" ) );
  let resumed = out.find( "RESUMED" )
    .unwrap_or_else( || panic!( "the probe never came back from suspend_own_job: {out:?}" ) );
  assert!( stopped < resumed, "suspend_own_job returned before the job was continued: {out:?}" );
  assert!( out.contains( "EXITED_WITH=0" ), "the continued probe did not finish cleanly: {out:?}" );
}

/// rt07: with nothing doing job control, `suspend_own_job` returns at once.
///
/// Spawned straight onto a pty, the probe leads its own session, so its process group is
/// orphaned and the kernel discards `SIGTSTP`. The call must come back rather than leave the
/// caller waiting on a `fg` nobody can give.
#[ test ]
fn rt07_suspend_own_job_without_job_control_returns_at_once()
{
  if run_as_suspend_probe()
  {
    return;
  }
  let exe = std::env::current_exe().expect( "current_exe failed" );
  let config = SessionConfig::new( exe )
    .arg( "--exact" )
    .arg( "rt07_suspend_own_job_without_job_control_returns_at_once" )
    .arg( "--nocapture" )
    .env( SUSPEND_PROBE, "1" );
  let ( out, status ) = run_on_pty( &config );

  assert!( status.success(), "the probe failed: {out:?}" );
  assert!( out.contains( "RESUMED" ), "suspend_own_job never returned: {out:?}" );
}

/// rt08: under a wrapper, `suspend_own_job` stops the wrapper too, so the shell gets its terminal.
///
/// The shell watches only its own child — here `sh`, which runs the probe and waits for it. Were
/// only the probe to stop, `sh` would keep waiting, the shell would never see its job stop, and
/// the terminal would hang: the failure Claude Code itself fixed for launches through `npx`. The
/// trailing `exit` keeps `sh` from `exec`ing the probe in its own place.
#[ test ]
fn rt08_suspend_own_job_stops_a_wrapper_in_the_same_job()
{
  if run_as_suspend_probe()
  {
    return;
  }
  let exe = std::env::current_exe().expect( "current_exe failed" );
  let script = "set -m; sh -c '\"$PROBE_EXE\" --exact rt08_suspend_own_job_stops_a_wrapper_in_the_same_job --nocapture; exit $?'; \
    echo \"STOPPED_WITH=$?\"; fg >/dev/null; echo \"EXITED_WITH=$?\"";
  let config = SessionConfig::new( "bash" ).arg( "-c" ).arg( script ).env( "PROBE_EXE", exe ).env( SUSPEND_PROBE, "1" );
  let ( out, status ) = run_on_pty( &config );

  assert!( status.success(), "the shell around the wrapper failed: {out:?}" );
  let stopped = out.find( "STOPPED_WITH=148" )
    .unwrap_or_else( || panic!( "the wrapper never stopped, so the job never did: {out:?}" ) );
  let resumed = out.find( "RESUMED" )
    .unwrap_or_else( || panic!( "the probe never came back from suspend_own_job: {out:?}" ) );
  assert!( stopped < resumed, "suspend_own_job returned before the job was continued: {out:?}" );
  assert!( out.contains( "EXITED_WITH=0" ), "the continued job did not finish cleanly: {out:?}" );
}
