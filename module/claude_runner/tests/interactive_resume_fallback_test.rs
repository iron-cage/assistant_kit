//! Interactive resume on a real terminal: the resume-rejection fallback (BUG-648, BUG-674)
//! and resuming a `-p`-started session by id (BUG-675) — requires a real PTY.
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
//! On a real terminal `clr` now relays the child through a pty of its own (BUG-674), so
//! these tests run two ptys deep: the test's pty stands in for the operator's terminal,
//! and `clr`'s relay puts the fake `claude` on a second one behind it.
//!
//! claude's interactive `-c` skips every session a `-p` run started, so a fallback alone
//! could never continue one (BUG-675). IR-10–IR-14 seed sessions recording the entrypoint
//! they were started under, as claude does, and a fake `claude` that answers `-c` the way
//! real claude would for those sessions.
//!
//! ## Coverage
//!
//! | TC | Scenario | Expected |
//! |----|----------|----------|
//! | IR-1 | Bare `clr` on a real TTY; claude rejects `-c` on stderr | Falls back to a fresh session and succeeds, same as BUG-428's print-mode fallback |
//! | IR-2 | Bare `clr` on a real TTY; claude rejects `-c` on stdout — real claude's shape | Same fallback; the retry drops `-c` |
//! | IR-3 | Keystrokes typed at the real terminal | Reach the child through the relay |
//! | IR-4 | The operator's terminal settings after a relayed session | Identical to before it |
//! | IR-5 | `--interactive` with no terminal attached; claude rejects `-c` on stderr | Stderr-tee path still falls back |
//! | IR-6 | The real terminal resized while the child runs | The child's pty takes the new size |
//! | IR-7 | `Ctrl-Z` under a job-control shell, then `fg` | `clr`'s job stops with the terminal restored and claude stopped too; `fg` brings claude back |
//! | IR-8 | `Ctrl-Z` with nothing doing job control | claude is resumed at once instead of left waiting |
//! | IR-9 | claude's suspend words in ordinary output, its pty still raw | No suspend — the session runs to its own exit |
//! | IR-10 | Bare `clr` on a real TTY; the only session was started by `-p`, which `-c` refuses | Resumed by id (`--resume <id>`), no fallback |
//! | IR-11 | An older interactive session and a newer `-p` one; `-c` would pick the older | The newer `-p` session is resumed by id |
//! | IR-12 | The most recent session was started interactively | `-c`, unchanged |
//! | IR-13 | The `-p` session's directory has a print-mode `claude` running | `-c`, never a second writer on a transcript in use |
//! | IR-14 | A `-p` session without a terminal: print mode, or `--interactive` | `-c`, unchanged |

mod cli_binary_test_helpers;
use cli_binary_test_helpers::{ make_session_for, run_cli_in_dir_isolated };
use claude_pty_core::{ PtySession, SessionConfig, WinSize };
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

/// Finish `config` for a run on a pty in `target_dir`: `fake_dir`'s `claude` first on
/// `PATH`, and `claude_home` as both `CLAUDE_HOME` and `HOME` so no real session or
/// config can leak in.
fn on_pty( config : SessionConfig, target_dir : &std::path::Path, claude_home : &std::path::Path, fake_dir : &std::path::Path ) -> SessionConfig
{
  let path_val = format!( "{}:{}", fake_dir.display(), std::env::var( "PATH" ).unwrap_or_default() );
  let claude_home_str = claude_home.to_str().expect( "claude home path is not UTF-8" );
  config
    .cwd( target_dir )
    .env( "PATH", path_val )
    .env( "CLAUDE_HOME", claude_home_str )
    .env( "HOME", claude_home_str )
}

/// Wait until the fake `claude` has created `marker` — its sign that it is running and ready
/// for input — bounded so a fake that never starts fails the test instead of hanging it.
fn wait_for_file( marker : &std::path::Path )
{
  let waited = std::time::Instant::now();
  while !marker.exists()
  {
    assert!( waited.elapsed() < Duration::from_secs( 10 ), "the fake claude never started" );
    std::thread::sleep( Duration::from_millis( 20 ) );
  }
}

/// The text after `tag` in `output`, up to the end of its line.
fn tagged_value( output : &str, tag : &str ) -> Option< String >
{
  output.split( tag ).nth( 1 )
    .and_then( | rest | rest.split( [ '\r', '\n' ] ).next() )
    .map( str::to_string )
}

/// A fake `claude` that suspends on `Ctrl-Z` the way real claude does. It runs its pty in raw
/// mode, as the TUI does, and marks itself started with `started`, recording its pid in
/// `pid_file`. On the keystroke it turns the pty canonical again, prints claude's notice and
/// sends `SIGTSTP` to its own process group. Leading its own session on the relay's pty, that
/// group is orphaned, so the kernel discards the stop, and the fake waits for the `SIGCONT`
/// that `fg` would bring, reporting `RESUMED` when it arrives.
fn suspending_fake_claude( started : &std::path::Path, pid_file : &std::path::Path ) -> String
{
  format!(
    "#!/bin/sh\n\
     stty raw -echo\n\
     echo $$ > '{pid}'\n\
     : > '{started}'\n\
     dd bs=1 count=1 >/dev/null 2>&1\n\
     stty sane\n\
     echo 'Claude Code has been suspended. Run fg to bring Claude Code back.'\n\
     trap 'echo RESUMED; exit 0' CONT\n\
     kill -TSTP 0\n\
     while :; do sleep 1; done\n",
    pid = pid_file.display(),
    started = started.display(),
  )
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
///
/// **Superseded (BUG-674):** real claude prints this rejection to stdout, not stderr,
/// so the stderr-only interception above never fired outside this test. On a real
/// terminal the attempt now runs through a pty relay that sees both streams; this
/// stderr-shaped case stays as a regression guard for that relay, and IR-2 covers
/// the stdout shape real claude actually produces.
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

  let config = on_pty( SessionConfig::new( env!( "CARGO_BIN_EXE_clr" ) ), target_dir.path(), claude_home.path(), &fake_dir );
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

/// IR-2: bare `clr` on a real TTY where the fake `claude` rejects `-c` on **stdout** —
/// the stream real claude uses — must fall back exactly as IR-1 does, and the retry must
/// be the one that dropped `-c`.
///
/// `test_kind`: bug_reproducer(BUG-674)
///
/// ## Root Cause
/// BUG-648's fallback watched only stderr, tee'd from a pipe, while stdout stayed
/// inherited straight to the terminal. Real interactive claude prints "No conversation
/// found to continue" to stdout — under `script`, the rejection was in the captured
/// terminal output while a separately redirected stderr stayed empty — so the marker
/// never passed through `clr` at all and the fallback could not fire.
///
/// ## Why Not Caught
/// BUG-648's reproducer (IR-1) wrote the marker with `>&2`, encoding the very assumption
/// under test, so it passed against a mechanism that never worked for real claude.
/// Nothing compared the fake's output shape against a capture of real claude.
///
/// ## Fix Applied
/// On a real terminal `run_interactive_attempt()` relays the child through a pty
/// (`relay.rs`, over `ClaudeCommand::spawn_pty()`): claude still sees a terminal on every
/// stream, and every byte it prints passes through `clr`, scanned for the marker on its
/// way to the real terminal.
///
/// ## Prevention
/// A fake standing in for an external program must be shaped from a capture of that
/// program's real behavior, not from the fix's own assumption about it — otherwise the
/// test verifies the assumption instead of the program.
///
/// ## Pitfall
/// Piping stdout to see it is no option for a TUI: claude would see a non-terminal stdout
/// and change how it runs. A pty is the only intercept point that still looks like a
/// terminal to the child.
#[ test ]
fn bug_reproducer_674_interactive_rejection_on_stdout_falls_back()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );
  let _jsonl = make_session_for( claude_home.path(), target_str, "00000000-0000-0000-0000-000000000674" );

  // Real claude's shape: the rejection on stdout, exit 1. Every invocation's arguments
  // are logged, so the test can tell the resume attempt from the retry.
  let args_log = claude_home.path().join( "fake_claude_args.log" );
  let script = format!(
    "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nfor a in \"$@\"; do\n  if [ \"$a\" = \"-c\" ]; then\n    echo 'No conversation found to continue'\n    exit 1\n  fi\ndone\necho FRESH_SESSION_OK\nexit 0\n",
    log = args_log.display(),
  );
  let ( _tmp, fake_dir ) = write_fake_claude( &script );

  let config = on_pty( SessionConfig::new( env!( "CARGO_BIN_EXE_clr" ) ), target_dir.path(), claude_home.path(), &fake_dir );
  let session = PtySession::spawn( &config ).expect( "spawn clr under pty" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  assert!(
    status.success(),
    "a rejection printed to stdout must still trigger the fallback (unfixed: clr never \
     sees stdout, so the raw rejection stands and clr exits non-zero). Captured pty \
     output:\n{output}",
  );
  assert!( output.contains( "FRESH_SESSION_OK" ), "the retry never ran. Captured pty output:\n{output}" );
  assert!( output.contains( "was not resumable" ), "clr's own diagnostic is missing. Captured pty output:\n{output}" );

  let calls = std::fs::read_to_string( &args_log ).expect( "the fake claude never ran" );
  let calls : Vec< &str > = calls.lines().collect();
  assert_eq!( calls.len(), 2, "expected one rejected resume and one retry, got: {calls:?}" );
  assert!( calls[ 0 ].split_whitespace().any( | a | a == "-c" ), "the first attempt was not a resume: {calls:?}" );
  assert!( !calls[ 1 ].split_whitespace().any( | a | a == "-c" ), "the retry still passed -c: {calls:?}" );
}

/// IR-3: keystrokes typed at the real terminal reach the child through the relay.
///
/// The input half of the relay. The fake `claude` reads one line from its own pty and
/// prints it back tagged, so the tag appearing proves the bytes crossed both ptys — typed
/// at the test's pty, read by `clr`, written into the child's.
#[ test ]
fn ir3_keystrokes_reach_the_child_through_the_relay()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let ( _tmp, fake_dir ) = write_fake_claude( "#!/bin/sh\nIFS= read -r line\necho \"GOT:[$line]\"\n" );

  let config = on_pty( SessionConfig::new( env!( "CARGO_BIN_EXE_clr" ) ), target_dir.path(), claude_home.path(), &fake_dir );
  let session = PtySession::spawn( &config ).expect( "spawn clr under pty" );
  session.write( b"ping\r" ).expect( "type into the outer terminal" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  assert!( status.success(), "relayed session failed. Captured pty output:\n{output}" );
  assert!( output.contains( "GOT:[ping]" ), "the typed line never reached the child. Captured pty output:\n{output}" );
}

/// IR-4: the operator's terminal comes back from a relayed session exactly as it went in.
///
/// The relay holds the real terminal in raw mode for the session; a restore that missed
/// would leave the operator's shell echoing nothing. One shell on the pty records
/// `stty -g` — every setting, serialized — on both sides of `clr`.
#[ test ]
fn ir4_terminal_settings_survive_a_relayed_session()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let ( _tmp, fake_dir ) = write_fake_claude( "#!/bin/sh\necho RELAYED_OK\n" );

  let script = format!(
    "printf 'BEFORE=%s\\n' \"$(stty -g)\"; '{clr}'; printf 'AFTER=%s\\n' \"$(stty -g)\"",
    clr = env!( "CARGO_BIN_EXE_clr" ),
  );
  let config = on_pty( SessionConfig::new( "sh" ).arg( "-c" ).arg( script ), target_dir.path(), claude_home.path(), &fake_dir );
  let session = PtySession::spawn( &config ).expect( "spawn shell under pty" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  let before = tagged_value( &output, "BEFORE=" ).unwrap_or_else( || panic!( "no BEFORE settings. Captured pty output:\n{output}" ) );
  let after = tagged_value( &output, "AFTER=" ).unwrap_or_else( || panic!( "no AFTER settings. Captured pty output:\n{output}" ) );

  assert!( status.success(), "shell around clr failed. Captured pty output:\n{output}" );
  assert!( output.contains( "RELAYED_OK" ), "the session never ran through clr. Captured pty output:\n{output}" );
  assert_eq!( after, before, "clr left the terminal changed. Captured pty output:\n{output}" );
}

/// IR-5: with no terminal attached, `--interactive` still falls back — through the
/// stderr tee, since a relay has no terminal on this end to front.
///
/// `Command::output()` gives `clr` a null stdin and piped stdout/stderr, so
/// `run_interactive_attempt()` must take the non-relay path; the fake rejects on stderr,
/// the one stream that path watches.
#[ test ]
fn ir5_no_terminal_falls_back_through_the_stderr_tee()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );
  let _jsonl = make_session_for( claude_home.path(), target_str, "00000000-0000-0000-0000-000000006745" );

  let script = "#!/bin/sh\nfor a in \"$@\"; do\n  if [ \"$a\" = \"-c\" ]; then\n    echo 'No conversation found to continue' >&2\n    exit 1\n  fi\ndone\necho FRESH_SESSION_OK\nexit 0\n";
  let ( _tmp, fake_dir ) = write_fake_claude( script );
  let path_val = format!( "{}:{}", fake_dir.display(), std::env::var( "PATH" ).unwrap_or_default() );
  let claude_home_str = claude_home.path().to_str().expect( "claude home path is not UTF-8" );

  let out = run_cli_in_dir_isolated(
    &[ "--interactive" ],
    target_dir.path(),
    &[ ( "PATH", path_val.as_str() ), ( "CLAUDE_HOME", claude_home_str ), ( "HOME", claude_home_str ) ],
  );

  let stdout = String::from_utf8_lossy( &out.stdout );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!( out.status.success(), "no-terminal fallback failed.\nstdout:\n{stdout}\nstderr:\n{stderr}" );
  assert!( stdout.contains( "FRESH_SESSION_OK" ), "the retry never ran.\nstdout:\n{stdout}\nstderr:\n{stderr}" );
  assert!( stderr.contains( "was not resumable" ), "clr's own diagnostic is missing.\nstdout:\n{stdout}\nstderr:\n{stderr}" );
}

/// IR-6: resizing the real terminal while the child runs reaches the child's pty.
///
/// The relay polls the real terminal's size every tick and forwards a change; without that,
/// claude would keep drawing at the size it started with. The fake `claude` first marks
/// itself started — by then the relay has read the terminal's initial 24×80 and sized the
/// child's pty from it — so a new size seen afterwards can only have been forwarded. It then
/// waits for a line and prints its own pty's size.
#[ test ]
fn ir6_terminal_resize_reaches_the_child()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let started = claude_home.path().join( "fake_claude_started" );
  let script = format!(
    "#!/bin/sh\n: > '{started}'\nIFS= read -r line\necho \"SIZE:[$(stty size)]\"\n",
    started = started.display(),
  );
  let ( _tmp, fake_dir ) = write_fake_claude( &script );

  let config = on_pty( SessionConfig::new( env!( "CARGO_BIN_EXE_clr" ) ), target_dir.path(), claude_home.path(), &fake_dir );
  let session = PtySession::spawn( &config ).expect( "spawn clr under pty" );
  wait_for_file( &started );
  session.resize( WinSize::new( 41, 133 ) ).expect( "resize the outer terminal" );
  // Many relay ticks, so the forwarded size has landed before the child reads it.
  std::thread::sleep( Duration::from_secs( 1 ) );
  session.write( b"go\r" ).expect( "type into the outer terminal" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  assert!( status.success(), "relayed session failed. Captured pty output:\n{output}" );
  assert!( output.contains( "SIZE:[41 133]" ), "the resize never reached the child. Captured pty output:\n{output}" );
}

/// IR-7: `Ctrl-Z` in a relayed session suspends `clr`'s job, and `fg` brings claude back.
///
/// claude leads its own session on the relay's pty, so the kernel discards the `SIGTSTP` it
/// sends itself on `Ctrl-Z`; unless the relay steps in, claude hands the terminal back and then
/// waits for good, while the shell keeps waiting on `clr`. `set -m` gives the shell job
/// control, as at a prompt. While `clr` is stopped, the shell checks that the job stopped at
/// all (`$?` 148 = 128 + `SIGTSTP`), that the terminal is back in the mode the shell left it
/// in, and that claude itself is stopped too (`T`), as under real job control — then
/// continues the job with `fg`. A non-interactive shell restores no terminal modes of its own,
/// so the mode seen while stopped is the one `clr` left.
#[ test ]
fn ir7_ctrl_z_suspends_the_job_and_fg_resumes_claude()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let started = claude_home.path().join( "fake_claude_started" );
  let pid_file = claude_home.path().join( "fake_claude_pid" );
  let ( _tmp, fake_dir ) = write_fake_claude( &suspending_fake_claude( &started, &pid_file ) );

  let script = format!(
    "set -m\n\
     printf 'BEFORE=%s\\n' \"$(stty -g)\"\n\
     '{clr}'\n\
     echo \"STOPPED_WITH=$?\"\n\
     printf 'WHILE_STOPPED=%s\\n' \"$(stty -g)\"\n\
     for try in 1 2 3 4 5 6 7 8 9 10; do\n\
       read -r pid comm state rest < \"/proc/$(cat '{pid}')/stat\"\n\
       [ \"$state\" = T ] && break\n\
       sleep 0.2\n\
     done\n\
     echo \"CHILD_STATE=$state\"\n\
     fg >/dev/null\n\
     echo \"EXITED_WITH=$?\"\n",
    clr = env!( "CARGO_BIN_EXE_clr" ),
    pid = pid_file.display(),
  );
  let config = on_pty( SessionConfig::new( "bash" ).arg( "-c" ).arg( script ), target_dir.path(), claude_home.path(), &fake_dir );
  let session = PtySession::spawn( &config ).expect( "spawn shell under pty" );
  wait_for_file( &started );
  session.write( b"\x1a" ).expect( "press Ctrl-Z at the outer terminal" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  assert!( status.success(), "shell around clr failed. Captured pty output:\n{output}" );
  let stopped = output.find( "STOPPED_WITH=148" )
    .unwrap_or_else( || panic!( "clr's job never stopped on Ctrl-Z. Captured pty output:\n{output}" ) );
  let before = tagged_value( &output, "BEFORE=" ).unwrap_or_else( || panic!( "no BEFORE settings. Captured pty output:\n{output}" ) );
  let while_stopped = tagged_value( &output, "WHILE_STOPPED=" )
    .unwrap_or_else( || panic!( "no WHILE_STOPPED settings. Captured pty output:\n{output}" ) );
  assert_eq!( while_stopped, before, "clr stopped without restoring the terminal. Captured pty output:\n{output}" );
  assert!( output.contains( "CHILD_STATE=T" ), "claude kept running while clr was suspended. Captured pty output:\n{output}" );
  let resumed = output.find( "RESUMED" )
    .unwrap_or_else( || panic!( "claude never came back after fg. Captured pty output:\n{output}" ) );
  assert!( stopped < resumed, "claude came back before the job was continued. Captured pty output:\n{output}" );
  assert!( output.contains( "EXITED_WITH=0" ), "the continued job did not finish cleanly. Captured pty output:\n{output}" );
}

/// IR-8: with nothing doing job control, `Ctrl-Z` in a relayed session brings claude straight
/// back.
///
/// Spawned directly onto a pty, `clr` leads its own session, so its process group is orphaned
/// and its own stop is discarded too, exactly as claude's was. Nothing could ever `fg` it, so
/// the relay must resume claude at once rather than leave it waiting.
#[ test ]
fn ir8_ctrl_z_without_job_control_resumes_claude_at_once()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let started = claude_home.path().join( "fake_claude_started" );
  let pid_file = claude_home.path().join( "fake_claude_pid" );
  let ( _tmp, fake_dir ) = write_fake_claude( &suspending_fake_claude( &started, &pid_file ) );

  let config = on_pty( SessionConfig::new( env!( "CARGO_BIN_EXE_clr" ) ), target_dir.path(), claude_home.path(), &fake_dir );
  let session = PtySession::spawn( &config ).expect( "spawn clr under pty" );
  wait_for_file( &started );
  session.write( b"\x1a" ).expect( "press Ctrl-Z at the outer terminal" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  assert!( status.success(), "relayed session failed. Captured pty output:\n{output}" );
  assert!( output.contains( "RESUMED" ), "claude was left waiting for a resume. Captured pty output:\n{output}" );
}

/// IR-9: claude's suspend words in ordinary output do not suspend anything while its pty stays
/// raw.
///
/// The notice is plain text, so a conversation can quote it. A real suspend also hands the
/// terminal back, turning the child's pty canonical; text alone, from a TUI that stays in raw
/// mode past the confirmation window, must leave the session running. The fake holds raw mode
/// for well over that window before it restores the terminal and exits, as claude does on
/// `/exit`. Under job control, a wrong suspend would stop `clr` (`$?` 148) instead of letting
/// it finish.
#[ test ]
fn ir9_suspend_words_without_a_canonical_pty_are_just_text()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let ( _tmp, fake_dir ) = write_fake_claude(
    "#!/bin/sh\nstty raw -echo\necho 'Quoted in a reply: Claude Code has been suspended.'\nsleep 3\nstty sane\necho DONE_RAW\n",
  );

  let script = format!( "set -m\n'{clr}'\necho \"CLR_STATUS=$?\"\n", clr = env!( "CARGO_BIN_EXE_clr" ) );
  let config = on_pty( SessionConfig::new( "bash" ).arg( "-c" ).arg( script ), target_dir.path(), claude_home.path(), &fake_dir );
  let session = PtySession::spawn( &config ).expect( "spawn shell under pty" );
  let ( output, status ) = drain_to_completion( session, Duration::from_secs( 20 ) );

  assert!( status.success(), "shell around clr failed. Captured pty output:\n{output}" );
  assert!( output.contains( "DONE_RAW" ), "the session did not run to its own exit. Captured pty output:\n{output}" );
  assert!( output.contains( "CLR_STATUS=0" ), "clr suspended on text alone. Captured pty output:\n{output}" );
}

/// Seed `target`'s storage with session `uuid`, started under `entrypoint` — recorded on its
/// first user turn, where claude v2.1.283 puts it (`sdk-cli` for `claude -p`).
fn make_session_started_by( claude_home : &std::path::Path, target : &str, uuid : &str, entrypoint : &str ) -> std::path::PathBuf
{
  let file = make_session_for( claude_home, target, uuid );
  let turn = format!( r#"{{"type":"user","message":{{"role":"user","content":"hi"}},"entrypoint":"{entrypoint}","sessionId":"{uuid}"}}"# );
  std::fs::write( &file, format!( "{turn}\n" ) ).expect( "write session transcript" );
  file
}

/// A fake `claude` continuing the way claude v2.1.283 does: `--resume <id>` resumes that
/// session (`RESUMED_BY_ID=<id>`), no continuation flag starts a fresh one (`FRESH_SESSION`),
/// and `-c` runs `on_continue` — whatever the seeded sessions make real claude's `-c` do.
fn continuing_fake_claude( on_continue : &str ) -> String
{
  format!(
    "#!/bin/sh\n\
     prev=\n\
     for a in \"$@\"; do\n\
       if [ \"$prev\" = --resume ]; then echo \"RESUMED_BY_ID=$a\"; exit 0; fi\n\
       if [ \"$a\" = -c ]; then {on_continue}; fi\n\
       prev=$a\n\
     done\n\
     echo FRESH_SESSION\n",
  )
}

/// What real claude's interactive `-c` does when every session left was started by `-p`.
const C_REFUSED : &str = "echo 'No conversation found to continue'; exit 1";

/// Run bare `clr` on a pty in `target_dir` against `fake_dir`'s `claude`, with `extra_env` on
/// top of [`on_pty`]'s, to completion.
fn run_bare_clr( target_dir : &std::path::Path, claude_home : &std::path::Path, fake_dir : &std::path::Path, extra_env : &[ ( &str, &str ) ] ) -> ( String, std::process::ExitStatus )
{
  let config = extra_env.iter().fold(
    on_pty( SessionConfig::new( env!( "CARGO_BIN_EXE_clr" ) ), target_dir, claude_home, fake_dir ),
    | config, &( key, value ) | config.env( key, value ),
  );
  let session = PtySession::spawn( &config ).expect( "spawn clr under pty" );
  drain_to_completion( session, Duration::from_secs( 20 ) )
}

/// IR-10: bare `clr` on a real TTY, where the only session was started by `-p`, resumes that
/// session by id instead of letting claude's `-c` refuse it.
///
/// `test_kind`: bug_reproducer(BUG-675)
///
/// ## Root Cause
/// `build_claude_command()` continued every prior session with `-c`, and claude's interactive
/// `-c` skips each session whose transcript was started under an SDK entrypoint — `claude -p`
/// records `sdk-cli` on the first turn. With nothing else in the directory claude refused,
/// and BUG-674's fallback then opened a fresh session: the `-p` conversation stayed out of
/// reach interactively, whatever `clr` did after the refusal.
///
/// ## Why Not Caught
/// Every fixture session recorded no entrypoint at all, and BUG-674's reproducer stopped at
/// "the fallback runs" — a fresh session was accepted as the right outcome. BUG-674's own
/// resume-by-id probe ran with stdin redirected from `/dev/null`, which claude answers on a
/// non-interactive path, so it wrongly concluded `--resume <id>` could not work either.
///
/// ## Fix Applied
/// On a real terminal, when the session `clr` continues was started by an SDK entrypoint and
/// no print-mode `claude` is running in the target directory, `build_claude_command()` names
/// it — `--resume <id>`, which applies no entrypoint filter — instead of injecting `-c`.
///
/// ## Prevention
/// A fake `claude` must reproduce which sessions real claude's `-c` will pick, not just its
/// refusal text: this file's fakes answer `-c` the way claude v2.1.283 does for the sessions
/// each test seeds, and the seeds record the entrypoint claude writes.
///
/// ## Pitfall
/// Print mode must keep `-c` (IR-14): claude's SDK-side `-c` continues `-p` sessions, and its
/// non-interactive `--resume` without a prompt fails differently. Probing an interactive
/// claude needs a real terminal; a redirected stdin silently tests something else.
#[ test ]
fn bug_reproducer_675_print_started_session_resumed_by_id()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );
  let id = "00000000-0000-0000-0000-000000000675";
  let _jsonl = make_session_started_by( claude_home.path(), target_str, id, "sdk-cli" );
  let ( _tmp, fake_dir ) = write_fake_claude( &continuing_fake_claude( C_REFUSED ) );

  let ( output, status ) = run_bare_clr( target_dir.path(), claude_home.path(), &fake_dir, &[] );

  assert!( status.success(), "clr failed. Captured pty output:\n{output}" );
  assert_eq!(
    tagged_value( &output, "RESUMED_BY_ID=" ).as_deref(),
    Some( id ),
    "the -p session must be resumed by id (unfixed: -c is refused and a fresh session opens \
     instead). Captured pty output:\n{output}",
  );
  assert!( !output.contains( "was not resumable" ), "no fallback should be needed. Captured pty output:\n{output}" );
}

/// IR-11: with an older interactive session and a newer `-p` one, the newer is resumed.
///
/// Real claude's `-c` skips the `-p` session and silently continues the older interactive
/// one — no refusal for any fallback to catch. The older session's mtime is set an hour back
/// so "newer" never rests on write order.
#[ test ]
fn ir11_newer_print_started_session_wins_over_older_interactive_one()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );
  let older = make_session_started_by( claude_home.path(), target_str, "00000000-0000-0000-0000-00000000675a", "cli" );
  let hour_ago = std::time::SystemTime::now() - Duration::from_secs( 3600 );
  std::fs::File::options().write( true ).open( &older ).expect( "open older session" )
    .set_modified( hour_ago ).expect( "backdate older session" );
  let newer = "00000000-0000-0000-0000-00000000675b";
  let _jsonl = make_session_started_by( claude_home.path(), target_str, newer, "sdk-cli" );
  let ( _tmp, fake_dir ) = write_fake_claude( &continuing_fake_claude( "echo CONTINUED_OLDER_INTERACTIVE_SESSION; exit 0" ) );

  let ( output, status ) = run_bare_clr( target_dir.path(), claude_home.path(), &fake_dir, &[] );

  assert!( status.success(), "clr failed. Captured pty output:\n{output}" );
  assert_eq!(
    tagged_value( &output, "RESUMED_BY_ID=" ).as_deref(),
    Some( newer ),
    "the newer -p session must be resumed by id (unfixed: -c silently continues the older \
     interactive one). Captured pty output:\n{output}",
  );
}

/// IR-12: a session started interactively is still continued with `-c`.
#[ test ]
fn ir12_interactive_started_session_keeps_continue_flag()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );
  let _jsonl = make_session_started_by( claude_home.path(), target_str, "00000000-0000-0000-0000-00000000675c", "cli" );
  let ( _tmp, fake_dir ) = write_fake_claude( &continuing_fake_claude( "echo CONTINUED_WITH_C; exit 0" ) );

  let ( output, status ) = run_bare_clr( target_dir.path(), claude_home.path(), &fake_dir, &[] );

  assert!( status.success(), "clr failed. Captured pty output:\n{output}" );
  assert!( output.contains( "CONTINUED_WITH_C" ), "an interactive session must keep -c. Captured pty output:\n{output}" );
  assert!( !output.contains( "RESUMED_BY_ID=" ), "no resume by id for an interactive session. Captured pty output:\n{output}" );
}

/// A stand-in `/proc` for `CLR_PROC_DIR`, listing one print-mode `claude` whose working
/// directory is `dir`. Its pid is above Linux's `PID_MAX_LIMIT`, so it is never `clr`'s own.
fn proc_with_print_run_in( dir : &std::path::Path ) -> tempfile::TempDir
{
  let proc_root = tempfile::TempDir::new().expect( "create proc root" );
  let entry = proc_root.path().join( "4194305" );
  std::fs::create_dir( &entry ).expect( "create proc entry" );
  std::fs::write( entry.join( "cmdline" ), b"claude\0--print\0hello\0" ).expect( "write cmdline" );
  let real_dir = std::fs::canonicalize( dir ).expect( "canonicalize target dir" );
  std::os::unix::fs::symlink( real_dir, entry.join( "cwd" ) ).expect( "link cwd" );
  proc_root
}

/// IR-13: while a print-mode `claude` runs in the directory, the `-p` session is not resumed
/// by id — that run may still be writing it. `-c` stays, and with it BUG-674's fallback.
#[ test ]
fn ir13_print_run_in_the_directory_keeps_continue_flag()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );
  let _jsonl = make_session_started_by( claude_home.path(), target_str, "00000000-0000-0000-0000-00000000675d", "sdk-cli" );
  let ( _tmp, fake_dir ) = write_fake_claude( &continuing_fake_claude( C_REFUSED ) );
  let proc_root = proc_with_print_run_in( target_dir.path() );
  let proc_str = proc_root.path().to_str().expect( "proc root path is not UTF-8" );

  let ( output, status ) = run_bare_clr( target_dir.path(), claude_home.path(), &fake_dir, &[ ( "CLR_PROC_DIR", proc_str ) ] );

  assert!( status.success(), "clr failed. Captured pty output:\n{output}" );
  assert!( !output.contains( "RESUMED_BY_ID=" ), "a session a live -p run may be writing must not be resumed by id. Captured pty output:\n{output}" );
  assert!( output.contains( "was not resumable" ) && output.contains( "FRESH_SESSION" ), "-c and its fallback must run. Captured pty output:\n{output}" );
}

/// IR-14: without a terminal, a `-p` session keeps `-c` — in print mode, where claude's own
/// `-c` continues it, and under `--interactive`, where no real interactive claude runs.
#[ test ]
fn ir14_print_started_session_without_a_terminal_keeps_continue_flag()
{
  let claude_home = tempfile::TempDir::new().expect( "create claude home" );
  let target_dir   = tempfile::TempDir::new().expect( "create target dir" );
  let target_str   = target_dir.path().to_str().expect( "target dir path is not UTF-8" );
  let _jsonl = make_session_started_by( claude_home.path(), target_str, "00000000-0000-0000-0000-00000000675e", "sdk-cli" );
  let claude_home_str = claude_home.path().to_str().expect( "claude home path is not UTF-8" );
  let env = [ ( "CLAUDE_HOME", claude_home_str ), ( "HOME", claude_home_str ) ];

  for args in [ &[ "--dry-run", "hello" ][ .. ], &[ "--dry-run", "--interactive" ] ]
  {
    let out = run_cli_in_dir_isolated( args, target_dir.path(), &env );
    let stdout = String::from_utf8_lossy( &out.stdout );
    assert!( out.status.success(), "{args:?} failed. stderr:\n{}", String::from_utf8_lossy( &out.stderr ) );
    assert!( stdout.contains( " -c" ), "{args:?} must keep -c. Got:\n{stdout}" );
    assert!( !stdout.contains( "--resume" ), "{args:?} must not resume by id. Got:\n{stdout}" );
  }
}
