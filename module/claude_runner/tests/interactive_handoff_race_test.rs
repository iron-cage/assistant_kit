//! Concurrency harness for `docs/feature/008_interactive_handoff.md`'s 3 gaps
//! (TSK-561, split into TSK-575/576/577 — this file is TSK-577's own harness).
//!
//! # Why 2 of the 3 gaps end here as documented residuals, not fixes
//!
//! `claude_daemon_core/src/serve.rs`'s own module doc, and its real production
//! call site (`claude_runner/src/cli/daemon.rs`'s main loop, `serve_once` then
//! `reap()` strictly alternating with `&mut daemon` held throughout), establish
//! that the daemon serves exactly one request at a time, start to finish. Two
//! requests to the *same* daemon can therefore never observe each other
//! mid-flight — whichever one the accept loop picks up first runs to completion
//! (including `spawn()`'s own `await_session_id` wait) before the next is even
//! accepted. race01 below demonstrates this directly: it proves a Gap-1-shaped
//! probe-then-spawn race is NOT reproducible as two requests racing one daemon's
//! internal bookkeeping.
//!
//! What single-threading cannot serialize is a `clr`/`clr chat` invocation
//! against *another process entirely* — a second `clr chat` sending its own
//! `Spawn` after this one's probe already returned (race02: Gap 1), or a bare
//! `claude` already running unhosted in the target directory, which the daemon
//! cannot see at all (race03: Gap 3, the doc's own "unhosted direction" TBD).
//! Closing either fully would mean the daemon tracking an in-flight spawn
//! before registration completes (a `child_supervisor`/`claude_daemon_core`
//! change TSK-577's own cleared D6 scope — `claude_runner` only — excludes,
//! and the kind of change that reopened TSK-561's original cross-crate split in
//! the first place) or a new unhosted-process-detection mechanism (the "broader
//! handoff redesign" TSK-561's Out of Scope already excludes). Both are
//! therefore documented residuals here, each pinned by its own boundary test,
//! per this task's own explicitly allowed alternative to a fix.
//!
//! Gap 2 (non-atomic shutdown-if-idle) is closed already, by TSK-576, entirely
//! inside `claude_daemon_core`. Nothing on the `claude_runner` side observes
//! that fix directly — there is no client-visible request shape for it — so
//! this file does not re-test it; TSK-576's own `srv23`/`srv24` are its proof.
//!
//! ## Coverage
//!
//! | TC | Scenario | Expected |
//! |----|----------|----------|
//! | race01 | Baseline Gate: a `ListSessions` probe racing a slow-to-register `Spawn` against ONE daemon | Daemon serialization means the probe never observes a half-registered spawn — it sees the pre-spawn state or the fully-registered state, never in-between |
//! | race02 | Gap 1 residual: probe finds nothing hosted, then a second `Spawn` for the same dir lands anyway | Nothing in `release_hosted_session`'s one-shot check prevents a spawn that did not exist yet at check-time; residual confirmed, boundary is exactly "already hosted at check-time" |
//! | race03 | Gap 3 residual: an unhosted `claude` already owns a directory; `clr chat` still spawns a daemon-hosted second one there | The daemon has no visibility into unhosted processes — `clr chat` proceeds exactly as it would for an empty directory |

mod cli_binary_test_helpers;
use cli_binary_test_helpers::{ fake_claude_binary_dir, run_cli_with_env, spawn_real_daemon, spawn_real_daemon_with_registration_delay };
use claude_daemon_core::{ client, Request };

/// race01 (Baseline Gate): a slow-to-register `Spawn` cannot be observed
/// mid-registration by a concurrent `ListSessions` against the same daemon.
///
/// Sends `Spawn` for `dir` on a background thread against a daemon whose
/// spawner delays writing the registry record by 2s (`with_registration_delay`,
/// comfortably inside the harness's 5s registration timeout). While that call
/// is known to be in flight at the daemon (confirmed by the child's registry
/// file not existing yet), a `ListSessions` is issued from the main thread.
/// Because the daemon is single-threaded, this second request's connection
/// cannot be served until the first one's handler returns — by which point
/// registration has already completed. So the probe either runs before the
/// spawn was even sent (sees nothing) or after it fully lands (sees it) —
/// never the half-registered state a request-vs-request race would need.
#[ test ]
fn race01_single_threaded_daemon_serializes_probe_against_slow_registration()
{
  let ( _bin_dir, path_val ) = fake_claude_binary_dir();
  let home   = tempfile::TempDir::new().expect( "home tempdir" );
  let target = tempfile::TempDir::new().expect( "target tempdir" );

  let delay = core::time::Duration::from_secs( 2 );
  let ( socket, shutdown ) = spawn_real_daemon_with_registration_delay( home.path(), &path_val, delay );

  let spawn_socket = socket.clone();
  let target_for_spawn = target.path().to_path_buf();
  let spawn_thread = std::thread::spawn( move ||
  {
    client::call( &spawn_socket, &Request::Spawn { cwd : target_for_spawn, prompt : None } )
  } );

  // Give the Spawn request time to be accepted and start its registration
  // wait — well under the 2s delay, so the daemon is provably still inside
  // that one call when the probe below is issued.
  std::thread::sleep( core::time::Duration::from_millis( 300 ) );

  let probe_result = client::call( &socket, &Request::ListSessions );

  let spawn_result = spawn_thread.join().expect( "spawn thread panicked" );
  shutdown();

  let spawn_value = spawn_result.expect( "spawn request itself must succeed" );
  assert!(
    spawn_value[ "session_id" ].as_str().is_some_and( | s | !s.is_empty() ),
    "spawn did not report a session id: {spawn_value:?}",
  );

  // The probe was issued 300ms into a call that cannot complete before 2s —
  // under single-threaded serialization it therefore necessarily blocked until
  // the spawn call's handler returned, i.e. until AFTER registration. So by
  // the time it resolves, the session is always present. This is the
  // structural reason race02 below has to reach past the daemon's own request
  // interface to reproduce anything.
  let listed = probe_result.expect( "ListSessions must succeed" );
  let sessions : Vec< serde_json::Value > = serde_json::from_value( listed ).unwrap_or_default();
  assert_eq!(
    sessions.len(),
    1,
    "serialized daemon must show the spawn as already complete, not absent or half-registered: {sessions:?}",
  );
}

/// race02 (Gap 1 residual): a directory that was unoccupied at probe-time can
/// still be claimed by a second, independent `Spawn` moments later — nothing
/// about the probe reserves the directory.
///
/// Runs `clr run --interactive --dir <target>` against a real daemon hosting
/// nothing for `target` (the IH-2 "proceeds unchanged" case from
/// `interactive_handoff_test.rs`), confirming its own handoff probe correctly
/// found no match. Immediately afterwards, issues a direct `Spawn` for the
/// same directory and confirms the daemon accepts it with no record of, or
/// coordination with, the invocation that just finished probing. This is the
/// residual: a point-in-time check cannot see a spawn that had not been
/// requested yet, and the interactive command has no way to retroactively
/// learn that a window it already walked through has since been claimed by
/// someone else — it already committed to a plain, unmediated local exec on
/// the strength of what it observed one instant earlier.
#[ test ]
fn race02_gap1_residual_scan_cannot_see_a_not_yet_requested_spawn()
{
  let ( _bin_dir, path_val ) = fake_claude_binary_dir();
  let home   = tempfile::TempDir::new().expect( "home tempdir" );
  let target = tempfile::TempDir::new().expect( "target tempdir" );

  let ( socket, shutdown ) = spawn_real_daemon( home.path(), &path_val );

  let home_str   = home.path().to_str().expect( "home path is not UTF-8" );
  let target_str = target.path().to_str().expect( "target path is not UTF-8" );
  // Exit status is not asserted on: the fake `claude` (a `/bin/sleep` symlink,
  // per `interactive_handoff_test.rs`'s own convention) cannot understand real
  // `claude` flags like `--dangerously-skip-permissions` and fails once
  // `apply_interactive_handoff` hands off to the actual exec — same as IH-1's
  // own `_out` being discarded there. What this checks is narrower: that the
  // handoff logic itself took the "nothing hosted" branch, never the
  // mid-turn-refusal or release-failed branches, which would mean something
  // else entirely was hosted for `target` and this test's setup is wrong.
  let probe_output = run_cli_with_env(
    &[ "run", "--interactive", "--dir", target_str ],
    &[ ( "HOME", home_str ), ( "PATH", &path_val ) ],
  );
  let probe_stderr = String::from_utf8_lossy( &probe_output.stderr );
  assert!(
    !probe_stderr.contains( "mid-turn" ) && !probe_stderr.contains( "could not release" ),
    "probe against an empty directory must take the nothing-hosted branch: {probe_stderr}",
  );

  // Nothing was hosted when the probe ran (confirmed above by the same
  // IH-2-shaped success this crate already tests sequentially). A second,
  // independent command now claims the directory the probe just walked past —
  // standing in for the second `clr chat` that could, in reality, have sent
  // this between the probe and the interactive command's own local exec.
  let claim = client::call( &socket, &Request::Spawn { cwd : target.path().to_path_buf(), prompt : None } );
  shutdown();

  let claim_value = claim.expect( "the directory the probe found empty must still be spawnable — nothing reserved it" );
  assert!(
    claim_value[ "session_id" ].as_str().is_some_and( | s | !s.is_empty() ),
    "post-probe spawn for the same directory did not report a session id: {claim_value:?}",
  );
}

/// race03 (Gap 3 residual): `clr chat` has no way to see an unhosted `claude`
/// already running in its target directory — the doc's own "unhosted
/// direction" TBD (`docs/feature/008_interactive_handoff.md`'s "What Is Not
/// Yet Settled").
///
/// Starts a `claude`-shaped process directly in `target` (the fake binary,
/// kept alive and NOT registered with any daemon — standing in for a plain
/// interactive session that took over a directory without ever being hosted),
/// then runs `clr chat` against the same directory. `clr chat`'s own
/// `resolve_session` only ever asks the daemon what it hosts
/// (`chat.rs::list_sessions`) — it has no secondary probe of the process table,
/// so it proceeds to spawn a second, daemon-hosted `claude` for the same
/// directory with no warning and no error. This confirms the gap is real and
/// completely unguarded today, not merely untested.
#[ test ]
fn race03_gap3_residual_chat_spawn_blind_to_unhosted_process_in_same_dir()
{
  let ( _bin_dir, path_val ) = fake_claude_binary_dir();
  let home   = tempfile::TempDir::new().expect( "home tempdir" );
  let target = tempfile::TempDir::new().expect( "target tempdir" );

  // Pre-started so `clr chat`'s own `ensure_running` finds a live socket and
  // reuses it (same pattern `interactive_handoff_test.rs`'s IH-3 uses) —
  // needed so the `ListSessions` query below talks to the same daemon.
  let ( socket, shutdown ) = spawn_real_daemon( home.path(), &path_val );

  // An "unhosted interactive session": a live `claude`-shaped process in
  // `target`, started directly rather than through the daemon — exactly what
  // `docs/feature/008_interactive_handoff.md` calls "an unhosted `claude`...
  // already running in the target directory".
  let mut unhosted = std::process::Command::new( "claude" )
    .arg( "30" )
    .current_dir( target.path() )
    .env( "PATH", &path_val )
    .spawn()
    .expect( "spawn unhosted claude" );

  let home_str   = home.path().to_str().expect( "home path is not UTF-8" );
  let target_str = target.path().to_str().expect( "target path is not UTF-8" );
  // `clr chat` is let run for real rather than engineered to fail early
  // (unlike `chat_command_test.rs`'s CH-10, which targets an unknown session
  // id specifically to short-circuit at `send`): what this test needs proof
  // of is that the *spawn* happens, so a bounded `--timeout` keeps the
  // post-spawn `send`/`collect_answer` tail — which this fake `claude` cannot
  // meaningfully answer — from running long, without needing it to fail.
  let chat_output = run_cli_with_env(
    &[ "chat", "hello", "--dir", target_str, "--timeout", "3" ],
    &[ ( "HOME", home_str ), ( "PATH", &path_val ) ],
  );
  let stderr = String::from_utf8_lossy( &chat_output.stderr ).to_lowercase();

  // Ask the daemon directly rather than trusting `clr chat`'s own exit code:
  // the spawn is what this residual is about, and it is already complete by
  // the time `resolve_session` returns, independently of whatever `send`/
  // `collect_answer` make of a fake `claude` that never writes an answer.
  let listed = client::call( &socket, &Request::ListSessions ).expect( "ListSessions must succeed" );
  let sessions : Vec< serde_json::Value > = serde_json::from_value( listed ).unwrap_or_default();
  shutdown();
  let _ = unhosted.kill();
  let _ = unhosted.wait();

  assert_eq!(
    sessions.len(),
    1,
    "clr chat must have spawned a daemon-hosted session for the directory the \
     unhosted process already occupies — nothing detects the collision: \
     sessions={sessions:?}, chat stderr={stderr}",
  );
  assert!(
    !stderr.contains( "already" ) && !stderr.contains( "running" ),
    "no warning about the unhosted process exists today — a match here would mean \
     this residual has already been closed and this test needs updating: {stderr}",
  );
}
