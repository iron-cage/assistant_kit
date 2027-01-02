# Parameter :: `show_results::`

<!-- BUG-668 — EC-10: any Boolean spelling turns it on, as unilang's parse takes it -->

Edge case tests for the `show_results::` parameter. Tests validate that `.session.tail` prints each tool result beneath the call
it answers, what a result body holds and leaves out, how it shares the fold with its turn, and which modes override it.

**Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | `show_results::1` prints each result beneath its call | Happy Path |
| EC-2 | Unset and `show_results::0` print no result body | Default |
| EC-3 | A failed call's output prints beneath `↳ error` | Happy Path |
| EC-4 | An empty result prints no body | Boundary |
| EC-5 | Result lines count toward the fold; the hint keeps `show_results::1` | Interaction |
| EC-6 | `full::1 show_results::1` prints a long result whole | Interaction |
| EC-7 | `compact::1` and `fields::` win over `show_results::1` | Precedence |
| EC-8 | A result body holds no control characters | Boundary |
| EC-9 | Folded, a result line past 304 columns is cut short | Boundary |
| EC-10 | Any Boolean spelling turns it on; a non-boolean is rejected | Type Validation |

## Test Coverage Summary

- Happy Path: 2 tests (EC-1, EC-3)
- Default: 1 test (EC-2)
- Boundary: 3 tests (EC-4, EC-8, EC-9)
- Interaction: 2 tests (EC-5, EC-6)
- Precedence: 1 test (EC-7)
- Type Validation: 1 test (EC-10)

**Total:** 10 edge cases

**Behavioral Divergence Pair:** EC-1 (`show_results::1`, the body printed) ↔ EC-2 (unset, the size label only)

## Test Cases

---

### EC-1: `show_results::1` prints each result beneath its call

- **Commands:** `.session.tail`
- **Given:** one `git status --short` call whose result, in a later record, is `RESULTLINEA`, a tab-led `RESULTLINEB`, a blank line
  and `RESULTLINED`
- **When:** `clg .session.tail last::1 show_results::1`
- **Then:** the `⚙ Bash · git status --short` headline and its `↳ 4 lines` label are unchanged, followed by `│ RESULTLINEA`,
  `│ ` and a tab before `RESULTLINEB`, a bare `│`, and `│ RESULTLINED`
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-2: Unset and `show_results::0` print no result body

- **Commands:** `.session.tail`
- **Given:** EC-1's session
- **When:** `clg .session.tail last::1`, and `clg .session.tail last::1 show_results::0`
- **Then:** neither prints `RESULTLINEA`: the call shows only its `↳ 4 lines` label
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-3: A failed call's output prints beneath `↳ error`

- **Commands:** `.session.tail`
- **Given:** one call whose error result is `cat: missing: No such file` and `second error line`
- **When:** `clg .session.tail show_results::1`
- **Then:** `↳ error` is followed by `│ cat: missing: No such file` and `│ second error line`
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-4: An empty result prints no body

- **Commands:** `.session.tail`
- **Given:** one turn of two calls: `true`, whose result is empty, and `echo ONLY`, whose result is `ONLY`
- **When:** `clg .session.tail show_results::1`
- **Then:** no `│` line follows `↳ empty`; a blank line, then `⚙ Bash · echo ONLY`, its `↳ 1 line` label and `│ ONLY`
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-5: Result lines count toward the fold; the hint keeps `show_results::1`

- **Commands:** `.session.tail`
- **Given:** one call whose result is 20 lines, `RESULT01` to `RESULT20`
- **When:** `clg .session.tail show_results::1`, then the call its fold hint names
- **Then:** the headline and `RESULT01` to `RESULT07` print and `RESULT08` does not; the hint reads
  `⋯ 13 more lines · clg .session.tail …` and carries `show_results::1`; its call prints `│ RESULT20`
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-6: `full::1 show_results::1` prints a long result whole

- **Commands:** `.session.tail`
- **Given:** one call whose result is 65 lines, `RESULT01` to `RESULT65`
- **When:** `clg .session.tail last::0 full::1 show_results::1`
- **Then:** `↳ 65 lines` is followed by `│ RESULT01` through `│ RESULT65`, and no `⋯` hint prints
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-7: `compact::1` and `fields::` win over `show_results::1`

- **Commands:** `.session.tail`
- **Given:** one call whose result is two lines
- **When:** `clg .session.tail compact::1 show_results::1`, and `clg .session.tail fields::content show_results::1`
- **Then:** each prints, byte for byte, what it prints without `show_results::1`
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-8: A result body holds no control characters

- **Commands:** `.session.tail`
- **Given:** one call whose result is a progress line `50%`, a carriage return, an erase-line escape and `100%` with a bell,
  then `DONE` in colour escapes
- **When:** `clg .session.tail show_results::1`
- **Then:** `↳ 2 lines` is followed by `│ 100%` and `│ DONE`, and no escape, carriage return or bell reaches stdout
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-9: Folded, a result line past 304 columns is cut short

- **Commands:** `.session.tail`
- **Given:** one call whose result is a single 1000-character line, `LONG`, 993 `x` and `END`
- **When:** `clg .session.tail show_results::1`, then the same with `full::1`
- **Then:** folded, the line prints 304 columns after its gutter, ending in `…`, and the hint reads
  `⋯ 1 line cut short · clg .session.tail …`; with `full::1` it prints whole and no hint prints
- **Exit:** 0
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### EC-10: Any Boolean spelling turns it on; a non-boolean is rejected

- **Commands:** `.session.tail`
- **Given:** one call whose result is `RESULTLINEA`
- **When:** `clg .session.tail show_results::YES`, then `clg .session.tail show_results::abc`
- **Then:** `YES` prints what `show_results::1` prints, where `show_results::0` prints less; `abc` fails, and stderr is
  `Argument Error: Cannot coerce value for argument 'show_results' to Boolean. Invalid boolean value`
- **Exit:** 0, then 1
- **Source:** [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)
