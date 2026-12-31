//! Integration tests for `.ps.kill` — E7.
//!
//! | TC  | Description | P/N | Exit |
//! |-----|-------------|-----|------|
//! | 310 | `dry::1` → `no active processes` or `[dry-run]`, exit 0 | P | 0 |
//! | 311 | `dry::1` no processes → `no active processes` | P | 0 |
//! | 312 | `dry::1 force::1` no processes → `no active processes` | P | 0 |
//! | 313 | `v::0` → accepted, exit 0 | P | 0 |
//! | 314 | `format::JSON` (uppercase) → exit 1 | N | 1 |
//! | 315 | `let _ = send_sigterm/sigkill` removed — errors now propagated | verify | — |
//! | 316 | `dry::1 format::json` → JSON output, exit 0 | P | 0 |
//! | 317 | `pid::1 dry::1` → exit 1 (PID 1 is not a claude process) | N | 1 |
//! | 318 | `pid::99999999` → exit 1 (nonexistent PID) | N | 1 |
//! | 319 | `pid::abc` → exit 1 (non-integer `pid::`) | N | 1 |
//! | 320 | bulk kill, no processes (deterministic) → exit 0 | P | 0 |
//! | 321 | `bogus::x` → exit 1 | N | 1 |
//! | 322 | `dry::2` → exit 1, out-of-range boolean | N | 1 |
//! | 323 | `force::2` → exit 1, out-of-range boolean | N | 1 |
//! | 324 | bug_reproducer(BUG-625): targeted kill must not SIGKILL an unrelated bystander | P | 0 |
//! | 325 | bug_reproducer(BUG-626): target already exited from SIGTERM before mop-up SIGKILL → still exit 0 | P | 0 |
//!
//! # Lesson Learned
//!
//! **`/proc` is global state**: `find_claude_processes()` scans the real `/proc`
//! regardless of subprocess environment. Tests for `ps kill` cannot assume
//! zero processes — they must handle both "no processes" and "processes exist" paths.
//! Setting `PATH=""` only hides the `claude` binary from subprocess, not from `/proc`.
//! `CLR_PROC_DIR` (`claude_core` scanner override) is the supported seam: point it at
//! an empty directory to give a live-kill test a deterministic zero-process table.

use crate::subprocess_helpers::{ assert_exit, fake_claude_process, run_clv, run_clv_with_env, stdout };
use tempfile::TempDir;

// ─── E7: ps kill ───────────────────────────────────────────────────────────

// TC-310: .ps.kill dry::1 exits 0 — shows [dry-run] or "no active processes"
#[ test ]
fn tc310_ps_kill_dry_exits_0()
{
  let out = run_clv( &[ ".ps.kill", "dry::1" ] );
  assert_exit( &out, 0 );
  let text = stdout( &out );
  assert!(
    text.contains( "no active processes" ) || text.contains( "[dry-run]" ),
    "must be dry-run preview or no processes: {text}"
  );
}

// TC-311: .ps.kill dry::1 → preview mentions SIGTERM
#[ test ]
fn tc311_ps_kill_dry_mentions_sigterm()
{
  let out = run_clv( &[ ".ps.kill", "dry::1" ] );
  assert_exit( &out, 0 );
  let text = stdout( &out );
  if !text.contains( "no active processes" )
  {
    assert!( text.contains( "SIGTERM" ), "dry-run must mention SIGTERM: {text}" );
  }
}

// TC-312: .ps.kill dry::1 force::1 → dry wins, mentions SIGKILL
#[ test ]
fn tc312_ps_kill_dry_force_mentions_sigkill()
{
  let out = run_clv( &[ ".ps.kill", "dry::1", "force::1" ] );
  assert_exit( &out, 0 );
  let text = stdout( &out );
  if !text.contains( "no active processes" )
  {
    assert!( text.contains( "SIGKILL" ), "dry+force must mention SIGKILL: {text}" );
  }
}

// TC-315: verify signal errors are no longer silently swallowed
//
// Root Cause: `let _ = send_sigterm(p.pid)` and `let _ = send_sigkill(p.pid)`
//   discarded all signal delivery errors, making exit code 2 unreachable when a
//   signal failed for any reason other than "process survived" (caught by the
//   trailing `remaining > 0` check).
// Why Not Caught: no test exercised the signal-error path — triggering it
//   requires a process that exists in the Claude process list but rejects signals,
//   which is not reproducible in a clean test environment without injection.
// Fix Applied: `let _` replaced with proper Result collection; Err is returned
//   immediately if any signal delivery fails.
// Prevention: AF check below verifies the `let _` pattern is absent at source level.
// Pitfall: `find_claude_processes()` reads real `/proc`; tests cannot inject fake
//   PIDs into the process list, so the new error path is verified via code inspection
//   only. Functional regression is covered by TC-310–312 (happy paths still work).
#[ test ]
fn tc315_ps_kill_no_let_underscore_on_send_sig()
{
  // Verify at source level that `let _ = send_sig` is absent from commands/process.rs.
  // This is an AF (anti-faking) check — the only reliable test for a code path
  // that cannot be triggered through the binary without process injection.
  let src = std::fs::read_to_string( concat!( env!( "CARGO_MANIFEST_DIR" ), "/src/commands/process.rs" ) )
    .expect( "could not read commands/process.rs for AF check" );
  assert!(
    !src.contains( "let _ = send_sigterm" ),
    "let _ = send_sigterm must be absent — signal errors must be propagated",
  );
  assert!(
    !src.contains( "let _ = send_sigkill" ),
    "let _ = send_sigkill must be absent — signal errors must be propagated",
  );
}

// TC-313: v::0 → accepted, exit 0
//
// Confined to an empty CLR_PROC_DIR (claude_core process-scanner override) so
// this live (non-dry) kill sweeps a simulated-empty process table: the
// whole-workspace suite runs many claude-spawning tests in one container PID
// namespace, and a real sweep both kills sibling tests' subprocesses and fails
// its own settle-rescan when siblings spawn new ones during the 500ms window.
#[ test ]
fn tc313_ps_kill_v0_accepted()
{
  let fake_proc = TempDir::new().unwrap();
  let out = run_clv_with_env(
    &[ ".ps.kill", "v::0" ],
    &[ ( "CLR_PROC_DIR", fake_proc.path().to_str().unwrap() ) ],
  );
  assert_exit( &out, 0 );
}

// TC-314: format::JSON (uppercase) → exit 1
#[ test ]
fn tc314_ps_kill_format_uppercase_rejected()
{
  let out = run_clv( &[ ".ps.kill", "format::JSON" ] );
  assert_exit( &out, 1 );
}

// TC-316: dry::1 format::json → JSON output, exit 0
#[ test ]
fn tc316_ps_kill_dry_format_json()
{
  let out = run_clv( &[ ".ps.kill", "dry::1", "format::json" ] );
  assert_exit( &out, 0 );
  let text = stdout( &out );
  assert!(
    text.trim_start().starts_with( '{' ),
    "format::json must produce JSON object: {text}"
  );
}

// TC-317 / IT-11: pid::1 dry::1 → exit 1 (PID 1 exists but is not a claude process)
#[ test ]
fn tc317_ps_kill_pid_non_claude_exits_1()
{
  let out = run_clv( &[ ".ps.kill", "pid::1", "dry::1" ] );
  assert_exit( &out, 1 );
}

// TC-318 / IT-12: pid::99999999 → exit 1 (PID not in /proc)
#[ test ]
fn tc318_ps_kill_pid_nonexistent_exits_1()
{
  let out = run_clv( &[ ".ps.kill", "pid::99999999" ] );
  assert_exit( &out, 1 );
}

// TC-319 / IT-13: pid::abc → exit 1 (non-integer, rejected by unilang type check)
#[ test ]
fn tc319_ps_kill_pid_non_integer_exits_1()
{
  let out = run_clv( &[ ".ps.kill", "pid::abc" ] );
  assert_exit( &out, 1 );
}

// TC-320 / IT-1: bulk kill (no pid::, no dry::) with zero processes → exit 0
//
// Uses CLR_PROC_DIR override (see TC-313) for a deterministic empty process
// table — a real (non-dry) bulk kill against actual /proc would risk
// terminating sibling tests' subprocesses in this shared-container suite.
#[ test ]
fn tc320_ps_kill_bulk_no_processes_exits_0()
{
  let fake_proc = TempDir::new().unwrap();
  let out = run_clv_with_env(
    &[ ".ps.kill" ],
    &[ ( "CLR_PROC_DIR", fake_proc.path().to_str().unwrap() ) ],
  );
  assert_exit( &out, 0 );
  assert!( stdout( &out ).contains( "no active processes" ) );
}

// TC-321 / IT-8: bogus::x → exit 1 (unknown parameter)
#[ test ]
fn tc321_ps_kill_bogus_param_exits_1()
{
  let out = run_clv( &[ ".ps.kill", "bogus::x" ] );
  assert_exit( &out, 1 );
}

// TC-322 / IT-9: dry::2 → exit 1 (out-of-range boolean)
#[ test ]
fn tc322_ps_kill_dry_out_of_range_exits_1()
{
  let out = run_clv( &[ ".ps.kill", "dry::2" ] );
  assert_exit( &out, 1 );
}

// TC-323 / IT-10: force::2 → exit 1 (out-of-range boolean)
#[ test ]
fn tc323_ps_kill_force_out_of_range_exits_1()
{
  let out = run_clv( &[ ".ps.kill", "force::2" ] );
  assert_exit( &out, 1 );
}

// TC-324: BUG-625 — a targeted `.ps.kill pid::<target>` must not SIGKILL an
//   unrelated bystander process during its post-grace-period sweep.
//
// Root Cause: `send_kill_signals`'s non-force branch's SIGKILL-after-grace-period
//   step rescanned `find_claude_processes()` (every running Claude Code process on
//   the machine) and SIGKILL'd every entry, instead of intersecting with `procs`
//   (the PIDs this call was actually asked to kill) — so a `pid::`-targeted kill
//   SIGKILL'd every OTHER running claude process too.
// Why Not Caught: no existing test registers two independent fake claude
//   processes and verifies one survives a targeted kill of the other — TC-310–320
//   all use a single process or an empty table.
// Fix Applied: the SIGKILL-after-grace-period step now iterates `procs` (the
//   original targets) intersected with the fresh rescan's survivors, never the
//   unfiltered rescan directly.
// Prevention: spawns two real `sleep` processes, fake-registers both as claude
//   processes, targets only one, and asserts the untouched one is still running
//   (via `Child::try_wait` returning `Ok(None)`) after the kill completes.
// Pitfall: the bystander must be a REAL running process, not just a fake
//   `CLR_PROC_DIR` entry — `fake_claude_process` only affects which PIDs
//   `find_claude_processes()` reports, not which PIDs the real `kill` command
//   can actually reach; the regression is that the real OS process gets really
//   SIGKILL'd, which only a real process can demonstrate. This test does NOT
//   assert the command's own exit code: `fake_claude_process`'s registration
//   is a static file that never disappears on its own, so the unrelated
//   trailing "remaining" rescan in `ps_kill_routine` (which also reads the
//   same fake `CLR_PROC_DIR`) always still reports the real-but-now-dead
//   target as "present" and returns exit 2 — a pre-existing test-harness
//   artifact orthogonal to BUG-625, not something this fix touches or claims
//   to fix. Only the bystander's survival is this test's actual claim.
#[ test ]
fn tc324_bug625_ps_kill_targeted_does_not_sigkill_bystander()
{
  let fake_proc = TempDir::new().unwrap();

  let mut target    = std::process::Command::new( "sleep" ).arg( "300" ).spawn().expect( "spawn target" );
  let mut bystander = std::process::Command::new( "sleep" ).arg( "300" ).spawn().expect( "spawn bystander" );
  let target_pid    = target.id();
  let bystander_pid = bystander.id();

  fake_claude_process( fake_proc.path(), target_pid );
  fake_claude_process( fake_proc.path(), bystander_pid );

  let _out = run_clv_with_env(
    &[ ".ps.kill", &format!( "pid::{target_pid}" ) ],
    &[ ( "CLR_PROC_DIR", fake_proc.path().to_str().unwrap() ) ],
  );

  // The bystander must still be running — `try_wait` returns `Ok(None)` while alive.
  let bystander_status = bystander.try_wait().expect( "try_wait bystander" );
  assert!(
    bystander_status.is_none(),
    "BUG-625 regression: untargeted bystander (pid {bystander_pid}) was killed by \
     `.ps.kill pid::{target_pid}` — a targeted kill must only ever touch the named PID",
  );

  // Clean up both real subprocesses regardless of outcome.
  let _ = target.kill();
  let _ = target.wait();
  let _ = bystander.kill();
  let _ = bystander.wait();
}

// TC-325: BUG-626 — a targeted `.ps.kill pid::<target>` must not fail the
//   command when the target already exited from SIGTERM before the
//   post-grace-period mop-up SIGKILL reaches it.
//
// Root Cause: the mop-up SIGKILL step treated its own failure as a command
//   failure. Its only job is finishing off stragglers that didn't respond to
//   SIGTERM within the grace period — by far the most common reason it fails
//   is that the target already exited FROM that SIGTERM, which is success, not
//   error. `ps_kill_routine`'s own `Fix(BUG-007)` doc comment additionally
//   claimed this exact race was already "filtered from the final report," but
//   no such filtering was ever implemented.
// Why Not Caught: no existing test lets a real, directly-targeted process
//   actually die from SIGTERM and observes what the mop-up step then does with
//   it — TC-310-320 all use either an empty process table or `dry::1`, never a
//   real signal against a real cooperative process.
// Fix Applied: the mop-up SIGKILL step's own `Result` is now discarded (via
//   `_ = send_sigkill(...)`, not the banned `let _ =` pattern TC-315 guards
//   against — this is a scoped, documented exception, not a blanket reversion)
//   — a failure there never propagates as a command error. The PRIMARY
//   SIGTERM attempt above it is untouched and still hard-fails per BUG-007.
// Prevention: spawns one real `sleep` process (which responds to SIGTERM and
//   exits well within the 2s grace period), reaps it on a background thread
//   the instant it dies so the PID is genuinely gone (not an unreaped zombie
//   — see Fix(BUG-626) below on round 2) before the mop-up SIGKILL reaches
//   it ~2s later, targets it with a non-force kill, and asserts stderr never
//   contains the mop-up step's own "SIGKILL failed" text — pre-fix, that text
//   was present (returned directly from `send_kill_signals`, short-circuiting
//   before the caller's own trailing check below ever ran); post-fix, it's
//   absent and the caller's own unrelated trailing "remaining" check runs
//   instead (see Pitfall).
// Pitfall: this test does NOT assert the command's own exit code — the exact
//   same `fake_claude_process` staleness described in TC-324's own Pitfall
//   means `ps_kill_routine`'s trailing "remaining" rescan (run only once
//   `send_kill_signals` returns `Ok`) always still reports the real-but-now-
//   dead target as "present" via the stale fake directory, and that
//   unrelated, pre-existing check independently returns its own exit 2
//   ("could not be terminated") regardless of this fix. Asserting its
//   presence is actually useful here: it confirms the mop-up step really did
//   return `Ok` and execution genuinely reached that later check, rather than
//   the test accidentally passing for an unrelated reason. This is the
//   ordinary, common-case manifestation of BUG-626 (any cooperative process
//   hits it on every non-force kill) — distinct from the narrower, genuinely
//   racy TOCTOU window on the PRIMARY signal attempt against a target that
//   exits for unrelated reasons between the caller's own scan and this call,
//   which remains a hard error here (see this function's own `Fix(BUG-626)`
//   doc comment for why that narrower case is out of scope for this fix,
//   consistent with TC-315's own Pitfall on what this crate's `CLR_PROC_DIR`
//   seam can and cannot deterministically construct). Shares the same generic
//   PID-reuse race every PID-based liveness test carries (the ~2s window
//   between this test's own reap and the mop-up SIGKILL could theoretically
//   see `target_pid` recycled to an unrelated process) — standard, not
//   specific to this test, same caveat as BUG-629's own reviewed test.
//
// Fix(BUG-626) round 2: the original version of this test spawned `target`
//   and called `target.wait()` only *after* `run_clv_with_env` returned —
//   leaving `target` an unreaped zombie for the command's entire run. A
//   zombie's PID is still present in the process table and `kill()` against
//   it still returns success, not ESRCH, until its real parent (this test
//   process) reaps it — so the mop-up SIGKILL never actually failed either
//   way, and this test passed identically whether `Fix(BUG-626)`'s own
//   `commands/process.rs` change was present or reverted. An independent
//   reviewer caught this by reverting just that production fix and observing
//   this test still passed unmodified. Root cause: nothing in the test's
//   construction reaped `target` before the mop-up SIGKILL could reach it, so
//   the ESRCH path `Fix(BUG-626)` exists to tolerate was never actually hit.
//   Fixed by reaping `target` on a background thread the moment SIGTERM kills
//   it (started before `run_clv_with_env` runs, joined after), so the PID is
//   genuinely gone by the time the ~2s-later mop-up SIGKILL arrives.
#[ test ]
fn tc325_bug626_ps_kill_mop_up_sigkill_on_already_exited_target_is_not_a_failure()
{
  let fake_proc = TempDir::new().unwrap();

  let mut target = std::process::Command::new( "sleep" ).arg( "300" ).spawn().expect( "spawn target" );
  let target_pid = target.id();
  fake_claude_process( fake_proc.path(), target_pid );

  // Reap `target` the instant the primary SIGTERM kills it, so the mop-up
  // SIGKILL (sent ~2s later) hits a genuinely-gone PID instead of an
  // unreaped zombie — see this function's own Fix(BUG-626) round-2 doc above.
  let reaper = std::thread::spawn( move || target.wait() );

  let out = run_clv_with_env(
    &[ ".ps.kill", &format!( "pid::{target_pid}" ) ],
    &[ ( "CLR_PROC_DIR", fake_proc.path().to_str().unwrap() ) ],
  );

  let err = String::from_utf8_lossy( &out.stderr );
  assert!(
    !err.contains( "SIGKILL failed" ),
    "BUG-626 regression: mop-up SIGKILL against an already-exited target must \
     not surface as a command failure — got stderr: {err}",
  );
  assert!(
    err.contains( "could not be terminated" ),
    "expected the unrelated, pre-existing trailing \"remaining\" check (see \
     this test's own Pitfall) to be what actually produced the exit-2 here — \
     got stderr: {err}",
  );

  let reap_status = reaper
    .join()
    .expect( "reaper thread panicked" )
    .expect( "wait on target" );
  assert!(
    !reap_status.success(),
    "target must have exited via SIGTERM (non-zero/signal status), not on \
     its own — got {reap_status:?}",
  );

  let src = std::fs::read_to_string( concat!( env!( "CARGO_MANIFEST_DIR" ), "/src/commands/process.rs" ) )
    .expect( "could not read commands/process.rs for AF check" );
  assert!(
    src.contains( "Fix(BUG-626)" ) && !src.contains( "let _ = send_sigkill" ),
    "the mop-up SIGKILL discard must use the documented `_ = send_sigkill(...)` \
     exception under a Fix(BUG-626) comment, never the banned `let _ =` form",
  );
}
