# Command :: `.session.show`

<!-- BUG-664 — cites `push_content_field` in the file that declares it -->

Integration tests for the `.session.show` command. Tests verify session lookup (scope-resolved from the cwd, or in an explicit `project::`), display modes, field projection, and message selection.

**Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| INT-2 | session_id:: shows conversation content | Session View |
| INT-4 | session_id:: + project:: shows session in named project | Combined |
| INT-5 | show_metadata::1 suppresses content, shows metadata | Display Mode |
| INT-6 | show_metadata::1 + show_entries::1 shows raw entry list | Display Mode |
| INT-12 | show_entries::1 alone is a no-op in session-detail content mode | Display Mode |
| INT-13 | fields::single-field shows just that field for every entry | Field Projection |
| INT-14 | fields::multi-field shows requested fields in request order | Field Projection |
| INT-15 | fields::all shows every one of the 18 fields, including ones content mode drops | Field Projection |
| INT-16 | fields:: with an invalid token is rejected | Exit Codes |
| INT-17 | index::N narrows session-detail rendering to exactly one message | Message Selection |
| INT-18 | index:: beyond the entry count is rejected | Exit Codes |
| INT-19 | fields:: + index:: composed project one message's requested attributes | Field Projection |
| INT-25 | fields::all on a realistic (user-role) tool_result stays one flattened content line | Field Projection |

## Test Coverage Summary

- Session View: 1 test (INT-2)
- Combined: 1 test (INT-4)
- Display Mode: 3 tests (INT-5, INT-6, INT-12)
- Exit Codes: 2 tests (INT-16, INT-18)
- Field Projection: 5 tests (INT-13, INT-14, INT-15, INT-19, INT-25)
- Message Selection: 1 test (INT-17)

> **Known gap:** this catalog's `INT-N` numbering doesn't cover the `T01`–`T05` `scope::` cases, `INT-21`, and other named tests in `tests/cli_cmd_session_show_test.rs`, and `INT-12` has no implementing test — pre-existing staleness, flagged here rather than left implicit. IDs keep the numbering they had in the combined `.show` catalog, whose project-overview cases stayed in [`03_project_show.md`](03_project_show.md). The missing-`session_id::` rejection is covered by `tests/command_naming_test.rs` T10.

## Test Cases

---

### INT-2: session_id:: shows conversation content

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic
```

**Expected behavior:**
- Fixture: project `alpha` with session `-default_topic` containing known messages
- Session summary or content for session `-default_topic`; includes session ID in output
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md)

---

### INT-4: session_id:: + project:: shows session in named project

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::s1 project::alpha
```

**Expected behavior:**
- Fixture: project `alpha` with session `s1`; project `beta` with a different session `s1`
- Content or summary for session `s1` from project `alpha` specifically, not `s1` from `beta`
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md)

---

### INT-5: show_metadata::1 suppresses content, shows metadata only

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic show_metadata::1
```

**Expected behavior:**
- Fixture: session `-default_topic` with known user/assistant messages
- Metadata fields (e.g., entry count, session type, timestamps) present; actual message text absent
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md)

---

### INT-6: show_metadata::1 + show_entries::1 shows raw entry list

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic show_metadata::1 show_entries::1
```

**Expected behavior:**
- Fixture: session `-default_topic` with 4 known entries: 2 user, 2 assistant
- Metadata fields (entry count, session type, timestamps) present, followed by a raw numbered list of all 4 entries (UUID, type, timestamp) — no formatted message content
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md)

---

### INT-12: show_entries::1 alone is a no-op in session-detail content mode

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic show_entries::1
```

**Expected behavior:**
- Fixture: session `-default_topic` with 4 known entries: 2 user, 2 assistant
- Full formatted conversation content for all 4 entries — identical output to the same command without `show_entries::1` (content mode always shows all entries regardless of this flag; it only has effect nested inside `show_metadata::1`, see INT-6)
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md)

---

### INT-13: fields::single-field shows just that field for every entry

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic fields::timestamp
```

**Expected behavior:**
- Fixture: session `-default_topic` with 3 known entries at distinct timestamps
- Output shows exactly one `timestamp` line per entry (plus the entry header identifying which message it is); no message text, no other attribute
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/32_fields.md](../param/32_fields.md) EC-1

---

### INT-14: fields::multi-field shows requested fields in request order

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic fields::model,uuid
```

**Expected behavior:**
- Fixture: session `-default_topic` with a known assistant entry (known `model`, known `uuid`)
- Each entry's block lists the `model` line before the `uuid` line — matching request order, not canonical vocabulary order
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/32_fields.md](../param/32_fields.md) EC-2

---

### INT-15: fields::all shows every one of the 18 fields, including ones content mode drops

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic fields::all
```

**Expected behavior:**
- Fixture: session `-default_topic` with one assistant entry carrying a `tool_use` block (known `id`/`name`/`input`) and one successful `tool_result` block, plus one user entry with `thinking_metadata` present
- Output includes every one of the 18 canonical field lines for that entry, including `parent_uuid`, `cwd`, `version`, `git_branch`, `request_id`, the user entry's `thinking_level`/`thinking_disabled`, the tool_use block's `id` and full `input` JSON, and the successful tool_result's `content` — none of which the default chat-log content mode ever prints (see [`../../../../docs/cli/readme.md` § Local Style Conventions](../../../../docs/cli/readme.md))
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/32_fields.md](../param/32_fields.md) EC-3

---

### INT-16: fields:: with an invalid token is rejected

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic fields::bogus
```

**Expected behavior:**
- Fixture: any valid session
- stderr contains `unknown field 'bogus' — valid fields: uuid, parent_uuid, timestamp, entry_type, cwd, session_id, version, git_branch, user_type, is_sidechain, content, thinking_level, thinking_disabled, model, message_id, stop_reason, stop_sequence, request_id, or all`; stdout empty
- Exit code: 1
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/32_fields.md](../param/32_fields.md) EC-4

---

### INT-17: index::N narrows session-detail rendering to exactly one message

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic index::2
```

**Expected behavior:**
- Fixture: session `-default_topic` with 4 known entries, each with distinguishable content
- Output shows only the 2nd entry's chat-log content; entries 1, 3, 4 absent entirely
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/33_index.md](../param/33_index.md) EC-1

---

### INT-18: index:: beyond the entry count is rejected

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic index::99
```

**Expected behavior:**
- Fixture: session `-default_topic` with 4 known entries
- stderr contains `index out of range: 99 · 4 entries`; stdout empty
- Exit code: 1
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/33_index.md](../param/33_index.md) EC-6

---

### INT-19: fields:: + index:: composed project one message's requested attributes

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::-default_topic fields::uuid,model index::3
```

**Expected behavior:**
- Fixture: session `-default_topic` with 4 known entries, entry 3 a known assistant message
- Output shows only entry 3's `uuid` and `model` lines — no other entry, no other field
- Exit code: 0
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/32_fields.md](../param/32_fields.md) EC-12; [param/33_index.md](../param/33_index.md) EC-9

---

### INT-25: fields::all on a realistic (user-role) tool_result stays one flattened content line

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::sess fields::all index::2
```

**Expected behavior:**
- Fixture: a two-entry session — an assistant `tool_use` entry, then a *separate* user entry carrying the `tool_result` answering it (the shape every real Claude Code session actually has, distinct from INT-15's synthetic same-message fixture)
- Output shows `content · <flattened result text>` for the user entry; none of the `content.tool_result.tool_use_id`/`content.tool_result.content`/`content.tool_result.is_error` sub-field keys appear anywhere — that breakout is wired to the assistant-entry branch only (`src/cli/field_selector.rs`'s `push_content_field`), and a real tool_result never arrives on an assistant entry
- Exit code: 0
- Found during task 529 Round 3's live DX walkthrough: `docs/cli/param/32_fields.md` previously promised `tool_use_id`/`is_error` breakout for "tool-result" without this role qualifier; corrected to match `docs/cli/type/15_field_selector.md`'s already-correct wording
- **Source:** [command/17_session_show.md](../../../../docs/cli/command/17_session_show.md); [param/32_fields.md](../param/32_fields.md) EC-14
