# Parameter :: 21. `count::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `count::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `count::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Boolean mode flag for `.project.list` that suppresses the full listing and outputs only the count as a bare integer. Absorbed from the removed `.list`; now pairs with `ids::` instead of `type::conversation`.

**Type:** Boolean

**Fundamental Type:** Boolean

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)
- Only meaningful with `ids::1`
- When `1`: outputs bare integer count + newline, no other output
- When `0` (default): outputs full listing

**Default:** `0` (full listing)

**Commands:** [`.project.list`](../command/07_project_list.md)

**Purpose:** Enables scripting use cases where only the count is needed. For example, `clg .project.list project::abc123 ids::1 count::1` outputs `3` and nothing else.

**Examples:**
```bash
# Count mode on
count::1    # Output bare integer only

# Count mode off (default)
count::0    # Output full listing

# Combined with ids:: and project::
.project.list project::abc123 ids::1 count::1   # e.g., outputs "3"
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean flag | `1`, `true`, `yes` count only; `0`, `false`, `no` full listing |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 7 | [`.project.list`](../command/07_project_list.md) | `0` | Only meaningful with `ids::1`; absorbed from the removed `.list` |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 4 | [Query Storage Programmatically](../user_story/004_query_storage_programmatically.md) | developer |
