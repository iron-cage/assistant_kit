# Parameter Group :: Session Identification

<!-- BUG-649 — CC-7: `.session.tail` resolves `session_id::` as `.session.show` does -->

Interaction tests for the Session Identification group (`session_id::`). Tests verify direct session access behavior in `.session.show`, `.session.export` and `.session.tail`.

**Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| CC-1 | session_id:: in .session.show displays session content | Cross-Command |
| CC-2 | session_id:: in .session.export exports the same session | Cross-Command |
| CC-3 | Same session_id:: value resolves same session in both commands | Cross-Command Consistency |
| CC-4 | session_id:: required in both .session.export and .session.show | Required |
| CC-5 | session_id:: depends on project:: for scoping | Dependency |
| CC-6 | session_id:: without project:: resolves via cwd | Dependency |
| CC-7 | session_id:: resolves the same session in .session.tail as in .session.show | Cross-Command Consistency |

## Test Coverage Summary

- Cross-Command: 2 tests (CC-1, CC-2)
- Cross-Command Consistency: 2 tests (CC-3, CC-7)
- Required: 1 test (CC-4)
- Dependency: 2 tests (CC-5, CC-6)

## Test Cases

---

### CC-1: session_id:: in .session.show displays session content

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a project at cwd containing session `test-session-uuid`.
- **When:** `clg .session.show session_id::test-session-uuid`
- **Then:** Conversation content from the specified session with user/assistant entries.; session content displayed
- **Exit:** 0
- **Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)

---

### CC-2: session_id:: in .session.export exports the same session

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a project at cwd containing session `test-session-uuid`.
- **When:** `clg .session.export session_id::test-session-uuid`
- **Then:** Valid JSONL content from the specified session written to stdout.; valid JSONL output for the specified session
- **Exit:** 0
- **Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)

---

### CC-3: Same session_id:: value resolves same session in both commands

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a project at cwd containing session `test-session-uuid` with a known entry count of 4.
- **When:** `clg .session.show session_id::test-session-uuid` and `clg .session.export session_id::test-session-uuid`
- **Then:** Both commands operate on the same session; `.session.export` JSONL line count matches entry count visible in `.session.show`.; in both + consistent session resolution and entry counts
- **Exit:** 0
- **Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)

---

### CC-4: session_id:: required in both .session.export and .session.show

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a project at cwd.
- **When:** `clg .session.export` (no `session_id::`) and `clg .session.show` (no `session_id::`)
- **Then:** Both exit 1 with an error on stderr; `.session.show`'s names the missing argument (`The required argument 'session_id' is missing`). Neither falls back to another target — the project-level view `.show` once rendered without `session_id::` is now [`.project.show`](../command/03_project_show.md).; both exit 1 + missing-argument error
- **Exit:** 1
- **Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)

---

### CC-5: session_id:: depends on project:: for scoping

- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with two projects — `/home/testuser/project-a` and `/home/testuser/project-b` — each having a session named `-default_topic`. Run from a directory that is not either project.
- **When:** `clg .session.show session_id::-default_topic project::/home/testuser/project-a`
- **Then:** Session content from `project-a`'s `-default_topic` session, not from `project-b`.; session resolved within the specified project scope
- **Exit:** 0
- **Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)

---

### CC-6: session_id:: without project:: resolves via cwd

- **Given:** `cd /home/testuser/project-a && export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with project at `/home/testuser/project-a` having session `-default_topic`.
- **When:** `clg .session.show session_id::-default_topic` (no `project::`)
- **Then:** Session content from `project-a`'s `-default_topic` session.; session resolved via cwd-matched project
- **Exit:** 0
- **Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)

---

### CC-7: session_id:: resolves the same session in .session.tail as in .session.show

- **Given:** two sessions in one project, `aaaa1111-…` and `aaaa2222-…`, each ending with its own marker message
- **When:** `clg .session.tail session_id::aaaa1111` and `clg .session.show session_id::aaaa1111`; then both with `session_id::aaaa`
- **Then:** both print the first session's message and not the second's; given the prefix both sessions start with, both fail with one message,
  `session_id 'aaaa' matches 2 sessions: aaaa1111-…, aaaa2222-…`
- **Exit:** 0, then 1
- **Source:** [param_group/03_session_identification.md](../../../../docs/cli/param_group/03_session_identification.md)
