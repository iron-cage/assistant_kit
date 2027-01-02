# Parameter :: 14. `session_id::`

<!-- BUG-649 — `.session.tail` accepts `session_id::`, so its fold hint can pin the session -->
<!-- BUG-654 — an exact id wins, a unique prefix resolves, an ambiguous prefix is an error -->
<!-- BUG-661 — the messages for a session that doesn't exist -->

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
- Resolves to the session with that ID, else to the one session whose ID starts with it; a prefix several IDs start with is an error naming them,
  at most five, then `…`: `"session_id '{value}' matches {n} sessions: {id}, …"`
- Error if session not found: `"Session not found: {value}"`, or a form naming where it looked
  ([`SessionId`](../type/09_session_id.md))

**Default:** none — required in `.session.show` and `.session.export`; unset in `.session.tail`, which then prints the most recently modified non-agent session

**Commands:** `.session.show`, `.session.export`, `.session.tail`

**Purpose:** Identifies a specific session by its filename stem (JSONL filename without `.jsonl`). Required by `.session.show` and `.session.export`; a project overview, which needs no session, is [`.project.show`](../command/03_project_show.md).
In `.session.tail` it is optional: it pins the session to print, as the fold hint does, and can't be given with `topic::`.

**Examples:**
```bash
# Named sessions
session_id::-default_topic
session_id::-commit

# UUID sessions
session_id::feed0001-0000-4000-8000-000000000001

# A prefix only that session's ID starts with
session_id::feed0001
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
| 12 | [`.session.tail`](../command/12_session_tail.md) | unset — most recent session | Selects the session to print; give this or `topic::`, not both |
| 17 | [`.session.show`](../command/17_session_show.md) | none — required | Identifies the session to display |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
| 3 | [Export Session for Review](../user_story/003_export_session_for_review.md) | developer |
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
