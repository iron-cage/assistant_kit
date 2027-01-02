# Parameter :: 31. `ids::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `ids::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `ids::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Raw conversation-ID scripting output mode for `.project.list`, paired with `project::`. Absorbed from the removed `.list`'s `type::conversation` early-dispatch path.

**Type:** Boolean

**Fundamental Type:** Boolean flag

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)
- Requires `project::`
- When `1`: outputs one conversation ID per line for the given project (or, with `count::1`, a single bare integer); no path headers, no session detail
- When `0` (default): normal `.project.list` listing behavior — `project::` plays no special early-dispatch role

**Default:** `0`

**Commands:** [`.project.list`](../command/07_project_list.md)

**Purpose:** Enables scripting use cases where a specific project's conversation IDs (not the full session listing) are needed. For example, `clg .project.list project::abc123 ids::1` lists one conversation ID per line; `clg .project.list project::abc123 ids::1 count::1` outputs only the count. Replaces the removed `.list`'s `type::conversation` early-dispatch path — same underlying algorithm (load project, build session families, group into conversations, emit IDs), reachable through `.project.list` instead of a separate command.

**Examples:**
```bash
# List conversation IDs for a project
.project.list project::abc123 ids::1

# Count conversations in a project as a bare integer
.project.list project::abc123 ids::1 count::1

# Without project:: — error (required)
.project.list ids::1   # error: ids:: requires project::
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean flag | `1`, `true`, `yes` on; `0`, `false`, `no` off |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 7 | [`.project.list`](../command/07_project_list.md) | `0` | Requires `project::`; pairs with `count::` |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 4 | [Query Storage Programmatically](../user_story/004_query_storage_programmatically.md) | developer |
