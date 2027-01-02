# Parameter Group :: 3. Session Identification

<!-- BUG-649 — `.session.tail` takes `session_id::` too -->

### Scope

- **Purpose**: Specify the Session Identification parameter group.
- **Responsibility**: Member parameters, coherence semantics, and command usage for Session Identification.
- **In Scope**: Group membership, shared behavior, command interactions.
- **Out of Scope**: Individual parameter specs (→ `param/`), type constraints (→ `type/`).

**Parameters:** `session_id::`

**Pattern:** Direct session access by exact identifier

**Purpose:** Identifies a specific session by its filename stem for single-session operations (display or export). When used without an accompanying `project::` parameter, `session_id::` is looked up across the projects `scope::` resolves (default `local`: the current project and its topic variants) — the first project containing a matching session is used.
`.session.tail` takes it optionally, in place of its recency fallback, and looks it up only in the project its `path::` or cwd resolves.

**Used By:** `.session.show`, `.session.export`, `.session.tail` (3 commands total)

**Semantic Coherence Test:**
- "Does `session_id::` identify a specific session for direct access?" → YES

**Why NOT `session::` (filter):**
- `session::` is a substring filter for *narrowing a listing* — it affects which sessions appear in results
- `session_id::` identifies *exactly one* session for a direct operation
- Different semantic purpose: filter expression vs direct identifier

**Parameter Details:**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `session_id::` | [`SessionId`](../type/09_session_id.md) | required in `.session.show` and `.session.export`; optional in `.session.tail` | Session filename stem (without `.jsonl`), or a unique prefix of it |

**Examples:**
```bash
.session.show session_id::-default_topic
.session.export session_id::-default_topic output::conversation.md
.session.tail session_id::-default_topic
```

### Referenced Commands

| # | Command | Membership | Excluded Params |
|---|---------|------------|-----------------|
| 6 | [`.session.export`](../command/06_session_export.md) | Full | — |
| 12 | [`.session.tail`](../command/12_session_tail.md) | Full | — |
| 17 | [`.session.show`](../command/17_session_show.md) | Full | — |

### Referenced Parameters

| # | Parameter | Type | Default | Role in Group |
|---|-----------|------|---------|---------------|
| 14 | [`session_id::`](../param/14_session_id.md) | [`SessionId`](../type/09_session_id.md) | — (required; unset in `.session.tail`) | Direct session identifier |

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
| 3 | [Export Session for Review](../user_story/003_export_session_for_review.md) | developer |
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
