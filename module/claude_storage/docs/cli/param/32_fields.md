# Parameter :: 32. `fields::`

### Scope

- **Purpose**: Specify the `fields::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `fields::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Attribute-projection selector for `.project.show`, `.session.show`, and `.session.tail`. When given, every in-scope message renders as an explicit field-by-field block (one line per requested attribute) instead of the default chat-log content format — the mechanism behind "total control over formatting, projection and filtering": any single attribute, or any combination, on any message. On `.session.tail` specifically, "in-scope message" means every entry inside every turn still in view (see `.session.tail`'s own [`index::`](../command/12_session_tail.md) note) — a turn merging several entries under one assistant `message.id` projects one field-block per entry, not one per turn — and `fields::` there overrides `compact::`/`full::` entirely when given.

**Type:** [`FieldSelector`](../type/15_field_selector.md)

**Fundamental Type:** Comma-separated string list wrapper

**Constraints:**
- Comma-separated list of field-name tokens, case-insensitive, or the single special token `all`
- Each token must be one of the 18 canonical names (see [`FieldSelector`](../type/15_field_selector.md)) or `all`
- `all` cannot be combined with other tokens
- Error on invalid token: `"unknown field '{token}' — valid fields: uuid, parent_uuid, timestamp, entry_type, cwd, session_id, version, git_branch, user_type, is_sidechain, content, thinking_level, thinking_disabled, model, message_id, stop_reason, stop_sequence, request_id, or all"`

**Default:** — (omitted entirely) — output stays the default chat-log content format; `fields::` is purely opt-in and changes no byte of the default rendering

**Commands:** [`.project.show`](../command/03_project_show.md), [`.session.show`](../command/17_session_show.md), [`.session.tail`](../command/12_session_tail.md)

**Purpose:** Every attribute the storage layer parses off a JSONL entry is addressable, individually or in combination — `fields::timestamp` shows just when each message was sent, `fields::uuid,model` shows two attributes side by side, `fields::all` prints everything the entry carries (including attributes the default content view silently drops: `parent_uuid`, `cwd`, `session_id`, `version`, `git_branch`, `user_type`, `is_sidechain`, user `thinking_level`/`thinking_disabled` extended-thinking settings, assistant `model`/`message_id`/`stop_reason`/`stop_sequence`/`request_id`, and, **for a `content` block attached to an assistant entry specifically**, tool-call `id`/`name`/full JSON `input`, tool-result `tool_use_id`/`is_error` and successful — not just error — results, and thinking-block `signature`). A real tool-result always arrives as a `user`-role entry, which renders `content` as one flattened line instead (see [`type/15_field_selector.md`](../type/15_field_selector.md)'s role-scoped `content` entry) — the sub-field breakout only fires for the (non-standard) case of a `tool_use`/`tool_result` block attached to an assistant entry. Applies to every place the show commands render message content: `.session.show`'s entries and `.project.show`'s tail window; has no effect on `.session.show`'s `show_metadata::1` summary block (only the per-entry rendering it may append). Combine with [`index::`](33_index.md) to project fields from exactly one message instead of every in-scope message.

**Examples:**
```bash
# Just the timestamp of every message in a session
.session.show session_id::abc123 fields::timestamp

# uuid and model side by side
.session.show session_id::abc123 fields::uuid,model

# Every attribute the entry carries
.session.show session_id::abc123 fields::all

# One field, from the project overview's tail window
.project.show fields::content

# One specific message's full attribute set (see index::)
.session.show session_id::abc123 fields::all index::3

# Every entry of every turn in .session.tail's default window
.session.tail fields::timestamp

# One turn's entries only (see index:: — counts turns here, not entries)
.session.tail fields::all index::2
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| [`FieldSelector`](../type/15_field_selector.md) | Comma-separated list wrapper | String | One of 18 canonical field names, or `all` alone |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 3 | [`.project.show`](../command/03_project_show.md) | — (chat-log format) | Applies to the tail-window rendering |
| 12 | [`.session.tail`](../command/12_session_tail.md) | — (turn/compact rendering) | Projects every entry of every in-view turn; overrides `compact::`/`full::` |
| 17 | [`.session.show`](../command/17_session_show.md) | — (chat-log format) | Applies to every rendered entry, not to the `show_metadata::1` summary block |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
