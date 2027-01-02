# Type :: 9. `SessionId`

<!-- BUG-649 — `.session.tail` takes a `SessionId` too -->
<!-- BUG-654 — an exact id wins, a unique prefix resolves, an ambiguous prefix is an error -->
<!-- BUG-657 — every command that looks a session up rejects `""`, not only `.session.show` -->
<!-- BUG-661 — the messages for a session that doesn't exist -->

### Scope

- **Purpose**: Specify the `SessionId` semantic type.
- **Responsibility**: Validation rules, fundamental type, and parameter mapping for `SessionId`.
- **In Scope**: Parsing rules, valid/invalid values, error messages.
- **Out of Scope**: Parameter usage (→ `param/`), command context (→ `command/`).

**Purpose:** Direct session identifier by filename stem. Used for single-session operations where the exact session is known.

**Fundamental Type:** Wrapper around string

**Constants:**
- DEFAULT = none (required in `.session.show` and `.session.export`; unset, `.session.tail` takes the most recent session, `.storage.count` and `.session.search` all in scope)

**Constraints:**
- Non-empty string; surrounding spaces are trimmed first, so spaces alone are empty
- Error if session not found, naming the value as given:
  - `"Session not found: {value}"` with `project::`, and in `.session.tail`, `.storage.count` and `.session.search`
  - `"Session '{value}' not found in current directory projects"` from `.session.show` without `project::`
  - `"Session '{value}' not found in scope-resolved projects"` from `.session.export` without `project::`

**Parsing:**
```
Trim, validate non-empty string, then resolve:
  Input: "-default_topic"                       → SessionId("-default_topic")
  Input: "feed0001-0000-4000-8000-000000000001" → SessionId("feed0001-...")
  Input: ""                                     → Error("session_id must be non-empty")
  Input: "   "                                  → Error("session_id must be non-empty")
  Resolve → the session whose ID is the input, else the one session whose ID starts with it
  Resolve → Error("session_id '{input}' matches {n} sessions: {id}, …") if several IDs start with it and none is it
  Resolve → Error("Session not found: {input}"), or a form naming where it looked, if no file matches
```

**Methods:**
- `get() -> string` — Raw session ID value
- `filename() -> string` — Returns `{id}.jsonl`
- `is_uuid() -> boolean` — True when ID is UUID format
- `is_named() -> boolean` — True when ID is human-readable (starts with `-`)

**Commands:** `.session.show`, `.session.export`, `.session.tail` (through `session_id::`); `.storage.count`, `.session.search` (through `session::`)

### Referenced Commands

| # | Command | Via Parameter |
|---|---------|---------------|
| 4 | [`.storage.count`](../command/04_storage_count.md) | `session::` |
| 5 | [`.session.search`](../command/05_session_search.md) | `session::` |
| 6 | [`.session.export`](../command/06_session_export.md) | `session_id::` |
| 12 | [`.session.tail`](../command/12_session_tail.md) | `session_id::` |
| 17 | [`.session.show`](../command/17_session_show.md) | `session_id::` |

### Referenced Parameters

| # | Parameter | Commands |
|---|-----------|----------|
| 13 | [`session::`](../param/13_session.md) | 4 |
| 14 | [`session_id::`](../param/14_session_id.md) | 3 |
