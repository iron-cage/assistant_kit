# Parameter :: `output::`

<!-- BUG-658 — EC-5 and EC-8 give a blank `output::` to an export that would otherwise write -->
<!-- BUG-660 — EC-6's exit code for a failed write -->

Edge case tests for the `output::` parameter. Tests validate required enforcement, path handling, and overwrite behavior.

**Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Required — missing output:: exits with 1 | Required Enforcement |
| EC-2 | Absolute path accepted | Behavioral Divergence |
| EC-3 | ~ prefix path accepted | Path Expansion |
| EC-4 | Relative path accepted | Behavioral Divergence |
| EC-5 | Empty value rejected | Boundary Values |
| EC-6 | Nonexistent parent directory exits with 2 | Error Handling |
| EC-7 | Existing file is overwritten without error | Overwrite |
| EC-8 | Whitespace-only path rejected | Boundary Values |

## Test Coverage Summary

- Required Enforcement: 1 test (EC-1)
- Behavioral Divergence: 2 tests (EC-2, EC-4)
- Path Expansion: 1 test (EC-3)
- Boundary Values: 2 tests (EC-5, EC-8)
- Error Handling: 1 test (EC-6)
- Overwrite: 1 test (EC-7)

**Total:** 8 edge cases

**Behavioral Divergence Pair:** EC-2 (absolute path, file at absolute location) ↔ EC-4 (relative path, file at cwd-relative location)

## Test Cases

---

### EC-1: Required — missing output:: exits with 1

- **Commands:** `.session.export`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.export session_id::-default_topic`
- **Then:** stderr contains an error indicating `output::` is required or missing.; error indicating output path is required
- **Exit:** 1
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

---

### EC-2: Absolute path accepted

- **Commands:** `.session.export`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.export session_id::-default_topic output::/tmp/test-out/absolute.md`
- **Then:** No error; file written at the exact absolute path `/tmp/test-out/absolute.md`.; file created at specified absolute path
- **Exit:** 0
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

---

### EC-3: ~ prefix path accepted

- **Commands:** `.session.export`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.export session_id::-default_topic output::~/tmp/clg-test-output.md`
- **Then:** No error; file written at the expanded home-relative path.; file created at tilde-expanded path
- **Exit:** 0
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

---

### EC-4: Relative path accepted

- **Commands:** `.session.export`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.export session_id::-default_topic output::session-output.md`
- **Then:** No error; file written at `session-output.md` relative to cwd.; file created at relative path (resolved from cwd)
- **Exit:** 0
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

---

### EC-5: Empty value rejected

- **Commands:** `.session.export`
- **Given:** session `-default_topic` in the cwd's project
- **When:** `clg .session.export session_id::-default_topic 'output::""'`
- **Then:** error message `path must be non-empty` from the routine, nothing written; a bare `output::` is a parse error instead
- **Exit:** 1
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

---

### EC-6: Nonexistent parent directory exits with 2

- **Commands:** `.session.export`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.export session_id::-default_topic output::/nonexistent/dir/file.md`
- **Then:** stderr is one line starting `Export failed:`, naming the file it couldn't create and why; nothing is written
- **Exit:** 2
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

---

### EC-7: Existing file is overwritten without error

- **Commands:** `.session.export`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` + create `/tmp/test-out/existing.md` with sentinel content `ORIGINAL`
- **When:** `clg .session.export session_id::-default_topic output::/tmp/test-out/existing.md`
- **Then:** No error; file at `/tmp/test-out/existing.md` contains new export content (original sentinel content gone).; file overwritten (original content replaced)
- **Exit:** 0
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)

---

### EC-8: Whitespace-only path rejected

- **Commands:** `.session.export`
- **Given:** session `-default_topic` in the cwd's project
- **When:** `clg .session.export session_id::-default_topic output::" "`
- **Then:** error message `path must be non-empty`; no file named by the space is written
- **Exit:** 1
- **Source:** [param/08_output.md](../../../../docs/cli/param/08_output.md)
