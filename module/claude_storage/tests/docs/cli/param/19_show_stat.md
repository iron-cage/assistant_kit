# Parameter :: `show_stat::`

<!-- BUG-668 — EC-3 expects what unilang's Boolean parse does -->

Edge case tests for the `show_stat::` parameter. Tests validate boolean acceptance, default behavior, and mode interaction.

**Source:** [param/19_show_stat.md](../../../../docs/cli/param/19_show_stat.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Value 0 accepted (default, no footer) | Valid Input |
| EC-2 | Value 1 accepted (no-op, no footer) | Valid Input |
| EC-3 | Non-boolean value rejected | Type Validation |
| EC-4 | Omitted uses default of 0 | Default |
| EC-5 | No effect in metadata mode (metadata::1) | Mode Interaction |
| EC-6 | Combined with show_tokens::1 | Parameter Interaction |

## Test Coverage Summary

- Valid Input: 2 tests (EC-1, EC-2)
- Type Validation: 1 test (EC-3)
- Default: 1 test (EC-4)
- Mode Interaction: 1 test (EC-5)
- Parameter Interaction: 1 test (EC-6)

**Total:** 6 edge cases

## Test Cases

---

### EC-1: Value 0 accepted (default, no footer)

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::session-test show_stat::0`
- **Then:** Session content displayed without statistics footer
- **Exit:** 0
- **Source:** [param/19_show_stat.md](../../../../docs/cli/param/19_show_stat.md)

---

### EC-2: Value 1 accepted (no-op, no footer)

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::session-test show_stat::1`
- **Then:** Session content displayed identically to `show_stat::0` — no separate statistics footer (content mode's key:val attribute block already shows the equivalent fields unconditionally)
- **Exit:** 0
- **Source:** [param/19_show_stat.md](../../../../docs/cli/param/19_show_stat.md)

---

### EC-3: Non-boolean value rejected

- **Commands:** `.session.show`
- **Given:** an empty storage root
- **When:** `clg .session.show session_id::any show_stat::abc`
- **Then:** stderr is `Argument Error: Cannot coerce value for argument 'show_stat' to Boolean. Invalid boolean value`
- **Exit:** 1
- **Source:** [param/19_show_stat.md](../../../../docs/cli/param/19_show_stat.md)

---

### EC-4: Omitted uses default of 0

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::session-test`
- **Then:** Session content displayed without statistics footer (same as show_stat::0)
- **Exit:** 0
- **Source:** [param/19_show_stat.md](../../../../docs/cli/param/19_show_stat.md)

---

### EC-5: No effect in metadata mode (metadata::1)

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::session-test show_stat::1 show_metadata::1`
- **Then:** Metadata mode output (structured fields); statistics footer not appended
- **Exit:** 0
- **Source:** [param/19_show_stat.md](../../../../docs/cli/param/19_show_stat.md)

---

### EC-6: Combined with show_tokens::1

- **Commands:** `.session.show`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture`
- **When:** `clg .session.show session_id::session-test show_stat::1 show_tokens::1`
- **Then:** Output includes the token usage section; `show_stat::1` remains a no-op (no separate statistics footer)
- **Exit:** 0
- **Source:** [param/19_show_stat.md](../../../../docs/cli/param/19_show_stat.md)
