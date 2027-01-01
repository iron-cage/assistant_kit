# Parameter :: `count::`

Edge case tests for the `count::` parameter. Tests validate Boolean parsing, count-only output under `ids::1`, and the empty-project and no-`ids::` cases.

**Source:** [param/21_count.md](../../../../docs/cli/param/21_count.md)

> **Note:** Every case runs on [`.project.list`](../command/07_project_list.md), the parameter's only command. EC-1–EC-6 tested the removed `.list`, whose `count::1` counted every listed project — a role `.storage.count` (`target::projects`) serves now; they were retired with `.list` and the IDs aren't reused. `.project.list`'s `count::` is narrower: it only acts together with `ids::1` (see [`31_ids.md`](../../../../docs/cli/param/31_ids.md)), replacing one `project::`-selected project's conversation-ID listing with its bare-integer count; EC-7–EC-12 cover that. Known gap: EC-7's fixture holds no orphan agent session. With one, `count::1` currently prints one more than `ids::1` lists, because the count includes conversation groups without a root session, which the listing skips (`src/cli/projects.rs`, `ids::` branch). That case isn't specified either way yet.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-7 | `ids::1 count::1` outputs the bare-integer count of the listed IDs | Count Mode |
| EC-8 | `count::0` leaves the `ids::1` listing unchanged | Default |
| EC-9 | `count::2` rejected | Boundary Values |
| EC-10 | `count::true` accepted as truthy | Type Validation |
| EC-11 | Empty project outputs `0` | Empty State |
| EC-12 | `count::1` without `ids::1` has no effect | Scope |

## Test Coverage Summary

- Count Mode: 1 test (EC-7)
- Default: 1 test (EC-8)
- Boundary Values: 1 test (EC-9)
- Type Validation: 1 test (EC-10)
- Empty State: 1 test (EC-11)
- Scope: 1 test (EC-12)

**Total:** 6 edge cases

**Behavioral Divergence Pair:** EC-7 (count::1, bare integer) ↔ EC-8 (count::0, ID listing)

## Test Cases

---

### EC-7: `ids::1 count::1` outputs the bare-integer count of the listed IDs

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project at `{path}` holding three sessions (`session-a`, `session-b`, `session-c`) and no agent sessions
- **When:** `clg .project.list project::{path} ids::1 count::1`
- **Then:** `3` and nothing else — the number of IDs the same query lists without `count::`.; + stdout is the bare integer only
- **Exit:** 0
- **Source:** [param/21_count.md](../../../../docs/cli/param/21_count.md)

---

### EC-8: `count::0` leaves the `ids::1` listing unchanged

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project at `{path}` holding three sessions (`session-a`, `session-b`, `session-c`) and no agent sessions
- **When:** `clg .project.list project::{path} ids::1 count::0`
- **Then:** The three session IDs, one per line — byte-identical to omitting `count::`.; + output equals the plain `ids::1` listing
- **Exit:** 0
- **Source:** [param/21_count.md](../../../../docs/cli/param/21_count.md)

---

### EC-9: `count::2` rejected

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project at `{path}` holding three sessions (`session-a`, `session-b`, `session-c`) and no agent sessions
- **When:** `clg .project.list project::{path} ids::1 count::2`
- **Then:** `Argument Error: Cannot coerce value for argument 'count' to Boolean. Invalid boolean value`; + error names `count` and its Boolean type
- **Exit:** 1
- **Source:** [param/21_count.md](../../../../docs/cli/param/21_count.md)

---

### EC-10: `count::true` accepted as truthy

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project at `{path}` holding three sessions (`session-a`, `session-b`, `session-c`) and no agent sessions
- **When:** `clg .project.list project::{path} ids::1 count::true`
- **Then:** `3` — the Boolean parser takes `true` (like `yes`) as a truthy spelling.; + same output as `count::1`
- **Exit:** 0
- **Source:** [param/21_count.md](../../../../docs/cli/param/21_count.md)

---

### EC-11: Empty project outputs `0`

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with an empty project directory `feed0002-0000-4000-8000-000000000002`
- **When:** `clg .project.list project::feed0002-0000-4000-8000-000000000002 ids::1 count::1`
- **Then:** `0`; + a bare zero, not empty output or an error
- **Exit:** 0
- **Source:** [param/21_count.md](../../../../docs/cli/param/21_count.md)

---

### EC-12: `count::1` without `ids::1` has no effect

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project at `{path}` holding three sessions (`session-a`, `session-b`, `session-c`) and no agent sessions
- **When:** `clg .project.list scope::global count::1`
- **Then:** The regular project listing, unchanged — `count::` only acts under `ids::1`.; + output identical to `clg .project.list scope::global`, not a bare integer
- **Exit:** 0
- **Source:** [param/21_count.md](../../../../docs/cli/param/21_count.md)
