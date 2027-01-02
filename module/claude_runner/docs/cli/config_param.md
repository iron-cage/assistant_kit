# CLI: Config File Parameters

### Scope

- **Purpose**: Document the config-file parameter tier (`~/.clr/config.toml` user-level, `.clr.toml` project-level) — the 4th of 5 levels in the CLI parameter resolution chain.
- **Responsibility**: Specify the eligible parameter set, TOML key names, file discovery rules, precedence, and error handling.
- **In Scope**: `ConfigDefaults` eligible-parameter enumeration, TOML key reference, discovery order (project > user), `CLR_CONFIG_DIR` test-injection override, example `config.toml`, error handling (malformed TOML, missing file, unknown key), provider-gate suppression of the two model keys ([Provider Gate](#provider-gate)).
- **Out of Scope**: CLI parameter semantics (→ `param/`), `CLR_*` env var fallbacks (→ [003_env_param.md](003_env_param.md)), JSON `--args-file` config (→ [../feature/004_json_config.md](../feature/004_json_config.md)), `isolated`/`refresh`/`ps` participation in the `ConfigDefaults` tier (not implemented — separate dispatch paths, revisit only if a concrete need arises).

**One narrow exception, easy to misread as a contradiction:** `isolated` never goes through `load_config()`/`apply_config_defaults()` — the mechanism this document specifies — but it does read the same two files for exactly one key. When no model is set by the CLI flag, by an `--args-file` `"model"` key, or by `CLR_MODEL`, `resolve_isolated_default_model()` (`claude_runner_core::isolated`) reads `model` from project `.clr.toml`, then the user `config.toml` (the same file this tier reads, `CLR_CONFIG_DIR` included), via a separate `get_tiered()` lookup that bypasses `ConfigDefaults`. The practical effect is that `isolated --model` resolves through the same 5 *levels* as `run`/`ask`, reaching level 4 by a different route; level 5 is the same built-in `DEFAULT_MODEL` (`claude-sonnet-5`) for all three. There are two differences. The main one: `run`/`ask`/`topic` withhold levels 4–5 on a non-anthropic seat ([Provider Gate](#provider-gate)), `isolated` never does. So "`isolated` has no config-file tier" is true of the tier defined here and false as a statement about the files; state which one is meant. The second, narrower one: when neither `CLR_CONFIG_DIR` nor `HOME` resolves to a user tier, `resolve_isolated_default_model()` returns early (`user_config_path()?`) and never reaches the project `.clr.toml` check either — `isolated` ends up reading neither file. `run`/`ask`/`topic`'s `discover_config_paths()` checks project and user independently, so they still read project `.clr.toml` in that same environment. With `HOME` unset this predates BUG-007's fix. With `HOME` set but empty it's new with that fix: before it, `isolated` built a cwd-relative `.clr/config.toml` and still read the project file. BUG-007's fix kept the early return; decision D-14 (whether `isolated` gets a real config tier) would settle it. `refresh` touches neither: it pins `REFRESH_DEFAULT_MODEL`. See [parity/001_run_ask_isolated.md](parity/001_run_ask_isolated.md) for the full three-way model cascade comparison. The project-file read is pinned by a regression test — `tests/isolated_defaults_test.rs` writes `model = "cfg-pinned-model"` into a temp-dir `.clr.toml` and asserts the `--dry-run` preview passes `--model cfg-pinned-model` (Fix(BUG-485)); run `./verb/test_only bug485` to see it pass. The user-file read, `CLR_CONFIG_DIR` included, is pinned by that file's `bug007` test and by `claude_runner_core`'s lookup tests (see [`CLR_CONFIG_DIR`](#clr_config_dir)). To watch the same resolution by hand: `printf 'model = "cfg-pinned-model"\n' > .clr.toml && clr isolated --creds <creds> --dry-run` prints `--model cfg-pinned-model`, and adding `--model sonnet` overrides it.

### Discovery & Precedence

`clr run` / `clr ask` read config defaults from up to two TOML files, in `load_config()` (`src/cli/config.rs`), called from `dispatch_run()` immediately after `apply_env_vars()`. `clr topic` shares this same code path (it delegates to `run`'s handler):

1. **Project-level**: `.clr.toml` in the current working directory
2. **User-level**: `config.toml` under `$CLR_CONFIG_DIR` (if set and non-empty), else `$HOME/.clr` (if `HOME` is set and non-empty), else none. The path comes from `claude_runner_core::user_config_path()`, the same resolver `isolated` and clp use (see [`CLR_CONFIG_DIR`](#clr_config_dir))

Both files are optional. A missing file at either location is silently treated as empty — no error. When both files set the same key, **the project file wins**. Merging happens on raw TOML tables before the typed deserialize step, so an absent key is never confused with an explicit `false` for `bool` fields.

**Turning the project file off (BUG-595):** `--no-project-config` / `CLR_NO_PROJECT_CONFIG` make `discover_config_paths()` resolve the project path to `None` outright — the file is never read, not merely read-then-discarded — for a run started in a working directory the caller doesn't trust (e.g. a reviewed pull request's clone). The user tier and every higher-precedence tier are completely unaffected; without the opt-out, nothing changes and the project file still wins as above. See [param/096_no_project_config.md](param/096_no_project_config.md). There is no analogous opt-out for the user tier itself — `config.toml` is the user's own file, not one a working directory can impose.

```sh
printf 'model = "model-from-the-clone"\n' > .clr.toml
clr --dry-run "task"                       # project file applies: --model model-from-the-clone
clr --no-project-config --dry-run "task"   # project file skipped: falls through to the user tier / built-in default
```

**Full 5-level precedence chain:**

1. CLI flag (wins unconditionally when provided)
2. `--args-file` / `CLR_ARGS_FILE` JSON config (see [../feature/004_json_config.md](../feature/004_json_config.md))
3. `CLR_*` env var (see [003_env_param.md](003_env_param.md))
4. **Config file** — project `.clr.toml`, then user `config.toml` (this document)
5. Built-in default — for `model`, `DEFAULT_MODEL` (`claude-sonnet-5`), filled inside `apply_config_defaults()` together with level 4 and withheld with it by the [Provider Gate](#provider-gate)

A config-file value is applied only when the corresponding field is still unset after levels 1–3 — the exact same fill-only-if-unset guard used by `apply_env_vars()` and JSON config application.

**Profile tier (sits between level 3 and level 4):** `apply_profile_defaults()` (`src/cli/config.rs`), called from `dispatch_run()` immediately after the profile tier's own predecessor (`apply_env_vars()`) and immediately before `load_config()`/`apply_config_defaults()` above, fills `model`/`effort` from a named profile in `.clr.yaml` (project, ancestor walk-up from cwd stopping at `.git`/`$HOME`) or `config.yaml` (user, same `$CLR_CONFIG_DIR`/`$HOME/.clr` tiering as `config.toml`). The profile is selected by [`--profile`/`CLR_PROFILE`](param/097_profile.md) if set, else by the mode-specific `default_profile.print`/`default_profile.interactive` pointer in the same files. Because it runs before level 4 but fills the same fields with the same fill-only-if-unset guard, a profile's `model`/`effort` take priority over the flat config-file tier per-field while still falling through to it for anything the profile itself leaves unset. `model` is withheld by the same [Provider Gate](#provider-gate) as level 4's; `effort` is never gated, matching level 4. See [`feature/007_yaml_global_config.md`](feature/007_yaml_global_config.md) for the full mechanism and `claude_profile`'s `.profile.*` commands for managing profiles — this document's 41-parameter table below is the flat config-file tier only; profile fields are a separate, narrower set (`model`/`effort`/`provider`) managed through its own commands, not through `.clr.toml`/`config.toml` keys.

**Discovery:** Use `--dry-run` or `--trace` to see effective values after config-file application — no `--dry-run`-specific code exists for this tier; it is a natural consequence of `apply_config_defaults()` running before the existing dry-run print step.

```sh
echo 'model = "claude-opus-4-8"' > .clr.toml
clr --dry-run "task"                 # shows: claude --model claude-opus-4-8 ...
clr --model sonnet --dry-run "task"  # CLI wins; config value ignored
```

### Eligibility Rule

A parameter qualifies for the config-file tier if its value is a stable, repeatable-choice default — the kind of setting a user or project would want to set once and reuse across invocations. A parameter is excluded if its value is inherently specific to a single invocation (see [Not Configurable](#not-configurable) below). The eligible set is a closed, explicitly enumerated list (this document) — not automatically every `CliArgs` field.

### Eligible Parameters (41 total)

TOML keys are **snake_case**, matching `ConfigDefaults` struct field names exactly (unlike JSON `--args-file` keys, which are kebab-case matching CLI flag names).

**Model and Effort**

| TOML Key | CLI Flag | CLR_* Env Var | Type | Notes |
|----------|----------|---------------|------|-------|
| `model` | [`--model`](param/003_model.md) | `CLR_MODEL` | string | Ignored while the seat's env block pins `ANTHROPIC_MODEL` — see [Provider Gate](#provider-gate) |
| `max_tokens` | [`--max-tokens`](param/009_max_tokens.md) | `CLR_MAX_TOKENS` | u32 | |
| `effort` | [`--effort`](param/017_effort.md) | `CLR_EFFORT` | string | Parsed as `EffortLevel` (`low`/`medium`/`high`/`max`); invalid values silently ignored |
| `no_effort_max` | [`--no-effort-max`](param/018_no_effort_max.md) | `CLR_NO_EFFORT_MAX` | bool | |
| `fallback_model` | [`--fallback-model`](param/067_fallback_model.md) | `CLR_FALLBACK_MODEL` | string | Ignored while the seat's env block pins `ANTHROPIC_MODEL` — see [Provider Gate](#provider-gate) |

**Concurrency**

| TOML Key | CLI Flag | CLR_* Env Var | Type | Notes |
|----------|----------|---------------|------|-------|
| `max_sessions` | [`--max-sessions`](param/033_max_sessions.md) | `CLR_MAX_SESSIONS` | u32 | |
| `gate_poll_secs` | [`--gate-poll-secs`](param/033_max_sessions.md) | `CLR_GATE_POLL_SECS` | u64 | Poll interval between gate attempts; default 30. `run`/`ask`/`topic` only — `isolated` stays env-var-only |
| `gate_max_attempts` | [`--gate-max-attempts`](param/033_max_sessions.md) | `CLR_GATE_MAX_ATTEMPTS` | u32 | Attempt limit before gate exhaustion; default 1000. `run`/`ask`/`topic` only — `isolated` stays env-var-only |
| `gate_stale_secs` | [`--gate-stale-secs`](param/033_max_sessions.md) | `CLR_GATE_STALE_SECS` | u64 | Staleness threshold for reclaiming a stalled slot; unset by default (`None`). `run`/`ask`/`topic` only — `isolated` stays env-var-only |

**Retry — Tier 2 (per-class)**

| TOML Key | CLI Flag | CLR_* Env Var | Type |
|----------|----------|---------------|------|
| `retry_on_transient` | [`--retry-on-transient`](param/034_retry_on_transient.md) | `CLR_RETRY_ON_TRANSIENT` | u8 |
| `transient_delay` | [`--transient-delay`](param/035_transient_delay.md) | `CLR_TRANSIENT_DELAY` | u32 |
| `retry_on_account` | [`--retry-on-account`](param/040_retry_on_account.md) | `CLR_RETRY_ON_ACCOUNT` | u8 |
| `account_delay` | [`--account-delay`](param/041_account_delay.md) | `CLR_ACCOUNT_DELAY` | u32 |
| `retry_on_auth` | [`--retry-on-auth`](param/042_retry_on_auth.md) | `CLR_RETRY_ON_AUTH` | u8 |
| `auth_delay` | [`--auth-delay`](param/043_auth_delay.md) | `CLR_AUTH_DELAY` | u32 |
| `retry_on_service` | [`--retry-on-service`](param/044_retry_on_service.md) | `CLR_RETRY_ON_SERVICE` | u8 |
| `service_delay` | [`--service-delay`](param/045_service_delay.md) | `CLR_SERVICE_DELAY` | u32 |
| `retry_on_process` | [`--retry-on-process`](param/046_retry_on_process.md) | `CLR_RETRY_ON_PROCESS` | u8 |
| `process_delay` | [`--process-delay`](param/047_process_delay.md) | `CLR_PROCESS_DELAY` | u32 |
| `retry_on_validation` | [`--retry-on-validation`](param/048_retry_on_validation.md) | `CLR_RETRY_ON_VALIDATION` | u8 |
| `validation_delay` | [`--validation-delay`](param/049_validation_delay.md) | `CLR_VALIDATION_DELAY` | u32 |
| `retry_on_runner` | [`--retry-on-runner`](param/050_retry_on_runner.md) | `CLR_RETRY_ON_RUNNER` | u8 |
| `runner_delay` | [`--runner-delay`](param/051_runner_delay.md) | `CLR_RUNNER_DELAY` | u32 |
| `retry_on_unknown` | [`--retry-on-unknown`](param/052_retry_on_unknown.md) | `CLR_RETRY_ON_UNKNOWN` | u8 |
| `unknown_delay` | [`--unknown-delay`](param/053_unknown_delay.md) | `CLR_UNKNOWN_DELAY` | u32 |

**Retry — Tier 1 (override) and Tier 3 (default)**

| TOML Key | CLI Flag | CLR_* Env Var | Type | Notes |
|----------|----------|---------------|------|-------|
| `retry_override` | [`--retry-override`](param/054_retry_override.md) | `CLR_RETRY_OVERRIDE` | u8 | Forces retry count for all error classes |
| `retry_override_delay` | [`--retry-override-delay`](param/055_retry_override_delay.md) | `CLR_RETRY_OVERRIDE_DELAY` | u32 | Forces delay for all error classes |
| `retry_default` | [`--retry-default`](param/056_retry_default.md) | `CLR_RETRY_DEFAULT` | u8 | Fallback retry count for all unset classes |
| `retry_default_delay` | [`--retry-default-delay`](param/057_retry_default_delay.md) | `CLR_RETRY_DEFAULT_DELAY` | u32 | Fallback delay for all unset classes |

**Timeout**

| TOML Key | CLI Flag | CLR_* Env Var | Type |
|----------|----------|---------------|------|
| `timeout` | [`--timeout`](param/036_timeout.md) | `CLR_TIMEOUT` | u32 |

**Output**

| TOML Key | CLI Flag | CLR_* Env Var | Type | Notes |
|----------|----------|---------------|------|-------|
| `output_style` | [`--output-style`](param/070_output_style.md) | `CLR_OUTPUT_STYLE` | string | `summary`/`raw`; invalid values exit 1 |
| `summary_fields` | [`--summary-fields`](param/071_summary_fields.md) | `CLR_SUMMARY_FIELDS` | string | Preset name or comma-separated field whitelist; invalid values exit 1 |
| `quiet` | [`--quiet`](param/074_quiet.md) | `CLR_QUIET` | bool | |

**Journal**

| TOML Key | CLI Flag | CLR_* Env Var | Type | Notes |
|----------|----------|---------------|------|-------|
| `journal` | [`--journal`](param/072_journal.md) | `CLR_JOURNAL` | string | `full`/`meta`/`off`; invalid values exit 1 |
| `journal_dir` | [`--journal-dir`](param/073_journal_dir.md) | `CLR_JOURNAL_DIR` | string | |

**Session Behavior**

| TOML Key | CLI Flag | CLR_* Env Var | Type | Notes |
|----------|----------|---------------|------|-------|
| `no_chrome` | [`--no-chrome`](param/021_no_chrome.md) | `CLR_NO_CHROME` | bool | |
| `no_persist` | [`--no-persist`](param/022_no_persist.md) | `CLR_NO_PERSIST` | bool | |
| `no_compact_window` | [`--no-compact-window`](param/077_no_compact_window.md) | `CLR_NO_COMPACT_WINDOW` | bool | Suppresses `CLAUDE_CODE_AUTO_COMPACT_WINDOW` injection |

**Tools and Budget**

| TOML Key | CLI Flag | CLR_* Env Var | Type | Notes |
|----------|----------|---------------|------|-------|
| `allowed_tools` | [`--allowed-tools`](param/063_allowed_tools.md) | `CLR_ALLOWED_TOOLS` | string | Forwarded as-is to claude |
| `disallowed_tools` | [`--disallowed-tools`](param/064_disallowed_tools.md) | `CLR_DISALLOWED_TOOLS` | string | Forwarded as-is to claude |
| `max_budget_usd` | [`--max-budget-usd`](param/065_max_budget_usd.md) | `CLR_MAX_BUDGET_USD` | string | Forwarded as-is to claude; no parse validation |

### Not Configurable

The following categories of `CliArgs` fields are excluded by the Eligibility Rule — they are inherently specific to a single invocation, not stable repeatable defaults:

| Category | Examples | Reason |
|----------|----------|--------|
| Positional message | `[MESSAGE]` | The task text itself; never a default |
| File I/O paths | `--file`, `--output-file`, `--mcp-config`, `--json-schema` | Path is specific to one invocation |
| One-shot behavior flags | `--dry-run`, `--new-session`, `--interactive`, `--trace` | Meaningless as a persistent default |
| Call-specific values | `--expect`, `--expect-strategy`, `--topic`, `--topic-mode`, `--session-dir`, `--from`, `--keep-clone`, `--add-dir`, `--dir` | Tied to one task's working context |
| Meta and self-referential | `--help`, `--args-file` | `--help` exits before resolution; `--args-file` chaining is not supported |
| Security-sensitive | `--setting-sources`, `--no-project-config` | A project `.clr.toml` beats the user's `config.toml` on the same key (above) — a config key would let the directory under review turn either opt-out back on, defeating it; see [param/095_setting_sources.md](param/095_setting_sources.md) (BUG-594) and [param/096_no_project_config.md](param/096_no_project_config.md) (BUG-595). `--no-project-config` is additionally self-referential: a file can't decide whether it is read. |

All other `CliArgs` fields not listed in [Eligible Parameters](#eligible-parameters-41-total) above (e.g. `--verbose`, `--no-skip-permissions`, `--no-ultrathink`, `--keep-claudecode`, `--strip-fences`, `--system-prompt`, `--append-system-prompt`, `--output-format`, `--max-turns`) are simply not part of this task's scope — extending config-file coverage to additional parameters is a separate follow-up if a concrete need arises.

`isolated`, `refresh`, and `ps` don't take part in this tier — separate `CliArgs`-shaped structs and dispatch paths.
`refresh` and `ps` read no config file at all; `isolated` reads the `model` key through its own lookup (the exception at the top of this document).

### Provider Gate

The gate keys on the seat's **live routing state**: a non-empty `env.ANTHROPIC_MODEL` in `~/.claude/settings.json` — the block `clp .account.use` writes when activating a redirect account and removes when switching back to an anthropic one (Feature 071's transactional contract). While that block is live, `apply_config_defaults()` ignores the config tier's `model` and `fallback_model` keys, and withholds the level-5 built-in `DEFAULT_MODEL` too — no `--model` is emitted unless levels 1–3 set one. Rationale: a config-tier model would be promoted to an explicit `--model` flag — the strongest model source the claude binary knows — silently overriding that seat binding on every launch, and the built-in default would do exactly the same. Suppressing both restores the intended strength ordering: launcher defaults stay defaults.

The standing `provider` pin in `~/.clr/config.toml` (written by `clp .provider.select`) is **not** read by `clr` — it records standing rotation intent for `clp`, survives seat switch-backs by design, and therefore cannot stand in for per-launch routing state (BUG-548: keying the gate on the pin suppressed the config model on a fully-anthropic seat after a kimi→anthropic switch, and failed to suppress on a redirect seat activated without `.provider.select`). A `provider` key in a config file is treated like any unknown key: silently ignored.

Unaffected by the gate:

- Levels 1–3 (CLI `--model`/`--fallback-model`, `--args-file` JSON, `CLR_MODEL`/`CLR_FALLBACK_MODEL`) — explicit per-invocation intent still wins.
- Every non-model config key (`effort`, `max_sessions`, …) — applies as usual on any seat.
- `isolated`'s own `resolve_isolated_default_model()` lookup (the exception above): not gated (pinned by `tests/config_file_test.rs` T24); its `claude` runs under a temp `HOME` with no seat env block.
- `refresh` — pins `REFRESH_DEFAULT_MODEL`, reads no config.
- A profile's `provider` field (see [the profile tier note above](#discovery--precedence)): stored by `clp .profile.save` and returned by `claude_runner_core::read_profile_field`, but nothing in `clr`'s own resolution ever reads it — same rationale as the `provider` config key below, applied to the same field name in a different file.

With `--trace`, each ignored key is named on stderr with the live signal that caused it — e.g. `config model 'claude-opus-5-5' ignored (seat env pins ANTHROPIC_MODEL=kimi-k3)`. A withheld built-in default produces no note: only config keys that were actually set are reported.

Verify by hand (on a seat with a live redirect env block — check with the first command):

```sh
grep -o '"ANTHROPIC_MODEL"[^,}]*' ~/.claude/settings.json   # e.g. "ANTHROPIC_MODEL" : "kimi-k3"
printf 'model = "claude-opus-5-5"\n' > .clr.toml
clr --dry-run "task"                          # preview contains no --model (neither the config value nor the built-in default)
clr --trace --dry-run "task"                  # stderr: config model 'claude-opus-5-5' ignored (seat env pins ANTHROPIC_MODEL=kimi-k3)
clr --model claude-opus-4-8 --dry-run "task"  # CLI flag survives the gate
```

Counterpart (anthropic seat): after `clp .account.use <anthropic-account>` removes the env block, the same `.clr.toml` yields a preview **with** `--model claude-opus-5-5` and no trace note — the config tier applies again with no further action. Remove the `.clr.toml` and the preview shows the built-in `--model claude-sonnet-5` instead.

### Example `config.toml`

```toml
# ~/.clr/config.toml (user-level) or .clr.toml (project-level, cwd)
model = "claude-opus-4-8"
# A `provider` key (written by `clp .provider.select` for clp's rotation scoping)
# is ignored by clr like any unknown key — the model gate reads the live seat
# state in ~/.claude/settings.json instead (see Provider Gate).
max_sessions = 4
effort = "high"
timeout = 600
quiet = true
retry_on_transient = 3
transient_delay = 5
journal = "meta"
```

Project `.clr.toml` values win over user `config.toml` values on the same key; unrecognized keys (e.g. a typo, or a key from a newer `clr` version) are silently ignored.

### `CLR_CONFIG_DIR`

Test-injection override for user-level discovery only — mirrors the existing `CLR_GATE_DIR` pattern (Env Param 5) and is itself Env Param 7 in [003_env_param.md](003_env_param.md).
When set to a non-empty value, `config.toml` is looked up at `$CLR_CONFIG_DIR/config.toml` instead of `$HOME/.clr/config.toml`.
For `run`/`ask`/`topic`, project-level `.clr.toml` discovery in the current directory is unaffected.
For `isolated` it isn't quite: with `HOME` unset or empty, setting the override is what gives it a user tier, and so what lets it read project `.clr.toml` at all (see below).

Every reader and writer of the user file resolves it through `claude_runner_core::user_config_path()`.
They are this tier, `isolated`'s model lookup, clp's `.model scope::subprocess` and `.provider.select`, and clp `.usage`'s Gate 10, so the override moves them together.
With neither `CLR_CONFIG_DIR` nor `HOME` set to a non-empty value there's no user tier at all.
A `.clr/config.toml` under the current directory is never read in its place, and `isolated` then skips project `.clr.toml` too (see the `isolated` exception at the top of this document).
Pinned for `run` by `tests/config_file_test.rs` T10: with the override set, `HOME`'s `model` never applies.
T10 sets the override to directories whose `config.toml` sets `model`, sets only `effort`, is empty, holds only a comment or is missing, and to a directory that doesn't exist.
T23 pins `run` with no override and `HOME` unset or empty: no user tier, and no cwd `.clr/config.toml` read.
Pinned for `isolated` by `tests/isolated_defaults_test.rs`'s `bug007_isolated_dry_run_reads_user_tier_through_clr_config_dir` over T10's six directories: the preview never uses `HOME`'s file.
The lookup itself is pinned in `claude_runner_core`'s `tests/isolated_model_resolution_test.rs`: T8–T10 the override, T11 no user tier, T12 an override with no file or no directory.
T13 pins an empty override, which counts as unset, and T14 an override `config.toml` that sets no `model`.
That crate's `tests/config_path_test.rs` is the resolver's decision table.
Run `./verb/test_only t10_clr_config_dir t23_no_home bug007` here to see this crate's three pass.

### Error Handling

| Scenario | Behavior |
|----------|----------|
| File absent (either location) | Silently treated as empty — no error |
| Malformed TOML (present file) | `clr` exits 1; stderr names the offending file path |
| Unknown key (present, well-formed file) | Silently ignored; other recognized keys in the same file still apply |

### Sources

| File | Relationship |
|------|--------------|
| `../../src/cli/config.rs` | `ConfigDefaults`, `discover_config_paths()`, `load_config()`, `apply_config_defaults()` |
| `../../src/cli/mod.rs` | Call site — `dispatch_run()`, immediately after `apply_env_vars()` |

### Tests

| File | Relationship |
|------|--------------|
| `../../tests/config_file_test.rs` | T01–T25: precedence (CLI/JSON/env/config/default), project-over-user, `CLR_CONFIG_DIR` scope, malformed TOML, unknown key, dry-run reflection, invalid `output_style`/`journal`/`summary_fields` rejection, config-only `gate_poll_secs`/`gate_max_attempts` timing (T16), provider gate — live-env suppression, no-pin no-op, CLI-wins, trace note, stale-pin MRE (T17–T21, BUG-548), built-in default model withheld too (T22), no user tier and no cwd `.clr/config.toml` with no `CLR_CONFIG_DIR` and `HOME` unset or empty (T23, BUG-007), `isolated`'s config model not gated by a live seat env block (T24), `--no-project-config` / `CLR_NO_PROJECT_CONFIG` skip the project file while the user tier still applies (T25, BUG-595) |
