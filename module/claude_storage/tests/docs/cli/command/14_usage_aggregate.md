# Command :: `.usage.aggregate`

<!-- BUG-664 — INT-12 smoke-tests the command's own copy of the depth walk -->

Integration tests for the `.usage.aggregate` command, implemented in `tests/cli_cmd_usage_aggregate_test.rs`. Tests verify grouping (session/project/model/day), `sort::`/`order::` wiring, column projection (`columns::`), the `model::` filter's percent-recompute-against-filtered-total behavior, `limit::`'s post-aggregation cap semantics, a byte-exact worked-example render, and exit/validation codes. `scope::`/`depth::` reuse `.usage.list`'s own machinery byte-for-byte and are only smoke-tested here (INT-11/INT-12) — exhaustive per-value coverage lives in `cli_cmd_usage_list_test.rs`'s own INT-1 through INT-8.

**Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| INT-1 | Default group::session shows one row per session | Grouping |
| INT-2 | group::project sums multiple sessions into one row | Grouping |
| INT-3 | group::model separates rows by model name | Grouping |
| INT-4 | group::day separates rows by calendar day | Grouping |
| INT-5 | sort::calls order::desc orders by call count, not total | Sorting & Order |
| INT-6 | order::asc reverses the sort::calls result from INT-5 | Sorting & Order |
| INT-7 | columns:: custom subset projects only the chosen columns | Column Projection |
| INT-8 | Default columns:: excludes First/Last | Column Projection |
| INT-9 | model:: filters before grouping; Pct recomputes against filtered total | Filtering |
| INT-10 | limit:: caps the grouped row count, not the raw session count | Limit Semantics |
| INT-11 | scope::global reaches .usage.aggregate (representative smoke test) | Reused Scope Machinery |
| INT-12 | depth:: caps candidates beyond the component distance (smoke test) | Reused Scope Machinery |
| INT-13 | Full table render matches the worked example byte-for-byte | Worked Example |
| INT-14 | No matching sessions in non-local scope exits 0 with header-only output | Exit Codes |
| INT-15 | scope::local with no project at cwd exits 2 | Exit Codes |
| INT-16 | Invalid group:: value rejected | Input Validation |
| INT-17 | Invalid sort:: value rejected | Input Validation |
| INT-18 | Invalid order:: value rejected | Input Validation |
| INT-19 | Invalid columns:: entry rejected | Input Validation |
| INT-20 | Negative depth:: is rejected | Input Validation |
| INT-21 | Negative limit:: is rejected | Input Validation |
| INT-22 | Multiple parameters compose correctly in one invocation | Composition |
| INT-23 | model:: matching zero sessions exits 0 with header-only output | Filtering |
| INT-24 | columns:: including first/last renders raw timestamps | Column Projection |
| INT-25 | columns::rank numbers rows by sorted position | Column Projection |
| INT-26 | Rank reflects post-limit position | Column Projection |
| INT-27 | columns:: cache_write/cache_read split sums to cache | Column Projection |
| INT-28 | Default columns:: excludes Rank/CacheW/CacheR | Column Projection |
| B528 | Cross-project session_id duplication inflates totals | Bug Reproducer |
| B544 | Group header tracks group:: and session rows name their project | Bug Reproducer |
| B550 | group::project's Group column tail-truncates instead of colliding sibling prefixes | Bug Reproducer |

## Test Coverage Summary

- Grouping: 4 tests (INT-1 through INT-4)
- Sorting & Order: 2 tests (INT-5, INT-6)
- Column Projection: 7 tests (INT-7, INT-8, INT-24 through INT-28)
- Filtering: 2 tests (INT-9, INT-23)
- Limit Semantics: 1 test (INT-10)
- Reused Scope Machinery: 2 tests (INT-11, INT-12)
- Worked Example: 1 test (INT-13)
- Exit Codes: 2 tests (INT-14, INT-15)
- Input Validation: 6 tests (INT-16 through INT-21)
- Composition: 1 test (INT-22)
- Bug Reproducer: 3 tests (B528, B544, B550)

## Test Cases

---

### INT-1: Default group::session shows one row per session

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate
```

**Expected behavior:**
- Fixture: two sessions in the same project, each a known 8-char short id prefix
- Output has a header row and exactly 2 data rows — one per session, matching `.usage.list`'s own per-session granularity at the default
- Both short ids appear in stdout
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-2: group::project sums multiple sessions into one row

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate group::project
```

**Expected behavior:**
- Fixture: two sessions in the same project with input totals 600 and 400 (neither session shows the summed value alone)
- Output has exactly 1 data row; its `Total` column reads `1.0k` (600+400)
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-3: group::model separates rows by model name

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate group::model
```

**Expected behavior:**
- Fixture: two sessions in the same project with distinct models (`claude-opus-5`, `claude-haiku-5`)
- Output has exactly 2 data rows, each labeled by its model name — the two sessions do not merge despite sharing a project
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-4: group::day separates rows by calendar day

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate group::day
```

**Expected behavior:**
- Fixture: two sessions in the same project with `first_timestamp` on distinct calendar days (`2025-06-01`, `2025-06-05`)
- Output has exactly 2 data rows, each labeled `YYYY-MM-DD`
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-5: sort::calls order::desc orders by call count, not total

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate sort::calls order::desc
```

**Expected behavior:**
- Fixture: three sessions with calls/total deliberately inversely correlated — S1 (1 call, total 300), S2 (3 calls, total 200), S3 (5 calls, total 100)
- Row order in stdout is S3, then S2, then S1 (most calls first) — proves `sort::` actually reorders away from the default `total`-descending order, since a total-based sort would produce the opposite order
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/35_sort.md](../../../../docs/cli/param/35_sort.md)

---

### INT-6: order::asc reverses the sort::calls result from INT-5

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate sort::calls order::asc
```

**Expected behavior:**
- Fixture: identical to INT-5 (S1/S2/S3 with 1/3/5 calls)
- Row order in stdout is S1, then S2, then S3 (fewest calls first) — the exact reverse of INT-5's `order::desc` result under the same `sort::calls` key
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/36_order.md](../../../../docs/cli/param/36_order.md)

---

### INT-7: columns:: custom subset projects only the chosen columns

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate columns::group,total
```

**Expected behavior:**
- Fixture: one session
- Header row contains exactly the group label (`Session` under the default `group::session`) and `Total`; every other column label (`Project`, `Sessions`, `Calls`, `Input`, `Output`, `Cache`, `MaxCtx`, `Pct`, `First`, `Last`) is absent
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/38_columns.md](../../../../docs/cli/param/38_columns.md)

---

### INT-8: Default columns:: excludes First/Last

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate
```

**Expected behavior:**
- Fixture: one session
- Header row contains all 10 default labels for `group::session` (`Session`, `Project`, `Sessions`, `Calls`, `Input`, `Output`, `Cache`, `MaxCtx`, `Total`, `Pct`); `First` and `Last` are both absent
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/38_columns.md](../../../../docs/cli/param/38_columns.md)

---

### INT-9: model:: filters before grouping; Pct recomputes against filtered total

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate model::opus
```

**Expected behavior:**
- Fixture: two `claude-opus-5` sessions (100 tokens each) and one `claude-haiku-5` session (800 tokens) in the same project
- Output has exactly 2 data rows (haiku session entirely absent, not merely hidden); each surviving row shows `50.0%`, computed against the filtered 200-token total — never `10.0%`, which is what the same row would show against the unfiltered 1000-token grand total
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/37_model.md](../../../../docs/cli/param/37_model.md)

---

### INT-10: limit:: caps the grouped row count, not the raw session count

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate scope::global group::project limit::2
```

**Expected behavior:**
- Fixture: three distinct single-session projects with totals 900, 600, and 300
- Output has exactly 2 data rows — the 900 and 600 rows survive, the 300 row is cut entirely, not merely reordered — proving the cap applies AFTER `group::project` aggregation and `sort::`/`order::` ranking, distinct from `.usage.list`'s own flat per-session `limit::`
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/22_limit.md](../../../../docs/cli/param/22_limit.md)

---

### INT-11: scope::global reaches .usage.aggregate (representative smoke test)

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate scope::global
```

**Expected behavior:**
- Fixture: two sessions in two unrelated projects
- Both sessions appear in stdout — confirms `.usage.aggregate` genuinely wires `scope::` into `resolve_scoped_projects`, the same function `.usage.list` uses; NOT an exhaustive re-derivation of `.usage.list`'s own 5-scope-value coverage (`cli_cmd_usage_list_test.rs` INT-1 through INT-5), which already covers every `scope::` value exhaustively against the identical underlying function
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/12_scope.md](../../../../docs/cli/param/12_scope.md)

---

### INT-12: depth:: caps candidates beyond the component distance (smoke test)

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate scope::under path::/a depth::1
```

**Expected behavior:**
- Fixture: projects at `/a`, `/a/b`, `/a/b/c`, each with one session
- Output contains the `/a` (distance 0) and `/a/b` (distance 1) sessions; the `/a/b/c` (distance 2) session is absent — confirms `.usage.aggregate` wires `depth::` into its own copy of the `beyond_depth`/`component_distance` boundary check `.usage.list` exhaustively tests (`cli_cmd_usage_list_test.rs` INT-7/INT-8); NOT a re-derivation
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/26_depth.md](../../../../docs/cli/param/26_depth.md)

---

### INT-13: Full table render matches the worked example byte-for-byte

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate columns::group,sessions,calls,input,output,cache,max_context,total,percent
```

**Expected behavior:**
- Fixture: project at cwd with two sessions built to match the doc's worked example exactly: session 1 (4 calls, In=500, Out=300, Cache=200), session 2 (2 calls, In=100, Out=50, Cache=50)
- The metric projection is named explicitly because the default set now also renders `Project` (`Fix(BUG-544)`), whose value is a per-run temp path and so cannot appear in a byte-exact literal; default column *order* is byte-locked by INT-14's header-only output instead
- stdout equals, byte-for-byte:
```
Session                   Sessions   Calls     Input    Output     Cache    MaxCtx     Total     Pct
aaaaaaaa                         1       4       500       300       200       700      1.0k   83.3%
bbbbbbbb                         1       2       100        50        50       150       200   16.7%
```
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-14: No matching sessions in non-local scope exits 0 with header-only output

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate scope::global
```

**Expected behavior:**
- Fixture: empty storage — no projects
- stdout is exactly the header row (`Session  Project  Sessions  Calls  Input  Output  Cache  MaxCtx  Total  Pct`, correctly widthed); no data rows; stderr is empty
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-15: scope::local with no project at cwd exits 2

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate
```

**Expected behavior:**
- Fixture: run from a directory with no matching storage project; default `scope::local` applies
- stderr contains exactly `"No project found for current directory"`
- Exit code: 2
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-16: Invalid group:: value rejected

**Command:**
```
clg .usage.aggregate group::bogus
```

**Expected behavior:**
- `bogus` is not a valid `group::` value (accepted: `session`, `project`, `model`, `day`)
- stderr names the invalid value; no table output on stdout
- Exit code: 1
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/34_group.md](../../../../docs/cli/param/34_group.md)

---

### INT-17: Invalid sort:: value rejected

**Command:**
```
clg .usage.aggregate sort::bogus
```

**Expected behavior:**
- `bogus` is not a valid `sort::` value (accepted: `total`, `input`, `output`, `cache`, `max_context`, `calls`, `sessions`, `group`)
- stderr names the invalid value; no table output on stdout
- Exit code: 1
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/35_sort.md](../../../../docs/cli/param/35_sort.md)

---

### INT-18: Invalid order:: value rejected

**Command:**
```
clg .usage.aggregate order::bogus
```

**Expected behavior:**
- `bogus` is not a valid `order::` value (accepted: `asc`, `desc`)
- stderr names the invalid value; no table output on stdout
- Exit code: 1
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/36_order.md](../../../../docs/cli/param/36_order.md)

---

### INT-19: Invalid columns:: entry rejected

**Command:**
```
clg .usage.aggregate columns::group,bogus
```

**Expected behavior:**
- `bogus` is not a valid column key, even alongside the valid `group` entry in the same list
- stderr names the invalid value; no table output on stdout
- Exit code: 1
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/38_columns.md](../../../../docs/cli/param/38_columns.md)

---

### INT-20: Negative depth:: is rejected

**Command:**
```
clg .usage.aggregate depth::-1
```

**Expected behavior:**
- stderr is exactly `"depth must be non-negative"` — identical validation code path to `.usage.list`'s own INT-20
- No table output on stdout
- Exit code: 1
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/26_depth.md](../../../../docs/cli/param/26_depth.md)

---

### INT-21: Negative limit:: is rejected

**Command:**
```
clg .usage.aggregate limit::-1
```

**Expected behavior:**
- stderr is exactly `"limit must be non-negative"` — identical validation code path to `.usage.list`'s own INT-21
- No table output on stdout
- Exit code: 1
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/22_limit.md](../../../../docs/cli/param/22_limit.md)

---

### INT-22: Multiple parameters compose correctly in one invocation

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate group::model sort::sessions order::asc columns::group,sessions limit::1
```

**Expected behavior:**
- Fixture: three models with distinct session counts — `opus` (1 session), `haiku` (2 sessions), `sonnet` (3 sessions)
- Every prior INT test varies exactly one parameter; this is the first to combine `group::`/`sort::`/`order::`/`columns::`/`limit::` in a single call and confirm they still compose correctly rather than interfering
- Output has exactly 1 data row (the `opus` group — fewest sessions, kept by ascending `sort::sessions` plus `limit::1`); the header contains only `Model` (the active `group::` dimension) and `Sessions`, every other column label absent
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md)

---

### INT-23: model:: matching zero sessions exits 0 with header-only output

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate model::nonexistent-model-xyz
```

**Expected behavior:**
- Fixture: one real session that exists but does not match the filter — distinct from INT-14, where storage itself is empty; here storage has data but `model::` filters all of it out
- stdout is header-only, zero data rows; exit 0, not an error — exercises the zero-grand-total `percent` branch end-to-end through the CLI, confirming no `NaN`/`inf` ever reaches stdout
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/37_model.md](../../../../docs/cli/param/37_model.md)

---

### INT-24: columns:: including first/last renders raw timestamps

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .usage.aggregate columns::group,first,last
```

**Expected behavior:**
- Fixture: one session with known, distinct `first_ts`/`last_ts` values
- INT-7/INT-8 only ever project default-set columns; this is the first to request `first`/`last` (excluded from the default set) and confirm they render — header shows exactly `Session`/`First`/`Last`; the data row contains both raw ISO-8601 timestamps verbatim, no reformatting or truncation
- Exit code: 0
- **Source:** [command/14_usage_aggregate.md](../../../../docs/cli/command/14_usage_aggregate.md), [param/38_columns.md](../../../../docs/cli/param/38_columns.md)
