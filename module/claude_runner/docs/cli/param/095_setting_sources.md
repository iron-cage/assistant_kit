# CLI Parameter: --setting-sources

Restrict which settings sources Claude Code loads (e.g. `user` to skip the working
directory's `.claude/` hooks, skills, and `.mcp.json`). Use this when the working
directory is untrusted — such as a reviewed pull request's clone — and the caller
wants claude to run without executing anything that clone ships.

- **Type:** string
- **Default:** — (claude's own default; all settings sources loaded when not specified)
- **Command:** [`run`](../command/01_run.md)
- **Group:** [Claude-Native Flags](../param_group/01_claude_native_flags.md)
- **Validation:** requires a value; `--setting-sources` at end of argv → error; no validation of recognised source names (claude validates at spawn time)
- **JSON Key:** — (no `--args-file`/stdin JSON support; CLI flag or `CLR_SETTING_SOURCES` only — BUG-594's own fix scope)
- **Env:** `CLR_SETTING_SOURCES` (string; applied only when `--setting-sources` absent from CLI)

```sh
clr "Fix bug" --setting-sources user           # skip project/local settings — only ~/.claude applies
CLR_SETTING_SOURCES=user clr "Review this PR"  # env var fallback
```

**Not a config-file key:** deliberately absent from `docs/cli/config_param.md`'s Eligible
Parameters — a project `.clr.toml` living in the same untrusted directory could otherwise
re-enable its own hooks by setting this key, defeating the opt-out it exists to provide.
See [config_param.md § Not Configurable](../config_param.md#not-configurable).

### Referenced Parameter Groups

| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 1 | [Claude-Native Flags](../param_group/01_claude_native_flags.md) | Full | `--print`, `--model`, `--verbose`, `--effort`, `--json-schema`, `--mcp-config`, `--output-format`, `--input-format`, `--max-turns`, `--allowed-tools`, `--disallowed-tools`, `--max-budget-usd`, `--add-dir`, `--fallback-model` |

### Referenced Commands

| # | Command | Default | Notes |
|---|---------|---------|-------|
| 1 | [`run`](../command/01_run.md) | — | — |
| 5 | [`ask`](../command/05_ask.md) | — | — |
| 11 | [`topic`](../command/11_topic.md) | — | Identical to `ask`; delegates to `run`'s handler |

Not available on `isolated`/`refresh`: both already have their own separate forwarding
mechanisms (`isolated`'s `--` passthrough covers it directly) — out of scope for BUG-594.
