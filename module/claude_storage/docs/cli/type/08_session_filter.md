# Type :: 8. `SessionFilter`

### Scope

- **Purpose**: Specify the `SessionFilter` semantic type.
- **Responsibility**: Validation rules, fundamental type, and parameter mapping for `SessionFilter`.
- **In Scope**: Parsing rules, valid/invalid values, error messages.
- **Out of Scope**: Parameter usage (→ `param/`), command context (→ `command/`).

**Purpose:** Case-insensitive substring matcher against session IDs (JSONL filename stems). Semantically distinct from `SessionId` — this is a pattern for filtering, not a direct identifier.

**Fundamental Type:** Wrapper around string

**Constants:**
- DEFAULT = unset (no filter applied)

**Constraints:**
- Non-empty string when provided
- Match semantics: case-insensitive substring of session filename stem (without `.jsonl`)

**Parsing:**
```
Validate non-empty string:
  Input: "commit" → SessionFilter("commit")
  Input: ""       → Error("session filter must be non-empty")
```

**Methods:**
- `get() -> string` — Raw substring value
- `matches(session_id: string) -> boolean` — True if session ID contains substring (case-insensitive)

**Commands:** `.storage.count`, `.session.search`, `.project.list`

### Referenced Commands

| # | Command | Via Parameter |
|---|---------|---------------|
| 4 | [`.storage.count`](../command/04_storage_count.md) | `session::` |
| 5 | [`.session.search`](../command/05_session_search.md) | `session::` |
| 7 | [`.project.list`](../command/07_project_list.md) | `session::` |

### Referenced Parameters

| # | Parameter | Commands |
|---|-----------|----------|
| 13 | [`session::`](../param/13_session.md) | 4 |
