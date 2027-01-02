# Parameter :: 6. `show_metadata::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `show_metadata::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `show_metadata::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Show session metadata only, suppressing conversation content.

**Type:** Boolean

**Fundamental Type:** Boolean flag

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)
- `0` = show conversation content (default)
- `1` = show technical metadata only

**Default:** `0`

**Commands:** `.session.show`

**Purpose:** When enabled, displays session technical metadata (session ID, entry count, first/last timestamps, token usage) without loading or rendering conversation content. Useful for inspecting session characteristics without reading the full content.

**Examples:**
```bash
show_metadata::0    # Show content (default)
show_metadata::1    # Metadata only
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean flag | `1`, `true`, `yes` on; `0`, `false`, `no` off |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 17 | [`.session.show`](../command/17_session_show.md) | `0` | Shows metadata only when enabled; composes with `show_entries::` (appends a raw entry list to the metadata block) rather than excluding it |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 3 | [Export Session for Review](../user_story/003_export_session_for_review.md) | developer |
