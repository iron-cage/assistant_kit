# CLI Parameter: --profile

Select a named profile (`model` + `effort`, optionally `provider`) from the project
`.clr.yaml` (ancestor walk-up from the current directory, stopping at `.git`/`$HOME`) or
user `config.yaml` (`$CLR_CONFIG_DIR`/`$HOME/.clr`). A profile's fields are applied with
the same precedence as the flat config-file tier — CLI flags and `--args-file`/`CLR_*` env
vars still win when explicitly set. See
[`feature/007_yaml_global_config.md`](../feature/007_yaml_global_config.md) for the
profile mechanism and `claude_profile`'s `.profile.*` commands for managing profiles.

- **Type:** string
- **Default:** none on the CLI itself — absent, the mode-specific `default_profile.print`/
  `default_profile.interactive` pointer is consulted instead (same files, same tiering)
- **Command:** [`run`](../command/01_run.md)
- **Validation:** the resolved name (explicit or from the default-profile pointer) must
  exist in at least one tier, or `clr` exits 1 naming the profiles that do exist
- **Env:** `CLR_PROFILE` (applied only when `--profile` absent from CLI)

```sh
clr "task" --profile fast              # use the "fast" profile's model/effort
CLR_PROFILE=deep clr "task"            # env var fallback
clr "task"                             # no --profile: default_profile.<mode> pointer, if set
```

**Effect:** `apply_profile_defaults()` resolves the profile name (explicit, else the
mode-specific default-profile pointer — mode decided by the same `is_print_invocation`
single source of truth the print/interactive dispatch itself uses), then fills `model`
(seat-gated, same Provider Gate as the flat config tier — BUG-548) and `effort`
(ungated) from that profile, before the flat `.clr.toml`/`config.toml` tier runs. A
profile's `provider` field, if set, is never read by `clr` — it is store-only, read only
by `clp` (see [config_param.md § Provider Gate](../config_param.md#provider-gate)).

### Referenced Type

| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| string | Primitive | String | must name a profile that exists in at least one tier |

### Referenced Parameter Groups

*None — `--profile` is a `clr`-internal profile selector, never forwarded to the claude
subprocess.*

### Referenced Commands

| # | Command | Default | Notes |
|---|---------|---------|-------|
| 1 | [`run`](../command/01_run.md) | none (falls to default-profile pointer) | — |
| 5 | [`ask`](../command/05_ask.md) | none | — |
| 11 | [`topic`](../command/11_topic.md) | none | Identical to `ask`; delegates to `run`'s handler |

Not available on `isolated`/`refresh`: neither participates in the config-file tier at all
(`config_param.md`'s `## Not Configurable` note), so the profile tier built on top of it
does not apply either.
