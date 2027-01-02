# Parameter :: `path::`

<!-- BUG-658 — EC-4 gives `path::""`, which reaches the routine; a bare `path::` is a parse error -->

Edge case tests for the `path::` parameter. Tests validate semantics per-command, path expansion, and empty value handling.

**Source:** [param/09_path.md](../../../../docs/cli/param/09_path.md) | [type/10_storage_path.md](../../../../docs/cli/type/10_storage_path.md)

> **Note:** EC-5/EC-6 tested the removed `.list`'s `path::`, which acted as a path-substring filter. That role is now `.project.list`'s `filter::` (see [`29_filter.md`](29_filter.md)), a different parameter, so they were retired with `.list` and the IDs aren't reused. Every remaining case exercises `path::` as a path or scope anchor.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Absolute path accepted in .storage.show | Type Validation |
| EC-2 | ~ prefix expanded in .storage.show | Path Expansion |
| EC-3 | Relative path accepted in .project.exists | Type Validation |
| EC-4 | Empty value rejected | Boundary Values |
| EC-7 | Default in .project.exists resolves to cwd | Default |
| EC-8 | Nonexistent path in .project.exists exits with code 1 (not error) | Semantics (.project.exists) |

## Test Coverage Summary

- Type Validation: 2 tests (EC-1, EC-3)
- Path Expansion: 1 test (EC-2)
- Boundary Values: 1 test (EC-4)
- Default: 1 test (EC-7)
- Semantics (.project.exists): 1 test (EC-8)

**Total:** 6 edge cases

**Behavioral Divergence Pair:** EC-1 (absolute path in .storage.show) ↔ EC-2 (~ prefix in .storage.show)

## Test Cases

---

### EC-1: Absolute path accepted in .storage.show

- **Commands:** `.storage.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .storage.show path::/tmp/test-fixture`
- **Then:** Status output reflecting the storage at `/tmp/test-fixture` (same as default in this setup).; status output references the given absolute path as storage root
- **Exit:** 0
- **Source:** [param/09_path.md](../../../../docs/cli/param/09_path.md)

---

### EC-2: ~ prefix expanded in .storage.show

- **Commands:** `.storage.show`
- **Given:** clean environment
- **When:** `clg .storage.show path::~/.claude/`
- **Then:** Status output reflecting the storage at the expanded home path.; + `~` expanded correctly and storage at that path is reported
- **Exit:** 0
- **Source:** [param/09_path.md](../../../../docs/cli/param/09_path.md)

---

### EC-3: Relative path accepted in .project.exists

- **Commands:** `.project.exists`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` (fixture has no storage for `subdir/project`)
- **When:** `clg .project.exists path::subdir/project`
- **Then:** Exit 1 (no history for this path); relative path format accepted without a format-validation error
- **Exit:** 1
- **Source:** [param/09_path.md](../../../../docs/cli/param/09_path.md)

---

### EC-4: Empty value rejected

- **Commands:** `.storage.show`
- **Given:** clean environment
- **When:** `clg .storage.show 'path::""'`
- **Then:** error message `path must be non-empty` from the routine; a bare `path::` is a parse error instead
- **Exit:** 1
- **Source:** [param/09_path.md](../../../../docs/cli/param/09_path.md)

---

### EC-7: Default in .project.exists resolves to cwd

- **Commands:** `.project.exists`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .project.exists` (run from a directory that has a known project in the fixture)
- **Then:** Exit 0 indicating the cwd project has history.; + cwd project recognized as having history without explicit `path::` argument
- **Exit:** 0
- **Source:** [param/09_path.md](../../../../docs/cli/param/09_path.md)

---

### EC-8: Nonexistent path in .project.exists exits with code 1 (not error)

- **Commands:** `.project.exists`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .project.exists path::/tmp/nonexistent-dir-xyzabc`
- **Then:** "No session history found" or similar not-found message; no stack trace or exception output.; + graceful not-found message (not a crash or unhandled error)
- **Exit:** 1
- **Source:** [param/09_path.md](../../../../docs/cli/param/09_path.md)
