# Parameter :: 11. `query::`

<!-- BUG-659 — the empty-query example is `'query::""'`; a bare `query::` is the parser's error -->

### Scope

- **Purpose**: Specify the `query::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `query::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Search query string. Required by `.session.search`.

**Type:** String

**Fundamental Type:** String (raw)

**Constraints:**
- Must be non-empty
- Error on empty: `"query must be non-empty"`

**Default:** none — **required**

**Commands:** `.session.search`

**Alias:** `q`

**Purpose:** The text to search for in session content. Default matching is case-insensitive substring. Multi-word phrases should be quoted in the shell.

**Examples:**
```bash
# Valid values
query::error                        # Single term
query::"session management"         # Phrase (shell-quoted)
q::version_bump                     # Using alias

# Invalid values
'query::""'                         # "query must be non-empty"; a bare query:: is a parse error
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| String | Base type | String | Non-empty |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 5 | [`.session.search`](../command/05_session_search.md) | none — required | Search term; alias `q` supported |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
