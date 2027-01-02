# Parameter :: 19. `show_stat::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `show_stat::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `show_stat::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Accepted for backward compatibility; has no effect on `.session.show` output.

**Type:** Boolean

**Fundamental Type:** Boolean

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)

**Default:** `0`

**Commands:** `.session.show`

**Purpose:** Accepted for backward compatibility but has no effect in either `.session.show` mode — content mode's key:val attribute block and `show_metadata::1` mode's structured fields (see [`../command/17_session_show.md`](../command/17_session_show.md)) both already show the session's entry count and timestamp range unconditionally. Independent of `show_tokens::`.

**Examples:**
```bash
show_stat::0    # Default — no effect (parameter accepted, ignored)
show_stat::1    # No effect — content already shows the equivalent fields unconditionally
```

**Group:** [Output Control](../param_group/01_output_control.md)

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean flag | `1`, `true`, `yes` on; `0`, `false`, `no` off |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 1 | [Output Control](../param_group/01_output_control.md) | Full | `show_tokens::`, `show_tree::`, `show_topic::`, `show_results::` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 17 | [`.session.show`](../command/17_session_show.md) | `0` | No effect — accepted for backward compatibility |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
