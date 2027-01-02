//! REPL session-lifetime tests for `clg --repl` (task-482 and BUG-662 reproducers).
//!
//! ## Coverage
//!
//! T01-T03 per `task/claude_storage/482_repl_eof_infinite_busy_loop.md`'s
//! Test Matrix — stdin EOF must exit the REPL cleanly instead of spinning
//! in a tight `read_line() -> Ok(0) -> continue` busy-loop, and the
//! explicit `exit` path must keep working.
//!
//! BUG-662 — a command that fails with exit code 2 one-shot must print its
//! error in the REPL and leave the session running.
//!
//! Every test runs the real `clg` binary as a subprocess with piped stdin
//! and a hard timeout: a regression to the busy-loop kills the child and
//! fails the assertion loudly instead of hanging the suite.
//!
//! ## Test Case Index
//!
//! | ID | Test Name | Category |
//! |----|-----------|----------|
//! | T01 | `t01_repl_immediate_eof_exits_cleanly` | EOF Handling |
//! | T02 | `t02_repl_eof_after_command_exits_cleanly` | EOF Handling |
//! | T03 | `t03_repl_explicit_exit_still_works` | Regression |
//! | BUG-662 | `bug_662_a_miss_leaves_the_repl_running` | Failing Commands |
// BUG-662 — a command failing inside a REPL session

mod common;

use core::time::Duration;

/// Hard ceiling for one REPL subprocess run. The buggy build spins forever;
/// a healthy build exits in well under a second. Generous enough for a
/// loaded CI container, tight enough to fail fast on regression.
const REPL_TIMEOUT : Duration = Duration::from_secs( 10 );

/// Build an `assert_cmd` command for `clg --repl` with piped stdin and an
/// isolated storage root, so no REPL-internal command can touch live state.
///
/// Wraps `common::clg_cmd()` via `assert_cmd::Command::from_std` because
/// only `assert_cmd::Command` offers `.timeout()` — the anti-hang guard
/// this test file exists to provide (AF1).
fn repl_cmd( home : &tempfile::TempDir ) -> assert_cmd::Command
{
  let mut cmd = assert_cmd::Command::from_std( common::clg_cmd() );
  cmd
    .arg( "--repl" )
    .env( "HOME", home.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", home.path().join( "storage" ).to_str().unwrap() )
    .timeout( REPL_TIMEOUT );
  cmd
}

// test_kind: bug_reproducer(task-482)
//
// ## Root Cause
// `run_repl()`'s read loop handled only the `Err` arm of
// `io::stdin().read_line()`. EOF returns `Ok(0)` — not `Err` — so the
// empty buffer trimmed to `""`, hit `if input.is_empty() { continue; }`,
// and looped straight back into `read_line`, which at EOF returns `Ok(0)`
// again immediately without blocking: a tight busy-loop pegging a CPU
// core, escapable only by SIGINT/SIGKILL.
//
// ## Why Not Caught
// No test ever drove the REPL as a subprocess; REPL coverage before this
// file was limited to help-interception logic tested via one-shot argv
// invocations, which never reach the interactive read loop.
//
// ## Fix Applied
// The `if let Err(e)` form became a 3-arm `match`: `Ok(0)` prints a
// newline (closing the unterminated `> ` prompt line) plus the same
// `Goodbye!` farewell as the explicit `exit` path and breaks the loop;
// `Ok(_)` proceeds; `Err(e)` keeps the pre-existing message + continue.
//
// ## Prevention
// Any future REPL input-loop change must keep an explicit `Ok(0)` arm;
// these timeout-guarded subprocess tests fail loudly (child killed at
// REPL_TIMEOUT) if EOF ever falls back into the spin.
//
// ## Pitfall
// `read_line` signals EOF in-band as `Ok(0)`, not out-of-band as `Err`.
// Any `if let Err` / `let-else` handling of `read_line` silently treats
// EOF as "empty input" — in a loop, that is an infinite spin, because
// reads at EOF do not block.

/// T01: `clg --repl` with empty piped stdin (immediate EOF) exits 0
/// promptly with a farewell, instead of spinning forever.
#[ test ]
fn t01_repl_immediate_eof_exits_cleanly()
{
  let home = tempfile::TempDir::new().unwrap();
  let assert = repl_cmd( &home ).write_stdin( "" ).assert();
  let out = assert.get_output().clone();
  assert.success();
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    stdout.contains( "Goodbye!" ),
    "EOF exit must print the farewell; stdout: {stdout}"
  );
}

/// T02: a command followed by EOF is processed, then the REPL exits 0
/// cleanly — EOF after real input takes the same clean-exit path.
#[ test ]
fn t02_repl_eof_after_command_exits_cleanly()
{
  let home = tempfile::TempDir::new().unwrap();
  let assert = repl_cmd( &home ).write_stdin( "help\n" ).assert();
  let out = assert.get_output().clone();
  assert.success();
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    stdout.contains( "storage explorer" ),
    "the `help` line must render global usage (tagline) before EOF exit; stdout: {stdout}"
  );
  assert!(
    stdout.contains( "Goodbye!" ),
    "EOF after a command must still print the farewell; stdout: {stdout}"
  );
}

/// T03 (regression): the explicit `exit` command keeps working unchanged.
#[ test ]
fn t03_repl_explicit_exit_still_works()
{
  let home = tempfile::TempDir::new().unwrap();
  let assert = repl_cmd( &home ).write_stdin( "exit\n" ).assert();
  let out = assert.get_output().clone();
  assert.success();
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    stdout.contains( "Goodbye!" ),
    "explicit exit must print the farewell; stdout: {stdout}"
  );
}

/// The session id BUG-662's follow-up line locates; `.session.locate session::`
/// computes its path without reading the disk, so the line can't miss.
const BUG_662_SESSION : &str = "00000000-0000-4000-8000-000000000662";

/// Feed `cmd`'s REPL the failing `line`, then a `.session.locate` that must
/// still run, and assert the REPL printed `message` and reached EOF cleanly.
fn assert_repl_outlives_miss( cmd : &mut assert_cmd::Command, line : &str, message : &str, path : &str )
{
  let input = format!( "{line}\n.session.locate session::{BUG_662_SESSION} path::{path}\n" );
  let assert = cmd.write_stdin( input ).assert();
  let out = assert.get_output();
  let stdout = String::from_utf8_lossy( &out.stdout );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert_eq!(
    out.status.code(), Some( 0 ),
    "`{line}` must not end the REPL;\nstdout: {stdout}\nstderr: {stderr}"
  );
  assert!( stderr.contains( message ), "`{line}` must print `{message}`; stderr: {stderr}" );
  assert!(
    stdout.contains( &format!( "{BUG_662_SESSION}.jsonl\n" ) ),
    "the line after `{line}` must still run; stdout: {stdout}"
  );
  assert!( stdout.contains( "Goodbye!" ), "the REPL must end at EOF; stdout: {stdout}" );
}

// test_kind: bug_reproducer(BUG-662)
//
// ## Root Cause
// Nine routines picked their documented exit code 2 by calling
// `std::process::exit( 2 )` themselves. One-shot mode runs one routine per
// process, so that worked there; the REPL runs every line's routine in the
// REPL's own process, so the same call ended the session and dropped the
// lines after it.
//
// ## Why Not Caught
// The REPL tests fed it only `help` and `exit`, never a failing command, and
// each command's exit-2 test runs it one-shot, where exiting is what's wanted.
//
// ## Fix Applied
// The routines return `exit_2_error( message )`, an ordinary error that also
// records exit code 2. `execute_oneshot` exits with the recorded code; the
// REPL prints the error like any other and never reads the code.
//
// ## Prevention
// This test feeds the REPL each of the nine calls' misses, then a line that
// must still run; a routine that ends the process fails it at once.
//
// ## Pitfall
// A routine runs once per process only in one-shot mode. Whatever a routine
// does to the process, exiting included, happens to the whole REPL session.

/// BUG-662: every miss that exits 2 one-shot prints its error in the REPL and
/// leaves the session running, so the next line still runs.
#[ test ]
fn bug_662_a_miss_leaves_the_repl_running()
{
  let home = tempfile::TempDir::new().unwrap();
  let claude = home.path().join( ".claude" );
  let none = home.path().join( "none" );
  std::fs::create_dir_all( &none ).unwrap();
  // A project with no session: `.usage.price path::` finds it, then has nothing to price.
  let empty = home.path().join( "empty" );
  std::fs::create_dir_all( &empty ).unwrap();
  let encoded = claude_storage_core::encode_path( &empty ).unwrap();
  std::fs::create_dir_all( home.path().join( "storage" ).join( "projects" ).join( encoded ) ).unwrap();
  let missing = home.path().join( "missing" );
  let ( none, empty, missing ) = ( none.to_str().unwrap(), empty.to_str().unwrap(), missing.to_str().unwrap() );

  let no_project = "No project found for current directory".to_string();
  let misses =
  [
    ( ".session.tail".to_string(), no_project.clone() ),
    ( format!( ".session.tail path::{none}" ), format!( "No project found for path: {none}" ) ),
    ( ".usage.list".to_string(), no_project.clone() ),
    ( ".usage.aggregate".to_string(), no_project.clone() ),
    ( ".usage.price".to_string(), no_project ),
    ( format!( ".usage.price path::{empty}" ), "No session found in project".to_string() ),
    ( format!( ".storage.show path::{missing}" ), format!( "Storage root does not exist: {missing}" ) ),
    ( format!( ".session.locate path::{none}" ), "no sessions in ".to_string() ),
  ];
  for ( line, message ) in &misses
  {
    let mut cmd = repl_cmd( &home );
    cmd.current_dir( none ).env( "CLAUDE_HOME", &claude );
    assert_repl_outlives_miss( &mut cmd, line, message, none );
  }

  // `~` needs `HOME`: without it `.usage.price` can't resolve `path::`.
  let mut cmd = repl_cmd( &home );
  cmd.current_dir( none ).env( "CLAUDE_HOME", &claude ).env_remove( "HOME" );
  assert_repl_outlives_miss( &mut cmd, ".usage.price path::~/x", "No project found for path: ~/x (", none );
}
