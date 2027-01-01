# Parameter Group :: Project Scope

Interaction tests for the Project Scope group (`project::`). Tests verify consistent project resolution across commands using this group.

**Source:** [param_group/02_project_scope.md](../../../../docs/cli/param_group/02_project_scope.md)

> **Note:** CC-6 sweeps the five commands that resolve one project for display, search, export, or counting: `.project.show`, `.session.show`, `.session.search`, `.session.export`, `.storage.count`. [`.project.list`](../command/07_project_list.md) is also a member — its `project::` pins the `ids::` scripting path, covered by its own command spec — and the removed `.list` is no longer part of the sweep.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| CC-1 | project:: resolves same project in .session.show and .session.search | Cross-Command Consistency |
| CC-2 | project:: with absolute path format works in .session.export | Format Resolution |
| CC-3 | project:: with UUID format works in .storage.count | Format Resolution |
| CC-4 | Absent project:: defaults to cwd in .session.show | Default Resolution |
| CC-5 | Absent project:: defaults to cwd in .session.export | Default Resolution |
| CC-6 | Same project:: value returns same project in all 5 commands | Cross-Command Consistency |

## Test Coverage Summary

- Cross-Command Consistency: 2 tests (CC-1, CC-6)
- Format Resolution: 2 tests (CC-2, CC-3)
- Default Resolution: 2 tests (CC-4, CC-5)

## Test Cases

---

### CC-1: project:: resolves same project in .session.show and .session.search

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with project at `/home/testuser/myproject` having a known session `VALID-UUID` and entries containing "hello".
- **When:** `clg .session.show session_id::VALID-UUID project::/home/testuser/myproject` and `clg .session.search query::hello project::/home/testuser/myproject`
- **Then:** `.session.show` returns session content from `myproject`; `.session.search` returns results scoped to `myproject` only.; in both commands + results scoped to the specified project
- **Exit:** 0
- **Source:** [param_group/02_project_scope.md](../../../../docs/cli/param_group/02_project_scope.md)

---

### CC-2: project:: with absolute path format works in .session.export

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with project at `/home/testuser/myproject` having session `VALID-UUID`.
- **When:** `clg .session.export session_id::VALID-UUID project::/home/testuser/myproject`
- **Then:** Session exported as valid JSONL to stdout.; valid JSONL output for the correct session
- **Exit:** 0
- **Source:** [param_group/02_project_scope.md](../../../../docs/cli/param_group/02_project_scope.md)

---

### CC-3: project:: with UUID format works in .storage.count

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a project stored under UUID directory `PROJ-UUID` containing 10 known entries.
- **When:** `clg .storage.count project::PROJ-UUID`
- **Then:** Entry count of 10 for the UUID-identified project.; correct count for the UUID-identified project
- **Exit:** 0
- **Source:** [param_group/02_project_scope.md](../../../../docs/cli/param_group/02_project_scope.md)

---

### CC-4: Absent project:: defaults to cwd in .session.show

- **Given:** `cd /home/testuser/myproject && export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with session `VALID-UUID` in that project.
- **When:** `clg .session.show session_id::VALID-UUID` (no `project::` param)
- **Then:** Session content from the cwd-matched project.
- **Exit:** 0
- **Source:** [param_group/02_project_scope.md](../../../../docs/cli/param_group/02_project_scope.md)

---

### CC-5: Absent project:: defaults to cwd in .session.export

- **Given:** `cd /home/testuser/myproject && export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with session `VALID-UUID` in that project.
- **When:** `clg .session.export session_id::VALID-UUID` (no `project::` param)
- **Then:** Session exported as JSONL from the cwd-matched project.; valid export from the cwd-resolved project
- **Exit:** 0
- **Source:** [param_group/02_project_scope.md](../../../../docs/cli/param_group/02_project_scope.md)

---

### CC-6: Same project:: value returns same project in all 5 commands

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with project at `/home/testuser/myproject` having 2 sessions and 10 entries.
- **When:** `.project.show`, `.session.show`, `.session.search`, `.session.export`, `.storage.count` all with `project::/home/testuser/myproject`
- **Then:** All commands operate on the same project; counts and session lists are consistent.; in all commands + consistent project resolution across all 5 commands
- **Exit:** 0
- **Source:** [param_group/02_project_scope.md](../../../../docs/cli/param_group/02_project_scope.md)
