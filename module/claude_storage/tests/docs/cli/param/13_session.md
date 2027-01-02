# Parameter :: `session::`

<!-- BUG-657 — EC-5 gives `session::""`, which reaches the filter -->

Edge case tests for the `session::` parameter (filter, not `session_id::`). Tests validate substring matching on `.project.list` and session scoping on `.storage.count`.

**Source:** [param/13_session.md](../../../../docs/cli/param/13_session.md) | [type/08_session_filter.md](../../../../docs/cli/type/08_session_filter.md)

> **Note:** EC-1–EC-5 run on [`.project.list`](../command/07_project_list.md) with `detail::sessions scope::global`; `detail::sessions` is what puts session IDs in its output. They were written against the removed `.list` and keep their meaning: a case-insensitive substring match. EC-6 tested `.list`'s auto-enabled session display, which `.project.list` doesn't have; it was retired with `.list` and the ID isn't reused. EC-7 runs on `.storage.count`.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Partial match at start of session ID | Matching |
| EC-2 | Partial match in middle of session ID | Matching |
| EC-3 | Case-insensitive match | Matching |
| EC-4 | No match returns empty results | Matching |
| EC-5 | Empty value rejected | Boundary Values |
| EC-7 | session:: in .storage.count restricts to matching session | Scoping |

## Test Coverage Summary

- Matching: 4 tests (EC-1, EC-2, EC-3, EC-4)
- Boundary Values: 1 test (EC-5)
- Scoping: 1 test (EC-7)

**Total:** 6 edge cases

**Behavioral Divergence Pair:** EC-1 (start-of-ID match) ↔ EC-2 (middle-of-ID match)

## Test Cases

---

### EC-1: Partial match at start of session ID

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding sessions `-default_topic` and `other-session`
- **When:** `clg .project.list detail::sessions scope::global session::default`
- **Then:** `-default_topic` listed; `other-session` filtered out.; + only IDs containing `default`
- **Exit:** 0
- **Source:** [param/13_session.md](../../../../docs/cli/param/13_session.md)

---

### EC-2: Partial match in middle of session ID

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding sessions `-default_topic` and `other-session`
- **When:** `clg .project.list detail::sessions scope::global session::topic`
- **Then:** `-default_topic` listed — the match is a substring anywhere in the ID, not a prefix; `other-session` filtered out.; + only IDs containing `topic`
- **Exit:** 0
- **Source:** [param/13_session.md](../../../../docs/cli/param/13_session.md)

---

### EC-3: Case-insensitive match

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding sessions `-default_topic` and `other-session`
- **When:** `clg .project.list detail::sessions scope::global session::DEFAULT`
- **Then:** Same listing as `session::default`.; + case-insensitive match
- **Exit:** 0
- **Source:** [param/13_session.md](../../../../docs/cli/param/13_session.md)

---

### EC-4: No match returns empty results

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding sessions `-default_topic` and `other-session`
- **When:** `clg .project.list detail::sessions scope::global session::zzznomatch999`
- **Then:** An empty listing, no error.; + no session IDs in output
- **Exit:** 0
- **Source:** [param/13_session.md](../../../../docs/cli/param/13_session.md)

---

### EC-5: Empty value rejected

- **Commands:** `.project.list`
- **Given:** two sessions in the cwd's project
- **When:** `clg .project.list detail::sessions scope::global 'session::""'`
- **Then:** error message `session filter must be non-empty`, never a list of every session; a bare `session::` is a parse error instead
- **Exit:** 1
- **Source:** [param/13_session.md](../../../../docs/cli/param/13_session.md)

---

### EC-7: session:: in .storage.count restricts to matching session

- **Commands:** `.storage.count`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .storage.count target::entries session::default`
- **Then:** Entry count only for sessions matching `default`; not a total across all sessions.; + count scoped to matching sessions only
- **Exit:** 0
- **Source:** [param/13_session.md](../../../../docs/cli/param/13_session.md)
