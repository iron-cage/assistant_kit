# CLI Parameter: --no-project-config

Skip the working directory's `.clr.toml` project-level config file for this run; the
user-level `config.toml` (and every higher-precedence tier) still applies unchanged. Use
this when the working directory is untrusted — such as a reviewed pull request's clone —
and the caller doesn't want that directory's own config overriding their own.

- **Type:** bool
- **Default:** false
- **Command:** [`run`](../command/01_run.md)
- **Validation:** none — a plain presence/absence switch
- **Env:** `CLR_NO_PROJECT_CONFIG` (bool: `"1"` or `"true"`; applied only when `--no-project-config` absent from CLI)

```sh
clr "task" --no-project-config           # skip cwd's .clr.toml; user config.toml still applies
CLR_NO_PROJECT_CONFIG=1 clr "task"       # env var fallback
```

**Effect:** `discover_config_paths()` resolves the project path to `None` outright,
regardless of whether `.clr.toml` exists in the working directory — the file is never
read, not merely read-then-discarded. The user tier (`$CLR_CONFIG_DIR`/`$HOME/.clr`) and
every higher-precedence tier (CLI flags, `--args-file`/stdin JSON, other `CLR_*` env vars)
are completely unaffected. See [config_param.md § Discovery & Precedence](../config_param.md#discovery--precedence).

**Not a config-file key itself:** a file can't decide whether it is read — exposing this
switch as a `.clr.toml`/`config.toml` key would be self-referential and is not supported.

### Referenced Type

| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| bool | Primitive | bool | present/absent |

### Referenced Parameter Groups

*None — `--no-project-config` is not a member of any parameter group (it's a `clr`-internal
config-loading switch, never forwarded to the claude subprocess).*

### Referenced Commands

| # | Command | Default | Notes |
|---|---------|---------|-------|
| 1 | [`run`](../command/01_run.md) | false | — |
| 5 | [`ask`](../command/05_ask.md) | false | — |
| 11 | [`topic`](../command/11_topic.md) | false | Identical to `ask`; delegates to `run`'s handler |

Not available on `isolated`/`refresh`: neither participates in the config-file tier at all
(`config_param.md`'s `## Not Configurable` note) — out of scope for BUG-595.
