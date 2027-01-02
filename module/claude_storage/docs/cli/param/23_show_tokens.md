# Parameter :: 23. `show_tokens::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `show_tokens::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `show_tokens::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Show token usage statistics section.

**Type:** Boolean

**Fundamental Type:** Boolean

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)

**Default:** `0`

**Commands:** `.session.show`, `.storage.show`

**Purpose:** When set to `1`, includes a token usage breakdown in the output — input tokens, output tokens, cache read tokens, and cache creation tokens.

In `.storage.show`: triggers full JSONL parsing of all session files to compute token totals. On large storage (thousands of sessions / GB of JSONL) this can take minutes. Default fast path uses filesystem-only stats and completes in under a second.

In `.session.show`: appends token usage to session output (metadata or content mode).

**Examples:**
```bash
show_tokens::0    # Default — no token usage section
show_tokens::1    # Include token usage section
```

**Group:** [Output Control](../param_group/01_output_control.md)

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean flag | `1`, `true`, `yes` on; `0`, `false`, `no` off |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 1 | [Output Control](../param_group/01_output_control.md) | Full | `show_stat::`, `show_tree::`, `show_topic::`, `show_results::` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 1 | [`.storage.show`](../command/01_storage_show.md) | `0` | Triggers slow JSONL parse for token totals |
| 17 | [`.session.show`](../command/17_session_show.md) | `0` | Appends token usage to session output |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
