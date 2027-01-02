//! Interactive-mode resume-rejection fallback (BUG-648) — requires a real PTY.
#![ cfg( unix ) ]
//!
//! `run_interactive()`'s default (no `--timeout`, real-TTY) path ran
//! `builder.execute_interactive()` with fully inherited stdio and no equivalent of
//! `run_print_mode()`'s BUG-428 fallback: claude's own resume-rejection ("No
//! conversation found to continue") surfaced raw to the user's terminal with no
//! recovery. Reproducing this requires `std::io::stdin().is_terminal()` to
//! genuinely return `true` inside the spawned `clr` subprocess — every other test
//! in this crate invokes `clr` via `Command::output()`, which pipes stdio and can
//! never satisfy that check, so this file uses `claude_pty_core::PtySession`
//! (already an in-workspace, feature-gated dependency of this crate — see
//! `claude_daemon_core`'s own use of it) to attach the child to a genuine
//! pseudo-terminal instead.
//!
//! ## Coverage
//!
//! | TC | Scenario | Expected |
//! |----|----------|----------|
//! | IR-1 | Bare `clr` on a real TTY; claude rejects `-c` | Falls back to a fresh session and succeeds, same as BUG-428's print-mode fallback |

mod cli_binary_test_helpers;
use cli_binary_test_helpers::make_session_for;
use claude_pty_core::{ PtySession, SessionConfig };
use core::time::Duration;

/// Write a fake `claude` shell script to a temp dir and return `(TempDir, script_dir_path)`.
fn write_fake_claude( script : &str ) -> ( tempfile::TempDir, std::path::PathBuf )
{
  use std::os::unix::fs::PermissionsExt as _;
  let tmp  = tempfile::tempdir().expect( "create temp dir" );
  let fake = tmp.path().join( "claude" );
  std::fs::write( &fake, script ).expect( "write fake claude" );
  std::fs::set_permissions( &fake, std::fs::Permissions::from_mode( 0o755 ) )
    .expect( "chmod fake claude" );
  let dir = tmp.path().to_path_buf();
  ( tmp, dir )
}

/// Run `session` to completion, collecting every byte written to the pty, bounded by
/// `max_wait` so a regression that hangs the child fails the test loudly instead of
/// hanging the suite.
fn drain_to_completion( mut session : PtySession, max_wait : Duration ) -> ( String, std::process::ExitStatus )
{
  use std::io::Read;

  let mut reader = session.take_reader().expect( "reader not yet taken" );
  let ( tx, rx ) = std::sync::mpsc::channel();
  std::thread::spawn( move ||
  {
    let mut buf = Vec::new();
    let _ = reader.read_to_end( &mut buf );
    let _ = tx.send( buf );
  } );

  let start = std::time::Instant::now();
  let status = loop
  {
    if let Some( status ) = session.try_wait().expect( "try_wait" )
    {
      break status;
    }
    assert!(
      start.elapsed() < max_wait,
      "child did not exit within {max_wait:?} — interactive resume-rejection fallback may be hanging",
    );
    std::thread::sleep( Duration::from_millis( 50 ) );
  };

  let bytes = rx.recv_timeout( Duration::from_secs( 5 ) )
    .expect( "pty reader thread did not report output after child exit" );
  let _ = session.shutdown();
  ( String::from_utf8_lossy( &bytes ).to_string(), status )
}

/// IR-1: bare `clr` (no message, no flags) on a real TTY, in a directory with a
/// genuine prior session, where the fake `claude` rejects any `-c` attempt — must
/// fall back to a fresh session (dropping `-c`) and succeed, emitting clr's own
/// diagnostic, exactly mirroring `bug_reproducer_428_resume_rejected_no_retry`'s
/// print-mode assertions.
///
/// `test_kind`: bug_reproducer(BUG-648)
///
/// ## Root Cause
/// `run_interactive()`'s default path inherited stdin/stdout/stderr directly via
/// `execute_interactive()`/`Command::status()` — no interception point existed at
/// all, so the BUG-428 fallback (which depends on captured output) was structurally
/// unreachable from this path. The gap was scoped to `run_print_mode()` only when
/// BUG-428 was originally fixed; `run_interactive()` — the single most common
/// invocation shape, bare `clr` with no flags — never received an equivalent.
///
/// ## Why Not Caught
/// No prior test exercised `run_interactive()`'s fast (`timeout_secs == 0`) path
/// under a genuine TTY with a rejecting `claude`: doing so requires
/// `stdin().is_terminal()` to return `true` inside the subprocess, which every
/// existing helper (`run_cli_with_env`, `run_with_path_env`, etc.) cannot provide
/// since they invoke `clr` via `Command::output()` (always piped).
///
/// ## Fix Applied
/// `run_interactive_attempt()` (`execution.rs`) replaces the bare
/// `execute_interactive()` call in the `timeout_secs == 0` branch: spawns via the
/// new `ClaudeCommand::spawn_tty_stderr_piped()` (stdin/stdout still fully
/// inherited; only stderr piped), tees every stderr line live to the real stderr
/// while watching for `RESUME_REJECTED_MARKER`, and on a one-shot basis retries
/// with `-c` dropped — mirroring `run_print_mode()`'s BUG-428 mechanism.
///
/// ## Prevention
/// A reactive fallback keyed on a subprocess's captured output must be checked
/// against every dispatch path that can reach the same subprocess invocation, not
/// just the one the original bug report happened to repro against — BUG-428's own
/// generalized lesson, now generalized a second time from print mode to interactive
/// mode specifically.
///
/// ## Pitfall
/// Only stderr is intercepted; stdin/stdout stay fully inherited so the real
/// interactive TTY rendering and keystroke input are never altered on the success
/// path — see `run_interactive_attempt()`'s own doc comment for why piping stdout
/// too would be a strictly worse tradeoff.
#[ test ]
fn bug_reproducer_648_interactive_resume_rejected_falls_back()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );

  // Seed a genuine-turn session for the EXACT directory clr will run in — bare
  // invocation resolves `session_from_dir` from cwd (no --from), so this must match
  // byte-for-byte what `PtySession`'s `cwd()` is given below.
  let _jsonl = make_session_for( claude_home.path(), target_str, "00000000-0000-0000-0000-000000000648" );

  // Same rejection script BUG-428's print-mode reproducer uses: rejects any `-c`,
  // succeeds once it is dropped.
  let script = "#!/bin/sh\nfor a in \"$@\"; do\n  if [ \"$a\" = \"-c\" ]; then\n    echo 'No conversation found to continue' >&2\n    exit 1\n  fi\ndone\necho FRESH_SESSION_OK\nexit 0\n";
  let ( _tmp, fake_dir ) = write_fake_claude( script );
  let path_val = format!( "{}:{}", fake_dir.display(), std::env::var( "PATH" ).unwrap_or_default() );

  let claude_home_str = claude_home.path().to_str().expect( "claude home path is not UTF-8" );
  let bin = env!( "CARGO_BIN_EXE_clr" );
  let config = SessionConfig::new( bin )
    .cwd( target_dir.path() )
    .env( "PATH", path_val )
    .env( "CLAUDE_HOME", claude_home_str )
    .env( "HOME", claude_home_str );

  let session = PtySession::spawn( &config ).expect( "spawn clr under pty" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  assert!(
    status.success(),
    "a resume-rejected interactive session must fall back to a fresh session and \
     succeed (unfixed: claude's raw rejection surfaces and the process exits \
     non-zero with no recovery). Captured pty output:\n{output}",
  );
  assert!(
    output.contains( "FRESH_SESSION_OK" ),
    "the fallback retry without -c must actually run and its output must reach the \
     terminal. Captured pty output:\n{output}",
  );
  assert!(
    output.contains( "was not resumable" ),
    "clr must emit its own diagnostic explaining the fallback, exactly as \
     run_print_mode()'s BUG-428 fallback does (unfixed: claude's raw, \
     uncontextualized rejection is the only thing the user sees). Captured pty \
     output:\n{output}",
  );
}
