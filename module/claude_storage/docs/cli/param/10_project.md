# Parameter :: 10. `project::`

<!-- BUG-658 — a blank value is rejected by every command that takes `project::` -->
<!-- BUG-659 — the empty example is quoted, `'project::""'`; the shell leaves a bare `project::` otherwise -->
<!-- BUG-661 — the message for a project that doesn't exist -->

### Scope

- **Purpose**: Specify the `project::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `project::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Project identifier for scoping operations to a specific project.

**Type:** [`ProjectId`](../type/05_project_id.md)

**Fundamental Type:** String (multi-format identifier)

**Constraints:**
- Accepts multiple formats (see type definition)
- Non-empty: an empty or spaces-only value is the error `"project must be non-empty"`
- Error if project not found: `"Failed to load project {value}: Project not found: {dir}"`, `{dir}` being the directory looked for

**Default:** resolves to the project for the current working directory

**Commands:** `.project.show`, `.session.show`, `.storage.count`, `.session.search`, `.session.export`, `.project.list`

**Purpose:** Restricts an operation to a specific project. Without `project::`, most commands default to the current directory's project. Use `project::` when working with a project other than the current directory.

**Accepted formats:**
- Absolute path: `project::/home/alice/projects/my-app`
- Path-encoded ID: `project::-home-alice-projects-my-app`
- UUID: `project::feed0001-0000-4000-8000-000000000001`
- Debug form, as the removed `.list` printed it: `project::Path("/home/alice/projects/my-app")`

**Examples:**
```bash
# All equivalent — identify the same project
project::/home/alice/projects/my-app
project::-home-alice-projects-my-app
project::feed0001-0000-4000-8000-000000000001

# Invalid
'project::""'           # Empty project error; unquoted, the shell passes a bare project::
project::"   "          # Spaces-only project error
project::nonexistent    # Project not found error
```

**Group:** [Project Scope](../param_group/02_project_scope.md)

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| [`ProjectId`](../type/05_project_id.md) | String (multi-format) | String | Non-empty; project must exist in storage |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 2 | [Project Scope](../param_group/02_project_scope.md) | Full | *(sole member)* |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 3 | [`.project.show`](../command/03_project_show.md) | current dir project | Project whose overview is shown |
| 4 | [`.storage.count`](../command/04_storage_count.md) | — | Scopes count to this project |
| 5 | [`.session.search`](../command/05_session_search.md) | — | Restricts search to this project |
| 6 | [`.session.export`](../command/06_session_export.md) | current dir | Source project for session lookup |
| 7 | [`.project.list`](../command/07_project_list.md) | — | Required for `ids::` scripting mode (see [`31_ids.md`](31_ids.md)) |
| 17 | [`.session.show`](../command/17_session_show.md) | — | Restricts session search to this project |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
