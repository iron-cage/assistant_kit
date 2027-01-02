# Parameter :: 14. `session_id::`

<!-- BUG-649 — `.session.tail` accepts `session_id::`, so its fold hint can pin the session -->
<!-- BUG-654 — an exact id wins, a unique prefix resolves, an ambiguous prefix is an error -->

### Scope

- **Purpose**: Specify the `session_id::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `session_id::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Direct session identifier for single-session operations.

**Type:** [`SessionId`](../type/09_session_id.md)

**Fundamental Type:** String (filename stem)

**Constraints:**
- Non-empty string
- Error if session not found: `"session not found: {value}"`

**Default:** none — required in both `.session.show` and `.session.export`

**Commands:** `.session.show`, `.session.export`

**Purpose:** Identifies a specific session by its filename stem (JSONL filename without `.jsonl`). Required by both commands; a project overview, which needs no session, is [`.project.show`](../command/03_project_show.md).

**Examples:**
```bash
# Named sessions
session_id::-default_topic
session_id::-commit

# UUID sessions
session_id::feed0001-0000-4000-8000-000000000001
```

**Group:** [Session Identification](../param_group/03_session_identification.md)

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| [`SessionId`](../type/09_session_id.md) | String (filename stem) | String | Non-empty; session must exist |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 3 | [Session Identification](../param_group/03_session_identification.md) | Full | *(sole member)* |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 6 | [`.session.export`](../command/06_session_export.md) | none — required | Identifies the session to export |
| 17 | [`.session.show`](../command/17_session_show.md) | none — required | Identifies the session to display |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
| 3 | [Export Session for Review](../user_story/003_export_session_for_review.md) | developer |
