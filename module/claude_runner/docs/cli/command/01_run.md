# CLI Command: run

### Description

Execute Claude Code as a subprocess with configurable flags — the default command invoked whenever no explicit subcommand is given. Use `clr` for interactive REPL sessions or `clr "message"` for single-turn print-mode execution with automatic session continuation.

-- **Parameters:** `[MESSAGE]`, `--print`, `--model`, `--verbose`, `--no-skip-permissions`, `--interactive`, `--new-session`, `--dir`, `--topic`, `--topic-mode`, `--max-tokens`, `--session-dir`, `--dry-run`, `--quiet`, `--trace`, `--no-ultrathink`, `--system-prompt`, `--append-system-prompt`, `--effort`, `--no-effort-max`, `--no-chrome`, `--no-persist`, `--json-schema`, `--mcp-config`, `--file`, `--strip-fences`, `--keep-claudecode`, `--keep-clone`, `--output-file`, `--expect`, `--expect-strategy`, `--max-sessions`, and retry/input/output flags
-- **Exit Codes:** 0 (success) | 1 (error) | 2 (rate-limit/transient) | 3 (expect mismatch) | 4 (timeout) | N (subprocess passthrough) | 128+signal (signal)
-- **Modes:** interactive, print, dry-run, trace

### Syntax

```sh
clr [OPTIONS] [MESSAGE]
clr run [OPTIONS] [MESSAGE]
```

The `run` token is optional — both forms are equivalent. When `run` appears as the first positional token it is stripped before delegation to the default run mode.

### Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| [`[MESSAGE]`](../param/001_message.md) | [`MessageText`](../type/01_message_text.md) | — | Prompt text for Claude |
| [`-p`/`--print`](../param/002_print.md) | bool | auto | Print mode (default when message given, stdin is not a terminal, or `--file`/piped stdin content is present; explicit alias) |
| [`--model`](../param/003_model.md) | [`ModelName`](../type/04_model_name.md) | `claude-sonnet-5` | Model to use; config-file `model` overrides the built-in default, and both are withheld on a non-anthropic seat ([Provider Gate](../config_param.md#provider-gate)) |
| [`--verbose`](../param/004_verbose.md) | bool | false | Enable Claude verbose output |
| [`--no-skip-permissions`](../param/005_no_skip_permissions.md) | bool | false | Disable automatic permission bypass |
| [`--interactive`](../param/006_interactive.md) | bool | false | Forces TTY passthrough, overriding all auto-print triggers |
| [`--new-session`](../param/007_new_session.md) | bool | false | Start fresh session (disables default continuation) |
| [`--dir`](../param/008_dir.md) | [`DirectoryPath`](../type/02_directory_path.md) | cwd | Working directory (alias: `--to`) |
| [`--topic`](../param/028_topic.md) | string | `.` | Named isolated conversation — new topics fork the base session in place; existing `-NAME` dirs / `--from` / `--global` use the legacy topic directory; `.` = identity |
| [`--topic-mode`](../param/088_topic_mode.md) | enum | auto | Force `--topic`'s mechanism: `fork` or `dir` |
| [`--global`](../param/087_global.md) | bool | false | Resolve `--topic`'s base to the global topic home instead of cwd (alias: `-g`) |
| [`--max-tokens`](../param/009_max_tokens.md) | [`TokenLimit`](../type/03_token_limit.md) | 128000 | Max output tokens |
| [`--session-dir`](../param/010_session_dir.md) | [`DirectoryPath`](../type/02_directory_path.md) | — | Session storage directory (deprecated, inert — BUG-493) |
| [`--dry-run`](../param/011_dry_run.md) | bool | false | Print command without executing |
| [`--quiet`](../param/074_quiet.md) | bool | false | Suppress non-fatal runner diagnostics |
| [`--trace`](../param/013_trace.md) | bool | false | Print env+command to stderr then execute (like `set -x`) |
| [`--no-ultrathink`](../param/014_no_ultrathink.md) | bool | false | Disable default ultrathink message suffix |
| [`--system-prompt`](../param/015_system_prompt.md) | [`SystemPromptText`](../type/06_system_prompt_text.md) | — | Set system prompt (replaces the default) |
| [`--append-system-prompt`](../param/016_append_system_prompt.md) | [`SystemPromptText`](../type/06_system_prompt_text.md) | — | Append text to the default system prompt |
| [`--effort`](../param/017_effort.md) | [`EffortLevel`](../type/07_effort_level.md) | max | Override reasoning effort level (default: max) |
| [`--no-effort-max`](../param/018_no_effort_max.md) | bool | false | Suppress default `--effort max` injection |
| [`--no-chrome`](../param/021_no_chrome.md) | bool | false | Suppress default `--chrome` injection |
| [`--no-persist`](../param/022_no_persist.md) | bool | false | Disable session persistence (`--no-session-persistence`) |
| [`--json-schema`](../param/023_json_schema.md) | [`JsonSchemaText`](../type/10_json_schema_text.md) | — | JSON schema for structured output |
| [`--mcp-config`](../param/024_mcp_config.md) | [`McpConfigPath`](../type/11_mcp_config_path.md) | — | MCP server config file (repeatable, 0+) |
| [`--file`](../param/025_file.md) | [`FilePath`](../type/12_file_path.md) | — | File content piped as subprocess stdin |
| [`--strip-fences`](../param/026_strip_fences.md) | bool | false | Strip outermost markdown code fences from stdout |
| [`--keep-claudecode`](../param/027_keep_claudecode.md) | bool | false | Preserve `CLAUDECODE` env var in subprocess (default: removed) |
| [`--output-file`](../param/029_output_file.md) | string | — | Write captured stdout to file in addition to printing (tee behavior) |
| [`--expect`](../param/030_expect.md) | string | — | Pipe-separated enum values; stdout must match one after trim+lowercase |
| [`--expect-strategy`](../param/031_expect_strategy.md) | enum | `fail` | Mismatch handling: exit 3 (`fail`), retry (`retry`), or fallback (`default:<V>`) |
| [`--max-sessions`](../param/033_max_sessions.md) | u32 | `8` | Max concurrent non-interactive claude sessions before blocking (0 = unlimited; interactive exempt) |
| [`--retry-on-transient`](../param/034_retry_on_transient.md) | u8 | auto | Transient class retry count (Tier 2; effective default = 2 via fallback) |
| [`--transient-delay`](../param/035_transient_delay.md) | u32 | auto | Transient class delay (Tier 2; effective default = 30 via fallback) |
| [`--timeout`](../param/036_timeout.md) | u32 | `0` = unlimited (TSK-503) | Seconds before watchdog kills subprocess; armed only when expressed (absent → `DEFAULT_PRINT_TIMEOUT_SECS = 0`) |
| [`--retry-on-account`](../param/040_retry_on_account.md) | u8 | auto | Account class retry count (Tier 2; effective default = 2 via fallback) |
| [`--account-delay`](../param/041_account_delay.md) | u32 | auto | Account class delay (Tier 2) |
| [`--retry-on-auth`](../param/042_retry_on_auth.md) | u8 | auto | Auth class retry count (Tier 2) |
| [`--auth-delay`](../param/043_auth_delay.md) | u32 | auto | Auth class delay (Tier 2) |
| [`--retry-on-service`](../param/044_retry_on_service.md) | u8 | auto | Service class retry count (Tier 2) |
| [`--service-delay`](../param/045_service_delay.md) | u32 | auto | Service class delay (Tier 2) |
| [`--retry-on-process`](../param/046_retry_on_process.md) | u8 | auto | Process class retry count (Tier 2) |
| [`--process-delay`](../param/047_process_delay.md) | u32 | auto | Process class delay (Tier 2) |
| [`--retry-on-validation`](../param/048_retry_on_validation.md) | u8 | auto | Validation class retry count (Tier 2; only with `--expect-strategy retry`) |
| [`--validation-delay`](../param/049_validation_delay.md) | u32 | auto | Validation class delay (Tier 2) |
| [`--retry-on-runner`](../param/050_retry_on_runner.md) | u8 | auto | Runner class retry count (Tier 2) |
| [`--runner-delay`](../param/051_runner_delay.md) | u32 | auto | Runner class delay (Tier 2) |
| [`--retry-on-unknown`](../param/052_retry_on_unknown.md) | u8 | auto | Unknown class retry count (Tier 2) |
| [`--unknown-delay`](../param/053_unknown_delay.md) | u32 | auto | Unknown class delay (Tier 2) |
| [`--retry-override`](../param/054_retry_override.md) | u8 | auto | Tier 1: forces retry count for all error classes |
| [`--retry-override-delay`](../param/055_retry_override_delay.md) | u32 | auto | Tier 1: forces delay for all error classes |
| [`--retry-default`](../param/056_retry_default.md) | u8 | `2` | Tier 3: fallback retry count for all unset classes |
| [`--retry-default-delay`](../param/057_retry_default_delay.md) | u32 | `30` | Tier 3: fallback delay for all unset classes |
| [`--output-style`](../param/070_output_style.md) | enum | `summary` | Output rendering style: `summary` (key:val header via `render_summary()`) or `raw` (bypass rendering) |
| [`--summary-fields`](../param/071_summary_fields.md) | string | `full` | Summary field selection: `minimal`/`standard`/`full`/custom whitelist |
| [`--journal`](../param/072_journal.md) | enum | `full` | Journal level: `full` (stdout+stderr ≤1MB each), `meta` (metadata only), `off` (disabled) |
| [`--journal-dir`](../param/073_journal_dir.md) | path | `~/.clr/journal/` | Directory for journal JSONL files; overrides `CLR_JOURNAL_DIR` |
| [`--output-format`](../param/061_output_format.md) | enum | — | Output format (`text`/`json`/`stream-json`) |
| [`--input-format`](../param/081_input_format.md) | enum | — | Input format (`text`/`stream-json`) |
| [`--max-turns`](../param/062_max_turns.md) | u32 | — | Max agentic turns before stopping; unset = unlimited |
| [`--allowed-tools`](../param/063_allowed_tools.md) | string | — | Restrict Claude to specified tools only |
| [`--disallowed-tools`](../param/064_disallowed_tools.md) | string | — | Prevent Claude from using specified tools |
| [`--max-budget-usd`](../param/065_max_budget_usd.md) | f64 | — | Max dollar budget for session |
| [`--add-dir`](../param/066_add_dir.md) | path | — | Additional directory for Claude Code to access |
| [`--fallback-model`](../param/067_fallback_model.md) | string | — | Fallback model when primary unavailable |
| [`--args-file`](../param/075_args_file.md) | [`FilePath`](../type/12_file_path.md) | — | Load clr params from JSON config file; stdin JSON auto-detected when no TTY |
| [`--from`](../param/076_from.md) | [`DirectoryPath`](../type/02_directory_path.md) | cwd | Source directory for session cross-loading (`-c` transplant); see [User Story 028](../user_story/028_session_transplant.md) |
| [`--keep-clone`](../param/089_keep_clone.md) | bool | false | Preserve an existing destination session copy on a `--from` transplant instead of the default re-clone |
| [`--setting-sources`](../param/095_setting_sources.md) | string | — | Restrict which settings sources claude loads (e.g. `user` to skip cwd `.claude/` hooks/skills/`.mcp.json`); BUG-594 |
| [`--no-project-config`](../param/096_no_project_config.md) | bool | false | Skip the cwd's `.clr.toml` project config for this run; user config tier unaffected; BUG-595 |

**Algorithm (7 steps):**
1. Parse flags; apply JSON config (from `--args-file`/`CLR_ARGS_FILE`/stdin) for unset parameters; apply CLR_* env var fallbacks for still-unset parameters; apply config-file defaults (project `.clr.toml` overriding the user `config.toml`: `$CLR_CONFIG_DIR/config.toml`, else `~/.clr/config.toml`) for still-unset parameters — this is the final configurable tier for every parameter including `--model`, below which only built-in defaults remain (`--model` → `DEFAULT_MODEL` = `claude-sonnet-5`, withheld together with the config-file model keys on a non-anthropic seat — [Provider Gate](../config_param.md#provider-gate)).
2. If invocation is non-interactive (print mode) and `--max-sessions > 0`, count active non-interactive `claude` processes; block in 30-second polling loop until slot available or 1000-attempt limit reached (exit 1 on limit). Interactive invocations skip this step entirely.
3. If `--dry-run`, render command preview via `describe()` / `describe_env()`; emit to stdout; exit 0.
4. Resolve execution directory (`--dir` + `--topic`): a fork-mode topic stays in the base directory (its session id is computed instead — see [`--topic`](../param/028_topic.md) § Mode selection); a dir-mode topic creates and enters the `/-NAME` topic directory when `--topic` is set and not `"."`.
5. Assemble subprocess command with injected defaults (`--dangerously-skip-permissions`, `--effort max`, `ultrathink` suffix, `-c` continuation unless `--new-session`; for a fork-mode topic, `--resume`/`--fork-session`/`--session-id` arguments replace the `-c` continuation).
6. Execute subprocess (`execute()` for print mode with `--timeout` watchdog, `execute_interactive()` for REPL) — except when `--output-format stream-json` is set, which takes a dedicated live-streaming path (see Notes) instead of steps 6–7 below.
7. Post-process output: strip fences if `--strip-fences`; validate against `--expect` if set; tee to `--output-file` if set; propagate subprocess exit code.

### Execution Modes

All modes apply `-c` automatically (continuing the previous session).
Use `--new-session` to start fresh.

| Invocation | Mode | Path |
|------------|------|------|
| `clr` | Interactive REPL | `execute_interactive()` + `-c` |
| `clr run` | Interactive REPL (explicit) | strip `run`, `execute_interactive()` + `-c` |
| `clr "Fix bug"` | **Print (default)** | `execute()` + `--print` + `-c` |
| `clr run "Fix bug"` | Print (explicit alias) | strip `run`, `execute()` + `--print` + `-c` |
| `clr -p "Fix bug"` | Print (flag explicit) | `execute()` + `--print` + `-c` |
| `clr --interactive "Fix bug"` | Interactive | `execute_interactive()` + `-c` |
| `clr --dry-run "Fix bug"` | Preview only | `describe()` / `describe_env()` (shows `-c`) |
| `clr --trace "Fix bug"` | Trace (print then execute) | `describe_env()` + `describe()` to stderr, then `execute()` |
| `clr --new-session "Fix bug"` | Fresh session, print | `execute()` + `--print` (no `-c`) |

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Error (parse failure, print mode requested with no message/`--file`/stdin content, execution error, binary not found) |
| 2 | Rate-limit passthrough from claude (subprocess exited 2); or runner-generated: Transient retries exhausted |
| 3 | Expect mismatch — output did not match `--expect` values after all retries |
| 4 | CLR-layer watchdog timeout: subprocess exceeded `--timeout`; stderr contains "Error: timeout after Ns" |
| N | Passthrough from claude subprocess (print mode propagates the subprocess exit code exactly) |
| 128+signal | Subprocess killed by signal; follows POSIX convention (e.g., SIGTERM → 143, SIGKILL → 137) |

### Examples

```sh
# Interactive REPL (no message)
clr

# Print mode — default when message given
clr "Explain this function" --model sonnet

# Explicit run subcommand — identical to implicit form
clr run "Explain this function" --model sonnet

# Explicit print mode (same as above)
clr -p "Explain this function" --model sonnet

# Interactive with message — opt in
clr --interactive "Fix bug" --dir /path/to/project

# Start a fresh session
clr --new-session "Analyse this new codebase"

# Dry-run preview with token limit (output shows -c)
clr --dry-run "Run tests" --max-tokens 50000
```

### Notes

`--dry-run` takes precedence over execution regardless of other flags. If present, no subprocess is launched.

`--output-format stream-json` streams NDJSON events to stdout live, as they arrive from the subprocess — each line is printed and flushed immediately rather than buffered until exit. This bypasses the retry hierarchy, `--expect` validation, and `--output-style`/summary rendering entirely: none of that post-processing applies to a raw event stream, since it assumes one accumulated response. `--input-format stream-json` is independent — it only changes how `clr` labels the outbound stdin stream to `claude` and does not by itself enable streaming output.

### Related Commands

| # | Command | Relationship |
|---|---------|--------------|
| 1 | [`ask`](05_ask.md) | Pure semantic alias for `run` with identical behavior |
| 2 | [`isolated`](03_isolated.md) | Credential-isolated variant; does not share session state |
| 3 | [`refresh`](04_refresh.md) | Credential refresh only; no task execution |
| 4 | [`topic`](11_topic.md) | Alias for `run` with an auto-naming `--topic` default |

### Referenced Parameter Groups

| # | Group | Membership | Excluded Params |
|---|-------|------------|-----------------|
| 1 | [Claude-Native Flags](../param_group/01_claude_native_flags.md) | Full | — |
| 2 | [Runner Control](../param_group/02_runner_control.md) | Full | — |
| 3 | [System Prompt](../param_group/03_system_prompt.md) | Full | — |

### Referenced Command Group

| # | Group | Role |
|---|-------|------|
| 1 | [run / ask / topic](../command_group/01_run_ask.md) | Canonical — `ask` and `topic` delegate to this command's handler |

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 1 | [001_interactive_repl.md](../user_story/001_interactive_repl.md) | Developer |
| 2 | [002_print_mode_capture.md](../user_story/002_print_mode_capture.md) | Developer |
| 3 | [003_interactive_with_message.md](../user_story/003_interactive_with_message.md) | Developer |
| 4 | [004_dry_run_preview.md](../user_story/004_dry_run_preview.md) | Developer |
| 5 | [005_project_specific_execution.md](../user_story/005_project_specific_execution.md) | Developer |
| 6 | [006_verbose_debugging.md](../user_story/006_verbose_debugging.md) | Developer |
| 7 | [007_fresh_session.md](../user_story/007_fresh_session.md) | Developer |
| 8 | [008_trace_execution.md](../user_story/008_trace_execution.md) | Developer |
| 9 | [009_custom_system_prompt.md](../user_story/009_custom_system_prompt.md) | Developer |
| 11 | [011_file_input.md](../user_story/011_file_input.md) | Developer |
| 12 | [012_code_block_extraction.md](../user_story/012_code_block_extraction.md) | Developer |
| 13 | [013_structured_json_pipeline.md](../user_story/013_structured_json_pipeline.md) | Developer |
| 17 | [017_model_selection.md](../user_story/017_model_selection.md) | Developer |
| 18 | [018_env_var_configuration.md](../user_story/018_env_var_configuration.md) | Developer |
| 19 | [019_mcp_config_injection.md](../user_story/019_mcp_config_injection.md) | Developer |
| 20 | [020_suppress_effort_max.md](../user_story/020_suppress_effort_max.md) | Developer |
| 21 | [021_keep_claudecode_context.md](../user_story/021_keep_claudecode_context.md) | Developer |
| 22 | [022_session_isolation_topic.md](../user_story/022_session_isolation_topic.md) | Developer |
| 23 | [023_output_file_capture.md](../user_story/023_output_file_capture.md) | Developer |
| 24 | [024_enum_output_validation.md](../user_story/024_enum_output_validation.md) | Developer |
| 25 | [025_concurrency_gate.md](../user_story/025_concurrency_gate.md) | Developer |
| 28 | [028_session_transplant.md](../user_story/028_session_transplant.md) | Developer |

---

**Category:** Task execution
**Complexity:** 25
**API Requirement:** Write
**Idempotent:** No
**Risk Level:** Low
