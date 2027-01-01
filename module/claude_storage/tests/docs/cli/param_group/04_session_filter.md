# Parameter Group :: Session Filter

Interaction tests for the Session Filter group (`session::`, `agent::`, `min_entries::`). Tests verify that the filters AND-combine.

**Source:** [param_group/04_session_filter.md](../../../../docs/cli/param_group/04_session_filter.md)

> **Note:** CC-5–CC-7 run on [`.project.list`](../command/07_project_list.md), the group's only full implementor, with `detail::sessions scope::global`; they were written against the removed `.list` and keep their meaning. CC-1–CC-4 tested `.list`'s auto-enabled session display and its `show_sessions::0` override. `.project.list` has neither: session filters narrow the counts of the default `detail::projects` view, and `detail::sessions` must be passed explicitly to see session lines. They were retired with `.list` and the IDs aren't reused.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| CC-5 | session:: + agent:: combined filters sessions by both | Combined Filter |
| CC-6 | session:: + min_entries:: combined filters by both criteria | Combined Filter |
| CC-7 | All three filters are AND-combined (not OR) | Filter Logic |

## Test Coverage Summary

- Combined Filter: 2 tests (CC-5, CC-6)
- Filter Logic: 1 test (CC-7)

## Test Cases

---

### CC-5: session:: + agent:: combined filters sessions by both

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding main session `main-commit` and agent sessions `agent-commit-123` and `agent-other-456` attached to it.
- **When:** `clg .project.list detail::sessions scope::global session::commit agent::1`
- **Then:** Only `agent-commit-123` is listed — it alone matches both filters; `main-commit` fails `agent::1`, `agent-other-456` fails `session::commit`.; only sessions matching both filters
- **Exit:** 0
- **Source:** [param_group/04_session_filter.md](../../../../docs/cli/param_group/04_session_filter.md)

---

### CC-6: session:: + min_entries:: combined filters by both criteria

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding `short-commit` (3 entries), `long-commit` (8 entries), and `long-default` (8 entries).
- **When:** `clg .project.list detail::sessions scope::global session::commit min_entries::5`
- **Then:** Only `long-commit` is listed; `short-commit` is below the threshold and `long-default` lacks the substring.; only sessions meeting both criteria
- **Exit:** 0
- **Source:** [param_group/04_session_filter.md](../../../../docs/cli/param_group/04_session_filter.md)

---

### CC-7: All three filters are AND-combined (not OR)

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding main session `main-anchor` (2 entries) with agent sessions `agent-commit-long` (6 entries), `agent-other-long` (6 entries), and `agent-commit-short` (2 entries) attached to it, plus main session `main-commit-long` (6 entries).
- **When:** `clg .project.list detail::sessions scope::global session::commit agent::1 min_entries::5`
- **Then:** Only `agent-commit-long` is listed; each other candidate fails exactly one filter.; only sessions satisfying ALL three filters simultaneously
- **Exit:** 0
- **Source:** [param_group/04_session_filter.md](../../../../docs/cli/param_group/04_session_filter.md)
