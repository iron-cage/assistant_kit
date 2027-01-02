# Parameter :: `case_sensitive::`

<!-- BUG-668 — EC-3 expects what unilang's Boolean parse does -->

Edge case tests for the `case_sensitive::` parameter. Tests validate boolean enforcement and search behavior impact.

**Source:** [param/02_case_sensitive.md](../../../../docs/cli/param/02_case_sensitive.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Value 0 uses case-insensitive matching | Behavior |
| EC-2 | Value 1 enables case-sensitive matching | Behavior |
| EC-3 | String "true" accepted as on | Type Validation |
| EC-4 | Omitted defaults to 0 (case-insensitive) | Default |
| EC-5 | case_sensitive::1 misses case-different matches | Behavior |
| EC-6 | case_sensitive::0 finds case-different matches | Behavior |

## Test Coverage Summary

- Behavior: 4 tests (EC-1, EC-2, EC-5, EC-6)
- Type Validation: 1 test (EC-3)
- Default: 1 test (EC-4)

**Total:** 6 edge cases

**Behavioral Divergence Pair:** EC-1 (case_sensitive::0, case-insensitive) ↔ EC-2 (case_sensitive::1, case-sensitive)

## Test Cases

---

### EC-1: Value 0 uses case-insensitive matching

- **Commands:** `.session.search`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` (fixture session must contain the word "Error" with uppercase E)
- **When:** `clg .session.search query::error case_sensitive::0`
- **Then:** stdout contains match results including lines with "Error", "ERROR", and "error".; case-different matches appear in results
- **Exit:** 0
- **Source:** [param/02_case_sensitive.md](../../../../docs/cli/param/02_case_sensitive.md)

---

### EC-2: Value 1 enables case-sensitive matching

- **Commands:** `.session.search`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` (fixture session must contain "Error" but not "error" in lowercase)
- **When:** `clg .session.search query::Error case_sensitive::1`
- **Then:** stdout contains matches for "Error" exactly; lowercase "error" entries are not returned.; only exact-case matches returned
- **Exit:** 0
- **Source:** [param/02_case_sensitive.md](../../../../docs/cli/param/02_case_sensitive.md)

---

### EC-3: String "true" accepted as on

- **Commands:** `.session.search`
- **Given:** one session in `proj-cs3` whose last message is `test value`
- **When:** `clg .session.search query::TEST case_sensitive::true project::proj-cs3`
- **Then:** the output of `case_sensitive::1`, no match, where `case_sensitive::0` finds the message
- **Exit:** 0
- **Source:** [param/02_case_sensitive.md](../../../../docs/cli/param/02_case_sensitive.md)

---

### EC-4: Omitted defaults to 0 (case-insensitive)

- **Commands:** `.session.search`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` (fixture session must contain "Error" with uppercase E)
- **When:** `clg .session.search query::error`
- **Then:** stdout contains matches including "Error", "ERROR", and "error" — identical to EC-1 with explicit `case_sensitive::0`.; case-different matches appear (default case-insensitive behavior applied)
- **Exit:** 0
- **Source:** [param/02_case_sensitive.md](../../../../docs/cli/param/02_case_sensitive.md)

---

### EC-5: case_sensitive::1 misses case-different matches

- **Commands:** `.session.search`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` (fixture session must contain "ERROR" in all caps but not "error" in lowercase)
- **When:** `clg .session.search query::error case_sensitive::1`
- **Then:** stdout returns no matches (or fewer matches) because the lowercase query does not match the uppercase stored content.; uppercase-only stored content not returned when searching lowercase with case_sensitive::1
- **Exit:** 0
- **Source:** [param/02_case_sensitive.md](../../../../docs/cli/param/02_case_sensitive.md)

---

### EC-6: case_sensitive::0 finds case-different matches

- **Commands:** `.session.search`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` (fixture session must contain "ERROR", "Error", and "error")
- **When:** `clg .session.search query::error case_sensitive::0`
- **Then:** stdout returns all three case variations: "ERROR", "Error", and "error".; all case variants of the query term returned in results
- **Exit:** 0
- **Source:** [param/02_case_sensitive.md](../../../../docs/cli/param/02_case_sensitive.md)
