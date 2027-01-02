# Type :: 5. `ProjectId`

<!-- BUG-658 — TC-5 and TC-7: an empty or spaces-only value is rejected by every command that reads one -->
<!-- BUG-661 — TC-6's message for a missing project -->

Type constraint tests for `ProjectId` — multi-format project identifier.

**Source:** [type/05_project_id.md](../../../../docs/cli/type/05_project_id.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| TC-1 | Absolute path format accepted | Valid Input |
| TC-2 | Path-encoded ID format accepted | Valid Input |
| TC-3 | UUID format accepted | Valid Input |
| TC-4 | Path(...) form accepted | Valid Input |
| TC-5 | Empty input rejected | Invalid Input |
| TC-6 | Unresolvable project rejected | Not Found |
| TC-7 | Spaces-only input rejected | Invalid Input |

## Test Coverage Summary

- Valid Input: 4 tests (TC-1, TC-2, TC-3, TC-4)
- Invalid Input: 2 tests (TC-5, TC-7)
- Not Found: 1 test (TC-6)

**Total:** 7 cases

## Test Cases

---

### TC-1: Absolute path format accepted

- **Given:** Input string `"/home/alice/projects/my-app"` and project exists in storage
- **When:** `ProjectId` is parsed and resolved
- **Then:** Accepted; `path_encoded()` returns the path-encoded form of the input path

---

### TC-2: Path-encoded ID format accepted

- **Given:** Input string `"-home-alice-projects-my-app"` (starts with `-`) and project exists
- **When:** `ProjectId` is parsed and resolved
- **Then:** Accepted as path-encoded ID directly; `get()` returns the raw input

---

### TC-3: UUID format accepted

- **Given:** Input string `"feed0001-0000-4000-8000-000000000001"` and project exists
- **When:** `ProjectId` is parsed and resolved
- **Then:** Accepted; `is_uuid()` returns true

---

### TC-4: Path(...) form accepted

- **Given:** Input string `"Path(\"/home/alice/projects/my-app\")"` and project exists
- **When:** `ProjectId` is parsed and resolved
- **Then:** Accepted; path extracted from the `Path(...)` wrapper and encoded to path-encoded form

---

### TC-5: Empty input rejected

- **Given:** Input string `""`, from every command that reads a `ProjectId`
- **When:** `ProjectId` is parsed
- **Then:** Rejected; error message is `project must be non-empty`, never the storage's `projects/` directory as a project

---

### TC-6: Unresolvable project rejected

- **Given:** Input string `"/home/alice/no-such-project"` and no matching project in storage
- **When:** `ProjectId` is resolved
- **Then:** Rejected; error message starts `Failed to load project /home/alice/no-such-project: Project not found: `

---

### TC-7: Spaces-only input rejected

- **Given:** Input string `"   "`, from every command that reads a `ProjectId`
- **When:** `ProjectId` is parsed
- **Then:** Rejected; error message is `project must be non-empty`, never a UUID of the spaces
