# Invariant: Session Mismatch Detection

### Scope

- **Purpose**: Document the two layers that guard `claude -c` session continuation against resuming the wrong conversation: a non-blocking post-execution diagnostic (the original layer), and a blocking pre-spawn guard (TSK-562) that stops the wrong session from ever being handed to `claude` in the first place.
- **Responsibility**: State when each layer fires, what each means, what each does NOT do, and the implementation mechanism for both.
- **In Scope**: `expected_session_id` capture in `build_claude_command()`, `extract_session_id()` call on success path in `run_print_mode()`, stderr warning format, non-fatal semantics (non-blocking layer); `check_workspace_membership()`'s recorded-cwd-vs-target-dir comparison, `--allow-workspace-mismatch` override, blocking semantics (blocking layer, TSK-562).
- **Out of Scope**: The `-c` injection decision (→ `invariant/001_default_flags.md`), continuation detection algorithm (→ `claude_storage_core/docs/feature/004_continuation_detection.md`), BUG-320 root cause analysis (closed — → `task/claude_runner/bug/320_clr_dir_daemon_env_session_contamination.md`), `claude_storage_core::encode_path`'s lossy-encoding algorithm itself (→ `claude_storage_core/src/path.rs`; this doc only documents that it is lossy and what claude_runner does about it).

### Layer 1 — Non-Blocking Post-Execution Diagnostic

### Invariant Statement

When `clr run` or `clr ask` injects `-c` (i.e. `expected_session_id` is `Some`), the runner MUST compare the actual `session_id` field from claude's JSON result envelope with the expected UUID on the success path. If they differ, the runner MUST emit a `[Runner] warning` line to stderr before printing the result. The run MUST NOT fail — the warning is diagnostic only.

| Condition | Behavior |
|-----------|----------|
| `expected_session_id` is `None` (no `-c` injected) | No comparison, no warning |
| `expected_session_id` is `Some(uuid)` AND actual matches | Silent success |
| `expected_session_id` is `Some(uuid)` AND actual differs | `[Runner] warning: session mismatch — expected {uuid}, got {actual} (BUG-320 detected)` on stderr; result still printed; exit 0 |
| `expected_session_id` is `Some(uuid)` AND result has no `session_id` field | Silent — non-JSON output or `--output-format text` mode; comparison skipped |

### Rationale

BUG-320 confirmed root cause (H6 — closed 2026-06-29): a daemon inherited `CLR_DIR=<wrong-project>` from its launching shell (`pr_review/run.sh:78 export CLR_DIR`); `parse.rs:313` substituted `CLR_DIR` as the effective directory override; `session_exists()` found the wrong project's session; `cmd.current_dir()` redirected the subprocess; `claude -c` resumed the wrong project's session. The fix for H6 is in wplan_daemon (BUG-1129 — `execute_job_sync()` must sanitize subprocess env before spawn).

The diagnostic warning (this invariant) remains independently valuable: it detects any session mismatch regardless of cause — env contamination, filesystem race, or unknown future mechanisms — and surfaces it in stderr without failing the run. By the time the mismatch is detected, claude has already responded using the wrong session; aborting post-hoc would discard a completed result.

### Enforcement Mechanism

Three components collaborate to enforce this invariant:

1. **`builder.rs` — capture expected UUID:**
   `session_exists()` returns `Option<SessionId>` (the UUID of the most-recently-modified `.jsonl` file in the session storage directory) instead of `bool`. `build_claude_command()` stores this as `expected_session_id` and returns `(ClaudeCommand, Option<SessionId>)`. The `-c` injection condition is unchanged: `expected_session_id.is_some()`.

2. **`summary.rs` — extract actual UUID:**
   `extract_session_id(stdout: &str) -> Option<String>` parses the `session_id` field from a CLR result envelope. Guards on compound gate per invariant/008 (BUG-437 fix) — accepts old SDK (`"type":"result"`, no `"subtype"`) and new SDK (`"subtype"` present, no top-level `"type"`); returns `None` for non-result stream chunks that have neither.

3. **`execution.rs` — compare and warn:**
   On the success path in `run_print_mode()`, after capturing `raw_stdout` and before fence-stripping:
   ```rust
   if let Some( expected ) = expected_session_id
   {
     if let Some( actual ) = super::summary::extract_session_id( &output.stdout )
     {
       if actual.as_str() != expected.as_str()
       {
         eprintln!( "[Runner] warning: session mismatch — expected {}, got {} (BUG-320 detected)",
           expected.as_str(), actual );
       }
     }
   }
   ```

### Violation Consequences

If the mismatch comparison is removed or bypassed:

- Session contamination events (like BUG-320) produce no warning — the wrong session responds silently, visible only through behavioral anomalies in output content.
- No grep-able signal exists to identify the problem in automation logs — `(BUG-320 detected)` would be absent from stderr.
- Automated pipelines that filter for `[Runner] warning` to detect environment contamination lose their signal.

The warning is not a safeguard (the wrong session has already responded) — it is observability. Loss of the warning delays diagnosis of source bugs like BUG-1129.

### Warning Format

```
[Runner] warning: session mismatch — expected <expected-uuid>, got <actual-uuid> (BUG-320 detected)
```

The `(BUG-320 detected)` suffix makes the warning grep-able and links it to the documented bug. The warning is emitted on stderr. It appears before the result output so it is visible even when stdout is captured to `--output-file`.

### Non-Fatal Design Decision

The warning is intentionally non-fatal. Reasons:
- The wrong session has already responded; aborting discards a completed response.
- The mismatch does not indicate data corruption — only a wrong session was loaded.
- The user can retry with `--new-session` if the wrong context is detected.
- A dry-run `-c` probe to verify the UUID before commit was the speculated future option here and remains correctly un-built as literally described (it would cost a second invocation) — but TSK-562 closed the actual gap this layer left open via a cheaper mechanism that needs no second invocation at all: see Layer 2 below.

### Permanent Design Decision — `-c` Always Preferred Over `--resume <uuid>`

`clr` always uses `with_continue_conversation(true)` / `claude -c` for session continuation. Using `with_resume(Some(uuid))` / `claude -r <uuid>` was evaluated as an alternative for BUG-320 and **explicitly rejected. Do not revisit this decision.**

Reasons:
- `-c` is semantically natural and matches `claude --help`: "continue the most recent conversation in the current directory"
- `-c` is resilient: gracefully falls through to a fresh session when UUID files are missing, stale, or deleted; `--resume <uuid>` fails hard if the session file is gone
- BUG-320's confirmed root cause (H6) was daemon env contamination in wplan_daemon — a defect outside claude_runner, not in the `-c` mechanism itself
- This diagnostic warning provides the observability needed without altering the continuation mechanism

`most_recent_session_id()` (added by TSK-334) is used exclusively for UUID capture pre-spawn and comparison post-execution. It does **not** drive `--resume`. See `task/claude_runner/bug/320_clr_dir_daemon_env_session_contamination.md § Fix Location`.

### Fixed Defects

**BUG-320 (diagnostic hardening — closed 2026-06-29) — `clr -c` resumed wrong session via daemon `CLR_DIR` env contamination (H6):**
Daemon inherited `CLR_DIR=<wrong-project>` from launching shell; `parse.rs:313` substituted it as effective dir override; `claude -c` resumed the wrong project's session. Fix is in wplan_daemon (BUG-1129). This warning provides independent observability for any future mismatch regardless of cause. Root cause: `task/claude_runner/bug/320_clr_dir_daemon_env_session_contamination.md`.

### Layer 2 — Blocking Pre-Spawn Workspace-Membership Guard (TSK-562)

**Invariant Statement:** Before `build_claude_command()` injects `-c` for a non-fork invocation (the same `expected_id.is_some() && resume_allowed` condition Layer 1 observes), the runner MUST load the matched session's own first-recorded `cwd` (written by `claude` into the transcript at session-creation time, independent of the storage bucket path) and compare it against the directory this invocation is about to hand `claude` as its real working directory. On a confirmed divergence, the runner MUST refuse to inject `-c` and MUST exit non-zero with a message naming both directories, unless `--allow-workspace-mismatch` was given. Inability to determine the recorded `cwd` (missing file, read error, no `cwd` field at all) MUST NOT block — only a confirmed divergence does.

**Why this is a different mechanism from Layer 1, not a tightening of it:** Layer 1 compares the UUID `clr` *expected* claude to resume against the UUID claude *actually* resumed — both numbers come from `clr`'s own prediction and claude's own after-the-fact report; a UUID-contaminated effective directory (BUG-320's own CLR_DIR mechanism) produces no divergence here, because the wrong UUID is consistently predicted *and* consistently resumed. Layer 2 instead checks whether the matched session file itself actually belongs to the directory being resolved, using a signal (`Session::stats().cwd`) that is written independently of the storage bucket lookup. The gap it closes is `claude_storage_core::encode_path`'s own documented *lossy* encoding (`path.rs`: `_`, `.`, `-`, and `/` all collapse to `-`) — two distinct real directories (e.g. `foo_bar` and `foo-bar`) can share one storage bucket, so a lookup keyed purely on the encoded bucket name can silently return a session that was never created in the directory asking for it. This is a defense-in-depth layer independent of BUG-320's own wplan_daemon fix (BUG-1129), per this task's own Out-of-Scope: it was not built to catch CLR_DIR contamination specifically, and empirically does not (BUG-320's own incident produces no divergence under this check, since the contaminated effective directory and the resumed session's recorded `cwd` agree with each other — only with the operator's actual intent).

| Condition | Behavior |
|-----------|----------|
| No qualifying session matched (`expected_id` is `None`), or fork-mode topic | Guard does not run |
| `--allow-workspace-mismatch` given | Guard does not run; `-c` injected unconditionally (loud opt-out — the flag itself is the loud signal, matching this invariant's own non-silent-bypass requirement) |
| Matched session's recorded `cwd` cannot be determined (file missing/unreadable, no `cwd` field) | Fails open — `-c` injected, no block, no warning |
| Matched session's recorded `cwd` canonicalizes to the same directory as the resolved target | Silent success — zero added friction (TSK-562 AF2) |
| Matched session's recorded `cwd` diverges from the resolved target | Blocks: `Error: workspace-membership guard (BUG-320 follow-up) — refusing to resume <uuid>` naming both directories on stderr; `exit(1)`; `-c` never injected |

**Baseline Gate (M1):** run once, empirically, against this code with the guard's call site temporarily commented out — the exact bucket-collision scenario (`foo_bar`/`foo-bar` siblings) reproduced silently: no workspace-membership warning anywhere in stderr, `clr` proceeded all the way to actually attempting `claude -c` against the wrong session. (The attempt then failed for an unrelated reason — the test harness's `/bin/sleep`-as-`claude` stand-in does not understand `--dangerously-skip-permissions` — but the divergence itself produced zero signal, which is the property M1 checks.)

### Sources

| File | Notes |
|------|-------|
| `../../src/cli/builder.rs` | `session_exists()` returning `Option<SessionId>`; `build_claude_command()` returning `(ClaudeCommand, Option<SessionId>)`; `check_workspace_membership()` (Layer 2, TSK-562) |
| `../../src/cli/summary.rs` | `extract_session_id(stdout) -> Option<String>` |
| `../../src/cli/execution.rs` | Comparison + warning emission on success path in `run_print_mode()` (Layer 1) |
| `../../src/cli/parse.rs` | `--allow-workspace-mismatch` flag (Layer 2) |
| `../../../claude_storage_core/src/session.rs` | `Session::stats()`'s `cwd` extraction (first-entry-wins) that Layer 2 reads |
| `../../../claude_storage_core/src/path.rs` | `encode_path()` — the documented lossy encoding Layer 2 defends against |

### Tests

| File | Notes |
|------|-------|
| `../../tests/session_verification_test.rs` | `sv1`–`sv4`: match/mismatch/no-session/non-result-type coverage (Layer 1) |
| `../../tests/summary_unit_test.rs` | `extract_session_id` unit tests (result type, non-result type, absent field) (Layer 1) |
| `../../tests/workspace_membership_guard_test.rs` | `wsg01`–`wsg03`: collision blocked, matching-directory zero-friction, override bypass (Layer 2, TSK-562) |

### Invariants

| File | Relationship |
|------|--------------|
| [invariant/001_default_flags.md](001_default_flags.md) | `-c` injection decision that gates this check |
| [invariant/008_render_summary_gate.md](008_render_summary_gate.md) | compound gate (`subtype` presence OR `"type":"result"`) that `extract_session_id()` inherits (BUG-437 fix) |

### Features

| File | Relationship |
|------|--------------|
| `module/claude_storage_core/docs/feature/004_continuation_detection.md` | Upstream API spec: `most_recent_session_id()` / `most_recent_session_in_dir()` that supply `Option<SessionId>` used here |
