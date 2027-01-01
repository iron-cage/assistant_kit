# Parameter :: `session_id::`

Edge case tests for the `session_id::` parameter (direct identifier, not filter). Tests validate required enforcement and not-found handling.

**Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md) | [type/09_session_id.md](../../../../docs/cli/type/09_session_id.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Named session ID (e.g., -default_topic) accepted | Format |
| EC-2 | UUID session ID accepted | Format |
| EC-3 | Empty value rejected | Boundary Values |
| EC-4 | Unknown session ID exits with error | Error Handling |
| EC-5 | Required in .session.export — missing exits with 1 | Required Enforcement |
| EC-6 | Required in .session.show — missing exits with 1 | Required Behavior |
| EC-7 | Whitespace-only value rejected | Boundary Values |

## Test Coverage Summary

- Format: 2 tests (EC-1, EC-2)
- Boundary Values: 2 tests (EC-3, EC-7)
- Error Handling: 1 test (EC-4)
- Required Enforcement: 1 test (EC-5)
- Required Behavior: 1 test (EC-6)

**Total:** 7 edge cases

**Behavioral Divergence Pair:** EC-1 (named session ID format) ↔ EC-2 (UUID session ID format)

## Test Cases

---

### EC-1: Named session ID (e.g., -default_topic) accepted

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::-default_topic`
- **Then:** Session content for the session stored as `-default_topic.jsonl` in the current project.; content from `-default_topic` session displayed
- **Exit:** 0
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-2: UUID session ID accepted

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::feed0001-0000-4000-8000-000000000001`
- **Then:** Session content for the session stored as `feed0001-0000-4000-8000-000000000001.jsonl`.; + content from UUID session displayed
- **Exit:** 0
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-3: Empty value rejected

- **Commands:** `.session.show`
- **Given:** clean environment
- **When:** `clg .session.show session_id::`
- **Then:** Error about empty session ID value (e.g., `session_id must be non-empty`).; + error about empty session_id value
- **Exit:** 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-4: Unknown session ID exits with error

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::-nonexistent-session-zzz`
- **Then:** `session not found: -nonexistent-session-zzz`; + error message `session not found: -nonexistent-session-zzz`
- **Exit:** 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-5: Required in .session.export — missing exits with 1

- **Commands:** `.session.export`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.export output::/tmp/out.md`
- **Then:** Error indicating `session_id::` is required for `.session.export`.; + error about missing `session_id::` for `.session.export`
- **Exit:** 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-6: Required in .session.show — missing exits with 1

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show` (run from a directory with a known project in the fixture, no `session_id::`)
- **Then:** Argument error naming the missing parameter (`The required argument 'session_id' is missing`) — no fallback to a project view, which is [`.project.show`](../command/03_project_show.md)'s job.; + missing-argument error on stderr
- **Exit:** 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-7: Whitespace-only value rejected

- **Commands:** `.session.show`
- **Given:** clean environment
- **When:** `clg .session.show session_id::   ` (value is spaces only)
- **Then:** Error about invalid or empty session ID value.; + error about whitespace-only session_id value
- **Exit:** 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)
