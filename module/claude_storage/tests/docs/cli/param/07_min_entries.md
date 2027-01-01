# Parameter :: `min_entries::`

Edge case tests for the `min_entries::` parameter. Tests validate non-negative integer enforcement and threshold filtering.

**Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md) | [type/01_entry_count.md](../../../../docs/cli/type/01_entry_count.md)

> **Note:** Every case runs on [`.project.list`](../command/07_project_list.md) with `detail::sessions scope::global`; `detail::sessions` is what puts session IDs in its output. EC-1–EC-6 and EC-8 were written against the removed `.list` and keep their meaning. EC-7 tested `.list`'s auto-enabled session display, which `.project.list` doesn't have; it was retired with `.list` and the ID isn't reused.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Value 0 accepted (no minimum) | Boundary Values |
| EC-2 | Value 1 accepted | Boundary Values |
| EC-3 | Large value (e.g., 10000) accepted | Boundary Values |
| EC-4 | Negative value rejected | Boundary Values |
| EC-5 | Float value rejected | Type Validation |
| EC-6 | String "ten" rejected | Type Validation |
| EC-8 | Unset shows all sessions (no threshold) | Default |

## Test Coverage Summary

- Boundary Values: 4 tests (EC-1, EC-2, EC-3, EC-4)
- Type Validation: 2 tests (EC-5, EC-6)
- Default: 1 test (EC-8)

**Total:** 7 edge cases

**Behavioral Divergence Pair:** EC-1 (min_entries::0, both sessions listed) ↔ EC-3 (min_entries::10000, none listed)

## Test Cases

---

### EC-1: Value 0 accepted (no minimum)

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding `session-short` (2 entries) and `session-long` (6 entries)
- **When:** `clg .project.list detail::sessions scope::global min_entries::0`
- **Then:** No threshold: both `session-short` and `session-long` listed.; + both sessions listed
- **Exit:** 0
- **Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md)

---

### EC-2: Value 1 accepted

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding `session-short` (2 entries) and `session-long` (6 entries)
- **When:** `clg .project.list detail::sessions scope::global min_entries::1`
- **Then:** Both sessions listed — each has at least 1 entry.; + both sessions listed
- **Exit:** 0
- **Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md)

---

### EC-3: Large value (e.g., 10000) accepted

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding `session-short` (2 entries) and `session-long` (6 entries)
- **When:** `clg .project.list detail::sessions scope::global min_entries::10000`
- **Then:** Accepted rather than rejected as out of range; no session reaches the threshold, so none is listed.; + exit 0 with neither session listed
- **Exit:** 0
- **Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md)

---

### EC-4: Negative value rejected

- **Commands:** `.project.list`
- **Given:** clean environment
- **When:** `clg .project.list min_entries::-1`
- **Then:** `Invalid min_entries: -1. Must be non-negative`; + error names the rejected value
- **Exit:** 1
- **Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md)

---

### EC-5: Float value rejected

- **Commands:** `.project.list`
- **Given:** clean environment
- **When:** `clg .project.list min_entries::2.5`
- **Then:** `Argument Error: Cannot coerce value for argument 'min_entries' to Integer. invalid digit found in string`; + Integer coercion error naming `min_entries`
- **Exit:** 1
- **Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md)

---

### EC-6: String "ten" rejected

- **Commands:** `.project.list`
- **Given:** clean environment
- **When:** `clg .project.list min_entries::ten`
- **Then:** `Argument Error: Cannot coerce value for argument 'min_entries' to Integer. invalid digit found in string`; + Integer coercion error naming `min_entries`
- **Exit:** 1
- **Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md)

---

### EC-8: Unset shows all sessions (no threshold)

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding `session-short` (2 entries) and `session-long` (6 entries)
- **When:** `clg .project.list detail::sessions scope::global`
- **Then:** All sessions listed without any entry-count filter applied.; + both sessions listed (no implicit threshold)
- **Exit:** 0
- **Source:** [param/07_min_entries.md](../../../../docs/cli/param/07_min_entries.md)
