# Type :: 9. `SessionId`

### Scope

- **Purpose**: Specify the `SessionId` semantic type.
- **Responsibility**: Validation rules, fundamental type, and parameter mapping for `SessionId`.
- **In Scope**: Parsing rules, valid/invalid values, error messages.
- **Out of Scope**: Parameter usage (→ `param/`), command context (→ `command/`).

**Purpose:** Direct session identifier by filename stem. Used for single-session operations where the exact session is known.

**Fundamental Type:** Wrapper around string

**Constants:**
- DEFAULT = none (required in both `.session.show` and `.session.export`)

**Constraints:**
- Non-empty string
- Error if session not found: `"session not found: {value}"`

**Parsing:**
```
Validate non-empty string, then resolve:
  Input: "-default_topic"                       → SessionId("-default_topic")
  Input: "feed0001-0000-4000-8000-000000000001" → SessionId("feed0001-...")
  Input: ""                                     → Error("session_id must be non-empty")
  Resolve → Error("session not found: " + input) if file not in storage
```

**Methods:**
- `get() -> string` — Raw session ID value
- `filename() -> string` — Returns `{id}.jsonl`
- `is_uuid() -> boolean` — True when ID is UUID format
- `is_named() -> boolean` — True when ID is human-readable (starts with `-`)

**Commands:** `.session.show`, `.session.export`

### Referenced Commands

| # | Command | Via Parameter |
|---|---------|---------------|
| 6 | [`.session.export`](../command/06_session_export.md) | `session_id::` |
| 17 | [`.session.show`](../command/17_session_show.md) | `session_id::` |

### Referenced Parameters

| # | Parameter | Commands |
|---|-----------|----------|
| 13 | [`session::`](../param/13_session.md) | 4 |
| 14 | [`session_id::`](../param/14_session_id.md) | 2 |
