# Parameter :: 3. `show_entries::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `show_entries::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `show_entries::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Render the currently-displayed entry window as a raw UUID/type/timestamp list instead of formatted content.

**Type:** Boolean

**Fundamental Type:** Boolean flag

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)
- `0` = formatted content (default)
- `1` = raw entry list (UUID, type, timestamp — no message content)

**Default:** `0`

**Commands:** `.project.show`, `.session.show`

**Purpose:** When enabled, renders entries as a numbered UUID/type/timestamp list instead of formatted conversation content — useful for inspecting session structure or counting messages without loading full content. Effect depends on the command and mode: on `.session.show` in metadata mode (`show_metadata::1`), it appends the raw list to the metadata block; on `.session.show` in content mode (default, no `show_metadata::1`), it has no effect — content mode always shows full formatted entries regardless; on `.project.show`, it renders the `last::`-windowed message view (see [`last::`](25_last.md)) as the same raw list instead of formatted chat.

**Examples:**
```bash
show_entries::0                                    # Formatted content (default)
show_entries::1 show_metadata::1 session_id::ID     # .session.show: raw entry list appended to the metadata block
show_entries::1                                     # .project.show: last last:: messages rendered as a raw list
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean flag | `1`, `true`, `yes` on; `0`, `false`, `no` off |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 3 | [`.project.show`](../command/03_project_show.md) | `0` | Renders the `last::`-windowed tail as a raw entry list |
| 17 | [`.session.show`](../command/17_session_show.md) | `0` | No effect in content mode; appends a raw entry list in metadata mode |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
