# Parameters

### Responsibility Table

| File | Responsibility |
|------|----------------|
| 001_message.md | `[MESSAGE]` positional parameter spec |
| 002_print.md | `--print` / `-p` flag spec |
| 003_model.md | `--model` parameter spec |
| 004_verbose.md | `--verbose` flag spec |
| 005_no_skip_permissions.md | `--no-skip-permissions` flag spec |
| 006_interactive.md | `--interactive` flag spec |
| 007_new_session.md | `--new-session` flag spec |
| 008_dir.md | `--dir` / `--to` parameter spec |
| 009_max_tokens.md | `--max-tokens` parameter spec |
| 010_session_dir.md | `--session-dir` parameter spec (DEPRECATED, inert → BUG-493) |
| 011_dry_run.md | `--dry-run` flag spec |
| 012_verbosity.md | `--verbosity` parameter spec (DEPRECATED → see 074_quiet.md) |
| 013_trace.md | `--trace` flag spec |
| 014_no_ultrathink.md | `--no-ultrathink` flag spec |
| 015_system_prompt.md | `--system-prompt` parameter spec |
| 016_append_system_prompt.md | `--append-system-prompt` parameter spec |
| 017_effort.md | `--effort` parameter spec |
| 018_no_effort_max.md | `--no-effort-max` flag spec |
| 019_creds.md | `--creds` parameter spec |
| 020_timeout.md | `--timeout` parameter spec |
| 021_no_chrome.md | `--no-chrome` flag spec |
| 022_no_persist.md | `--no-persist` flag spec |
| 023_json_schema.md | `--json-schema` parameter spec |
| 024_mcp_config.md | `--mcp-config` parameter spec |
| 025_file.md | `--file` parameter spec |
| 026_strip_fences.md | `--strip-fences` flag spec |
| 027_keep_claudecode.md | `--keep-claudecode` flag spec |
| 028_topic.md | `--topic` parameter spec |
| 029_output_file.md | `--output-file` parameter spec |
| 030_expect.md | `--expect` parameter spec |
| 031_expect_strategy.md | `--expect-strategy` parameter spec |
| 033_max_sessions.md | `--max-sessions` parameter spec |
| 034_retry_on_transient.md | `--retry-on-transient` parameter spec (renamed from --retry-on-rate-limit) |
| 035_transient_delay.md | `--transient-delay` parameter spec (renamed from --retry-delay) |
| 036_timeout.md | `--timeout` parameter spec (run/ask) |
| 040_retry_on_account.md | `--retry-on-account` parameter spec |
| 041_account_delay.md | `--account-delay` parameter spec |
| 042_retry_on_auth.md | `--retry-on-auth` parameter spec |
| 043_auth_delay.md | `--auth-delay` parameter spec |
| 044_retry_on_service.md | `--retry-on-service` parameter spec (renamed from --retry-on-api-error) |
| 045_service_delay.md | `--service-delay` parameter spec (renamed from --api-error-delay) |
| 046_retry_on_process.md | `--retry-on-process` parameter spec |
| 047_process_delay.md | `--process-delay` parameter spec |
| 048_retry_on_validation.md | `--retry-on-validation` parameter spec (renamed from --expect-retries) |
| 049_validation_delay.md | `--validation-delay` parameter spec |
| 050_retry_on_runner.md | `--retry-on-runner` parameter spec |
| 051_runner_delay.md | `--runner-delay` parameter spec |
| 052_retry_on_unknown.md | `--retry-on-unknown` parameter spec (renamed from --retry-on-unknown-error) |
| 053_unknown_delay.md | `--unknown-delay` parameter spec |
| 054_retry_override.md | `--retry-override` parameter spec (Tier 1) |
| 055_retry_override_delay.md | `--retry-override-delay` parameter spec (Tier 1) |
| 056_retry_default.md | `--retry-default` parameter spec (Tier 3, default=2) |
| 057_retry_default_delay.md | `--retry-default-delay` parameter spec (Tier 3, default=30) |
| 058_mode.md | `--mode` parameter spec (ps session filter) |
| 059_columns.md | `--columns` parameter spec (ps column selector) |
| 060_wide.md | `--wide` flag spec (ps wide output) |
| 068_pid.md | `--pid` parameter spec (ps PID filter) |
| 069_inspect.md | `--inspect` flag spec (ps key:value output) |
| 070_output_style.md | `--output-style` parameter spec (runner-level rendering control) |
| 071_summary_fields.md | `--summary-fields` parameter spec (summary field selection) |
| 061_output_format.md | `--output-format` parameter spec |
| 062_max_turns.md | `--max-turns` parameter spec |
| 063_allowed_tools.md | `--allowed-tools` parameter spec |
| 064_disallowed_tools.md | `--disallowed-tools` parameter spec |
| 065_max_budget_usd.md | `--max-budget-usd` parameter spec |
| 066_add_dir.md | `--add-dir` parameter spec |
| 067_fallback_model.md | `--fallback-model` parameter spec |
| 072_journal.md | `--journal` parameter spec |
| 073_journal_dir.md | `--journal-dir` parameter spec |
| 074_quiet.md | `--quiet` flag spec (suppress non-fatal runner diagnostics) |
| 075_args_file.md | `--args-file` parameter spec |
| 076_from.md | `--from` parameter spec (session cross-loading source dir) |
| 077_no_compact_window.md | `--no-compact-window` flag spec (suppress `CLAUDE_CODE_AUTO_COMPACT_WINDOW` injection) |
| 078_name.md | `--name` parameter spec (tools name filter) |
| 079_category.md | `--category` parameter spec (tools category filter) |
| 080_value.md | `--value` parameter spec (tools single-column bare output) |
| 081_input_format.md | `--input-format` parameter spec (Claude-Native, text/stream-json) |
| 082_gate_poll_secs.md | `--gate-poll-secs` parameter spec (concurrency gate poll interval) |
| 083_gate_max_attempts.md | `--gate-max-attempts` parameter spec (concurrency gate attempt limit) |
| 084_gate_stale_secs.md | `--gate-stale-secs` parameter spec (concurrency gate staleness reclaim threshold) |
| 085_gate_remaining_timeout_secs.md | `CLR_REMAINING_TIMEOUT_SECS` env-var spec (gate remaining timeout budget clamp) |
| 086_no_stdin.md | `--no-stdin` flag spec (disable all stdin reading — JSON config detection and forwarding) |
| 087_global.md | `--global` flag spec (resolve `--topic`'s base to the global topic home) |
| 088_topic_mode.md | `--topic-mode` parameter spec (force fork or dir topic mechanism) |
| 089_keep_clone.md | `--keep-clone` flag spec (preserve existing destination copy on `--from` re-clone) |
| 090_pick.md | `--pick` parameter spec (`delegate`'s selection policy) |
| 091_seed.md | `--seed` parameter spec (`delegate`'s reproducible draw) |
| 092_concurrency.md | `--concurrency` / `-j` parameter spec (the fan-out commands' bound) |
| 093_count.md | `--count` parameter spec (`pool`'s target topic count) |
| 094_prefix.md | `--prefix` parameter spec (which pool `pool` fills) |
| 095_setting_sources.md | `--setting-sources` parameter spec (restrict claude's settings sources; BUG-594) |
| 096_no_project_config.md | `--no-project-config` flag spec (skip cwd's `.clr.toml`; BUG-595) |

### Retired Parameter IDs

These parameter IDs exist in the sequence but have no corresponding file. The IDs are retired and must not be reused.

| ID | Notes |
|----|-------|
| 032 | Retired — parameter removed; gap predates current tracking |
| 037 | Retired — parameter removed; gap predates current tracking |
| 038 | Retired — parameter removed; gap predates current tracking |
| 039 | Retired — parameter removed; gap predates current tracking |

### Not Listed Here

The session-management flags — `chat --session`, `chat --raw`, `chat --timeout`, and
`sessions --json` — have no instance in this collection. Each belongs to exactly one
command, and each is defined by that command's algorithm rather than by the value it
takes: `--raw` selects which of two output paths runs, and `--timeout` bounds a
client-side wait rather than arming a subprocess watchdog (contrast
[020](020_timeout.md) and [036](036_timeout.md), which do). They are specified in
[`../command/14_chat.md`](../command/14_chat.md) and
[`../command/15_sessions.md`](../command/15_sessions.md), beside the steps that give them
their meaning, and tested in `tests/docs/cli/command/14_chat.md` (CH-1–CH-10) and
`15_sessions.md` (SC-1–SC-8).

`chat --dir` is the exception, folded into [008_dir.md](008_dir.md): it names the same
directory every other command's `--dir` names, so a second file would be a second place
for that answer to drift.

Positionals are likewise specified by the command that takes them — `kill <PID>`,
`query <PID> <METHOD> [ARGS...]`, `daemon [SUBCOMMAND]`, `chat <MESSAGE>`.
`[MESSAGE]` ([001](001_message.md)) predates that line.

### All Parameters (92 total; 2 deprecated)

| # | Parameter | Type | Default | Valid Values | Description | Used In |
|---|-----------|------|---------|--------------|-------------|---------|
| 1 | `[MESSAGE]` | [`MessageText`](../type/01_message_text.md) | — | Any text | Prompt text for Claude | 2 cmds |
| 2 | `-p`/`--print` | bool | auto | present/absent | Explicit print mode (auto-default: message, non-TTY stdin, or file/stdin content) | 1 cmd |
| 3 | `--model` | [`ModelName`](../type/04_model_name.md) | `claude-sonnet-5` | Any model name | Claude model to use | 1 cmd |
| 4 | `--verbose` | bool | false | present/absent | Enable Claude verbose output | 1 cmd |
| 5 | `--no-skip-permissions` | bool | false | present/absent | Disable automatic permission bypass | 1 cmd |
| 6 | `--interactive` | bool | false | present/absent | Forces TTY passthrough, overriding all auto-print triggers | 1 cmd |
| 7 | `--new-session` | bool | false | present/absent | Start fresh session (disables default continuation) | 1 cmd |
| 8 | `--dir` | [`DirectoryPath`](../type/02_directory_path.md) | cwd | Any path | Working directory | 7 cmds |
| 9 | `--max-tokens` | [`TokenLimit`](../type/03_token_limit.md) | 128000 | 0 to 4294967295 | Max output tokens | 1 cmd |
| 10 | `--session-dir` | [`DirectoryPath`](../type/02_directory_path.md) | — | Any path | Session storage directory — **DEPRECATED**, inert (BUG-493) | 1 cmd |
| 11 | `--dry-run` | bool | false | present/absent | Print command without executing | 1 cmd |
| 12 | `--verbosity` | ~~[`VerbosityLevel`](../type/05_verbosity_level.md)~~ | ~~3~~ | ~~0 to 5~~ | **DEPRECATED** — see `--quiet` (74) | — |
| 13 | `--trace` | bool | false | present/absent | Print diagnostic details to stderr then execute | 3 cmds |
| 14 | `--no-ultrathink` | bool | false | present/absent | Disable default ultrathink message suffix | 1 cmd |
| 15 | `--system-prompt` | [`SystemPromptText`](../type/06_system_prompt_text.md) | — | Any text | Set system prompt (replaces the default) | 1 cmd |
| 16 | `--append-system-prompt` | [`SystemPromptText`](../type/06_system_prompt_text.md) | — | Any text | Append text to the default system prompt | 1 cmd |
| 17 | `--effort` | [`EffortLevel`](../type/07_effort_level.md) | max | low/medium/high/max | Reasoning effort level forwarded to claude | 1 cmd |
| 18 | `--no-effort-max` | bool | false | present/absent | Suppress default `--effort max` injection | 1 cmd |
| 19 | `--creds` | [`CredentialsFilePath`](../type/08_credentials_file_path.md) | `~/.claude/.credentials.json` | Any existing file path | Credentials JSON file (optional; defaults to current account) | 2 cmds |
| 20 | `--timeout` | [`TimeoutSecs`](../type/09_timeout_secs.md) | 30/45 | Non-negative integer | Max seconds to wait for subprocess (30 isolated, 45 refresh) | 2 cmds |
| 21 | `--no-chrome` | bool | false | present/absent | Suppress default `--chrome` injection | 1 cmd |
| 22 | `--no-persist` | bool | false | present/absent | Disable session persistence (`--no-session-persistence`) | 1 cmd |
| 23 | `--json-schema` | [`JsonSchemaText`](../type/10_json_schema_text.md) | — | Valid JSON object string | JSON Schema for structured output validation | 1 cmd |
| 24 | `--mcp-config` | [`McpConfigPath`](../type/11_mcp_config_path.md) | — | Any existing file path | MCP server config file (repeatable) | 1 cmd |
| 25 | `--file` | [`FilePath`](../type/12_file_path.md) | — | Any readable file path | File content piped as subprocess stdin | 1 cmd |
| 26 | `--strip-fences` | bool | false | present/absent | Strip outermost markdown code fences from stdout | 1 cmd |
| 27 | `--keep-claudecode` | bool | false | present/absent | Preserve `CLAUDECODE` env var in subprocess (default: removed) | 1 cmd |
| 28 | `--topic` | string | `.` | `.` or any name | Named isolated conversation: new topics default to a same-dir session fork; existing `-NAME` dirs, `--from`, `--global` keep the legacy dir mechanism; `.` = identity | 3 cmds |
| 29 | `--output-file` | string | — | Any writable path | Write stdout to file in addition to printing (tee behavior) | 2 cmds |
| 30 | `--expect` | string | — | `val1\|val2\|…` | Pipe-separated enum values; stdout must match one after trim+lowercase | 2 cmds |
| 31 | `--expect-strategy` | enum | `fail` | `fail`/`retry`/`default:<V>` | Mismatch handling: exit 3, retry N times, or output fallback value | 2 cmds |
| 33 | `--max-sessions` | u32 | 8 | 0 to 4294967295 | Max concurrent non-interactive Claude Code sessions before blocking; 0 = unlimited; interactive exempt | 3 cmds |
| 34 | `--retry-on-transient` | u8 | auto | 0–255 | Transient class retry count (Tier 2) | 2 cmds |
| 35 | `--transient-delay` | u32 | auto | 0 to 4294967295 | Transient class delay (Tier 2) | 2 cmds |
| 36 | `--timeout` | u32 | `0` = unlimited (TSK-503) | 0 to 4294967295 | Seconds before watchdog kills subprocess; armed only when expressed (run/ask only; contrast with param 20) | 2 cmds |
| 40 | `--retry-on-account` | u8 | auto | 0–255 | Account class retry count (Tier 2) | 2 cmds |
| 41 | `--account-delay` | u32 | auto | 0 to 4294967295 | Account class delay (Tier 2) | 2 cmds |
| 42 | `--retry-on-auth` | u8 | auto | 0–255 | Auth class retry count (Tier 2) | 2 cmds |
| 43 | `--auth-delay` | u32 | auto | 0 to 4294967295 | Auth class delay (Tier 2) | 2 cmds |
| 44 | `--retry-on-service` | u8 | auto | 0–255 | Service class retry count (Tier 2) | 2 cmds |
| 45 | `--service-delay` | u32 | auto | 0 to 4294967295 | Service class delay (Tier 2) | 2 cmds |
| 46 | `--retry-on-process` | u8 | auto | 0–255 | Process class retry count (Tier 2) | 2 cmds |
| 47 | `--process-delay` | u32 | auto | 0 to 4294967295 | Process class delay (Tier 2) | 2 cmds |
| 48 | `--retry-on-validation` | u8 | auto | 0–255 | Validation class retry count (Tier 2); only with `--expect-strategy retry` | 2 cmds |
| 49 | `--validation-delay` | u32 | auto | 0 to 4294967295 | Validation class delay (Tier 2) | 2 cmds |
| 50 | `--retry-on-runner` | u8 | auto | 0–255 | Runner class retry count (Tier 2) | 2 cmds |
| 51 | `--runner-delay` | u32 | auto | 0 to 4294967295 | Runner class delay (Tier 2) | 2 cmds |
| 52 | `--retry-on-unknown` | u8 | auto | 0–255 | Unknown class retry count (Tier 2) | 2 cmds |
| 53 | `--unknown-delay` | u32 | auto | 0 to 4294967295 | Unknown class delay (Tier 2) | 2 cmds |
| 54 | `--retry-override` | u8 | auto | 0–255 | Tier 1: forces retry count for all error classes | 2 cmds |
| 55 | `--retry-override-delay` | u32 | auto | 0 to 4294967295 | Tier 1: forces delay for all error classes | 2 cmds |
| 56 | `--retry-default` | u8 | `2` | 0–255 | Tier 3: fallback retry count for all unset classes | 2 cmds |
| 57 | `--retry-default-delay` | u32 | `30` | 0 to 4294967295 | Tier 3: fallback delay for all unset classes | 2 cmds |
| 58 | `--mode` | enum | `all` | `all`/`interactive`/`print` | Filter `clr ps` by session execution mode | 1 cmd |
| 59 | `--columns` | string | 7 default cols | Comma-separated column keys | Select which columns to display in `clr ps` | 1 cmd |
| 60 | `--wide` | bool | false | present/absent | Show all 11 columns in `clr ps` | 1 cmd |
| 61 | `--output-format` | enum | — | `text`/`json`/`stream-json` | Output format for Claude Code response | 2 cmds |
| 62 | `--max-turns` | u32 | — | 0 to 4294967295 | Max agentic turns before stopping; unset = unlimited | 2 cmds |
| 63 | `--allowed-tools` | string | — | Tool name list | Restrict Claude to specified tools only | 2 cmds |
| 64 | `--disallowed-tools` | string | — | Tool name list | Prevent Claude from using specified tools | 2 cmds |
| 65 | `--max-budget-usd` | f64 | — | Positive float | Max dollar budget for session | 2 cmds |
| 66 | `--add-dir` | path | — | Any path | Additional directory for Claude Code to access | 2 cmds |
| 67 | `--fallback-model` | string | — | Any model name | Fallback model when primary unavailable | 2 cmds |
| 68 | `--pid` | string | — | Comma-separated numeric PIDs | Filter `clr ps` active table to specified process IDs only | 1 cmd |
| 69 | `--inspect` | bool | false | present/absent | Switch `clr ps` to key:value record output showing all 12 session attributes | 1 cmd |
| 70 | `--output-style` | enum | `summary` | `summary`/`raw` | Runner-level rendering control: `summary` routes stdout through `render_summary()`; `raw` passes through unchanged | 2 cmds |
| 71 | `--summary-fields` | string | `full` | `minimal`/`standard`/`full`/custom | Select which CLR envelope fields appear in summary header; custom = comma-separated field names | 2 cmds |
| 72 | `--journal` | enum | `full` | `full`/`meta`/`off` | Journal level for clr execution events: `full` captures stdout+stderr (≤1MB each), `meta` omits output, `off` disables | 3 cmds |
| 73 | `--journal-dir` | path | `~/.clr/journal/` | Any writable path | Directory for journal JSONL files; overrides `CLR_JOURNAL_DIR` | 3 cmds |
| 74 | `--quiet` | bool | false | present/absent | Suppress non-fatal runner diagnostics (retry/gate/warning messages) | 2 cmds |
| 75 | `--args-file` | [`FilePath`](../type/12_file_path.md) | — | Any readable file path | Load clr params from JSON config file; stdin JSON auto-detected when no TTY | 4 cmds |
| 76 | `--from` | [`DirectoryPath`](../type/02_directory_path.md) | cwd | Any existing directory path | Cross-load most recent session from another directory (transplanted into target storage before spawn); defaults to cwd, same as `--to` | 2 cmds |
| 77 | `--no-compact-window` | bool | false | present/absent | Suppress `CLAUDE_CODE_AUTO_COMPACT_WINDOW=400000` injection into subprocess environment | 4 cmds |
| 78 | `--name` | string | — | Any substring | Filter `clr tools` by tool name (case-insensitive substring) | 1 cmd |
| 79 | `--category` | string | — | Any substring | Filter `clr tools` by category (case-insensitive substring) | 1 cmd |
| 80 | `--value` | string | — | `idx`/`name`/`category`/`desc` | Print only the named column's value for each matching tool, one per line | 1 cmd |
| 81 | `--input-format` | enum | — | `text`/`stream-json` | Input format for Claude Code subprocess stdin | 2 cmds |
| 82 | `--gate-poll-secs` | u64 | 30 | Positive integer | Seconds between gate admission attempts; `run`/`ask`/`topic` full 5-tier; `isolated` env-var-only | 3 cmds |
| 83 | `--gate-max-attempts` | u32 | 1000 | Positive integer | Admission attempt limit before gate exhaustion; `run`/`ask`/`topic` full 5-tier; `isolated` env-var-only | 3 cmds |
| 84 | `--gate-stale-secs` | u64 | absent | Positive integer | Staleness threshold (sec) for reclaiming a live-but-stalled slot; absent = feature off; `run`/`ask`/`topic` full 5-tier; `isolated` env-var-only | 3 cmds |
| 85 | `CLR_REMAINING_TIMEOUT_SECS` | u64 | absent | Positive integer | Remaining external timeout budget (sec); clamps effective gate attempt count; env-var-only (no CLI flag) | all cmds |
| 86 | `--no-stdin` | bool | false | present/absent | Never read piped stdin — disables stdin JSON config detection and stdin forwarding; checked pre-parse (raw token/env scan) so a held-open pipe cannot hang clr (BUG-492) | 2 cmds |
| 87 | `--global` | bool | false | present/absent | Resolve `--topic`'s base to the global topic home instead of cwd (alias: `-g`); inert without a topic; `--dir` outranks it | 4 cmds |
| 88 | `--topic-mode` | enum | absent (auto) | `fork`, `dir` | Force `--topic`'s mechanism: `fork` (same-dir session fork) or `dir` (legacy `-NAME` directory); overrides automatic selection | 3 cmds |
| 89 | `--keep-clone` | bool | false | present/absent | Preserve an existing non-empty destination copy on an explicit `--from` re-clone instead of overwriting it; only its mtime is refreshed, so `-c` continuation still selects it | 3 cmds |
| 90 | `--pick` | enum | `idle` | `idle`, `random` | Which candidate set `delegate` draws from: topics with no turn in flight, or every live topic; `idle` falls back to the full set when all are busy | 1 cmd |
| 91 | `--seed` | u64 | clock+pid | Non-negative integer | Fix `delegate`'s draw (`seed % candidate count`) so the same seed over the same topic list reaches the same topic | 1 cmd |
| 92 | `--concurrency` | usize | 4 | Non-negative integer | Most fan-out children in flight at once (alias: `-j`); clamped to `1..=` the number of children | 2 cmds |
| 93 | `--count` | usize | required | Non-negative integer | How many pool topics must exist after `pool` runs; a target, never an increment; also accepted positionally | 1 cmd |
| 94 | `--prefix` | string | `t` | Non-empty; no `/` or newline; not `-`-leading or digit-trailing | Which pool `pool` fills, and therefore which existing topics count toward `--count` | 1 cmd |
| 95 | `--setting-sources` | string | — | Any value claude accepts (e.g. `user`) | Restrict which settings sources claude loads; opts an untrusted cwd's `.claude/` hooks/skills/`.mcp.json` out (BUG-594) | 3 cmds |
| 96 | `--no-project-config` | bool | false | present/absent | Skip the cwd's `.clr.toml` project config for this run; user config tier unaffected (BUG-595) | 3 cmds |

**Total:** 92 parameters (param 12 deprecated → replaced by 74; net count unchanged for that swap; params 75–77 added; params 78–80 added for the `clr tools` filter/projection redesign; params 81–85 added for `--input-format` and gate tuning knobs; param 86 added for the stdin opt-out; param 87 added for the global topic base; param 88 added for the fork/dir topic mechanism override; param 89 added for the `--from` re-clone opt-out; params 90–92 added for the `delegate`/`broadcast` forwarding commands; params 93–94 added for the `pool` provisioning command; param 95 added for the `--setting-sources` opt-out (BUG-594); param 96 added for the `--no-project-config` opt-out (BUG-595))

**Groups:** Parameters 2–4, 17, 23, 24, 61–67, 81, and 95 form [Claude-Native Flags](../param_group/01_claude_native_flags.md). Parameters 5–11, 13, 14, 18, 21, 22, 25–36, 40–57, 70–76, 82–86 form [Runner Control](../param_group/02_runner_control.md). Parameters 15–16 form [System Prompt](../param_group/03_system_prompt.md). Parameters 19–20 form [Credential Operations](../param_group/04_credential_operations.md). Parameters 58–60, 68–69 form [Session Listing](../param_group/05_session_listing.md). Parameter 77 (and `--timeout`, `--trace`, `--dry-run`, `--journal`, `--journal-dir`) form [Running Commands](../param_group/06_running_commands.md). Parameters 78–80 (plus shared members 59 `--columns` and 69 `--inspect`) form [Tool Listing](../param_group/07_tool_listing.md). Parameter 96 belongs to no parameter group — a `clr`-internal config-loading switch never forwarded to claude.

### Navigation

- [`[MESSAGE]`](001_message.md)
- [`--print`](002_print.md)
- [`--model`](003_model.md)
- [`--verbose`](004_verbose.md)
- [`--no-skip-permissions`](005_no_skip_permissions.md)
- [`--interactive`](006_interactive.md)
- [`--new-session`](007_new_session.md)
- [`--dir`](008_dir.md)
- [`--max-tokens`](009_max_tokens.md)
- [`--session-dir`](010_session_dir.md)
- [`--dry-run`](011_dry_run.md)
- ~~[`--verbosity`](012_verbosity.md)~~ (DEPRECATED → `--quiet`)
- [`--trace`](013_trace.md)
- [`--no-ultrathink`](014_no_ultrathink.md)
- [`--system-prompt`](015_system_prompt.md)
- [`--append-system-prompt`](016_append_system_prompt.md)
- [`--effort`](017_effort.md)
- [`--no-effort-max`](018_no_effort_max.md)
- [`--creds`](019_creds.md)
- [`--timeout`](020_timeout.md)
- [`--no-chrome`](021_no_chrome.md)
- [`--no-persist`](022_no_persist.md)
- [`--json-schema`](023_json_schema.md)
- [`--mcp-config`](024_mcp_config.md)
- [`--file`](025_file.md)
- [`--strip-fences`](026_strip_fences.md)
- [`--keep-claudecode`](027_keep_claudecode.md)
- [`--topic`](028_topic.md)
- [`--output-file`](029_output_file.md)
- [`--expect`](030_expect.md)
- [`--expect-strategy`](031_expect_strategy.md)
- [`--max-sessions`](033_max_sessions.md)
- [`--retry-on-transient`](034_retry_on_transient.md)
- [`--transient-delay`](035_transient_delay.md)
- [`--timeout` (run/ask)](036_timeout.md)
- [`--retry-on-account`](040_retry_on_account.md)
- [`--account-delay`](041_account_delay.md)
- [`--retry-on-auth`](042_retry_on_auth.md)
- [`--auth-delay`](043_auth_delay.md)
- [`--retry-on-service`](044_retry_on_service.md)
- [`--service-delay`](045_service_delay.md)
- [`--retry-on-process`](046_retry_on_process.md)
- [`--process-delay`](047_process_delay.md)
- [`--retry-on-validation`](048_retry_on_validation.md)
- [`--validation-delay`](049_validation_delay.md)
- [`--retry-on-runner`](050_retry_on_runner.md)
- [`--runner-delay`](051_runner_delay.md)
- [`--retry-on-unknown`](052_retry_on_unknown.md)
- [`--unknown-delay`](053_unknown_delay.md)
- [`--retry-override`](054_retry_override.md)
- [`--retry-override-delay`](055_retry_override_delay.md)
- [`--retry-default`](056_retry_default.md)
- [`--retry-default-delay`](057_retry_default_delay.md)
- [`--mode`](058_mode.md)
- [`--columns`](059_columns.md)
- [`--wide`](060_wide.md)
- [`--pid`](068_pid.md)
- [`--inspect`](069_inspect.md)
- [`--output-style`](070_output_style.md)
- [`--summary-fields`](071_summary_fields.md)
- [`--journal`](072_journal.md)
- [`--journal-dir`](073_journal_dir.md)
- [`--output-format`](061_output_format.md)
- [`--max-turns`](062_max_turns.md)
- [`--allowed-tools`](063_allowed_tools.md)
- [`--disallowed-tools`](064_disallowed_tools.md)
- [`--max-budget-usd`](065_max_budget_usd.md)
- [`--add-dir`](066_add_dir.md)
- [`--fallback-model`](067_fallback_model.md)
- [`--quiet`](074_quiet.md)
- [`--args-file`](075_args_file.md)
- [`--from`](076_from.md)
- [`--no-compact-window`](077_no_compact_window.md)
- [`--name`](078_name.md)
- [`--category`](079_category.md)
- [`--value`](080_value.md)
- [`--input-format`](081_input_format.md)
- [`--gate-poll-secs`](082_gate_poll_secs.md)
- [`--gate-max-attempts`](083_gate_max_attempts.md)
- [`--gate-stale-secs`](084_gate_stale_secs.md)
- [`CLR_REMAINING_TIMEOUT_SECS`](085_gate_remaining_timeout_secs.md)
- [`--no-stdin`](086_no_stdin.md)
- [`--global`](087_global.md)
- [`--topic-mode`](088_topic_mode.md)
- [`--keep-clone`](089_keep_clone.md)
- [`--pick`](090_pick.md)
- [`--seed`](091_seed.md)
- [`--concurrency`](092_concurrency.md)
- [`--count`](093_count.md)
- [`--prefix`](094_prefix.md)
- [`--setting-sources`](095_setting_sources.md)
- [`--no-project-config`](096_no_project_config.md)
- [`--profile`](097_profile.md)

### Quick Reference

**JSON key field:** Each parameter doc includes a `**JSON Key:**` metadata field showing the key name accepted by `--args-file` / `CLR_ARGS_FILE`. Parameters exclusive to the `ps` subcommand are not supported by `--args-file` and are marked accordingly. See [`../feature/004_json_config.md`](../../feature/004_json_config.md) for the complete parity table.

**Required parameters:** `[MESSAGE]` is required for print mode (which is the default when a message is given).

**Most used parameters:** `--model` (model selection), `--dir` (project targeting), `--topic` (session isolation by task name), `--dry-run` (debugging), `--new-session` (fresh start), `--interactive` (TTY passthrough with prompt), `--file` (stdin from file), `--strip-fences` (extract code block content).

**Commands by parameter count:** `run` = 70, `ask` = 70, `topic` = 70, `topics` = 4, `ps` = 5, `isolated` = 18, `refresh` = 8, `kill` = 0, `tools` = 5, `help` = 0.
