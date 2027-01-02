# Parameter :: `session_id::`

<!-- BUG-649 — EC-8: `.session.tail` takes `session_id::`, optional, and not with `topic::` -->
<!-- BUG-659 — EC-3 gives `session_id::""`; EC-3 and EC-7 name the check's message -->
<!-- BUG-661 — EC-4's message for a missing session -->

Edge case tests for the `session_id::` parameter (direct identifier, not filter). Tests validate required enforcement, not-found handling, and its optional use in `.session.tail`.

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
| EC-8 | Optional in .session.tail — selects by ID or prefix; with topic:: rejected | Optional Behavior |

## Test Coverage Summary

- Format: 2 tests (EC-1, EC-2)
- Boundary Values: 2 tests (EC-3, EC-7)
- Error Handling: 1 test (EC-4)
- Required Enforcement: 1 test (EC-5)
- Required Behavior: 1 test (EC-6)
- Optional Behavior: 1 test (EC-8)

**Total:** 8 edge cases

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
- **When:** `clg .session.show 'session_id::""'`
- **Then:** error message `session_id must be non-empty`; a bare `session_id::` is a parse error instead
- **Exit:** 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-4: Unknown session ID exits with error

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`, holding project `proj-sid4` with one session
- **When:** `clg .session.show session_id::-nonexistent-session-zzz project::proj-sid4`
- **Then:** stderr is exactly `Session not found: -nonexistent-session-zzz`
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
- **Given:** an empty storage root
- **When:** `clg .session.show 'session_id::   '` (value is spaces only)
- **Then:** error message `session_id must be non-empty`; a failed lookup names the session too, so only the message shows the check ran
- **Exit:** 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### EC-8: Optional in .session.tail — selects by ID or prefix; with topic:: rejected

- **Commands:** `.session.tail`
- **Given:** an older session `aaaaaaaa-…` and a newer session `bbbbbbbb-…` in the cwd's project
- **When:** `clg .session.tail session_id::aaaaaaaa`, then `clg .session.tail session_id::aaaaaaaa topic::work`
- **Then:** the first prints the older session, though recency alone picks the newer one; the second fails naming both parameters:
  `session_id:: and topic:: both name a session; give only one`
- **Exit:** 0, then 1
- **Source:** [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)
