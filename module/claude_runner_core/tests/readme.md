# tests/

This directory contains all functional tests for the `claude_runner_core` crate, which provides builder pattern API for executing Claude Code commands programmatically with zero process execution logic.

## Responsibility Table

| File | Responsibility |
|------|----------------|
| `builder_edge_cases_test.rs` | Test builder pattern edge cases |
| `builder_methods_test.rs` | Test builder method existence and chainability |
| `default_values_test.rs` | Test default value correctness |
| `environment_variables_test.rs` | Test environment variable setting |
| `migration_validation_test.rs` | Test migration completeness |
| `old_way_impossible_verification.rs` | Test deprecated pattern prevention |
| `responsibility_single_execution_point_test.rs` | Test single execution point principle |
| `types_test.rs` | Test type definitions and conversions |
| `verification_impossibility_test.rs` | Test impossibility layer verification (VER-3) |
| `verification_migration_metrics_test.rs` | Test migration metrics verification (VER-2) |
| `verification_negative_criteria_test.rs` | Test negative criteria verification (VER-6) |
| `verification_rollback_test.rs` | Test rollback impossibility verification (VER-4) |
| `verification_shortcuts_test.rs` | Test shortcuts detection verification (VER-5) |
| `manual_edge_case_check.rs` | Test edge case manual verification |
| `float_edge_cases_test.rs` | Test float parameter edge cases (NaN, infinity, negative) |
| `verbose_and_path_edge_cases_test.rs` | Test verbose flag and path parameter edge cases |
| `describe_test.rs` | Test describe() and describe_env() command inspection methods |
| `fanout_test.rs` | Test bounded fan-out: concurrency ceiling, input ordering, failure isolation |
| `execution_output_test.rs` | Test ExecutionOutput struct fields and Display formatting |
| `skip_permissions_test.rs` | Test skip_permissions flag and --dangerously-skip-permissions arg |
| `session_dir_tests.rs` | Test SessionManager directory creation and Strategy string parsing |
| `process_test.rs` | Process scanner: `/proc` scan, signal sending (TC-061–TC-071; TC-063 reproduces BUG-006) |
| `dry_run_test.rs` | Test dry_run mode and describe_compact() output (TSK-071) |
| `io_params_test.rs` | Test I/O parameter builder methods (TSK-072) |
| `tool_dir_params_test.rs` | Test tool and directory parameter builder methods (TSK-073) |
| `session_params_test.rs` | Test session parameter builder methods (TSK-074) |
| `prompt_permission_params_test.rs` | Test prompt and permission parameter builder methods (TSK-075) |
| `model_budget_params_test.rs` | Test model and budget parameter builder methods (TSK-076) |
| `mcp_extension_params_test.rs` | Test MCP and extension parameter builder methods (TSK-077) |
| `debug_advanced_params_test.rs` | Test debug and advanced parameter builder methods (TSK-078) |
| `terminal_ide_params_test.rs` | Test terminal and IDE parameter builder methods (TSK-079) |
| `pattern_e_empty_and_edge_cases_test.rs` | Test Pattern E empty-iterator bug fix and float edge cases |
| `isolated_test.rs` | Test IsolatedRunResult fields and RunnerError Display (T01–T08) |
| `isolated_model_resolution_test.rs` | Test `resolve_isolated_default_model()` tiered config.toml resolution + prefs.json regression guard (tasks 407/410, T4–T14, BUG-007) |
| `config_path_test.rs` | Test `user_config_path()` decision table over `CLR_CONFIG_DIR` × `HOME` (T01–T12, BUG-007/BUG-560) |
| `yaml_path_test.rs` | Test `user_yaml_path()`/`project_yaml_path()` resolution, incl. the `.git`/`HOME` walk-up boundary |
| `profile_test.rs` | Test tiered profile + `default_profile` read/write, scope targeting, missing-tier error |
| `classify_error_test.rs` | Test classify_error() and ErrorKind variants (T01–T12, BUG-037) |
| `bug_005_test.rs` | BUG-005 reproducer: timeout-with-credentials branch preserves partial stdout |
| `bug_243_test.rs` | BUG-243 reproducer: timeout with partial stdout preserved |
| `stdin_file_test.rs` | Test stdin content materialization to temp file (`with_stdin_content`) |
| `ps_table_test.rs` | Test `render_ps_table()` text/JSON formatting (T01–T07) |
| `control_stderr_drain_test.rs` | Regression: stderr-flooding subprocess must not deadlock control session |
| `spawn_pty_test.rs` | Test `spawn_pty()` terminal streams, environment, arguments, errors (BUG-674) |
| `fake_claude_bin/` | Shared fake-`claude`-script helper for subprocess tests (not a test binary) |
| `control_session_common/` | Shared real-`claude`-spawn helper for control-session tests (not a test binary) |
| `control_session_lifecycle_test.rs` | Test P0-1 fixture integrity + interrupt/timeout/crash/stopTask/backgroundTasks (task 415; manual track — excluded from default sweep, TSK-419) |
| `control_session_settings_test.rs` | Test live session-config control methods: permission mode, model, thinking tokens, flags, stream input (task 415; manual track — excluded from default sweep, TSK-419) |
| `control_session_cached_accessors_test.rs` | Test the 5 cached-accessor control methods (task 415; manual track — excluded from default sweep, TSK-419) |
| `control_session_mcp_test.rs` | Test MCP-server control methods: status, reconnect, toggle, set servers, permission override (task 415; manual track — excluded from default sweep, TSK-419) |
| `control_session_file_task_test.rs` | Test file/session-state control methods: rewind, context usage, read file, reload, seed read state (task 415; manual track — excluded from default sweep, TSK-419) |
| `docs/` | Test surface spec files (feature behavioral requirement cases) |
| `fixtures/sdk_control_capture/` | Real captured Agent SDK wire evidence for the 25 `Query` control methods (task 415 Phase 0) |

## Organization (47 test files)

Tests organized by functional domain and architectural principles (see Responsibility Table above).

### Scope

This test suite covers the claude_runner_core crate's builder pattern API for Claude Code command construction and comprehensive verification framework (47 test files):

**In Scope:**
- Builder pattern API (4 test files):
  - Edge cases: token limits (0, 1, 128K, u32::MAX), method overrides (last wins), argument accumulation
  - Methods: 69 with_*() methods, chainability, order independence
  - Defaults: tier 1 (bash_timeout=3.6M, auto_continue=true, telemetry=false, max_output_tokens=128K, chrome=--chrome), tier 2/3 (None)
  - Environment variables: each parameter sets correct env var, tier 1 defaults set vars
- Type definitions (1 test file):
  - ActionMode enum (Ask/Allow/Deny) with string conversions
  - LogLevel enum (Error/Warn/Info/Debug/Trace) with ordering and conversions
- Migration validation (2 test files):
  - Factory pattern completely removed, builder pattern universally adopted
  - Old patterns impossible (from_message/create/generate dont exist)
  - Single execution point enforcement
- Verification framework - 6-layer pyramid (5 test files, 231 validations total):
  - Layer 1 - Migration metrics (42 checks): 0%→100% shift in 8 metrics
  - Layer 2 - Rollback detection (27 checks): migration irreversible
  - Layer 3 - Impossibility (34 checks): old API wont compile
  - Layer 4 - Shortcuts detection (48 checks): no mocks/fakes/disabled tests
  - Layer 5 - Negative criteria (15 checks): forbidden patterns = 0
  - Layer 6 - Positive tests (65 tests): new pattern works
- Process scanning and signal delivery (1 test file):
  - `/proc` enumeration: excludes self PID, finds live `claude`-named processes, skips a live process whose argv[0] is not `claude` (TC-062–TC-064, TC-071)
  - `/proc` enumeration, no-panic checks only: TC-061; TC-065 with a deleted-CWD `sleep` running; TC-066 and TC-070, whose unreadable cmdline and missing `/proc` aren't set up
  - Signal sending: `send_sigterm` with a valid and a non-existent PID, `send_sigkill` with a valid PID (TC-067–TC-069)
- Bug reproducers with 5-section documentation:
  - issue-token-limit-default: Migration from factory pattern didnt preserve 200K default (later corrected to 128K, BUG-429)
  - Root Cause, Why Not Caught Initially, Fix Applied, Prevention, Pitfall documented
- Test organization: Test Matrix cataloging, Lessons Learned documentation, Cross-references in Out of Scope
- Bidirectional control protocol (5 test files, 28 Test Matrix rows, task 415 — **manual track**: excluded from the default `verb/test`/`verb/test_only` sweep via `claude_runner/.config/nextest.toml` `default-filter`, since the runbox image intentionally ships no `claude` binary; still compiled in every run; opt-in command in `tests/manual/readme.md` (TSK-419, fixes BUG-002)):
  - Real `claude` subprocess spawned via `spawn_control_session()` for every test — no mocking
  - Lifecycle/fault handling: `interrupt`, request timeout, subprocess crash, `stopTask`, `backgroundTasks`
  - Live session config: `setPermissionMode`, `setModel`, `setMaxThinkingTokens`, `applyFlagSettings`, `streamInput`
  - Cached accessors: `initializationResult`, `reinitialize`, `supportedCommands`/`Models`/`Agents`, `accountInfo`
  - MCP control: `mcpServerStatus`, `reconnectMcpServer`, `toggleMcpServer`, `setMcpServers`, `setMcpPermissionModeOverride`
  - File/session state: `rewindFiles`, `getContextUsage`, `readFile`, `reloadPlugins`, `reloadSkills`, `seedReadState`

**Out of Scope:**
- Session lifecycle management (→ claude_profile crate)
- Context injection from consumer_runner (→ dream_agent crate)
- Actual process execution of `execute()`/`spawn_piped()`/`spawn_tty()` non-interactive/interactive runs (→ dream_agent crate) — **exception:** `spawn_control_session()`'s bidirectional control protocol IS tested here via real `claude` subprocesses (task 415; see `control_session_*_test.rs` and `fixtures/sdk_control_capture/`), since the wire protocol itself is this crate's own responsibility
- Interactive terminal UI (→ terminal-based tools)
- Configuration hierarchy (→ config_hierarchy crate)

**Test Quality**: Uses process::Command inspection via test-only `build_command_for_test()` method. All tests validate builder output without executing Claude binary. Token limit tests validate environment variables. Override tests validate last-wins semantics. Accumulation tests validate args collection. Bug reproducer tests include complete 5-section documentation following test_organization.rulebook.md standards.

## Navigation

Test files follow domain-based naming that reflects the functionality being tested. Bug reproducer tests use `_bug_` suffix with issue ID. Edge case tests use descriptive suffixes (`_edge_case`, `_minimum`, `_boundary`, `_stress`).
