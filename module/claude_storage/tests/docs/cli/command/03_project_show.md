# Command :: `.project.show`

Integration tests for the `.project.show` command. Tests verify the project overview: cwd-based and explicit `project::` resolution, the tail window, and its projection.

**Source:** [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| INT-1 | No args shows current project's overview | Location-Aware |
| INT-3 | project:: selects explicit project | Project View |
| INT-7 | Exit code 1 when cwd has no project | Exit Codes |
| INT-8 | project:: with path-encoded ID | Project View |
| INT-20 | fields:: applies to the project-overview tail window, not just session-detail | Field Projection |
| INT-24 | A user entry holding only a successful tool result is named, not left blank | Content Rendering |

## Test Coverage Summary

- Location-Aware: 1 test (INT-1)
- Project View: 2 tests (INT-3, INT-8)
- Exit Codes: 1 test (INT-7)
- Field Projection: 1 test (INT-20)
- Content Rendering: 1 test (INT-24)

> **Known gap:** this catalog's `INT-N` numbering doesn't cover the `T07`–`T18` cases and other named tests in `tests/cli_cmd_project_show_test.rs` (added by tasks 513/525/526) — pre-existing staleness, flagged here rather than left implicit. IDs keep the numbering they had in the combined `.show` catalog: its session-detail cases moved to [`17_session_show.md`](17_session_show.md), and `T06`/`T15` were retired with the split, superseded by `tests/command_naming_test.rs` T11 (`.project.show` rejects session parameters).

## Test Cases

---

### INT-1: No args shows current project's overview

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .project.show
```

**Expected behavior:**
- Fixture: a project whose path-encoding matches the test's cwd, with 3 sessions; run from that cwd
- A summary block (project path, storage dir, session counts by type, total entries, first/last timestamp) followed by the last `last::` messages (default `10`) of the cwd project's most-recently-active session; the per-session list appears only under `detail::sessions`
- Exit code: 0
- **Source:** [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md)

---

### INT-3: project:: selects explicit project

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .project.show project::alpha
```

**Expected behavior:**
- Fixture: projects `alpha` and `beta`; run from a cwd that does not correspond to either project
- Session list for project `alpha`; no sessions from `beta` or any cwd-resolved project
- Exit code: 0
- **Source:** [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md)

---

### INT-7: Exit code 1 when cwd has no project

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .project.show
```

**Expected behavior:**
- Fixture: run from a directory (e.g., `/tmp`) that has no matching storage project
- Error message on stderr indicating the current directory has no project in storage
- Exit code: 1
- **Source:** [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md)

---

### INT-8: project:: with path-encoded ID

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .project.show project::-home-alice-projects-alpha
```

**Expected behavior:**
- Fixture: project stored with path-encoded ID `-home-alice-projects-alpha`, with 3 sessions
- Summary block followed by the full list of all sessions for the project with path-encoded ID `-home-alice-projects-alpha`
- Exit code: 0
- **Source:** [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md)

---

### INT-20: fields:: applies to the project-overview tail window, not just session-detail

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .project.show fields::timestamp last::5
```

**Expected behavior:**
- Fixture: cwd-resolved project, most-recently-active session with ≥5 known entries
- Project summary block unchanged, followed by field-projection blocks (not chat-log content) for the last 5 entries — proves `fields::` is not session-detail-only
- Exit code: 0
- **Source:** [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md); [param/32_fields.md](../param/32_fields.md) EC-10

---

### INT-24: A user entry holding only a successful tool result is named, not left blank

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .project.show last::2
```

**Expected behavior:**
- Fixture: a raw two-record session — an assistant `tool_use` and the user `tool_result` answering it
- The user entry's `TIMESTAMP · User:` header is followed by `↳ tool result`; the output contains no header standing over a blank line
- Exit code: 0
- `.session.tail` folds a successful `tool_result` onto the `⚙` line of the call it answers, so it never prints one alone. `.project.show`'s chat-log view has no call to fold onto — suppressing the block there left two lines that said nothing, and no way to distinguish an empty entry from a broken one
- **Source:** [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md)

---
