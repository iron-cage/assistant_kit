# Parameter :: `show_metadata::`

<!-- BUG-668 — EC-3 expects what unilang's Boolean parse does -->

Edge case tests for the `show_metadata::` parameter. Tests validate boolean enforcement and content suppression in `.session.show`.

**Source:** [param/06_metadata.md](../../../../docs/cli/param/06_metadata.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Value 0 shows conversation content | Behavior |
| EC-2 | Value 1 suppresses content, shows metadata | Behavior |
| EC-3 | Value "true" accepted as on | Type Validation |
| EC-4 | Omitted defaults to 0 (show content) | Default |
| EC-5 | show_metadata::1 output includes entry count | Output Format |
| EC-6 | show_metadata::1 output includes session timestamps | Output Format |

## Test Coverage Summary

- Behavior: 2 tests (EC-1, EC-2)
- Type Validation: 1 test (EC-3)
- Default: 1 test (EC-4)
- Output Format: 2 tests (EC-5, EC-6)

**Total:** 6 edge cases

**Behavioral Divergence Pair:** EC-1 (show_metadata::0, content shown) ↔ EC-2 (show_metadata::1, metadata only)

## Test Cases

---

### EC-1: Value 0 shows conversation content

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::-default_topic show_metadata::0`
- **Then:** stdout contains conversation message content (user and assistant message text from the session).; conversation content present in output
- **Exit:** 0
- **Source:** [param/06_metadata.md](../../../../docs/cli/param/06_metadata.md)

---

### EC-2: Value 1 suppresses content, shows metadata

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::-default_topic show_metadata::1`
- **Then:** stdout contains technical metadata fields (session ID, entry count, timestamps, token usage) without conversation message text.; metadata fields present, conversation content absent
- **Exit:** 0
- **Source:** [param/06_metadata.md](../../../../docs/cli/param/06_metadata.md)

---

### EC-3: Value "true" accepted as on

- **Commands:** `.session.show`
- **Given:** one session in `proj-md3`
- **When:** `clg .session.show session_id::-default_topic project::proj-md3 show_metadata::true`
- **Then:** the output of `show_metadata::1`, the technical metadata, where `show_metadata::0` shows the conversation
- **Exit:** 0
- **Source:** [param/06_metadata.md](../../../../docs/cli/param/06_metadata.md)

---

### EC-4: Omitted defaults to 0 (show content)

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::-default_topic`
- **Then:** stdout contains conversation message content, identical to running with explicit `show_metadata::0`.; conversation content shown (default applied)
- **Exit:** 0
- **Source:** [param/06_metadata.md](../../../../docs/cli/param/06_metadata.md)

---

### EC-5: show_metadata::1 output includes entry count

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::-default_topic show_metadata::1`
- **Then:** stdout contains a field showing the number of entries in the session (e.g., `entries: 12` or similar).; entry count present in metadata output
- **Exit:** 0
- **Source:** [param/06_metadata.md](../../../../docs/cli/param/06_metadata.md)

---

### EC-6: show_metadata::1 output includes session timestamps

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::-default_topic show_metadata::1`
- **Then:** stdout contains timestamp fields for the session's first and last entries (ISO 8601 format or similar).; timestamp fields present in metadata output
- **Exit:** 0
- **Source:** [param/06_metadata.md](../../../../docs/cli/param/06_metadata.md)
