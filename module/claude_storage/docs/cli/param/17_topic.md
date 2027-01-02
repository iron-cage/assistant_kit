# Parameter :: 17. `topic::`

<!-- BUG-649 — in `.session.tail`, `topic::` and `session_id::` exclude each other -->
<!-- BUG-654 — a topic names exactly one session, `-{topic}`, never a session it prefixes -->
<!-- BUG-656 — `.session.tail` checks the value like the other five commands -->
<!-- BUG-659 — the empty-topic example is `'topic::""'`; a bare `topic::` is the parser's error -->
<!-- BUG-661 — the message when `.session.tail` finds no session for the topic -->

### Scope

- **Purpose**: Specify the `topic::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `topic::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Session topic name appended as a `-{name}` suffix to the base directory path.

**Type:** [`TopicName`](../type/12_topic_name.md)

**Fundamental Type:** String (identifier)

**Constraints:**
- Must be non-empty when provided
- Must not contain `/`
- Do NOT include a leading `-` in the value — it is added automatically
- Error on empty: `"topic must be non-empty"`
- Error on slash: `"topic must not contain path separators"`
- Error when `.session.tail` finds no session for it: `"Session not found for topic: {value}"`
- Error when `.session.tail` is given `session_id::` too: `"session_id:: and topic:: both name a session; give only one"`

**Default:** unset (no suffix applied) for `.project.locate`, `.project.exists`; `default_topic` for `.session_dir.locate`, `.session_dir.ensure`; unset (falls back to the most recently modified non-agent session — BUG-488) for `.session.tail`; unset (selector — `latest` behavior applies instead) for `.session.locate`

**Commands:** `.project.locate`, `.project.exists`, `.session_dir.locate`, `.session_dir.ensure`, `.session.tail`, `.session.locate`

**Purpose:** Identifies a named session topic within a base directory. Claude Code uses hyphen-prefixed directories (`-default_topic`, `-work`, `-commit`) as session working directories. `topic::` takes the name without the leading hyphen and appends it as `{base}/-{topic}`.

**Sense collision (deliberate):** the paragraph above is the legacy dir-suffix sense, shared by every command EXCEPT `.session.locate`. In [`.session.locate`](../command/16_session_locate.md), `topic::` instead names a fork-mode topic — the value selects the deterministic session file `{storage}/{UUIDv5( canonical base, name )}.jsonl` inside the BASE directory's own storage, never a `-{topic}` sibling directory. Same name, same value constraints, disjoint resolution rule; see `16_session_locate.md § Topic Sense Collision` for the rationale.

**Examples:**
```bash
# Valid values
topic::default_topic    # → appended as /-default_topic
topic::work             # → appended as /-work
topic::commit           # → appended as /-commit

# Invalid values
'topic::""'             # "topic must be non-empty"; a bare topic:: is a parse error
topic::my/topic         # "topic must not contain path separators"
topic::-default_topic   # (legal — creates /-default_topic... but convention is without leading -)
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| [`TopicName`](../type/12_topic_name.md) | String (identifier) | String | Non-empty; no `/` characters; no leading `-` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 8 | [`.project.locate`](../command/08_project_locate.md) | unset | Appends `-{topic}` suffix to computed storage path |
| 9 | [`.project.exists`](../command/09_project_exists.md) | unset | Checks storage path with topic suffix |
| 10 | [`.session_dir.locate`](../command/10_session_dir_locate.md) | `default_topic` | Appends `-{topic}` to base directory |
| 11 | [`.session_dir.ensure`](../command/11_session_dir_ensure.md) | `default_topic` | Appends `-{topic}` to base directory |
| 12 | [`.session.tail`](../command/12_session_tail.md) | unset | Session topic suffix for the resolved session; omitted falls back to the most recently modified non-agent session |
| 16 | [`.session.locate`](../command/16_session_locate.md) | unset | **Fork-mode sense** — UUIDv5 session file in the base's storage, not a `-{topic}` dir suffix |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
| 5 | [Resume Claude Session](../user_story/005_resume_claude_session.md) | developer |
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
