# Environment Parameters

### Scope

- **Purpose**: Document CLR_* environment variable fallbacks, runtime configuration overrides, and CLAUDE_CODE_* subprocess variables.
- **Responsibility**: Specify env var names, corresponding CLI parameters, precedence rules, and type handling.
- **In Scope**: CLR_* input vars for run/isolated/refresh, CLR_* runtime config overrides (`CLR_GATE_DIR`, `CLR_GATE_POLL_SECS`, `CLR_GATE_MAX_ATTEMPTS`, `CLR_GATE_STALE_SECS`, `CLR_CONFIG_DIR`, `CLR_QUERY_DIR`, `CLR_TOPIC_HOME`, `CLR_TOPIC_REGISTRY_DIR`), and the 5 `CLAUDE_CODE_*` subprocess variables `clr` injects by default (`CLAUDE_CODE_MAX_OUTPUT_TOKENS`, `CLAUDE_CODE_AUTO_COMPACT_WINDOW`, `CLAUDE_CODE_BASH_TIMEOUT`, `CLAUDE_CODE_BASH_MAX_TIMEOUT`, `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS`), precedence, bool/parsed type semantics.
- **Out of Scope**: CLI parameter descriptions (→ param/), subprocess behavior beyond env injection, config-file TOML key reference (→ [config_param.md](config_param.md)).

### All Env Parameters (99 total)

| Category | Count | Purpose |
|----------|-------|---------|
| Input (CLR_*) — `run` subcommand | 68 | Caller env fallbacks for `run` parameters |
| Input (CLR_*) — `isolated` and `refresh` subcommands | 13 | Caller env fallbacks for credential operation parameters |
| Input (CLR_*) — `ps` subcommand | 5 | Caller env fallbacks for session listing display and flag thresholds |
| Runtime config (CLR_*) | 8 | Runtime configuration overrides (not CLI parameter fallbacks) |
| Subprocess (CLAUDE_CODE_*) — injected | 5 | Set by `clr` before spawning the `claude` subprocess |

**Total:** 100 environment variables

---

### Env Param 1: CLR_* Input Parameters — `run` Subcommand

Environment variable fallbacks for all 67 `run` subcommand parameters (63 standard + `CLR_ARGS_FILE` + `CLR_NO_COMPACT_WINDOW` + `CLR_SETTING_SOURCES` + `CLR_NO_PROJECT_CONFIG`).
`apply_env_vars()` in `src/cli/env.rs` reads these immediately after CLI parsing, before command
dispatch. Each variable is applied **only when the corresponding CLI field is still at its
zero/absent value** — the CLI flag always wins when both are present.

**Bool variables** accept `"1"` or `"true"` (case-insensitive) as truthy.
Any other value — including `"yes"`, `"0"`, `"false"`, empty, or absent — resolves to `false`.

**Parsed variables** (`CLR_MAX_TOKENS`, `CLR_EFFORT`, `CLR_TIMEOUT`, and all `CLR_RETRY_*` / `CLR_*_DELAY` variables) silently ignore
invalid values (parse failure → field stays at default). Exception: `CLR_RETRY_ON_VALIDATION` rejects invalid values at parse time.

<!-- BUG-639 — row 65: `topics`, `delegate`, `broadcast` and `pool` read `CLR_GLOBAL` too; it used to reach only `run`/`ask`/`topic` -->

| # | Variable | CLI Parameter | Type | JSON Key | Notes |
|---|----------|---------------|------|----------|-------|
| 1 | `CLR_MESSAGE` | [`[MESSAGE]`](param/001_message.md) | string | `"message"` | Escape hatch for messages containing shell-special characters (`(`, `)`, `&`, `;`, `\|`, etc.) — bypasses bash tokenization |
| 2 | `CLR_PRINT` | [`--print`](param/002_print.md) | bool | `"print"` | |
| 3 | `CLR_MODEL` | [`--model`](param/003_model.md) | string | `"model"` | |
| 4 | `CLR_VERBOSE` | [`--verbose`](param/004_verbose.md) | bool | `"verbose"` | |
| 5 | `CLR_NO_SKIP_PERMISSIONS` | [`--no-skip-permissions`](param/005_no_skip_permissions.md) | bool | `"no-skip-permissions"` | |
| 6 | `CLR_INTERACTIVE` | [`--interactive`](param/006_interactive.md) | bool | `"interactive"` | |
| 7 | `CLR_NEW_SESSION` | [`--new-session`](param/007_new_session.md) | bool | `"new-session"` | |
| 8 | `CLR_DIR` | [`--dir`](param/008_dir.md) | string | `"dir"` | |
| 9 | `CLR_MAX_TOKENS` | [`--max-tokens`](param/009_max_tokens.md) | u32 | `"max-tokens"` | Invalid values silently ignored |
| 10 | `CLR_SESSION_DIR` | [`--session-dir`](param/010_session_dir.md) | string | `"session-dir"` | DEPRECATED, no effect — parsed, warns on stderr (BUG-493) |
| 11 | `CLR_DRY_RUN` | [`--dry-run`](param/011_dry_run.md) | bool | `"dry-run"` | |
| 12 | `CLR_QUIET` | [`--quiet`](param/074_quiet.md) | bool | `"quiet"` | Applied only when `--quiet` is absent from CLI |
| 13 | `CLR_TRACE` | [`--trace`](param/013_trace.md) | bool | `"trace"` | |
| 14 | `CLR_NO_ULTRATHINK` | [`--no-ultrathink`](param/014_no_ultrathink.md) | bool | `"no-ultrathink"` | |
| 15 | `CLR_SYSTEM_PROMPT` | [`--system-prompt`](param/015_system_prompt.md) | string | `"system-prompt"` | |
| 16 | `CLR_APPEND_SYSTEM_PROMPT` | [`--append-system-prompt`](param/016_append_system_prompt.md) | string | `"append-system-prompt"` | |
| 17 | `CLR_EFFORT` | [`--effort`](param/017_effort.md) | string | `"effort"` | Parsed as `EffortLevel` (`low`/`medium`/`high`/`max`); invalid values silently ignored |
| 18 | `CLR_NO_EFFORT_MAX` | [`--no-effort-max`](param/018_no_effort_max.md) | bool | `"no-effort-max"` | |
| 19 | `CLR_NO_CHROME` | [`--no-chrome`](param/021_no_chrome.md) | bool | `"no-chrome"` | |
| 20 | `CLR_NO_PERSIST` | [`--no-persist`](param/022_no_persist.md) | bool | `"no-persist"` | |
| 21 | `CLR_JSON_SCHEMA` | [`--json-schema`](param/023_json_schema.md) | string | `"json-schema"` | |
| 22 | `CLR_MCP_CONFIG` | [`--mcp-config`](param/024_mcp_config.md) | string | `"mcp-config"` | Only one value via env var; multiple configs require CLI repeats (`--mcp-config A --mcp-config B`) |
| 23 | `CLR_FILE` | [`--file`](param/025_file.md) | string | `"file"` | Applied when `--file` absent; value is the file path |
| 24 | `CLR_STRIP_FENCES` | [`--strip-fences`](param/026_strip_fences.md) | bool | `"strip-fences"` | |
| 25 | `CLR_KEEP_CLAUDECODE` | [`--keep-claudecode`](param/027_keep_claudecode.md) | bool | `"keep-claudecode"` | |
| 26 | `CLR_TOPIC` | [`--topic`](param/028_topic.md) | string | `"topic"` | Applied when `--topic` absent and `CLR_TOPIC` non-empty; `.` = identity; values containing `/` silently ignored (Fix: BUG-233) |
| 27 | `CLR_OUTPUT_FILE` | [`--output-file`](param/029_output_file.md) | string | `"output-file"` | Applied when `--output-file` absent; value is the output file path |
| 28 | `CLR_EXPECT` | [`--expect`](param/030_expect.md) | string | `"expect"` | Applied when `--expect` absent; same `val1\|val2\|…` syntax |
| 29 | `CLR_EXPECT_STRATEGY` | [`--expect-strategy`](param/031_expect_strategy.md) | string | `"expect-strategy"` | Applied when `--expect-strategy` absent; accepts `fail`, `retry`, or `default:<V>` |
| 30 | `CLR_MAX_SESSIONS` | [`--max-sessions`](param/033_max_sessions.md) | u32 | `"max-sessions"` | Applied when `--max-sessions` absent; invalid values silently ignored (parse failure → field stays at default 8) |
| 31 | `CLR_RETRY_ON_TRANSIENT` | [`--retry-on-transient`](param/034_retry_on_transient.md) | u8 | `"retry-on-transient"` | Transient class retry count (Tier 2); default auto → fallback |
| 32 | `CLR_TRANSIENT_DELAY` | [`--transient-delay`](param/035_transient_delay.md) | u32 | `"transient-delay"` | Transient class delay (Tier 2); default auto → fallback |
| 33 | `CLR_TIMEOUT` | [`--timeout`](param/036_timeout.md) | u32 | `"timeout"` | Applied when `--timeout` absent; `0` = unlimited (no watchdog); invalid values silently ignored. **Cross-command:** also applies to `isolated`/`refresh` via Section 2 (same semantics: `0` = unlimited) |
| 34 | `CLR_RETRY_ON_ACCOUNT` | [`--retry-on-account`](param/040_retry_on_account.md) | u8 | `"retry-on-account"` | Account class retry count (Tier 2); default auto → fallback |
| 35 | `CLR_ACCOUNT_DELAY` | [`--account-delay`](param/041_account_delay.md) | u32 | `"account-delay"` | Account class delay (Tier 2); default auto → fallback |
| 36 | `CLR_RETRY_ON_AUTH` | [`--retry-on-auth`](param/042_retry_on_auth.md) | u8 | `"retry-on-auth"` | Auth class retry count (Tier 2); default auto → fallback |
| 37 | `CLR_AUTH_DELAY` | [`--auth-delay`](param/043_auth_delay.md) | u32 | `"auth-delay"` | Auth class delay (Tier 2); default auto → fallback |
| 38 | `CLR_RETRY_ON_SERVICE` | [`--retry-on-service`](param/044_retry_on_service.md) | u8 | `"retry-on-service"` | Service class retry count (Tier 2); default auto → fallback |
| 39 | `CLR_SERVICE_DELAY` | [`--service-delay`](param/045_service_delay.md) | u32 | `"service-delay"` | Service class delay (Tier 2); default auto → fallback |
| 40 | `CLR_RETRY_ON_PROCESS` | [`--retry-on-process`](param/046_retry_on_process.md) | u8 | `"retry-on-process"` | Process class retry count (Tier 2); default auto → fallback |
| 41 | `CLR_PROCESS_DELAY` | [`--process-delay`](param/047_process_delay.md) | u32 | `"process-delay"` | Process class delay (Tier 2); default auto → fallback |
| 42 | `CLR_RETRY_ON_VALIDATION` | [`--retry-on-validation`](param/048_retry_on_validation.md) | u8 | `"retry-on-validation"` | Validation class retry count (Tier 2); invalid values rejected at parse time |
| 43 | `CLR_VALIDATION_DELAY` | [`--validation-delay`](param/049_validation_delay.md) | u32 | `"validation-delay"` | Validation class delay (Tier 2); default auto → fallback |
| 44 | `CLR_RETRY_ON_RUNNER` | [`--retry-on-runner`](param/050_retry_on_runner.md) | u8 | `"retry-on-runner"` | Runner class retry count (Tier 2); default auto → fallback |
| 45 | `CLR_RUNNER_DELAY` | [`--runner-delay`](param/051_runner_delay.md) | u32 | `"runner-delay"` | Runner class delay (Tier 2); default auto → fallback |
| 46 | `CLR_RETRY_ON_UNKNOWN` | [`--retry-on-unknown`](param/052_retry_on_unknown.md) | u8 | `"retry-on-unknown"` | Unknown class retry count (Tier 2); default auto → fallback |
| 47 | `CLR_UNKNOWN_DELAY` | [`--unknown-delay`](param/053_unknown_delay.md) | u32 | `"unknown-delay"` | Unknown class delay (Tier 2); default auto → fallback |
| 48 | `CLR_RETRY_OVERRIDE` | [`--retry-override`](param/054_retry_override.md) | u8 | `"retry-override"` | Tier 1: forces retry count for all error classes; default auto |
| 49 | `CLR_RETRY_OVERRIDE_DELAY` | [`--retry-override-delay`](param/055_retry_override_delay.md) | u32 | `"retry-override-delay"` | Tier 1: forces delay for all error classes; default auto |
| 50 | `CLR_RETRY_DEFAULT` | [`--retry-default`](param/056_retry_default.md) | u8 | `"retry-default"` | Tier 3: fallback retry count for all unset classes; default 2 |
| 51 | `CLR_RETRY_DEFAULT_DELAY` | [`--retry-default-delay`](param/057_retry_default_delay.md) | u32 | `"retry-default-delay"` | Tier 3: fallback delay for all unset classes; default 30 |
| 52 | `CLR_OUTPUT_FORMAT` | [`--output-format`](param/061_output_format.md) | string | `"output-format"` | Parsed as enum (`text`/`json`/`stream-json`); any string accepted (forwarded as-is to claude) |
| 53 | `CLR_MAX_TURNS` | [`--max-turns`](param/062_max_turns.md) | string | `"max-turns"` | Forwarded as-is to claude; no parse validation |
| 54 | `CLR_ALLOWED_TOOLS` | [`--allowed-tools`](param/063_allowed_tools.md) | string | `"allowed-tools"` | Forwarded as-is to claude |
| 55 | `CLR_DISALLOWED_TOOLS` | [`--disallowed-tools`](param/064_disallowed_tools.md) | string | `"disallowed-tools"` | Forwarded as-is to claude |
| 56 | `CLR_MAX_BUDGET_USD` | [`--max-budget-usd`](param/065_max_budget_usd.md) | string | `"max-budget-usd"` | Forwarded as-is to claude; no parse validation |
| 57 | `CLR_ADD_DIR` | [`--add-dir`](param/066_add_dir.md) | string | `"add-dir"` | Forwarded as-is to claude |
| 58 | `CLR_FALLBACK_MODEL` | [`--fallback-model`](param/067_fallback_model.md) | string | `"fallback-model"` | Forwarded as-is to claude |
| 59 | `CLR_OUTPUT_STYLE` | [`--output-style`](param/070_output_style.md) | string | `"output-style"` | Parsed as enum (`summary`/`raw`); invalid values exit 1 (not silently ignored) |
| 60 | `CLR_SUMMARY_FIELDS` | [`--summary-fields`](param/071_summary_fields.md) | string | `"summary-fields"` | Preset name (`minimal`/`standard`/`full`) or comma-separated field whitelist; invalid values exit 1 |
| 61 | `CLR_JOURNAL` | [`--journal`](param/072_journal.md) | string | `"journal"` | Parsed as enum (`full`/`meta`/`off`); invalid values exit 1; default `full` |
| 62 | `CLR_JOURNAL_DIR` | [`--journal-dir`](param/073_journal_dir.md) | string | `"journal-dir"` | Applied when `--journal-dir` absent; path to journal JSONL directory; default `~/.clr/journal/` |
| 63 | `CLR_ARGS_FILE` | [`--args-file`](param/075_args_file.md) | string | `"args-file"` | Path to a JSON config file; applied when `--args-file` absent from CLI; JSON source overrides all other CLR_* vars but is overridden by explicit CLI flags. **Cross-command:** applies to `run`, `ask`, `isolated`, and `refresh` subcommands |
| 64 | `CLR_NO_COMPACT_WINDOW` | `--no-compact-window` | bool | `"no-compact-window"` | Suppresses `CLAUDE_CODE_AUTO_COMPACT_WINDOW` injection — subprocess inherits caller env or uses model native window |
| 65 | `CLR_GLOBAL` | [`--global`](param/087_global.md) | bool | `"global"` | Global topic home as base instead of CWD: `run`/`ask`/`topic` (inert without a topic), `topics`, `delegate`, `broadcast`, `pool`; `--dir` outranks it. Home from `CLR_TOPIC_HOME` (Env Param 12) |
| 66 | `CLR_TOPIC_MODE` | [`--topic-mode`](param/088_topic_mode.md) | string | `"topic-mode"` | Forces `--topic`'s mechanism (`fork` or `dir`); applied when `--topic-mode` absent; invalid values silently ignored (same convention as `CLR_TOPIC`); inert without a topic |
| 67 | `CLR_KEEP_CLONE` | [`--keep-clone`](param/089_keep_clone.md) | bool | `"keep-clone"` | Preserves an existing non-empty destination session copy on a `--from` transplant (mtime refresh only) instead of the default overwrite-with-fresh-copy; applied when `--keep-clone` absent |
| 68 | `CLR_SETTING_SOURCES` | [`--setting-sources`](param/095_setting_sources.md) | string | — | Forwarded as-is to claude; no `--args-file`/JSON support (BUG-594) |
| 69 | `CLR_NO_PROJECT_CONFIG` | [`--no-project-config`](param/096_no_project_config.md) | bool | — | Applied when `--no-project-config` absent; skips the cwd's `.clr.toml` project config tier entirely (BUG-595) |

**Precedence (current — 5 levels):**

1. CLI flag (wins unconditionally when provided)
2. JSON config (from `--args-file`, `CLR_ARGS_FILE`, or stdin JSON pipe — see [feature/004_json_config.md](../feature/004_json_config.md))
3. `CLR_*` env var (applied when CLI field absent and no JSON source)
4. Config file — project `.clr.toml` (cwd), then user `~/.clr/config.toml` (or `$CLR_CONFIG_DIR/config.toml`); applied only when CLI, JSON, and env are all absent — see [config_param.md](config_param.md)
5. Built-in default

**Discovery:** Use `--dry-run` or `--trace` to see effective values after env var and config-file application.

```sh
CLR_MODEL=sonnet clr --dry-run "task"           # shows: claude --model sonnet ...
CLR_MODEL=sonnet clr --model opus --dry-run "task"  # CLI wins; CLR_MODEL ignored
```

---

### Env Param 2: CLR_* Input Parameters — `isolated` and `refresh` Subcommands

Environment variable fallbacks for the 13 credential operation parameters.
`apply_isolated_env_vars()` and `apply_refresh_env_vars()` in `src/cli/cred_parse.rs` read these
after subcommand argument parsing.

| # | Variable | CLI Parameter | Type | JSON Key | Notes |
|---|----------|---------------|------|----------|-------|
| 1 | `CLR_CREDS` | [`--creds`](param/019_creds.md) | string | `"creds"` | Applied when `--creds` absent (`creds_path` is empty string) |
| 2 | `CLR_TIMEOUT` | [`--timeout`](param/020_timeout.md) | u64 | `"timeout"` | Applied when CLI timeout equals its command default (30 for `isolated`, 45 for `refresh`); `0` = unlimited (no watchdog), matching `run`/`ask` semantics. Also applies to `run`/`ask` via Section 1 row 34 |
| 3 | `CLR_TRACE` | [`--trace`](param/013_trace.md) | bool | `"trace"` | Applied when `--trace` absent; also applies to `run` via Section 1 |
| 4 | `CLR_DIR` | [`--dir`](param/008_dir.md) | string | `"dir"` | Applied when `--dir` absent; isolated only (refresh has no `--dir`) |
| 5 | `CLR_ADD_DIR` | [`--add-dir`](param/066_add_dir.md) | string | `"add-dir"` | Applied when `--add-dir` absent; single value (not comma-split); isolated only |
| 6 | `CLR_JOURNAL` | [`--journal`](param/072_journal.md) | string | `"journal"` | Applied when `--journal` absent; invalid values exit 1 |
| 7 | `CLR_JOURNAL_DIR` | [`--journal-dir`](param/073_journal_dir.md) | string | `"journal-dir"` | Applied when `--journal-dir` absent |
| 8 | `CLR_OUTPUT_FILE` | [`--output-file`](param/029_output_file.md) | string | `"output-file"` | Applied when `--output-file` absent; isolated only |
| 9 | `CLR_STRIP_FENCES` | [`--strip-fences`](param/026_strip_fences.md) | bool | `"strip-fences"` | Applied when `--strip-fences` absent; isolated only |
| 10 | `CLR_OUTPUT_STYLE` | [`--output-style`](param/070_output_style.md) | string | `"output-style"` | Applied when `--output-style` absent; isolated only |
| 11 | `CLR_SUMMARY_FIELDS` | [`--summary-fields`](param/071_summary_fields.md) | string | `"summary-fields"` | Applied when `--summary-fields` absent; isolated only |
| 12 | `CLR_NO_COMPACT_WINDOW` | `--no-compact-window` | bool | `"no-compact-window"` | Suppresses `CLAUDE_CODE_AUTO_COMPACT_WINDOW` injection; applies to both `isolated` and `refresh`. Cross-command: also applies to `run` via Section 1 row 64 |
| 13 | `CLR_DRY_RUN` | [`--dry-run`](param/011_dry_run.md) | bool | `"dry-run"` | Applied when `--dry-run` absent; `refresh` only (isolated uses CLI flag; run via Section 1 row 11) |

**Precedence (`--creds` only):**

1. `--creds` CLI flag (wins unconditionally when provided)
2. `CLR_CREDS` env var (applied when `--creds` absent)
3. `$HOME/.claude/.credentials.json` default (used when both `--creds` and `CLR_CREDS` are absent; exits 1 if `HOME` unset or file missing)

**Precedence (`--timeout`, `--trace`):**

1. `--timeout` / `--trace` CLI flag (wins)
2. `CLR_TIMEOUT` / `CLR_TRACE` env var (applied when CLI field absent/default)

**Limitation (`CLR_TIMEOUT`):** The env var check uses equality with the command's default
timeout as the sentinel, so an explicit `--timeout 30` on `isolated` (or `--timeout 45`
on `refresh`) is indistinguishable from the default — `CLR_TIMEOUT` will still override it.

**Note (`CLR_TRACE`):** `CLR_TRACE` is also listed in Section 1 (row 13) for the `run`
subcommand. It is a cross-command env var that applies to all three executing commands.

---

### Env Param 3: CLR_* Input Parameters — `ps` Subcommand

Environment variable fallbacks for the 5 `ps` session listing display and flag-threshold parameters.
`dispatch_ps()` in `src/cli/ps.rs` reads these before table rendering.
Each variable is applied **only when the corresponding CLI flag is absent** — the
CLI flag always wins when both are present.

`ps` subcommand parameters are not configurable via `--args-file` / JSON config; `CLR_PS_*` env vars apply only to the `ps` subcommand.

| # | Variable | CLI Parameter | Type | Notes |
|---|----------|---------------|------|-------|
| 1 | `CLR_PS_MODE` | [`--mode`](param/058_mode.md) | string | Parsed as enum (`all`/`interactive`/`print`); invalid values → exit 1 |
| 2 | `CLR_PS_COLUMNS` | [`--columns`](param/059_columns.md) | string | Comma-separated column keys; applied when `--columns` absent |
| 3 | `CLR_PS_PID` | [`--pid`](param/068_pid.md) | string | Comma-separated numeric PIDs; non-numeric entries silently ignored; applied when `--pid` absent |
| 4 | `CLR_PS_ANCIENT_SECS` | _(no CLI flag)_ | u64 | Elapsed-seconds threshold above which the 🕰 (Ancient) flag is shown; default `28800` (8 h); invalid values silently ignored |
| 5 | `CLR_PS_HIGH_RAM_MB` | _(no CLI flag)_ | u64 | RSS megabyte threshold above which the 🐘 (High RAM) flag is shown; default `400`; invalid values silently ignored |

**Precedence:**

1. CLI flag (wins unconditionally when provided)
2. `CLR_PS_*` env var (applied when CLI field absent)
3. Built-in default (`all` for mode, 7 default columns for columns, no PID filter, 28800 for ancient threshold, 400 for high-RAM threshold)

**Note:** `--wide` has no env var equivalent — it is a convenience shorthand only.
When both `CLR_PS_COLUMNS` and `--wide` are active, `CLR_PS_COLUMNS` wins (explicit
column selection overrides the convenience flag).

**Note (`CLR_PS_ANCIENT_SECS` / `CLR_PS_HIGH_RAM_MB`):** These variables have no corresponding
CLI flags. They are the only mechanism to override the flag thresholds. Invalid values (non-numeric,
overflow) are silently ignored — the built-in defaults are used instead.

---

### Env Param 4: `CLAUDE_CODE_MAX_OUTPUT_TOKENS`

Set by the `clr` runner immediately before spawning the `claude` subprocess.
Controls the maximum number of output tokens the Claude Code subprocess may
generate in a single turn.

- **Source parameter:** [`--max-tokens`](param/009_max_tokens.md)
- **Type:** u32 (serialized as decimal string)
- **Default:** `128000`
- **Mechanism:** injected via `std::process::Command::env("CLAUDE_CODE_MAX_OUTPUT_TOKENS", value.to_string())`
- **Scope:** subprocess-only; not visible to or read by `clr` itself

**Precedence:**

1. Explicit `--max-tokens <N>` CLI value (overrides default)
2. Built-in default `128000` (when `--max-tokens` is absent)

**Discovery:** Use `--dry-run` or `--trace` to see the current value in the
assembled environment before subprocess invocation.

```sh
clr --dry-run "test"                         # shows: CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000
clr --max-tokens 50000 --dry-run "test"      # shows: CLAUDE_CODE_MAX_OUTPUT_TOKENS=50000
```

---

### Env Param 5: Gate Runtime Configuration

<!-- BUG-481 — fixed: CLR_REMAINING_TIMEOUT_SECS row added to the table below (env-var-only, 1-tier), restoring the discovery path param/085 cross-references -->
Runtime configuration overrides for the `--max-sessions` concurrency gate (`gate.rs`), which gates
`run`, `ask`, **and** `isolated` (previously `run`/`ask` only — `isolated` was fixed to route
through the same mechanism; see [user_story/025_concurrency_gate.md](user_story/025_concurrency_gate.md)).
`CLR_GATE_DIR` remains env-var-only across all three commands, matching the
`CLR_PS_ANCIENT_SECS`/`CLR_PS_HIGH_RAM_MB` precedent (Env Param 3). The other 3 variables now
differ by command: `run`/`ask` resolve them through the full 5-tier `CliArgs` chain (CLI flag +
JSON key + env var + config file + default); `isolated` resolves them one-shot, env-var-only (no
CLI flag, JSON key, or config-file tier), consistent with `isolated`'s narrower parameter surface
elsewhere.

| Variable | Default | Type | Notes |
|----------|---------|------|-------|
| `CLR_GATE_DIR` | `/tmp/clr-gate` | path | Gate state directory; read by `gate_dir()` in `gate.rs`, called directly by `ps.rs`. No CLI flag/JSON/config tier for any command. |
| `CLR_GATE_POLL_SECS` | `30` | u64 | Poll interval between gate attempts; read by `gate_poll_secs()`/`gate_poll_secs_from()` in `gate_limits.rs`; invalid values silently fall back to `30`. `run`/`ask`: also settable via `--gate-poll-secs` CLI flag, `"gate-poll-secs"` JSON key, `gate_poll_secs` config key. `isolated`: env var + default only. |
| `CLR_GATE_MAX_ATTEMPTS` | `1000` | u32 | Attempt limit before gate exhaustion; read by `gate_max_attempts()`/`gate_max_attempts_from()` in `gate_limits.rs`; invalid values silently fall back to `1000`. `run`/`ask`: also settable via `--gate-max-attempts` CLI flag, `"gate-max-attempts"` JSON key, `gate_max_attempts` config key. `isolated`: env var + default only. |
| `CLR_GATE_STALE_SECS` | unset (`None`) | u64, optional | Staleness threshold for reclaiming a live-but-stalled slot owner; read by `gate_stale_secs()`/`gate_stale_secs_from()` in `gate_limits.rs`; unset or invalid values resolve to `None` (feature off) — a live owner denies unconditionally, exactly as before this variable existed; never a numeric fallback (BUG-400). The resolved on/off state is announced once per waiting gate entry in the `gate-deadline` line's `stale-reclaim` segment (BUG-481). `run`/`ask`: also settable via `--gate-stale-secs` CLI flag, `"gate-stale-secs"` JSON key, `gate_stale_secs` config key. `isolated`: env var + default only. |
| `CLR_REMAINING_TIMEOUT_SECS` | unset (`None`) | u64, optional | Remaining external timeout budget (seconds), set by a wrapping job runner before spawning `clr` — not by an operator configuring `clr` itself; clamps the gate's effective attempt ceiling to `floor(remaining / poll_secs).max(1)` so gate-wait cannot outlive the external deadline. Read by `effective_gate_attempts()` in `gate_limits.rs`. Env-var-only for ALL commands (no CLI flag, JSON key, or config tier — deliberately 1-tier, unlike the 3 knobs above). Unset or unparseable resolves to `None` (clamp off); the resolution state (off-unset / off-unparseable with raw value / nonlimiting / engaged) is announced once per waiting gate entry via the `gate-deadline` stderr line (BUG-481). See [param/085_gate_remaining_timeout_secs.md](param/085_gate_remaining_timeout_secs.md). |

**`CLR_GATE_DIR`:** Overrides the default gate state directory used by `gate.rs` (write) and
`ps.rs` (read). When a `clr` process is blocked at the `--max-sessions` concurrency gate,
`gate.rs` writes a JSON state file to `$CLR_GATE_DIR/{pid}.json`. `clr ps` reads those files
to populate the queued CLR processes table. Primary use: test isolation — override in tests
to point at a temp dir, preventing cross-test contamination from real gate files in
`/tmp/clr-gate/`.

**`CLR_GATE_POLL_SECS` / `CLR_GATE_MAX_ATTEMPTS` — `run`/`ask` (5-tier):** For `run` and `ask`,
these resolve through the same 5-level chain as any other `CliArgs` field: `--gate-poll-secs`/
`--gate-max-attempts` CLI flag > `"gate-poll-secs"`/`"gate-max-attempts"` JSON key (`--args-file`)
> `CLR_GATE_POLL_SECS`/`CLR_GATE_MAX_ATTEMPTS` env var > `gate_poll_secs`/`gate_max_attempts`
config-file key > built-in default (30s / 1000). `clr` sleeps `poll_secs` between attempts but
**not after the final attempt** — an `N`-attempt sequence elapses `(N-1) * poll_secs` seconds
before the gate-exhaustion path fires, since there is no reason to sleep immediately before giving
up. Exhaustion is then subject to further Runner-class retry via `--retry-on-runner`/
`--retry-override` (see [param/033_max_sessions.md](param/033_max_sessions.md) and
[param/054_retry_override.md](param/054_retry_override.md)) before `clr` actually exits. Primary
use: automation pipelines that want the gate to fail fast instead of waiting up to ~500 minutes
(999 x 30s) for the production defaults.

```sh
clr --max-sessions 1 --gate-poll-secs 5 --gate-max-attempts 12 --retry-override 0 "task"
# CLI-flag form: gate exhausts after ~55s (11 sleeps x 5s) instead of ~29970s (999 x 30s)
CLR_GATE_POLL_SECS=5 CLR_GATE_MAX_ATTEMPTS=12 clr --max-sessions 1 --retry-override 0 "task"
# env-var form: same effect; --retry-override 0 disables the runner-retry wrapper so
# exhaustion surfaces on the first pass
```

**`CLR_GATE_POLL_SECS` / `CLR_GATE_MAX_ATTEMPTS` — `isolated` (env-var-only):** `isolated`
resolves these 2 variables one-shot via direct `gate_poll_secs_from()`/`gate_max_attempts_from()`
calls inside `gate_isolated_session()` — no `--gate-poll-secs`/`--gate-max-attempts` CLI flag, no
JSON key, no config-file tier. `--max-sessions` for `isolated` is a 3-tier chain (CLI flag + `"max-sessions"` JSON key via
`--args-file` + `CLR_MAX_SESSIONS` env var — no config-file tier; see [param/033_max_sessions.md](param/033_max_sessions.md)).

**`CLR_GATE_STALE_SECS`:** Opt-in staleness threshold for reclaiming a slot from a live-but-stalled
owner (hung, deadlocked, or `SIGSTOP`ped — a process that never releases its slot but is not dead
either), checked in `acquire_slot()` alongside `pid_alive(owner)`. Unset by default: `is_stale` is
always `false`, so a live owner denies reclaim unconditionally, exactly as before this variable
existed. When set, a slot whose recorded owner is still alive but whose `since` timestamp exceeds
this many seconds becomes reclaim-eligible — it falls through into the same ticket-arbitrated
handoff a dead owner's slot already uses (no separate mechanism), closing the gap where a
hung-but-alive session could hold its slot forever with no escape hatch (see
`docs/invariant/012_gate_slot_atomicity.md` Provenance : BUG-400). Unlike `CLR_GATE_POLL_SECS` /
`CLR_GATE_MAX_ATTEMPTS`, an invalid value does **not** fall back to a numeric default — it resolves
to `None`, the same as unset, because there is no safe universal staleness threshold that would not
risk reclaiming a legitimately long-running session. For `run`/`ask` this resolves through the same
5-tier chain as the other 2 knobs (`--gate-stale-secs` CLI flag > `"gate-stale-secs"` JSON key >
`CLR_GATE_STALE_SECS` env var > `gate_stale_secs` config key > `None` default); for `isolated` it
remains env-var-only, same as `CLR_GATE_POLL_SECS`/`CLR_GATE_MAX_ATTEMPTS` above.

```sh
CLR_GATE_STALE_SECS=1800 clr --max-sessions 3 "task"
# a slot owner still alive after 30 minutes becomes reclaim-eligible instead of blocking
# indefinitely; a fresher owner (elapsed <= 1800s) is unaffected and still denies normally
```

**Commands affected:** `run`, `ask`, **and** `isolated` (`gate.rs` is now invoked from all three —
`isolated` previously bypassed the concurrency gate entirely; that gap is closed). `CLR_GATE_DIR`
is additionally read by `ps` for display.

**Precedence:** `CLR_GATE_DIR` has no precedence rule — always applied, no CLI flag/JSON/config
tier for any command. `CLR_GATE_POLL_SECS`/`CLR_GATE_MAX_ATTEMPTS`/`CLR_GATE_STALE_SECS` have a
full 5-level precedence chain for `run`/`ask` (see [config_param.md](config_param.md)); for
`isolated` they remain env-var + default only, with no competing tiers.

---

### Env Param 6: `CLAUDE_CODE_AUTO_COMPACT_WINDOW` — Injected Default

Set by `clr` before spawning any `claude` subprocess to cap the auto-compaction threshold at
400 000 tokens. This prevents extended-context models from accumulating a 1M-token context
window and triggering expensive compaction late in long sessions.

- **Type:** integer (tokens)
- **Injected value:** `400 000` (all 5 running commands: `run`, `ask`, `topic`, `isolated`, `refresh`)
- **Available since:** Claude Code v2.1.75 (2026-03-13)
- **Mechanism:** injected via `ClaudeCommand::new()` default in `claude_runner_core/src/command/mod.rs`
- **Scope:** `claude` subprocess only; not read by `clr` itself
- **Opt-out:** `--no-compact-window` / `CLR_NO_COMPACT_WINDOW=1` — suppresses injection; subprocess inherits caller env or uses model native window

**Effect:** When the subprocess conversation approaches this token count (as a percentage governed
by `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`), Claude Code compacts the context automatically. The
injected 400k cap prevents runaway context growth on extended-context models (e.g., 1M-window
Opus), without affecting the hard per-turn output limit set by `CLAUDE_CODE_MAX_OUTPUT_TOKENS`.

**Limitation:** Only meaningful for multi-turn interactive sessions that accumulate context.
Single-turn `--print` mode runs never trigger compaction regardless of this setting, because
context does not persist between invocations.

| Variable | Injected value | Opt-out | Notes |
|----------|----------------|---------|-------|
| `CLAUDE_CODE_AUTO_COMPACT_WINDOW` | `400 000` | `--no-compact-window` / `CLR_NO_COMPACT_WINDOW` | Caps compaction threshold, not hard context |

**Cross-reference:** `contract/claude_code/docs/param/074_auto_compact_window.md` — canonical
parameter spec (type, default, since, description, behavioral contract).

---

### Env Param 7: `CLR_CONFIG_DIR` — Config File Discovery

Overrides the directory holding clr's user-level `config.toml`, for every tool that reads
or writes that file. Mirrors the `CLR_GATE_DIR` pattern (Env Param 5): a test-injection
point, not a user-facing feature in its own right.

- **Type:** directory path (string)
- **Default:** `$HOME/.clr`
- **Commands affected:**
  - `run` / `ask` / `topic`: the config tier (`load_config()`, called from `dispatch_run()`)
  - `isolated`: the default-model lookup (`resolve_isolated_default_model()`)
  - `clp .model scope::subprocess`, `clp .provider.select`, and `clp .usage`'s Gate 10

  Project-level `.clr.toml` discovery in the current directory is unaffected for
  `run`/`ask`/`topic`. For `isolated`, it is unaffected only when a user tier also resolves
  (`CLR_CONFIG_DIR` or `HOME` set and non-empty) — with neither, `resolve_isolated_default_model()`
  returns before checking project `.clr.toml` at all. With `HOME` unset that predates BUG-007;
  with `HOME` empty BUG-007's fix introduced it (an empty `HOME` used to give a cwd-relative
  user path). Left open under decision D-14.
- **Mechanism:** `claude_runner_core::user_config_path()` is the one resolver all of them
  call (BUG-007, BUG-560):
  - a non-empty value gives `$CLR_CONFIG_DIR/config.toml`;
  - otherwise a non-empty `HOME` gives `$HOME/.clr/config.toml`;
  - with neither there's no user tier. `clr` reads none, and clp's config commands exit 2
    naming both variables. There's no cwd-relative fallback.
- **Primary use:** test isolation — override in tests to point user-level config discovery
  at a temp dir, preventing cross-test contamination from a real `~/.clr/config.toml`
- **Verify:** `CLR_CONFIG_DIR=/tmp/c clp .model scope::subprocess` prints
  `scope: subprocess (/tmp/c/config.toml)`, and `clr isolated --creds <creds> --dry-run x`
  previews the `model` set in that file.

| Variable | Default | Type | Notes |
|----------|---------|------|-------|
| `CLR_CONFIG_DIR` | `$HOME/.clr` | path | Relocates the user-level `config.toml` for `run`/`ask`/`topic`, `isolated` and clp's config commands alike; project `.clr.toml` discovery is separate and unaffected for `run`/`ask`/`topic` — for `isolated`, only when a user tier also resolves |

**No precedence rule** — this variable is always applied (there is no corresponding CLI flag).

**Full parameter list, TOML key reference, and the config-file precedence tier itself:**
see [config_param.md](config_param.md).

---

### Env Param 8: `CLAUDE_CODE_BASH_TIMEOUT` — Injected Default

Set by `clr` before spawning any `claude` subprocess. Raises the default
per-command Bash tool timeout from the binary's own 2-minute default to 1 hour.

- **Type:** integer (milliseconds)
- **Injected value:** `3 600 000` (1 hour) — field `bash_default_timeout_ms` in `ClaudeCommand::new()`
- **Binary default (unset):** `120 000` (2 minutes)
- **Mechanism:** injected via `env_pairs()` in `claude_runner_core/src/command/mod.rs`
- **Scope:** subprocess-only; not read by `clr` itself
- **Rationale (source comment):** standard 2-minute default causes premature
  timeout in real automation workflows

| Variable | Injected value | Binary default | Opt-out |
|----------|-----------------|-----------------|---------|
| `CLAUDE_CODE_BASH_TIMEOUT` | `3 600 000` | `120 000` | none exposed — always injected |

**Cross-reference:** `contract/claude_code/docs/param/013_bash_timeout.md` — canonical parameter spec.

---

### Env Param 9: `CLAUDE_CODE_BASH_MAX_TIMEOUT` — Injected Default

Set by `clr` before spawning any `claude` subprocess. Raises the ceiling on
model-requested Bash timeouts from the binary's own 10-minute default to 2 hours.

- **Type:** integer (milliseconds)
- **Injected value:** `7 200 000` (2 hours) — field `bash_max_timeout_ms` in `ClaudeCommand::new()`
- **Binary default (unset):** `600 000` (10 minutes)
- **Mechanism:** injected via `env_pairs()` in `claude_runner_core/src/command/mod.rs`
- **Scope:** subprocess-only; not read by `clr` itself

| Variable | Injected value | Binary default | Opt-out |
|----------|-----------------|-----------------|---------|
| `CLAUDE_CODE_BASH_MAX_TIMEOUT` | `7 200 000` | `600 000` | none exposed — always injected |

**Cross-reference:** `contract/claude_code/docs/param/012_bash_max_timeout.md` — canonical parameter spec.

---

### Env Param 10: `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS` — Injected Default

Set by `clr` before spawning any `claude` subprocess in print mode. Disables
the binary's own internal ceiling-exceeded sweep for outstanding background
tasks.

- **Type:** integer (milliseconds)
- **Injected value:** `0` — field `print_bg_wait_ceiling_ms` in `ClaudeCommand::new()`
- **Binary default (unset):** `600 000` (10 minutes)
- **Mechanism:** injected via `env_pairs()` in `claude_runner_core/src/command/mod.rs`
- **Scope:** subprocess-only; not read by `clr` itself

**What `0` actually does (do not assume "exit immediately"):** the binary's
internal `ceilingExceeded` computation requires the ceiling to be `> 0` as a
precondition — `0` fails that guard permanently, which disables the
ceiling-based forced sweep rather than triggering it instantly. See
`contract/claude_code/docs/param/131_print_bg_wait_ceiling_ms.md` for the
full decompiled evidence, and `docs/claude_code_background_task_env_vars.md`
(repo root) for independent, empirically-tested (live-process) confirmation
that `0` behaves as "wait indefinitely" for this path. A separate, fixed
~5-second grace period governs plain background Bash tasks regardless of
this setting.

**Relationship to clr's own timeout layer:** this is an *inner* layer —
claude's own internal wait logic for background work during its print-mode
wind-down. It is independent of clr's *outer* layer:
[`run_print_mode()`'s watchdog](../invariant/007_print_mode_timeout.md)
(`DEFAULT_PRINT_TIMEOUT_SECS = 0` since TSK-503 — armed only by an expressed
`--timeout`/`CLR_TIMEOUT`), which when armed unconditionally kills the entire
`claude` subprocess at the deadline regardless of what the inner ceiling is
doing. Setting `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` does not touch an
expressed outer bound — a long-running background agent can still be killed
by an expressed outer watchdog even though the inner ceiling has been
neutralized. Since TSK-503 the layers agree by default: with nothing
expressed, neither imposes a deadline.

| Variable | Injected value | Binary default | Opt-out |
|----------|-----------------|-----------------|---------|
| `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS` | `0` | `600 000` | none exposed — clr's outer bound is off by default too (TSK-503); an expressed `--timeout`/`CLR_TIMEOUT` arms it |

**Cross-reference:** `contract/claude_code/docs/param/131_print_bg_wait_ceiling_ms.md`
— canonical parameter spec (includes the corrected `ra>0` guard evidence).
[`invariant/007_print_mode_timeout.md`](../invariant/007_print_mode_timeout.md)
— clr's own outer watchdog, the more likely cause of "background work
dropped before finishing" for genuinely long-running tasks.

### Env Param 11: `CLR_QUERY_DIR` — Query Session Socket Directory

Runtime configuration override for the `clr query` command's Unix domain socket
directory (`query.rs`). No corresponding CLI flag or `--args-file` JSON key —
env-var-only, matching the `CLR_GATE_DIR` precedent (Env Param 5).

| Variable | Default | Type | Notes |
|----------|---------|------|-------|
| `CLR_QUERY_DIR` | `<temp-dir>/clr-query` | path | Query session socket directory; read by `query_dir()` in `query.rs` |

**`CLR_QUERY_DIR`:** Overrides the default directory where each query session's daemon
binds its `<pid>.sock` Unix domain socket. A query session's start form
(`clr query "<message>"`) creates the directory and binds the socket before printing the
session's PID; the dispatch form (`clr query <pid> <method>`) connects to
`$CLR_QUERY_DIR/<pid>.sock`. Primary use: test isolation — override in tests to point at
a temp dir, preventing cross-test contamination from real query sockets in the default
system temp directory.

```sh
CLR_QUERY_DIR=/tmp/my-test-query-dir clr query "task" &
# daemon binds /tmp/my-test-query-dir/<pid>.sock instead of <temp-dir>/clr-query/<pid>.sock
```

**Commands affected:** `query` only (`query_dir()` is invoked only from `query.rs`'s start
and dispatch forms, plus the liveness watchdog's socket cleanup).

**No precedence rule** — always applied; there is no corresponding CLI flag or JSON key.

---

### Env Param 12: `CLR_TOPIC_HOME` — Global Topic Home

Runtime configuration override for the base directory `--global` resolves to
(`claude_topic_core::identity::topic_home()`). No corresponding CLI flag or `--args-file` JSON key —
env-var-only, matching the `CLR_GATE_DIR` precedent (Env Param 5).

| Variable | Default | Type | Notes |
|----------|---------|------|-------|
| `CLR_TOPIC_HOME` | `<temp-dir>/clr-topic` | path | Base for `--global` topic directories; read by `topic_home()` in `claude_topic_core::identity` |

**`CLR_TOPIC_HOME`:** Chooses *where* the global topic home is; [`CLR_GLOBAL`](param/087_global.md)
(Env Param 1, #65) chooses *whether* it is used at all. Empty or unset falls back to
`<system temp dir>/clr-topic`. Because most systems clear the temp dir on reboot, set this
explicitly for topics that must survive one.

```sh
CLR_TOPIC_HOME=~/.clr/topic clr --global --topic notes "Jot this down"
# effective dir = ~/.clr/topic/-notes instead of <temp-dir>/clr-topic/-notes

CLR_TOPIC_HOME=~/.clr/topic clr topics --global --path notes
# ~/.clr/topic/-notes
```

**Commands affected:** `run`, `ask`, `topic`, `topics` — every consumer of
`claude_topic_core::topic_base()`, and only when `--global` is in effect.

**No precedence rule** — always applied when `--global` is in effect; there is no
corresponding CLI flag or JSON key. An explicit `--dir` bypasses it entirely by outranking
`--global` itself.

---

### Env Param 13: `CLR_TOPIC_REGISTRY_DIR` — Fork-Topic Name Registry Root

Runtime configuration override for where fork-mode topic names are recorded
(`claude_topic_core::registry`). No corresponding CLI flag or `--args-file` JSON
key — env-var-only, matching the `CLR_TOPIC_HOME` precedent (Env Param 12).

| Variable | Default | Type | Notes |
|----------|---------|------|-------|
| `CLR_TOPIC_REGISTRY_DIR` | `~/.clr/topics/` (relative `.clr/topics` when HOME unset) | path | Root holding one plain-text file per base directory (named by the base's storage encoding), one fork-topic name per line |

**Why it exists:** a fork-mode topic's session identity is `UUIDv5( canonical base, name )` —
one-way, so `clr topics` cannot recover names from session files. The registry is the name
side-channel. It is a convenience index, never an authority: recording is append-if-missing
and warn-never-fatal (a failed write cannot break the run that triggered it), and the
authoritative existence signal for a fork topic remains its session file.

```sh
CLR_TOPIC_REGISTRY_DIR=/srv/clr-registry clr --topic x "task"
# records "x" in /srv/clr-registry/<encoded-base> instead of ~/.clr/topics/<encoded-base>

CLR_TOPIC_REGISTRY_DIR=/srv/clr-registry clr topics
# lists fork topics from the same override
```

**Commands affected:** `run`, `ask`, `topic` (recording, on real fork-mode runs only —
dry-run never writes), and `topics` (listing). `topics --file` does NOT read it — the
name → file mapping is pure UUIDv5 computation.

**No precedence rule** — read directly wherever the registry is touched; there is no
CLI flag or JSON key tier above it.
