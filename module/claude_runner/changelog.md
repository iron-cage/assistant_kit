# Changelog

All notable changes to claude_runner will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- **BUG-674: bare `clr` after `clr -p` exited with claude's raw `No conversation found to continue`**
  - Claude refuses to resume a session started with `--print` interactively. BUG-648's one-shot retry without `-c` should have caught that, but it watched stderr only, and on a real terminal claude prints the rejection to stdout
  - Interactive runs on a real terminal (stdin and stdout both terminals, no stdin redirect, no `--timeout`) now go through a pty relay: claude runs on its own pty, `clr` holds the real terminal in raw mode and copies bytes both ways, forwarding resizes and scanning the output for the rejection. On rejection it announces `prior session was not resumable … — starting a new session instead` and opens a fresh session
  - Anything else keeps BUG-648's stderr tee. `--timeout` runs are unchanged
  - `Ctrl-Z` still suspends: on its own pty claude's stop is discarded (an orphaned process group), so the relay spots claude's suspend notice, stops claude, restores the terminal and stops its own job; `fg` brings claude back. With no job control (nothing to `fg` it), claude comes straight back
  - New: `claude_runner_core::ClaudeCommand::spawn_pty()` (feature `pty`), `has_stdin_redirect()`; `claude_pty_core::PtySession::spawn_command()`, `child_is_canonical()`, `stop_child()`, `continue_child_group()`, `RawModeGuard`, `real_terminal_size()`, `suspend_own_job()`
  - Tests: `tests/interactive_resume_fallback_test.rs` (IR-2 reproduces the bug; IR-3–IR-6 cover relay input, terminal restore, the no-terminal path, and resize forwarding; IR-7–IR-9 cover `Ctrl-Z` with and without job control, and suspend words that are only text)

- **BUG-007: `clr isolated` ignored `CLR_CONFIG_DIR` when resolving its default model**
  - `resolve_isolated_default_model()` hand-built `$HOME/.clr/config.toml`, so with `CLR_CONFIG_DIR` set `clr run` and `clr isolated` read different user-tier files under the same environment
  - Both now go through `claude_runner_core::user_config_path()`: `$CLR_CONFIG_DIR/config.toml` when set and non-empty, else `$HOME/.clr/config.toml`, else no user tier
  - Both now read a non-UTF-8 `HOME` or override (`var_os`). Before, a non-UTF-8 `HOME` made `isolated` skip both config tiers and `run` read a cwd-relative `.clr/config.toml`, and `run` ignored a non-UTF-8 override
  - Behavior change: with no override, `clr run`/`ask`/`topic` (`HOME` unset or empty) and `clr isolated` (`HOME` empty) no longer read a cwd-relative `.clr/config.toml` — there's simply no user tier. In that case `isolated` also skips the project `.clr.toml` check (its cascade returns as soon as the user tier resolves to nothing), while `run`/`ask`/`topic` still read project `.clr.toml` independently of the user tier. With `HOME` unset `isolated` already skipped it before this fix; with `HOME` empty this fix introduces the skip. Left open under D-14
  - The runner's private `user_config_dir()` copy in `src/cli/config.rs` is gone
  - Tests: `claude_runner_core` `tests/config_path_test.rs` (T01–T12), `tests/isolated_model_resolution_test.rs` (T8–T14; T8 reproduces the bug, T11 pins the no-user-tier skip); `claude_runner` `tests/isolated_defaults_test.rs` (`bug007_isolated_dry_run_reads_user_tier_through_clr_config_dir`), `tests/config_file_test.rs` (T10, T23, T24)

- **BUG-429: `max_output_tokens` builder default of 200,000 exceeded every current-tier model's real sync max-output ceiling**
  - `ClaudeCommand::new()` default lowered from `200_000` to `128_000` (`claude_runner_core/src/command/mod.rs`)
  - Model capability catalog (`contract/claude_code/docs/model/`) confirms no current-tier model (Sonnet 5, Opus 4.8, Fable 5) supports a 200k sync output ceiling
  - Docs, CLI help text, and tests updated across both `claude_runner_core` and `claude_runner` crates

- **BUG-430: `print_bg_wait_ceiling_ms` documentation incorrectly described `0` as "exit immediately"** (docs-only fix)
  - The default value `0` is correct and unchanged — it disables the ceiling-based forced-sweep path, so the wait is indefinite rather than immediate
  - Corrected wording in affected doc comments and docs

- **BUG-318: `--output-style raw` + `--json-schema` produced empty stdout** (TSK-336)
  - `builder.rs` Path B auto-inject gate widened: `effective_style == "summary" || cli.json_schema.is_some()` ensures `--output-format json` is injected when `--json-schema` is present regardless of `--output-style`
  - `execution.rs` raw success path: added `else if cli.json_schema.is_some()` branch calling `extract_structured_output()` — extracts the `structured_output` JSON field from the CLR envelope instead of passing through the empty `result` text field
  - `summary.rs` `render_summary()` body: falls back to `extract_structured_output()` when `result` is empty — also surfaces structured output in summary mode
  - New `pub(super) fn extract_structured_output(json: &str) -> Option<String>` + private `fn extract_json_value(s: &str, key: &str) -> Option<String>` added to `summary.rs`
  - Tests: EC-15 (`tests/output_style_test.rs`), S89 (`tests/param_extended_flags_test.rs`)

- **Backfilled fix log (BUG-383 – BUG-531)** — internal correctness, concurrency-gate reliability, and test-flake fixes shipped without individual changelog entries at the time; full detail in each bug's file under `task/claude_runner/bug/completed/`
  - BUG-383: `clr ps` container-flag path-prefix false match
  - BUG-384: `gate.rs` hand-rolled JSON `cwd` escaping gap
  - BUG-385: `clr ps` Task Column Test IT-19 Fails — Fixture Uses Stale Path Encoding, Not a Production Regression
  - BUG-386: `clr scope` `CLAUDE_SESSION_FILE` Empty Despite Existing Session
  - BUG-387: Print-mode concurrency gate has a check-then-spawn TOCTOU race — enforcement can be silently exceeded
  - BUG-391: Three Sibling Test Files Still Duplicate the Pre-BUG-366 `df()` Path Encoder (BUG-386 Residual)
  - BUG-392: `acquire_slot()` Crash-Recovery Reclaim Is Non-Atomic — Reopens a Narrow TOCTOU Window (BUG-387 Residual)
  - BUG-393: Slot-wait diagnostic message conflates global exhaustion and local race-loss into one undifferentiated text
  - BUG-394: Naive escape-unaware `.find('"')` truncates JSON string extraction at the first escaped quote (3 sites)
  - BUG-395: `extract_str()` returns `Some(<truncated>)` instead of `None` for an unterminated JSON string value
  - BUG-396: `acquire_slot()`'s "held by a live session" denial is mislabeled "lost reservation race"
  - BUG-399: `--timeout` does not bound the `--max-sessions` gate-wait phase — and this boundary is undocumented
  - BUG-400: Concurrency gate reclaim has no staleness check — a live-but-stalled slot holder can starve waiters indefinitely even when aggregate capacity exists
  - BUG-402: Orphaned reclaim ticket permanently blocks a slot index despite low live session count
  - BUG-403: `reset_to_pending()` omits `daemon_instance_ticks` from its NULL-out column list — stale ticks survive a retry re-queue
  - BUG-404: Concurrency gate computes and tries only one candidate slot index per attempt — waiter starves despite free/dead slots existing elsewhere
  - BUG-405: Reclaim-ticket winner that fails its own admission self-denies forever within that invocation
  - BUG-406: `retry_job()`/`replace_job()` (`.retry`/`.replace`, Suspended→Pending) never clear `daemon_instance_ticks` or `pid` — stale values survive into the re-queued job
  - BUG-407: `claim_slot_file()`'s `create_new`-then-`write!` is non-atomic — a crash mid-write permanently poisons any slot/ticket/takeover file it touches
  - BUG-408: BUG-402's closed record (and its downstream citations) describe a superseded fix implementation that does not match the code actually shipped in `gate.rs`
  - BUG-409: `TOOLS` array in `clr tools` holds only 26 of 40 contract-doc entries
  - BUG-422: `clr`'s session-slot gate displays (and admits against) a live process count that bidirectionally deviates from the true concurrent-session total — 24× over-read (`7/6`), 5× under-read (`5/6`/`4/6`) against a 357× stable `6/6` baseline — and the same fallible value feeds both the operator-facing message and the actual admission decision
  - BUG-423: Timeout-killed job's wrapper `Duration:` lands exactly on `Timeout:` because `clr`'s pre-execution concurrency gate (`wait_for_session_slot`) is not coordinated with the daemon's `timeout_secs` enforcement
  - BUG-424: Plain `cmd | clr run "msg"` (no `--file`) silently discards non-JSON piped stdin instead of forwarding it to the `claude` subprocess
  - BUG-425: Bare `clr`/`clr run` (no `[MESSAGE]`) unconditionally selects Interactive REPL mode with no TTY check — piped/non-TTY invocations either hang indefinitely or exit fast via claude's own "No conversation found to continue" guard
  - BUG-426: `clr` composes an invalid `claude` invocation when `-c` (session resume) is injected but no message argument is present — mode-selection and session-resume logic never check each other
  - BUG-427: Mode-selection and no-prompt validation never check `--file`/piped-stdin content presence — `clr` rejects or dispatches through a mismatched interactive-mode path, independent of TTY state
  - BUG-428: `session_exists()`/`most_recent_session_in_dir()` qualify a `.jsonl` transcript by structural file properties only (extension, `agent-` prefix, non-zero size, mtime) — never by content — causing invalid `-c` injection and claude's own misleading `"No conversation found to continue"` fast-exit
  - BUG-431: Gate message labels print-session count as "sessions active" — omits "print" qualifier, misleading operators about what is being limited
  - BUG-432: `shorten_path()` uses raw `starts_with` without path-separator boundary — same class as BUG-383, not swept to this site
  - BUG-433: Gate timeout error message labels print-session count as "active sessions" — same unqualified label as BUG-431, different site
  - BUG-434: `--effort max` rejected in interactive mode — Claude Code v2.1.78 removed `"max"` as a valid interactive-mode effort level, causing every bare `clr` invocation to fail immediately
  - BUG-435: Bare interactive `clr` (no message, no flags) does not continue a prior session — the D-10 guard excludes the bare-interactive case from `-c` injection even when a session exists
  - BUG-436: `render_summary()` falls back to raw JSON when `usage.iterations[].type` is `"message"` — `extract_str` finds nested key before absent top-level `"type":"result"`
  - BUG-437: `extract_session_id()` returns `None` for new SDK envelope — `"type":"result"` gate silently disables BUG-320 session mismatch detection
  - BUG-438: `extract_structured_output()` returns `None` for new SDK envelope — breaks `--json-schema` summary body and `--output-style raw --json-schema` mode
  - BUG-439: `usage_str` over-broad slice in `render_summary()` — `usage.*` field extractions are fragile to SDK serialization order of `iterations` vs scalar fields
  - BUG-440: `render_summary()` displays `type: message` for new SDK envelope — `extract_str(json,"type")` finds nested `usage.iterations[].type` after compound gate passes
  - BUG-442: `clr`'s `count_permission_denials()` scans for the first `]` after the array opens with no check that it is the array's own closing bracket — a denial's `reason`/`tool` string value containing a literal `]` truncates the count
  - BUG-445: `clr`'s `--timeout` flag gives zero `--max-sessions` gate-wait protection unless the caller also sets `CLR_REMAINING_TIMEOUT_SECS` — `watchdog.sh`'s health-check probe sets only `--timeout` and stalled 9697s/272s/903s against a 60s budget on 2026-08-09
  - BUG-473: `it1`/`it3`/`it4` `lim_it` tests lack a network-reachability precondition gate
  - BUG-474: `it3`'s `--timeout 0` doc/inline comments (plus 3 sibling doc sites) predate `Fix(I2)`'s "unlimited" semantics
  - BUG-475: `ec_creds1`/`ec_creds2`/`ec_creds3` lack the `network_reachable()` precondition gate added for BUG-473
  - BUG-476: `render_summary()`'s `model_name` extraction has no boundary check against `modelUsage`'s own closing brace — when a turn terminates before any model is dispatched (`"modelUsage":{}`), the unbounded quote-scan reads into the next JSON key and renders its name as `model:`
  - BUG-477: `render_summary()`'s `modelUsage` extraction reads only the first model entry — a turn that dispatches a second, more expensive model has its cost/tokens silently dropped from every rendered `model_*` field, while `total_cost_usd` (independently extracted) stays correct
  - BUG-478: `emit_credential_trace()`'s `--dry-run`/`--trace` preview reconstructs `ClaudeCommand` without `.with_home_isolation()`, so the previewed command shows `--chrome` while the real subprocess (`run_isolated_ext()`/`run_isolated_with_stdin_file()`, which both call `.with_home_isolation()`) never receives any chrome flag at all
  - BUG-479: Zombie-blind PID liveness starves gate slots and fabricates queue rows
  - BUG-480: Gate diagnostic hides slot occupancy
  - BUG-481: Silent-off env boundary disables gate protections undetectably
  - BUG-482: `workspace_invariants.rs` — stale "18 members" doc counts plus `claude_journal` Layer misclassification
  - BUG-485: `IsolatedModel::Default`'s config model preference (project `.clr.toml` / user `~/.clr/config.toml`) is consulted only by `run_isolated_ext()` — both `emit_credential_trace()`'s `--dry-run`/`--trace` preview and the `--file` real path (`run_isolated_with_stdin_file()`) fall back to `ISOLATED_DEFAULT_MODEL`, so the preview shows the wrong model and the two real execution paths run different models on identical inputs
  - BUG-486: `claude_runner_core::test_no_code_duplication` — threshold breach from a `#[cfg]`-gated same-name function pair
  - BUG-488: Thread-ID-blind PID liveness — a live thread's hidden `/proc/{tid}/stat` masks dead gate PIDs as running processes
  - BUG-490: `--session-from` cross-load silently no-ops — claude ≥2.x ignores `CLAUDE_CODE_SESSION_DIR`, so every "clone" starts a fresh session with no history and no error
  - BUG-491: Nonexistent `--dir`/`--to` target is misdiagnosed as "claude binary not found in PATH" and burns the full binary-missing retry ladder
  - BUG-492: An open-but-silent non-TTY stdin blocks `clr run`/`ask` forever before parsing — zero output, even `--dry-run`, and no opt-out exists
  - BUG-494: `ERROR_PATTERNS` has no pattern for "Failed to authenticate: OAuth session expired and could not be refreshed" — falls through to `ErrorKind::Unknown`, so the retry loop applies `--retry-on-unknown`/`--unknown-delay` instead of `--retry-on-auth`/`--auth-delay`
  - BUG-495: `ERROR_PATTERNS`'s only `QuotaExhausted` pattern (`"You've hit your limit"`) never matches the real-world `"...session limit"`/`"...weekly limit"` messages — 100% of real occurrences fall through to `ErrorKind::Unknown`
  - BUG-506: `cargo run -p claude_runner` is ambiguous — no `default-run` key across 4 `[[bin]]` targets breaks every documented manual-test recipe
  - BUG-507: `tests/manual/readme.md` TC-84/85/86/88 `cd` into an unrelated `mktemp -d` directory, then invoke `cargo run -p claude_runner` — Cargo cannot find the workspace manifest from outside the repo tree
  - BUG-508: T15/T16 concurrency-gate racer tests use a fixed 2s sleep to observe subprocess stderr — false-red under host scheduling contention instead of polling for the actual message
  - BUG-509: T16's 50ms `CLR_GATE_RECLAIM_TEST_DELAY_MS` reclaim-race widening window is too narrow to survive racer-process spawn scheduling skew under host contention — loser's first attempt can see `HeldByLive` instead of the intended `LostReclaimRace`
  - BUG-530: t16's first-poll message assertion depends on inter-process spawn skew the test never enforces — flaky under parallel suite load, and the third occurrence of this defect class on the same test
  - BUG-531: two `lim_it` tests make a real Claude API round-trip under `clr isolated`'s 30s default budget — times out under parallel suite load; the same file also skips silently when its live prerequisites are absent

### Changed

- **Built-in default model is now `claude-sonnet-5`** (`claude_runner_core::DEFAULT_MODEL`)
  - `run`/`ask`/`topic` pass `--model claude-sonnet-5` when no higher precedence level sets a model (CLI `--model`, `--args-file`, `CLR_MODEL`, config-file `model`) — previously no `--model` was passed and the `claude` binary picked its own default
  - Sonnet 5 accepts every default `clr` layers on top: `--effort max`, `CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000` (its output ceiling), and the 400k auto-compact window (below its 1M context)
  - Provider Gate: a non-empty `env.ANTHROPIC_MODEL` in `~/.claude/settings.json` withholds the built-in default together with the config tier, so non-anthropic seats keep their own model binding; `--trace` emits no note for the withheld default
  - `clr isolated` default switched from the `opus` alias (resolved by the binary per release and per settings) to the explicit ID `claude-sonnet-5` — isolated tasks now run on Sonnet, trading Opus's peak capability for speed and lower per-token cost; `--model claude-opus-5-5` (or config `model`) still runs Opus. `clr refresh` stays on `claude-sonnet-5` through its own `REFRESH_DEFAULT_MODEL`
  - **Breaking (`claude_runner_core` public API):** `ISOLATED_DEFAULT_MODEL` (`"opus"`) renamed to `DEFAULT_MODEL` (`"claude-sonnet-5"`) — one constant now backs both `IsolatedModel::Default` and `clr`'s level-5 default
  - `--help` for `run`/`isolated`/`ask`/`topic` prints `(default: claude-sonnet-5)`; the journal records `claude-sonnet-5` for runs that previously recorded no model
  - Docs: `docs/cli/param/003_model.md`, `docs/cli/config_param.md`, `docs/invariant/001_default_flags.md` (new `--model` default row), `docs/invariant/005_isolated_subprocess_defaults.md`, plus the parity, type, and param-group docs; tests: `config_file_test.rs` T22 (Provider Gate withholds the default), `isolated_defaults_test.rs` ISD-14, `param_edge_cases_test.rs` S08, and the exact-command assertions in `dry_run_test.rs`, `ultrathink_args_test.rs`, and `cli_args_ext_test.rs`; tests that pass a model through a CLI/env/config tier now use a non-default ID (`claude-opus-5-5`) or assert the exact `--model`/`--fallback-model` pair, so the built-in default can't satisfy them (`cli_args_test.rs` T10, `bug_reproducers_008_test.rs`, `config_file_test.rs` T17/T18/T20/T21, `fallback_model_test.rs` EC-1, `param_group_test.rs`, `env_var_test.rs` E03)

- **Default auto-compact window raised 300,000 → 400,000 tokens**
  - `DEFAULT_COMPACT_WINDOW` (`claude_runner_core/src/command/mod.rs`) is now `400_000`, so every `clr` subprocess gets `CLAUDE_CODE_AUTO_COMPACT_WINDOW=400000` unless opted out
  - `--no-compact-window` (env `CLR_NO_COMPACT_WINDOW`, config `no_compact_window`) still omits it, leaving the model's native window in effect
  - Docs and tests updated in both crates (`docs/cli/param/077_no_compact_window.md`, `claude_runner_core/docs/claude_params/071_compact_window.md`, `tests/no_compact_window_test.rs`, and the isolated-path tests)

- **`--max-sessions` default raised 6 → 8**
  - Reflects typical parallel workloads; users with stricter limits can still pass `--max-sessions <N>` explicitly

- **Removed `--verbosity` (0–5); replaced by `--quiet` bool flag** (TSK-337, Plan 038)
  - `src/verbosity.rs` and `VerbosityLevel` newtype deleted entirely
  - `--quiet` (env: `CLR_QUIET`) suppresses non-fatal CLR diagnostics: gate-wait messages, retry progress, retry-exhaustion messages, and the keep-claudecode nested-agent warning
  - Fatal errors (spawn failures, binary-not-found) are always emitted regardless of `--quiet`; `--dry-run` and `--trace` output similarly unaffected
  - `--verbose-detail` preview (former `--verbosity ≥ 4` behavior) removed; command preview is now exclusively via `--trace`
  - All 4 gate sites updated from `verbosity.shows_*()` to `!cli.quiet`
  - `tests/verbosity_test.rs` deleted; replaced by `tests/quiet_test.rs` (QT-1–QT-6)

- **Dependency upgrade: `data_fmt ^0.4 → ^0.6`** (TSK-327)
  - Migrated `clr ps` and `clr tools` from `TableCaption`/`.field()`/`.caption()` to `Heading`/`.with_field()`/`.with_heading()` (renamed in data_fmt TSK-009)
  - Removed two-pass probe workaround in `ps.rs::render_plain_table()` and inline in `tools.rs::dispatch_tools()` — data_fmt ≥0.5.1 fills heading rule to rendered table body width automatically (data_fmt TSK-008)
  - No behavioral change to `clr ps` / `clr tools` output content
- **Dependency upgrade: `cli_fmt ^0.9 → ^0.10`** — API-compatible; no code changes required
- **Dependency upgrade: `test_tools ^0.17 → ^0.18`** — API-compatible; no code changes required

### Added

- **`claude_runner_core::user_config_path()` / `user_config_path_from()`** — the single resolver for clr's user-tier `config.toml` (BUG-007); `claude_profile` uses it too (BUG-560)

- **`clr topic [OPTIONS] [MESSAGE]` — named, session-isolated workspace subcommand** (TSK-521)
  - Alias of `run`/`ask` that changes only `--subdir`'s default: auto-generates a slug from `MESSAGE` (lowercase, non-alphanumeric runs collapsed to `-`, truncated to 40 chars word-boundary-aware) when `--subdir` is omitted, disambiguated against existing subdirectories via a `-2`/`-3`... counter
  - Explicit `--subdir NAME` behaves byte-identically to `clr ask --subdir NAME` — no new session-management code; the pre-existing `--subdir`+`--from` clone/continue transplant mechanism handles first-call clone and subsequent-call continuation unmodified
  - New `src/cli/topic.rs` (`dispatch_topic()`, slug generation/disambiguation); wired into `src/lib.rs` and `src/cli/mod.rs`; `print_topic_help()` added to `src/cli/help.rs`
  - Tests: `tests/topic_command_test.rs` (T01-T08)

- **Container-only test execution enforcement** (commit `40927a98`)
  - `verb/test` rejects any `VERB_LAYER` set on the host; `verb/test.d/l0` is a hard-error stub (exits 1) — no host-native test execution path exists
  - Workspace-level `.config/setup-require-container` registered as a nextest setup script; checks three detection signals (`/.dockerenv`, `/run/.containerenv`, `RUNBOX_CONTAINER=1`); exits 1 before any test binary on bare host
  - `claude_runner` test suite reorganized: tests moved to flat `tests/` structure
  - Doc: `docs/invariant/010_container_only_test_execution.md`; spec: `tests/docs/invariant/010_container_only_test_execution.md`
  - Tests: IT-1–IT-5 (`tests/invariant_container_test.rs`): nextest.toml setup-script registration (IT-1); setup-require-container existence (IT-2); three-signal body checks (IT-3–IT-5)

- **Session mismatch detection** (TSK-334/335, BUG-320 hardening)
  - `session_exists()` returns `Option<SessionId>` instead of `bool`; `build_claude_command()` returns `(ClaudeCommand, Option<SessionId>)` — captures expected UUID for post-execution comparison
  - `extract_session_id(json) -> Option<String>` in `summary.rs`: parses `session_id` from CLR result envelope, gated on `"type":"result"` per invariant/008
  - On success path in `run_print_mode()`, if expected UUID differs from actual, emits `[Runner] warning: session mismatch` to stderr; non-fatal (exit 0)
  - `SessionId` newtype in `claude_storage_core`: typed wrapper for UUID stems; `most_recent_session_id()` / `most_recent_session_in_dir()` APIs
  - Tests: SV-1–SV-4 (`session_verification_test.rs`), IT-8–IT-10 (`summary_unit_test.rs`)
  - Doc: `invariant/009_session_mismatch_detection.md`

- **`clr isolated` param gap closure** (Plan 034, TSK-328–331)
  - `--dry-run` (TSK-328): print injected command without creating temp HOME or spawning; exit 0; consistent with `run`/`ask`
  - `--dir <PATH>` / `--add-dir <PATH>` (TSK-329): set working directory and grant additional read paths; validated before spawn; env fallbacks `CLR_DIR` / `CLR_ADD_DIR`
  - `--file <PATH>` (TSK-330): pipe file content as stdin to the isolated subprocess; pre-spawn existence check (exit 1 if missing)
  - `--expect <VALS>` / `--expect-strategy <STRAT>` (TSK-331): assert output matches pipe-separated patterns (case-insensitive, trimmed); `fail` → exit 3; `default:<V>` → print V, exit 0; `retry` unsupported (one-shot semantics) → exit 1
  - `--output-file <PATH>` (TSK-332): tee subprocess output to disk; env fallback `CLR_OUTPUT_FILE`
  - `--strip-fences` (TSK-332): strip outermost markdown code fences from output; env fallback `CLR_STRIP_FENCES`
  - `--output-style <MODE>` (TSK-332): output rendering control (`raw` default, `summary`); env fallback `CLR_OUTPUT_STYLE`; default is `raw` (not `summary` like `run`/`ask`); no auto-inject of `--output-format json` — use passthrough if needed
  - `--summary-fields <PROFILE>` (TSK-332): summary field selection (`full`/`standard`/`minimal`/custom); env fallback `CLR_SUMMARY_FIELDS`
  - `isolated` param count: 6 → 16; shared params with `run`/`ask` now 13 (was 3)
  - Exit code 3 now applies to `isolated` (`--expect` mismatch with `fail` strategy)
  - Tests: IT-12–IT-36 in `tests/isolated_test.rs` (25 new cases); spec: `tests/docs/cli/command/03_isolated.md`
  - Docs: `docs/cli/command/03_isolated.md`, `docs/cli/parity/001_run_ask_isolated.md`

- **Event journaling integration** (Plan 033, TSK-326)
  - `--journal <full|meta|off>` controls event emission level; `full` (default) captures stdout/stderr (≤1MB each), `meta` records metadata only, `off` disables journaling
  - `--journal-dir <PATH>` overrides journal directory; 3-tier resolution: CLI flag > `CLR_JOURNAL_DIR` env var > `~/.clr/journal/`
  - 8 emission points: Execution (success/error), Credential (isolated/refresh), GateWait (session slot acquired), Retry (per-class), Timeout (watchdog), RunnerRetry (spawn failure), Interactive (session start/end)
  - Best-effort: journal write failures never change the runner exit code
  - Parameters: [`--journal`](docs/cli/param/072_journal.md) (072), [`--journal-dir`](docs/cli/param/073_journal_dir.md) (073)
  - Env vars: `CLR_JOURNAL`, `CLR_JOURNAL_DIR`; invalid `CLR_JOURNAL` exits 1
  - New dependency: `claude_journal` (workspace)
  - Tests: `journal_integration_test.rs` (EC-1–EC-22); EC-11..EC-13: gate_wait, validation_retry, read-only isolation; EC-14: CLI-wins-over-env precedence; EC-15: 1MB truncation; EC-16: dry-run side-effect isolation (BUG-319); EC-17: bogus-flag exits 1; EC-18: case-sensitive; EC-19: missing-value; EC-20: duplicate last-wins; EC-21–EC-22: off+dir no-op

- **Help split: `RUNNER OPTIONS` / `CLAUDE CODE OPTIONS (forwarded)` sections** (TSK-232)
  - `clr --help` now uses `CliHelpTemplate` from `cli_fmt ^0.9` instead of 262-line hand-rolled `print!` calls
  - Two option groups: `RUNNER OPTIONS` (47 entries — flags consumed by the runner) and `CLAUDE CODE OPTIONS (forwarded)` (14 entries — flags passed to claude verbatim)
  - Users can now distinguish which flags `clr` processes vs. which pass through to claude
  - `print_help()` refactored into `runner_option_group()` + `claude_code_option_group()` helpers (under Clippy 100-line limit)
  - `cli_fmt` workspace dep upgraded `^0.8` → `^0.9`; all 7 workspace crates using `CliHelpData` migrated from struct literals to `CliHelpData::default()` + field assignment (E0639: struct is `#[non_exhaustive]` in 0.9)
  - Tests: EC-01–EC-06 in `tests/cli_args_ext_test.rs`; spec updated: `tests/docs/cli/command/02_help.md`

- feat: add `--summary-fields` parameter for summary output field selection (TSK-234)
  - Presets: `full` (default, 32 fields), `standard` (14 fields), `minimal` (7 fields)
  - Custom comma-separated field whitelists with validation
  - `CLR_SUMMARY_FIELDS` env var; CLI flag wins when both set
  - Tests: `tests/summary_fields_test.rs` (EC-01–EC-12)

- **`--output-style <MODE>` — runner-level print-mode rendering control** (TSK-231)
  - Two values: `summary` (default) routes stdout through `render_summary()` in `summary.rs` producing a key:val header; `raw` bypasses rendering and passes stdout unchanged
  - **Default changed:** `clr run -m "..."` (no flags) now renders the summary key:val header by default; previous behavior was raw text
  - When `--output-style summary` and `--output-format` is absent, `clr` auto-injects `--output-format json` into the subprocess command; graceful fallback to raw when non-JSON output is received (e.g. `--output-format text` explicitly set)
  - `CLR_OUTPUT_STYLE` env var: accepts `summary` or `raw`; invalid values exit 1 (not silently ignored); CLI flag wins when both set
  - **Separation of concerns:** `--output-style` is runner-level rendering; `--output-format` is a claude passthrough; the two are orthogonal
  - **Legacy alias preserved:** `--output-format summary` remains supported for backward compatibility
  - Sources: `src/cli/parse.rs` (field + dispatch + validation), `src/cli/env.rs` (CLR_OUTPUT_STYLE), `src/cli/builder.rs` (injection branch), `src/cli/execution.rs` (predicate replacement), `src/cli/help.rs` (OPTIONS entry)
  - Tests: `tests/output_style_test.rs` (EC-01–EC-13; EC-14 added by TSK-236); spec: `tests/docs/cli/param/070_output_style.md`

- **Default timeout kill test: `ec_timeout_default_kills` + `default_print_timeout()` helper** (TSK-228)
  - `default_print_timeout() -> u32` helper in `src/cli/execution.rs`: reads `_CLR_DEFAULT_TIMEOUT` env var (test-only override), falls back to `DEFAULT_PRINT_TIMEOUT_SECS` (3600); call site in `run_print_mode()` changed from `unwrap_or( DEFAULT_PRINT_TIMEOUT_SECS )` to `unwrap_or( default_print_timeout() )`
  - `ec_timeout_default_kills` integration test in `tests/timeout_test.rs`: sets `_CLR_DEFAULT_TIMEOUT=2`, fake claude sleeps 30s, asserts exit 4 within ~5s and stderr contains "timeout" — proves the `None → default` path fires `poll_timeout()` and kills the subprocess (gap not covered by EC-7 which tests `Some(1)` explicit path only)
  - `ec_timeout_default_constant_value` assertion updated: third assert added for `unwrap_or( default_print_timeout() )` at call site
  - `clr kill --stale` proposal cancelled (TSK-229, MAAV 0/4 FAIL, YAGNI): `--stale` syntax and IT-10..IT-14 reverted from kill docs

- **`clr ps --pid` PID filter and `--inspect` key:value output** (TSK-224)
  - `--pid <PIDs>`: restricts the active sessions table to the specified comma-separated process IDs;
    non-numeric entries exit 1; combined with `--mode` as an AND filter; `CLR_PS_PID` env var fallback
  - `-i`/`--inspect`: emits 12-attribute key:value record blocks per session instead of the table;
    ignores `--columns`/`--wide`; suppresses the Queued CLR Processes table; filters via `--pid`/`--mode`
  - `mode` promoted to `DEFAULT_COLUMNS` — visible in `clr ps` output without any flags
  - Parameters: [`--pid`](docs/cli/param/068_pid.md) (param 068), [`--inspect`](docs/cli/param/069_inspect.md) (param 069)
  - Tests: `ps_pid_test.rs` (EC-1–EC-8), `ps_inspect_test.rs` (EC-1–EC-9)

- **`clr ps` session flags** (TSK-225)
  - Each active session row can display emoji flags: 🐳 (container), 🕰 (ancient), 🐘 (high RAM),
    ⚠ (dead metrics), ⚡ (active), 🖨 (print mode), 👈 (this session)
  - `compute_flags()` + `FLAG_LEGEND` + `build_legend()` in `ps.rs`; legend appended below the table
  - Configurable thresholds: `CLR_PS_ANCIENT_SECS` (default 28800), `CLR_PS_HIGH_RAM_MB` (default 400);
    setting either to `0` triggers the flag on every process
  - Tests: `ps_flags_test.rs` (IT-30–IT-38, US-18–US-26, E41–E42)

- **`clr ps --mode`/`--columns`/`--wide` session listing params** (TSK-214)
  - `--mode <MODE>`: filter active sessions by mode (`print`/`interactive`/`all`); `CLR_PS_MODE` env var
  - `--columns <KEYS>`: select and reorder columns by comma-separated key names; `CLR_PS_COLUMNS` env var
  - `--wide`: shorthand for all columns; overrides `--columns`
  - Implementation: `PsConfig` + `classify_mode()` + `resolve_columns()` + `validate_columns()` +
    `COLUMN_KEYS`/`DEFAULT_COLUMNS` constants in `ps.rs`; `apply_ps_env_vars()` in `env.rs`
  - Parameters: [`--mode`](docs/cli/param/058_mode.md) (058), [`--columns`](docs/cli/param/059_columns.md) (059),
    [`--wide`](docs/cli/param/060_wide.md) (060)
  - Tests: `ps_mode_test.rs` (EC-1–EC-8), `ps_columns_test.rs` (EC-1–EC-10), `ps_wide_test.rs` (EC-1–EC-5)

- **7 Claude-native passthrough params** (Plan 021, TSK-215–221)
  - `--output-format` (061), `--max-turns` (062), `--allowed-tools` (063), `--disallowed-tools` (064),
    `--max-budget-usd` (065), `--add-dir` (066), `--fallback-model` (067)
  - Forwarded directly to the `claude` subprocess; `CLR_*` env var fallbacks for each
  - `--output-format summary` legacy alias routes through `render_summary()` in `summary.rs`
    (renders CLR result envelope as key:val header + text body)

- **`clr tools` subcommand** (Plan 021, TSK-222)
  - Lists all 26 Claude Code built-in tools in a plain-style table with Name, Category, Description columns
  - Source: `src/cli/tools.rs`; static `TOOLS` array sourced from `contract/claude_code/docs/tool/readme.md`
  - Unknown arguments exit 1 (e.g. `clr tools --bogus`)
  - Tests: `tools_command_test.rs` (IT-1–IT-9)

### Fixed

- **Timeout stderr double-emission on retry lines eliminated** (BUG-317)
  - `run_print_mode()` unconditionally forwarded `output.stderr` via `eprint!("{}", output.stderr)` at
    `execution.rs:454` with no trailing newline; `execute_print_attempt()` stores the CLR-synthesized
    timeout label `"timeout after Ns"` in the `stderr` field (exit code 4); the retry formatter then
    extracted the same string via `first_message()` and emitted `[Process] timeout after Ns — retrying…`;
    the two emissions concatenated without a separator → `"timeout after Ns[Process] timeout after Ns —
    retrying…"` on a single terminal line for every retry + exhaustion event
  - Fix: `eprint!` at line 454 gated on `output.exit_code != 4`; exit 4 is the exclusive CLR-internal
    timeout sentinel — no subprocess can produce it in CLR's taxonomy; the retry formatter already surfaces
    the full `[Process]` structured message, so suppressing the bare forward eliminates the double-emission
  - **Pitfall:** storing CLR-synthesized strings in `ExecutionOutput.stderr` violates the field's implicit
    contract (subprocess-originated only); any unconditional `eprint!` of `output.stderr` will double-emit
    when the retry formatter also surfaces the same string via `first_message()`
  - Tests: `ec_timeout_retry_no_double_emission` in `tests/timeout_test.rs` — asserts no stderr line
    starts with `"timeout after"` when timeout fires during a Process-class retry loop; spec: `36_timeout.md`

- **Windows compilation regressions in `claude_runner/tests/` fixed** (BUG-316)
  - Feature 064 pull introduced 3 failures on Windows: (F1) `bug_reproducers_247_test.rs` missing
    `#![cfg(unix)]` → E0432 on `use std::os::unix::process::ExitStatusExt`; (F2) 17 test files had
    `#![allow(missing_docs)]` after `#![cfg(unix)]` — inner attrs must precede cfg gates; (F3)
    `ps_flags_test.rs` ungated `stdout_str` import → E0432 on non-Linux
  - Fix: `#![allow(missing_docs)]` moved before `#![cfg(unix)]` across affected files; `ps_flags_test.rs`
    given crate-level `#![allow(missing_docs)]` + `#![cfg(unix)]` gate; ungated `Command` import
    removed from `output_file_test.rs`; `bug_reproducers_247_test.rs` given `#![cfg(unix)]` gate
  - Cross-platform path separator sweep across 4 test files (`ask_command_test.rs` t10,
    `env_var_ext_test.rs` e29/bug233, `param_extended_flags_test.rs` s81–s86, `param_group_test.rs`
    G2CC4/G2CC6) — `/-NAME` subdir assertions replaced with `std::path::MAIN_SEPARATOR` for both
    positive and negative assertions; tests with hardcoded `/tmp/` paths gated `#[cfg(unix)]`
  - Rule: (1) lint-suppression inner attrs must precede `#![cfg(unix)]`; (2) `/-NAME` assertions
    must use `MAIN_SEPARATOR`; (3) negative `!contains("/-")` assertions are equally broken on
    Windows — `\-` goes undetected; fix both directions when adding cross-platform guards

- **`--retry-on-auth` dead parameter — Auth now uses same 3-tier retry resolution as all classes** (BUG-325)
  - BUG-315 introduced `!is_auth_error` guard that blocked retry-block entry unconditionally for
    all Auth-class errors, making `--retry-on-auth` a permanently dead parameter regardless of its
    configured value; operator requirement: ALL error classes must use identical 3-tier resolution
  - Fix: removed `let is_auth_error = matches!(class, ErrorClass::Auth)` variable and
    `!is_auth_error &&` prefix from retry-block entry guard in `run_print_mode`; Auth now flows
    through `if attempts[class_idx] < limit` identically to Transient/Account/Service/Process/Unknown;
    `--retry-on-auth 0` still works as explicit opt-out (resolves to limit=0, guard false on entry)
  - Supersedes the BUG-315 entry below: Auth fail-fast was operator-rejected; the guard was a
    regression, not a design. BUG-315 fix for credential-recovery-hook path remains invalid.
  - Tests: `ec7_auth_error_retries_on_explicit_budget`, `ec8_auth_error_exhausts_retry_budget`,
    `mre_bug325_auth_retry_fires_on_configured_budget`, `b4_authentication_error_401_format_retries_and_exhausts`
    in `tests/retry_auth_test.rs`

- **`run_print_mode` retry loop now fails fast on auth errors** (BUG-315, TSK-323) ⚠️ SUPERSEDED by BUG-325
  - Auth errors (`ErrorKind::AuthError`) are persistent — the auth token is invalid and requires
    explicit credential recovery; the retry loop had no recovery mechanism, so each `sleep + continue`
    iteration reproduced the same 401 failure and exhausted N×delay seconds without useful output
  - Fix: guard the retry-block entry with `!is_auth_error &&` condition; when `kind` is
    `ErrorKind::AuthError`, the sleep+retry block is skipped and execution falls through to the
    non-retriable exit path, which prints `[Auth] …` and calls `process::exit(output.exit_code)`
  - `// Fix(BUG-315)` comment at guard: Root cause: auth errors are persistent without credential
    recovery; retrying consumes budget without recovery path; Pitfall: a retry loop operating on
    auth-class errors without a credential recovery hook deterministically exhausts its budget
  - Tests: `mre_bug315_auth_error_exits_retry_loop_immediately` in `tests/retry_auth_test.rs`
  - ⚠️ This guard was reversed by BUG-325: operator requirement confirmed Auth must retry under
    same 3-tier resolution as all other classes. `mre_bug315` test renamed to `mre_bug325`.

- **`authentication_error` 401 now correctly classified as `[Auth]`** (BUG-314, TSK-322)
  - `ERROR_PATTERNS` had no entry for `"authentication_error"`; the `"API Error: "` catch-all
    matched first → `ApiError` → `ErrorClass::Service`; auth-specific retry logic (`--retry-on-auth`,
    BUG-315 fail-fast guard) never fired on actual 401 credential failures
  - Fix: inserted `("authentication_error", ErrorKind::AuthError)` before `"API Error: "` in
    `claude_runner_core/src/types.rs` `ERROR_PATTERNS`; the Claude CLI 401 output string
    `"Failed to authenticate. API Error: 401 {\"type\":\"authentication_error\",...}"` now classifies
    as `Some(ErrorKind::AuthError)`, not `Some(ErrorKind::ApiError)`
  - `// Fix(BUG-314)` comment at insertion: this pattern must precede the `"API Error: "` catch-all;
    swapping their positions is a silent regression that re-classifies 401 as Service
  - Tests: `mre_bug314_authentication_error_classifies_as_auth_error` in `error_classification_test.rs`

- **`render_summary()` rewritten for CLR result envelope schema** (BUG-309, TSK-233)
  - `render_summary()` hard-gated on `"id"` field (Messages API schema) which is absent from the
    CLR result envelope emitted by `claude --output-format json`; `extract_str(json,"id")?` returned
    `None` on every live invocation; caller's `.unwrap_or(out)` silently printed raw JSON
  - Fix: gate changed to `extract_str(json,"session_id")?`; header now renders CLR envelope fields
    (`type`, `subtype`, `session_id`, `is_error`, `usage`, `total_cost_usd`); `result` field
    appears as text body after `---` separator
  - Removed: `ContentBlock` struct, `parse_content_blocks()`, `parse_input_keys()`, `find_close()`,
    3 unused color constants (`MAGENTA`, `BRIGHT_BLACK`, `BOLD_GREEN`)
  - Added: `extract_f64()` helper for `total_cost_usd` parsing
  - Both test fixtures (`output_style_test.rs`, `output_format_test.rs`) updated from Messages API
    to CLR result envelope; contract test `ec14_render_summary_clr_envelope_accepted` added
  - Tests: all 13 `output_style_test` EC pass, all 14 `output_format_test` EC pass, g2cc4 pass

- **`render_summary()` gate changed from optional `session_id` to invariant `type` field** (BUG-310, TSK-236)
  - `render_summary()` gated on `extract_str(json,"session_id")?` (the BUG-309 fix) which returned
    `None` for any CLR envelope missing `session_id`; at least one observed claude binary version
    emits a minimal 7-field envelope without `session_id`, restoring the BUG-309 raw-JSON symptom
  - Fix: gate replaced with `extract_str(json,"type")?` + `if msg_type != "result" { return None; }`;
    `session_id` now extracted with `.unwrap_or_default()` — absent = empty string, not `None`
  - **Structural anti-pattern documented (D15):** gating `render_summary()` on any optional CLR field
    with `?` is forbidden; only `"type":"result"` (invariant field) is a safe gate; see `docs/001_design_decisions.md`
  - Added: invariant doc `docs/invariant/008_render_summary_gate.md`; IT-7 structural guard in
    `tests/output_style_test.rs` asserts the anti-pattern substring is absent from source
  - Unit tests added to `src/cli/summary.rs`: IT-1 (minimal envelope → `Some`), IT-4 (type≠result → `None`),
    IT-5 (no type field → `None`), IT-6 (non-JSON → `None`)
  - Tests: EC-14 (`ec14_render_summary_minimal_envelope_no_session_id`) in `tests/output_style_test.rs`;
    IT-7 (`render_summary_gate_uses_type_not_session_id`) structural guard in same file

- **Retry diagnostic message shows human text, not raw JSON blob** (TSK-235)
  - In summary mode, `first_message()` returned the raw CLR JSON envelope when the subprocess
    exited with a retriable error — users saw `[Account] {"type":"result","session_id":...}` instead
    of the human-readable result text
  - Fix: `first_message()` gains a `use_summary: bool` parameter; when `use_summary` and stdout
    starts with `{`, it calls `super::summary::extract_result_text()` to extract the `"result"` field
    before falling back to line-scan; `use_summary` binding in `run_print_mode()` set from
    `cli.output_style.as_deref().unwrap_or("summary") == "summary"`
  - On error exhaustion, the raw `eprint!("{}", output.stdout)` is replaced with a `render_summary()`
    gate — produces the same key:val `---` header as the success path in summary mode
  - `pub(super) fn extract_result_text(json: &str) -> Option<String>` added to `summary.rs`
    as a thin wrapper over `extract_str(json, "result")`; raw mode (`--output-style raw`) is
    unaffected on both paths
  - Tests: EC-10 (`ec10_retry_message_shows_result_not_json_blob`),
    EC-11 (`ec11_exhaustion_output_rendered_not_raw_json`) in `retry_account_test.rs`

- **`clr ps` active sessions sorted oldest-first** (BUG-301, TSK-210)
  - `build_active_table()` was emitting rows in arbitrary filesystem order from `/proc`
  - Fix: sort by `read_process_metrics().started_at` ascending; `#[cfg(target_os = "linux")]` guard
  - Tests: IT-20, US-09

- **`clr ps` table width no longer overflows terminal** (BUG-300, TSK-211)
  - Single-pass render used terminal width for both caption and body, causing misaligned wrapping
  - Fix: two-pass render — first probe measures `body_width`, second pass uses `terminal_width(Some(body_width))`
    via `data_fmt 0.4` `build_view()` + `Format::format(&view)`
  - Tests: verified via existing ps_command_test suite

- **`guard_unknown_subcommand()` no longer false-matches short prefixes** (BUG-302, TSK-212)
  - 2–3 character inputs like `"is"` matched `"isolated"` via `sub.starts_with(first)`; the reverse
    branch `first.starts_with(sub)` matched morphological extensions like `"asking"` → `"ask"`
  - Fix: `first.len() >= 4` guard added to prefix branch; reverse extension branch removed entirely
  - Tests: `bug_reproducer_302_*` + 3 regression tests in `cli_args_ext_test.rs`; IN-7/IN-8

- **`print_ps_help()` key names aligned with `COLUMN_KEYS`** (BUG-303)
  - Help text used `num`/`command` but `COLUMN_KEYS` defined `idx`/`cmd`; users following help
    text got "unknown column" errors
  - Fix: 3 lines in `help.rs` corrected to `idx`/`cmd`
  - Tests: EC-10 regression in `ps_columns_test.rs`

- **`dispatch_tools()` now rejects unknown arguments** (Plan 021 post-verification)
  - `clr tools --bogus` silently exited 0; should exit 1 with error
  - Fix: unknown-arg guard in `src/cli/tools.rs` (lines 53–62)
  - Tests: IT-9 in `tools_command_test.rs`

- **`--chrome` suppressed in print mode to prevent permanent session hang** (BUG-304, INT mitigation)
  - `claude --print --chrome` sessions never exit: Node.js/libuv registers a ref-counted 1-second
    timerfd (Chrome CDP reconnect) that is never `unref()`'d after `--print` response flush; event
    loop cannot drain; `clr`'s `cmd.output()` deadlocks waiting for subprocess EOF
  - Fix: `builder.rs` computes `use_print` before the `no_chrome` guard; `if cli.no_chrome || use_print`
    suppresses `--chrome` in all print-mode invocations automatically
  - `--chrome` still injected in interactive mode (no message); `--no-chrome` remains the explicit opt-out
  - Root fix (EXT) required in upstream `claude` binary (`process.exit(0)` after flush)
  - Tests: `s35_default_chrome_injected_interactive`, `s35b_print_mode_suppresses_chrome`

- **`clr ps --help`/`-h`/`help` now exits 0 and prints help** (BUG-294, TSK-206)
  - `dispatch_ps()` lacked the `--help`/`-h`/`help` intercept present in all peer dispatch
    functions (`dispatch_kill`, `dispatch_ask`, `dispatch_isolated`, `dispatch_refresh`)
  - Fix: added help intercept arm; added `print_ps_help()` to `src/cli/help.rs`
  - `clr ps --unknown` still exits 1 (genuinely unknown flags unaffected)
  - Tests: IT-14 (`--help`), IT-15 (`-h`), IT-18 (positional `help`), US-8

- **`clr ps` Task column now correctly shows the last human-typed question** (BUG-295/296/297, TSK-207)
  - Three compounding bugs in `try_jsonl_task()` caused the column to always show "interactive":
    - (BUG-295) Path encoding replaced `/` with `-` but not `_`; Claude encodes both
    - (BUG-296) Content marker `"text":"` did not match Claude's actual JSONL field `"content":"`
    - (BUG-297) Line-selection predicate picked Form B tool_result lines instead of Form A
  - Fix: three one-line changes in `src/cli/ps.rs` `try_jsonl_task()`
  - Tests: IT-16 (end-to-end with underscore CWD), IT-17 (Form A preferred over Form B),
    IT-19 (underscore-free CWD regression)

- **Spawn errors now include `[Runner]` class prefix on all paths** (BUG-298, TSK-208)
  - `spawn_error_msg()` emitted unclassed errors; three bare `eprintln!("Error: {e}")` sites
    in `execution.rs` (expect-validation arm, no-timeout print arm, interactive arm)
    and the gate-timeout message in `gate.rs` all lacked the `[Runner]` prefix
  - Fix: `spawn_error_msg()` updated; bare arms changed to `eprintln!("Error: [Runner] {e}")`;
    gate-timeout message updated to `"Error: [Runner] session gate timed out — ..."` per spec
  - Tests: TC-12 in `error_classification_test.rs`

- **`--retry-on-runner`/`--runner-delay` now have runtime effect** (BUG-299, TSK-209)
  - Both params were parsed and documented but the `apply_runner_retry()` call site was never
    built; all Runner-class exits called `std::process::exit(1)` directly, bypassing retry
  - Fix: `execute_print_attempt()` returns `Result<ExecutionOutput, io::Error>` instead of
    calling `exit(1)` on spawn failure; `run_print_mode()` calls `apply_runner_retry()` on
    `Err`; `wait_for_session_slot()` in `gate.rs` accepts `cli: &CliArgs` and calls
    `apply_runner_retry()` on gate timeout
  - Tests: EC-7 (retry fires on absent binary), EC-8 (retry disabled with `--retry-on-runner 0`)

### Changed

- **⚡ flag trigger redesigned from kernel state R to two-sample CPU delta** (TSK-230)
  - Previous trigger: `/proc/{pid}/stat` field 3 == `R` (kernel scheduler state at sample instant);
    detected only 1–2 of 20 active sessions — effectively useless for monitoring
  - New trigger: read `/proc/{pid}/stat` fields 14+15 (utime+stime) twice with 1 s sleep; fire ⚡
    when delta >= 3 ticks (30 ms CPU in 1 s window); detected 16/20 active sessions in validation
  - Threshold of 3 ticks separates active work (6–100 ticks/s) from BUG-304 timer noise (1–2 ticks)
  - Flag renamed "On CPU" → "Active" in legend and help text
  - No-process optimization: pre-pass sleep skipped when `procs.is_empty()`
  - Tests: IT-39 (sleeping → no ⚡), IT-40 (busy-loop → ⚡), US-23 updated

- **Account error class retry default changed from 0 to auto** (BUG-307, BUG-308)
  - `class_default_count()` removed; `resolve_count()` simplified from 4-tier to 3-tier resolution
    (`--retry-override` ?? `--retry-on-<class>` ?? `--retry-default`); Account now inherits Tier 3
    fallback (effective default = 2) like all other error classes

- **Print-mode sessions now have a 1-hour default timeout watchdog** (BUG-305, TSK-227)
  - `run_print_mode()` used `cli.timeout.unwrap_or( 0 )`, leaving unattended sessions unbounded;
    four `clr run --print --chrome` sessions were found alive after 76–79 hours
  - Fix: `DEFAULT_PRINT_TIMEOUT_SECS: u32 = 3600` constant; `unwrap_or( DEFAULT_PRINT_TIMEOUT_SECS )`
    in `run_print_mode()` only; `run_interactive()` retains `unwrap_or( 0 )` (user-attended)
  - `--timeout 0` or `CLR_TIMEOUT=0` explicitly restores unlimited behavior
  - Stdin-file pre-check added before the retry loop — missing `--file` path now fast-fails with
    `"Error: cannot open stdin file '<path>': ..."` instead of entering runner retry
  - Tests: 7 new in `timeout_test.rs` + 1 in `env_var_test.rs`; invariant 007 created

- **Account class (`--retry-on-account`) default retry count changed from `auto` (effective 2) to `0`** (TSK-213)
  - Quota resets are measured in hours; 30-second retry delays are counterproductive for
    `QuotaExhausted` errors; retrying immediately after quota exhaustion wastes wall-clock time
  - Account class is now opt-in only: pass `--retry-on-account N` with a long `--account-delay`
    only for batch workflows that may span a billing-period boundary
  - Implementation: `class_default_count(ErrorClass)` returns `Some(0)` for Account, `None`
    for all others; inserted as new tier between class-specific and fallback in `resolve_count()`
  - `--retry-override` (Tier 1) still overrides this default when set
  - Tests: EC-9 (no retry without explicit `--retry-on-account`; Account class_default=0)

## [1.2.0] - 2026-06-14

### Added

- **`clr kill <pid>` subcommand** — terminate a running Claude Code session by PID (TSK-201)
  - Sends SIGTERM to the target process; validates PID belongs to a running `claude` process via `find_claude_processes()`
  - Exits 0 with `"Sent SIGTERM to Claude Code session <PID>."` on success; exits 1 if PID not found or not a `claude` process
  - Typo guard: `clr kil`, `clr killl` trigger "Did you mean 'kill'?" and exit 1
  - `clr kill --help` / `clr kill -h` exit 0 with usage info
  - Documented as command 07, user story 027 (6 acceptance criteria)

- **`clr ps` gate state files** — `gate.rs` writes JSON state to `$CLR_GATE_DIR/{pid}.json` on each polling cycle (TSK-200)
  - File contains: `cwd`, `since` (Unix timestamp), `attempt` (0-based), `message` (human-readable status)
  - Deleted when the process acquires a session slot or exhausts its retry budget
  - `CLR_GATE_DIR` environment variable overrides the default `/tmp/clr-gate/` gate state directory

- **`clr ps` queued CLR processes table** — second table shows `clr` processes blocked in `wait_for_session_slot()` (TSK-200)
  - Columns: `#`, `PID`, `CWD`, `Waiting`, `Attempt`
  - Present only when ≥1 gate state file exists in `$CLR_GATE_DIR`
  - No active sessions + queued waiters: prints "No active Claude Code sessions." sentinel above the queued table for context
  - `Waiting` column uses same duration format as `Elapsed`: `"45s"` / `"8m 30s"` / `"2h 15m"`

- **`clr ps` titled caption rule lines** — each table is preceded by a caption showing table name and count
  - Active sessions: `─── Active Sessions · N running ──────`
  - Queued waiters: `─── Queued · N waiting ──────`
  - Rendered via `data_fmt::TableCaption`; `data_fmt` dependency updated `^0.3` → `^0.4`

- **`CLAUDE.md` provisioned into isolated subprocess home** — `clr isolated` writes a fresh `CLAUDE.md` to `<temp_home>/.claude/CLAUDE.md` before invoking the subprocess (TSK-022)
  - Ensures the subprocess receives a clean, governed configuration regardless of host `~/.claude/CLAUDE.md` state
  - The temp home is isolated from the user's real `$HOME` via `--home <temp_home>` flag

- **3-tier retry hierarchy with 20 parameters** — class-specific retry counts and delays for all 8 error classes (TSK-205)
  - Tier 1 (`--retry-override`/`--retry-override-delay`): forces retry count/delay for all classes
  - Tier 2: per-class params (`--retry-on-<class>`/`--<class>-delay`) for Transient, Account, Auth, Service, Process, Validation, Runner, Unknown
  - Tier 3 (`--retry-default`/`--retry-default-delay`): fallback for unset classes (default: count=2, delay=30s)
  - Resolution: `resolve_count(override, class_specific, fallback).unwrap_or(2)`
  - Stderr error labels use `[Class]` prefix: `"Error: [Transient] rate limit (exit 2)"`
  - Param doc files 040–057; env vars `CLR_RETRY_ON_ACCOUNT` through `CLR_RETRY_DEFAULT_DELAY`

### Changed

- **`clr ps` table style** — unicode-box → plain-style; `Started` column renamed `Elapsed` with duration format (TSK-199, TSK-200)
  - Plain-style: no outer borders, dash separator under header row, 2-space column gaps
  - `Elapsed` shows time since process start as `"45s"` / `"8m 30s"` / `"2h 15m"` (was Unix timestamp string)
  - PIDs sorted numerically (ascending) in both tables; previously unordered

- **`clr ps` `$PRO` path shortening** — `Absolute Path` (active) and `CWD` (queued) columns replace the `$PRO` prefix with the literal `"$PRO"` string when the `PRO` env var is set (TSK-199)

- **Isolated subprocess model upgraded to Claude Opus 4.6** — `ISOLATED_DEFAULT_MODEL` changed from `claude-sonnet-5` to `claude-opus-4-8`; effort set to `EffortLevel::Max` (TSK-021)
  - `--dangerously-skip-permissions` injected when a message is present; `--no-session-persistence` always injected
  - Rationale: isolated mode runs high-stakes, single-shot tasks requiring maximum capability

- **Refresh subprocess model set to Claude Sonnet 4.6** — new `REFRESH_DEFAULT_MODEL` = `"claude-sonnet-5"`; effort set to `EffortLevel::Low`; `--no-chrome` and `--no-session-persistence` always injected (TSK-021)
  - Rationale: refresh is a lightweight credential-ping task; Sonnet at low effort is sufficient and faster

- **`--max-sessions` default raised 25 → 30** (Plan 011)
  - Reflects typical parallel workloads; users with stricter limits can still pass `--max-sessions <N>` explicitly

- **Retry param renames** — 6 params renamed to align with error class taxonomy (TSK-205)
  - `--retry-on-rate-limit` → `--retry-on-transient`; `--retry-delay` → `--transient-delay`
  - `--retry-on-api-error` → `--retry-on-service`; `--api-error-delay` → `--service-delay`
  - `--retry-on-unknown-error` → `--retry-on-unknown`; `--expect-retries` → `--retry-on-validation`
  - Old names rejected at parse time (exit 1)

- **Retry defaults now uniform via fallback tier** — all 8 error classes default to count=2/delay=30s via `--retry-default`/`--retry-default-delay` (TSK-205)
  - Previously only Transient had retry support (count=1, delay=30); all other classes were immediate-fail

### Fixed

- **`clr run`/`ask` timeout now exits 4** — disambiguates from rate-limit exit 2 (TSK-202)
  - `poll_timeout()` in `execution.rs` calls `std::process::exit(4)` instead of `exit(2)`
  - `clr isolated`/`refresh` timeout still exits 2 (preserves "no credentials refreshed" semantics)
  - Exit code contract tests added: `exit_code_contract_test.rs` (EC-1/EC-2/EC-3)

- **Stale gate files no longer displayed as live waiting processes in `clr ps`** (BUG-293)
  - `build_queued_table()` now probes `/proc/{pid}` before rendering; orphaned files self-heal via `remove_file`
  - `GateFile` RAII struct with `Drop` impl in `gate.rs` ensures cleanup on normal exit and panic unwind
  - Regression test: IT-13 in `ps_command_test.rs`

- **Isolated subprocess timeout semantics corrected** — `--timeout 0` now means "no deadline" (unlimited) for `clr isolated`, consistent with `clr run`/`clr ask` (TSK-022)
  - Previously `timeout=0` was passed to `wait_for_output()` which treated 0 as "expire immediately"
  - Fix: `run_isolated_command` uses `Option<Instant>` for deadline; `None` = no deadline

### Hygiene

- **code_hyg_l1 audit** — test file sizes reduced (all under 500 lines), duplicate helpers consolidated, Fix() doc comments completed
  - `user_story_test.rs` (1911 lines) split into `user_story_creds_isolated_test.rs` + `user_story_output_test.rs`
  - `cli_args_test.rs` (1076 lines) split into `cli_args_ext_test.rs`; `env_var_test.rs` (1027 lines) split into `env_var_ext_test.rs`
  - 7 bare `Fix(BUG-NNN)` source comments in `src/cli/mod.rs` completed with `Root cause:` and `Pitfall:` fields

## [1.1.0] - 2026-06-07

### Fixed

- **`guard_unknown_subcommand` now catches edit-distance-1 typos** (BUG-250)
  - `clr assk`, `clr runn`, etc. now emit "Did you mean '…'?" and exit 1 instead of silently falling through
  - Root cause: guard only used `starts_with` checks; mid-word insertions like "assk" matched neither direction
  - Fix: added `is_close_typo()` helper (first-char guard + Levenshtein ≤ 1); extended guard condition with `|| is_close_typo(first, sub)`
  - First-char constraint prevents false positives for words like "task" (edit distance 1 from "ask" but different initial letter)
  - Reproducer: `t12_ask_edit_distance_typo_caught_by_guard` in `tests/ask_command_test.rs`

- **`clr ask help` now shows ask help instead of hitting session gate** (BUG-249)
  - Previously treated positional "help" as a message and blocked on the `--max-sessions` gate
  - Root cause: only `--help`/`-h` flags were intercepted; positional "help" flowed into `dispatch_run`
  - Fix: positional "help" intercept added to `dispatch_ask()`, mirroring BUG-215 fix for `clr run help`
  - Reproducer: `t11_ask_positional_help_shows_help` in `tests/ask_command_test.rs`

- **`run_print_mode()` no longer discards stdout on non-zero subprocess exit** (BUG-247)
  - Captured stdout was silently dropped when exit code was non-zero; callers saw no diagnostic output
  - Fix: forward captured stdout to stderr before `std::process::exit()` on all failure paths

- **`--keep-claudecode` warning placement corrected** (BUG-248)
  - Warning now fires in all execution modes including `--dry-run` (placed before dry-run branch)
  - Gated on `shows_warnings()` (verbosity ≥ 2) so `--verbosity 0/1` remains silent

- **`ask` default `--max-tokens` corrected to 200000** (matching `run`)
  - Documentation incorrectly stated 8096; `ask` is a pure semantic alias with identical defaults to `run`

- **`run_print_mode()` error label now distinguishes quota exhaustion from rate limit** (BUG-037 follow-up)
  - `ErrorKind::QuotaExhausted` emits "quota exhausted" label; `ErrorKind::RateLimit` emits "rate limit"
  - Previously both were labelled identically, obscuring whether the issue was transient or period-bounded

- **Empty positional arg `""` after `--` separator no longer produces degenerate `"ultrathink "` message** (issue-empty-msg-double-dash)
  - `clr -- ""` now behaves identically to `clr --` (no message, no `--print`, interactive REPL)
  - Root cause: the `--` arm in `parse_args` used `positional.extend()` which copies all tokens verbatim; the empty-token guard in the `_` arm did not apply to this code path
  - Fix: filter empty tokens in the `--` arm via `.filter(|t| !t.is_empty())` before extending positional
  - Reproducer: `t57_empty_positional_after_double_dash_ignored` in `tests/ultrathink_args_test.rs`

- **Empty positional arg `""` no longer produces degenerate `"ultrathink "` message** (issue-empty-msg-ultrathink)
  - `clr ""` now behaves identically to bare `clr` (no message, no `--print`, interactive REPL)
  - Root cause: empty token was pushed to positional list, joined to `message = Some("")`, then the ultrathink prefix produced `"ultrathink "` (trailing space) and triggered print mode
  - Fix: skip empty tokens in the positional-arg collection path of `parse_args`
  - Reproducer: `t54_empty_positional_arg_ignored` in `tests/ultrathink_args_test.rs`

- **`--help`/`-h` now wins over unknown flags regardless of position** (issue-help-loses-to-unknown)
  - `clr --help --unknown` and `clr --unknown --help` both now exit 0 and show USAGE
  - Root cause: `parse_args` returned `Err` immediately on the first unknown flag; `main()` then took the error path before ever consulting `cli.help`
  - Fix: pre-scan for `--help`/`-h` at the top of `parse_args`; if found, return `CliArgs { help: true, .. }` immediately without full parsing
  - Reproducers: `t55_help_wins_over_subsequent_unknown_flag` and `t56_help_wins_over_preceding_unknown_flag` in `tests/ultrathink_args_test.rs`

### Added

- **`clr ps` subcommand** — list all running Claude Code sessions in a unicode-box table
  - Columns: `#`, `PID`, `Started`, `CPU%`, `RAM`, `State`, `Absolute Path`, `Task`
  - Data sourced from `/proc/{pid}/stat`, `/proc/{pid}/status`, `~/.claude/projects/` JSONL logs
  - "No active Claude Code sessions." message when 0 processes found; self-PID excluded from output
  - Typo guard: `clr p` and `clr pss` trigger "Did you mean 'ps'?" and exit 1
  - Linux-only (`#[cfg(target_os = "linux")]`); depends on `data_fmt` for table formatting
  - Documented as command 06, user story 026

- **`--output-file <PATH>` parameter** — write captured output to file (tee: stdout + file simultaneously)
  - Output is both printed to stdout and written to the specified path; file is created/truncated on each run
  - Env var fallback: `CLR_OUTPUT_FILE`
  - Documented as param 029, Group 2 (Runner Control)

- **`--expect <VALS>` parameter** — pipe-separated expected values; output mismatch exits 3
  - Case-insensitive, whitespace-trimmed comparison against captured stdout
  - Env var fallback: `CLR_EXPECT`
  - Documented as param 030, Group 2 (Runner Control)

- **`--expect-strategy <STRAT>` parameter** — mismatch handling: `fail` (default), `retry`, `default:<VAL>`
  - `fail`: exit 3 immediately; `retry`: re-invoke up to `--retry-on-validation` times; `default:<VAL>`: substitute value on mismatch
  - Env var fallback: `CLR_EXPECT_STRATEGY`
  - `--expect-strategy "default:"` (empty VALUE) is valid — substitutes empty string on mismatch
  - Documented as param 031, Group 2 (Runner Control)

- **`--retry-on-validation <N>` parameter** — retry count for Validation (expect-mismatch) errors (0–255; Tier 2, falls back to `--retry-default`)
  - Retries when `--expect-strategy retry` and output mismatches `--expect` pattern
  - Silently ignored when strategy is not `retry`
  - Env var fallback: `CLR_RETRY_ON_VALIDATION`
  - Documented as param 048, Group 2 (Runner Control)
  - Renamed from `--expect-retries` (TSK-205)

- **`--max-sessions <N>` parameter** — max concurrent claude sessions before blocking (0=unlimited, default: 25)
  - Blocks up to 100 attempts (30s each) polling `/proc/*/cmdline` for running `claude` processes
  - Env var fallback: `CLR_MAX_SESSIONS`
  - Documented as param 033, Group 2 (Runner Control)

- **`--retry-on-transient <N>` parameter** — retry count for Transient (rate-limit) errors (0–255; Tier 2 class-specific, falls back to `--retry-default`)
  - When subprocess exits 2 (`ErrorKind::RateLimit`) and retries remain, waits `--transient-delay` seconds and re-invokes
  - Applies to print-mode only; interactive mode not retried
  - Env var fallback: `CLR_RETRY_ON_TRANSIENT`
  - Documented as param 034, Group 2 (Runner Control)
  - Renamed from `--retry-on-rate-limit` (TSK-205)

- **`--transient-delay <SECS>` parameter** — seconds between Transient retries (u32; Tier 2, falls back to `--retry-default-delay`)
  - 0 = immediate retry (no sleep)
  - Env var fallback: `CLR_TRANSIENT_DELAY`
  - Documented as param 035, Group 2 (Runner Control)
  - Renamed from `--retry-delay` (TSK-205)

- **`--timeout <SECS>` parameter for `run`/`ask`** — kill subprocess after N seconds (u32, default: 0 = unlimited)
  - Spawns watchdog via `spawn_piped()` + `try_wait()` polling at 50ms intervals; sends SIGKILL on deadline
  - Applies to both print-mode and interactive mode
  - Semantic contrast with `isolated`/`refresh` where `--timeout 0` means immediate expiry
  - Env var fallback: `CLR_TIMEOUT`
  - Documented as param 036, Group 2 (Runner Control)

- **3-tier retry parameter hierarchy** — 20 retry parameters organized in override/class-specific/fallback tiers (TSK-205)
  - Tier 1 (Override): `--retry-override` and `--retry-override-delay` beat all class-specific settings
  - Tier 2 (Class-specific): per-error-class retry count and delay pairs for all 8 error classes
  - Tier 3 (Fallback): `--retry-default` (default: 2) and `--retry-default-delay` (default: 30s) apply when no class-specific value is set
  - Resolution: `effective_count(class) = override ?? class_specific ?? fallback`

- **Class-specific retry params** — per-error-class count/delay pairs (TSK-203, TSK-205)
  - `--retry-on-account`/`--account-delay` (params 040/041) — Account errors
  - `--retry-on-auth`/`--auth-delay` (params 042/043) — Auth errors
  - `--retry-on-service`/`--service-delay` (params 044/045) — Service (API) errors
  - `--retry-on-process`/`--process-delay` (params 046/047) — Process errors
  - `--validation-delay` (param 049) — delay between Validation retries
  - `--retry-on-runner`/`--runner-delay` (params 050/051) — Runner errors
  - `--retry-on-unknown`/`--unknown-delay` (params 052/053) — Unknown errors
  - All class-specific params use `Option<T>` (absent = defer to fallback tier)
  - Env var fallbacks: `CLR_RETRY_ON_{CLASS}` / `CLR_{CLASS}_DELAY`

- **Override and fallback tier params** — global retry control (TSK-205)
  - `--retry-override <N>` / `--retry-override-delay <SECS>` (params 054/055) — Tier 1; beats all class-specific
  - `--retry-default <N>` / `--retry-default-delay <SECS>` (params 056/057) — Tier 3; default 2/30s
  - Env var fallbacks: `CLR_RETRY_OVERRIDE`, `CLR_RETRY_OVERRIDE_DELAY`, `CLR_RETRY_DEFAULT`, `CLR_RETRY_DEFAULT_DELAY`

- **`[Class]` prefix in console error and retry output** — all retry progress and terminal error messages include error class (TSK-205)
  - Retry: `[Transient] <message> — retrying in Xs (attempt M/N)…`
  - Terminal: `Error: [Transient] <message> (exit N)`
  - Classes: Transient, Account, Auth, Service, Process, Validation, Runner, Unknown

- **`ErrorKind::QuotaExhausted` variant** — distinct from `ErrorKind::RateLimit`
  - Matched by "You've hit your limit" pattern in subprocess stdout/stderr
  - `RateLimit` = transient HTTP 429 (retry in seconds); `QuotaExhausted` = period boundary (wait for reset or switch account)
  - Priority-ordered before `AuthError` and `ApiError` in pattern scan

- **`ask` subcommand documented as pure semantic alias** — no behavioral differences from `run`
  - All flags, defaults, and exit codes are identical; `ask` exists for readability at call sites

- **Default `"ultrathink "` message prefix with `--no-ultrathink` opt-out** (task 090)
  - Every `clr` invocation prepends `"ultrathink "` to the message before forwarding to the `claude` subprocess, activating extended thinking mode for all automation without user intervention
  - `--no-ultrathink` flag disables the automatic prefix for callers managing their own prompt structure
  - Idempotent guard: messages already beginning with `"ultrathink"` are not double-prefixed
  - Single injection site in `build_claude_command()` via `effective_msg` local; all paths share the same transformation
  - Documented in `docs/invariant/001_default_flags.md` as the fourth default injection alongside `-c`, `--dangerously-skip-permissions`, and `--chrome`
  - 7 new tests (T50-T53 + 3 dry-run tests); 9 stale test assertions updated to reflect prefixed output

- **`--system-prompt <TEXT>` and `--append-system-prompt <TEXT>` flags** (tasks 084-085)
  - `--system-prompt` replaces the default Claude system prompt for the invocation
  - `--append-system-prompt` appends text to the active system prompt (compatible with `--system-prompt`)
  - Both flags forwarded to the `claude` subprocess; CLI delegates to `with_system_prompt()` / `with_append_system_prompt()` builder methods in `claude_runner_core`
  - Documented as Type 6 (`SystemPromptText`), Group 3 (`System Prompt`), params 15–16, Workflow 9
  - `docs/cli/parameter_interactions.md` and `docs/cli/testing/` added to bring crate to L4

### Changed

- **`guard_unknown_subcommand` threshold loosened** — now fires for any non-empty first token
  - Previously required `first.len() >= 4`; short typos like `clr p` and `clr pss` were unguarded
  - Safe because known subcommands (run, ask, isolated, refresh, ps) are dispatched before the guard
  - First-char check in `is_close_typo` prevents false positives for common words

- **Gate dedup: private `count_claude_sessions()` removed from `gate.rs`**
  - Replaced with `find_claude_processes().len()` from `claude_core::process` — single canonical source
  - No behavioral change; eliminates redundant `/proc` scanning logic

- **`src/cli/mod.rs` split into focused submodules** (Plan 007 refactor)
  - `cli/help.rs` — all 4 help-printing functions (`print_help`, `print_ask_help`, `print_isolated_help`, `print_refresh_help`)
  - `cli/gate.rs` — `wait_for_session_slot()` concurrency gate (uses `find_claude_processes()` from `claude_core::process`)
  - `cli/mod.rs` reduced from ~600 lines to ~440 lines

- **`--dangerously-skip-permissions` is now default-on** (task 058)
  - Every `clr` invocation silently injects `--dangerously-skip-permissions` to avoid stalling automation pipelines
  - New flag `--no-skip-permissions` disables the automatic bypass for contexts requiring human approval gates
  - `--dangerously-skip-permissions` is no longer a user-facing flag; passing it explicitly produces "unknown option" error
  - Default Flags Principle migrated to `docs/invariant/001_default_flags.md` (spec.md deleted post-migration)

- **Process management moved to `claude_runner_core`** (task 037)
  - `ClaudeCommand` builder and `execute()` moved from `claude_runner` to `claude_runner_core`
  - `claude_runner` binary now delegates process execution to `claude_runner_core`
  - Library surface intentionally minimal: only `COMMANDS_YAML` path and `VerbosityLevel`
  - `stale_ref_guard_test.rs` guards against any regression to pre-migration import paths

- **`architecture_migration_plan.md` removed** (task 037)
  - Post-migration artifact; no longer needed now that the move is complete

### Documentation

- **CLI documentation synced with unilang 5-phase pipeline migration** (task 040)
  - `docs/cli/commands.md`, `params.md`, `types.md`, `dictionary.md`,
    `parameter_groups.md`, `workflows.md` updated to reflect 5-phase architecture
  - `docs/001_design_decisions.md` updated with post-migration rationale
