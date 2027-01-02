# Command :: `.session.tail`

<!-- BUG-649 — INT-17 and INT-44..INT-48 specify the fold hint that names its own call; INT-50 was a second INT-34 -->
<!-- BUG-662 — INT-7 and INT-49 specify the two misses that exit 2 -->

Integration tests for the `.session.tail` command, in four families.

**Resolution** (INT-1..INT-11, INT-49, INT-50) verifies zero-parameter defaults, window size control, topic resolution,
the most-recently-modified-session fallback, which passes over a session with no entries, and not-found handling. Its fixtures are built from entry counts; record shape is irrelevant, and each fixture entry happens to form its own turn, so "entries" and "turns" coincide there.

**Rendering** (INT-12..INT-23) verifies how records become turns and how turns are drawn. Its fixtures are raw JSONL written line by line, because every case is *about* a record shape — a shared `message.id`, array-form content, a `tool_use`/`tool_result` pair, an unmodelled block type. These shapes cannot be expressed by an entry count.

**Field/Index Projection** (INT-25..INT-35, TSK-619) verifies the `fields::`/`index::` attribute-projection surface extended from `.project.show`/`.session.show`. `index::` counts **turns** within the `last::`-windowed slice, never raw entries and never the session's global turn count; `fields::` projects every entry of every in-view turn, one field-block per entry — a multi-entry turn (shared `message.id`) yields multiple blocks, not one. INT-34 additionally covers default (non-`fields`, non-`compact`) rendering's own session-header ordinal label, and INT-35 is a live cross-command comparison against `.session.show` for the same entry — both added after an independent acceptance review found the original INT-25..INT-33 set under-covered relative to the task's own Test Matrix.

**Tool Results and Fold Hints** (INT-36..INT-48) verify `show_results::`, which prints each tool result beneath the call it answers,
and the fold hint, which names the `.session.tail` call that prints a folded turn whole. Every hint case runs the hint's call,
as a reader pasting it would: a hint that merely looks right proves nothing.

**Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| INT-1 | No args, single session present, prints its last 4 entries | Location-Aware |
| INT-2 | last::N controls entry count | Entry Count |
| INT-3 | last::0 prints all entries | Entry Count |
| INT-4 | topic:: resolves a non-default session | Topic Resolution |
| INT-5 | path:: resolves a different directory's project | Project Scope |
| INT-6 | Fewer entries than requested prints all available | Boundary |
| INT-7 | Exit code 2 when cwd has no project | Exit Codes |
| INT-49 | Exit code 2 when `path::` has no project | Exit Codes |
| INT-8 | Negative last:: is rejected with exit code 1 | Input Validation |
| INT-9 | No args falls back to the most recent session when no `-default_topic` session exists | Recency Fallback |
| INT-10 | No args picks the most recently modified session among multiple candidates | Recency Fallback |
| INT-11 | No args excludes agent sessions from the most-recent fallback | Recency Fallback |
| INT-50 | No args falls back past a newer zero-entry session to an older, genuinely resumable one | Recency Fallback |
| INT-12 | Consecutive records sharing one `message.id` collapse into one turn | Turn Grouping |
| INT-13 | Array-form user `message.content` is parsed, not silently dropped | Content Parsing |
| INT-14 | A tool call renders its input summary and its result's line count | Tool Rendering |
| INT-15 | A turn holding only `tool_result` blocks never consumes a `last::` slot | Turn Grouping |
| INT-16 | Empty text and thinking blocks render nothing, not a bare label | Turn Grouping |
| INT-17 | Turns past 8 body lines fold; `full::1` unfolds them | Layout |
| INT-18 | `compact::1` prints one line per turn | Layout |
| INT-18b | `compact::1 full::1` — compact wins | Layout |
| INT-19 | Session header reports project, session id, and turn span | Layout |
| INT-20 | Output ends with exactly one newline | Layout |
| INT-21 | An unmodelled block type is marked, not dropped with its record | Content Parsing |
| INT-22 | A failed tool call is annotated `↳ error` | Tool Rendering |
| INT-23 | Array-form `tool_result.content` flattens instead of rejecting the record | Content Parsing |
| INT-24 | A tool with no path/command key still summarises (`status` outranks `taskId`) | Tool Rendering |
| INT-25 | `index::N` counts within the `last::` window, not the session's global turn count | Field/Index Projection |
| INT-26 | `index::` out of range names "turns", not "entries" | Field/Index Projection |
| INT-27 | `index::0` rejected as non-positive | Field/Index Projection |
| INT-28 | `fields::` alone projects every entry of every turn in the window | Field/Index Projection |
| INT-29 | `fields::` + `index::` composed narrows to one turn's entries | Field/Index Projection |
| INT-30 | A multi-entry turn renders one field-block per entry, each at its true position | Field/Index Projection |
| INT-31 | `fields::` takes precedence over `compact::` | Field/Index Projection |
| INT-32 | `index::` against a zero-turn window reports `· 0 turns` | Field/Index Projection |
| INT-33 | `fields::all` exposes the full 18-name canonical vocabulary on `.session.tail` | Field/Index Projection |
| INT-34 | Plain `index::N` in default rendering labels the session header with the turn's true global ordinal | Field/Index Projection |
| INT-35 | `fields::all index::N` renders the identical field-block `.session.show` renders for the same entry | Field/Index Projection |
| INT-36 | `show_results::1` prints each tool result beneath its call | Tool Results |
| INT-37 | A failed call's output prints beneath its `↳ error` label | Tool Results |
| INT-38 | An empty result prints no body | Tool Results |
| INT-39 | Result lines count toward the fold, and the hint keeps `show_results::1` | Tool Results |
| INT-40 | `full::1 show_results::1` prints a 65-line result whole | Tool Results |
| INT-41 | `compact::1` and `fields::` win over `show_results::1` | Tool Results |
| INT-42 | A result body prints what a terminal would have shown | Tool Results |
| INT-43 | Folded, a result line past 304 columns is cut short, and the hint says so | Tool Results |
| INT-44 | A fold hint repeats `path::`, quoted and escaped as a shell needs it | Fold Hint |
| INT-45 | A fold hint names its session, so it never drifts to a newer one | Fold Hint |
| INT-46 | `session_id::` selects a session by ID or unique prefix; with `topic::` it is rejected | Session Selection |
| INT-47 | A fold hint spells its session's ID out when another session shares its prefix | Fold Hint |
| INT-48 | A fold hint's `index::` is the turn's ordinal in the whole session | Fold Hint |

## Test Coverage Summary

- Location-Aware: 1 test (INT-1)
- Entry Count: 2 tests (INT-2, INT-3)
- Topic Resolution: 1 test (INT-4)
- Project Scope: 1 test (INT-5)
- Boundary: 1 test (INT-6)
- Exit Codes: 2 tests (INT-7, INT-49)
- Input Validation: 1 test (INT-8)
- Recency Fallback: 4 tests (INT-9, INT-10, INT-11, INT-50)
- Turn Grouping: 3 tests (INT-12, INT-15, INT-16)
- Content Parsing: 3 tests (INT-13, INT-21, INT-23)
- Tool Rendering: 3 tests (INT-14, INT-22, INT-24)
- Layout: 5 tests (INT-17, INT-18, INT-18b, INT-19, INT-20)
- Field/Index Projection: 11 tests (INT-25..INT-35)
- Tool Results: 8 tests (INT-36..INT-43)
- Fold Hint: 4 tests (INT-44, INT-45, INT-47, INT-48)
- Session Selection: 1 test (INT-46)

**Total:** 51 integration cases

## Test Cases

---

### INT-1: No args, single session present, prints its last 4 entries

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: a project whose path-encoding matches the test's cwd, with a `-default_topic` session containing 6 known entries
- The last 4 entries printed, oldest-first, as conversation content
- Exit code: 0
- The session is selected by the most-recently-modified-non-agent-session fallback (BUG-488); it is the only session in the fixture, so it is trivially both the default-named and the most recent one — this test does not by itself distinguish name-based resolution from recency-based resolution (see INT-9 for that distinction)
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-2: last::N controls entry count

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::2
```

**Expected behavior:**
- Fixture: same project, `-default_topic` session with 6 known entries
- Exactly the last 2 entries printed, oldest-first
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-3: last::0 prints all entries

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::0
```

**Expected behavior:**
- Fixture: `-default_topic` session with 6 known entries
- All 6 entries printed, oldest-first
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-4: topic:: resolves a non-default session

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail topic::work
```

**Expected behavior:**
- Fixture: project with both a `-default_topic` session and a `-work` session, each with distinct known content
- The last 4 entries from the `-work` session printed; no `-default_topic` content shown
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-5: path:: resolves a different directory's project

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail path::/home/alice/projects/alpha
```

**Expected behavior:**
- Fixture: project `alpha` with a `-default_topic` session; run from a cwd that does not correspond to `alpha`
- The last 4 entries from `alpha`'s `-default_topic` session printed
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-6: Fewer entries than requested prints all available

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::10
```

**Expected behavior:**
- Fixture: `-default_topic` session with only 3 known entries
- All 3 entries printed, oldest-first; no error or padding
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-7: Exit code 2 when cwd has no project

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: run from a directory (e.g., `/tmp`) that has no matching storage project
- stderr is exactly `No project found for current directory`
- Exit code: 2
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-8: Negative last:: is rejected with exit code 1

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::-1
```

**Expected behavior:**
- Fixture: same project, `-default_topic` session with 6 known entries (rejection happens before entries are loaded)
- Error message on stderr: exactly `"last must be non-negative"`
- Exit code: 1
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/25_last.md](../../../../docs/cli/param/25_last.md)

---

### INT-9: No args falls back to the most recent session when no `-default_topic` session exists

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: a project with exactly one UUID-named session (no `-default_topic` session written at all), containing 6 known entries
- The last 4 entries printed, oldest-first, from the UUID-named session
- Exit code: 0
- Regression coverage for BUG-488: real Claude Code sessions are UUID-named, never topic-tagged, so the zero-parameter default must not require a literal `-default_topic` session to exist
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-10: No args picks the most recently modified session among multiple candidates

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: a project with two UUID-named sessions written with distinguishable mtimes (older written first, then a delay, then the newer)
- Output contains the newer session's marker content; the older session's content is not required to resolve the assertion
- Exit code: 0
- Confirms the fallback actually compares modification times rather than picking an arbitrary/first-found session
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-11: No args excludes agent sessions from the most-recent fallback

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: a project with one main (UUID-named) session and one `agent-*`-named sidecar session, the agent session written more recently (newer mtime) than the main session
- Output contains the main session's content; the agent session's content is absent
- Exit code: 0
- Confirms agent sidecar sessions are never selected by the recency fallback even when they are the newest file in the project, matching `claude_storage_core::continuation`'s own established agent-exclusion convention
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-12: Consecutive records sharing one `message.id` collapse into one turn

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::1
```

**Expected behavior:**
- Fixture: three raw assistant records — one under `msg_earlier`, then two consecutive records both under `msg_shared`, each carrying a distinct marker
- Both `msg_shared` fragments printed under a single rule line; `msg_earlier`'s marker absent
- Exactly one rule line drawn — `last::1` selects one *turn*, which is two records
- Exit code: 0
- Without grouping, `last::1` would return the trailing fragment of a response and silently discard the rest of the same answer
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-13: Array-form user `message.content` is parsed, not silently dropped

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: two raw user records — one with string `message.content`, one with array-form content holding a single `text` block
- Both markers printed
- Exit code: 0
- Regression coverage for the silent-skip failure mode: `load_entries` drops any line the parser rejects, so a parser that accepted only the string form made the array-form majority of user records invisible rather than erroring
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-14: A tool call renders its input summary and its result's line count

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: an assistant `tool_use` record (`Bash`, `command: "git status --short"`) followed by the user `tool_result` record answering it with a 3-line body
- Output contains `⚙ Bash · git status --short` and the right-aligned annotation `↳ 3 lines`
- The result body itself is not printed
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-15: A turn holding only `tool_result` blocks never consumes a `last::` slot

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: four raw records — user question, assistant `tool_use`, user `tool_result`, assistant answer
- Exactly three rule lines drawn; the header reports `turns 1-3 of 3`; both the question and the answer markers appear
- Exit code: 0
- The `tool_result` record renders nothing of its own (its content is folded onto the `⚙` line), so counting it as a turn would silently shrink the visible window
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-16: Empty text and thinking blocks render nothing, not a bare label

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: one assistant record whose only block is empty `thinking`, then one whose blocks are an empty `text` and a non-empty `text`
- No `Thinking ·` label anywhere in the output; the non-empty sibling's marker present; exactly one rule line drawn — the empty-only turn is dropped entirely
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-17: Turns past 8 body lines fold; `full::1` unfolds them

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail full::1
```

**Expected behavior:**
- Fixture: one assistant record with a 20-line body
- Default run: body lines 1-8 present, line 9 absent, and the hint `⋯ 12 more lines · clg .session.tail session_id::aaaaaaaa last::0 index::1 full::1`,
  the call that prints this turn whole
- `full::1` run: all 20 lines present, no `⋯` anywhere
- Exit code: 0 for both
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/42_full.md](../../../../docs/cli/param/42_full.md)

---

### INT-18: `compact::1` prints one line per turn

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail compact::1
```

**Expected behavior:**
- Fixture: three turns — user, assistant, user — each carrying a distinct marker
- Exactly three marker-bearing rows; zero rule lines; the first row carries ordinal `1` and speaker `You`, the second names `Claude`
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/43_compact.md](../../../../docs/cli/param/43_compact.md)

---

### INT-18b: `compact::1 full::1` — compact wins

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail compact::1 full::1
```

**Expected behavior:**
- Fixture: a user turn plus an assistant turn with a 20-line body — long enough that `full::` demonstrably changes the *default* layout, so its inertness here is a real observation rather than a vacuous one
- Output byte-identical to `compact::1` alone over the same fixture (both runs share one fixture, so the project label in the header matches and the whole output can be compared)
- No unfolded body lines; zero rule lines
- Exit code: 0
- **Source:** [param/43_compact.md](../../../../docs/cli/param/43_compact.md), [param/42_full.md](../../../../docs/cli/param/42_full.md)

---

### INT-19: Session header reports project, session id, and turn span

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::2
```

**Expected behavior:**
- Fixture: five assistant records, each with its own `message.id`
- First output line carries the 8-character session-id prefix and the span `turns 4-5 of 5`
- Exit code: 0
- Without the span, a tail gives no indication of how much history sits above it
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-20: Output ends with exactly one newline

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: a single assistant record with a one-line body
- stdout ends with the body line followed by exactly one `\n` — no trailing blank line
- Exit code: 0
- The rendered string carries no trailing newline of its own: the CLI prints it through `println!`, which supplies the only one
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-21: An unmodelled block type is marked, not dropped with its record

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: one user record whose content array holds an `image` block followed by a `text` block
- Both the `⧉ image` marker and the text marker printed
- Exit code: 0
- Graceful degradation against schema drift: rejecting the block would reject the whole record, and a rejected record is invisible rather than loud
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-22: A failed tool call is annotated `↳ error`

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: an assistant `tool_use` record answered by a `tool_result` with `is_error: true`
- Output contains `↳ error` on the `⚙` line
- Exit code: 0
- Failure must be visible at the call site; folded to `↳ 2 lines` it would read as an ordinary result
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-23: Array-form `tool_result.content` flattens instead of rejecting the record

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: an assistant `tool_use` (`Read`, `file_path: "/tmp/x.rs"`) answered by a `tool_result` whose `content` is an array of two nested `text` blocks
- Output contains `⚙ Read · /tmp/x.rs` and `↳ 2 lines` — the nested blocks joined with a newline
- Exit code: 0
- The second of the two shapes Claude Code writes for `tool_result.content`; requiring a string rejected the whole record
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-24: A tool with no path/command key still summarises

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: one assistant `tool_use` record for `TaskUpdate`, whose input is `{"taskId": "42", "status": "completed"}` — no `command`, no `file_path`, no other originally-listed summary key
- Output contains `⚙ TaskUpdate · completed`; the opaque `42` does not appear as the summary
- Exit code: 0
- `TaskUpdate` is the most common tool in the local store after the file and shell tools, and every one of its calls rendered as a bare `⚙ TaskUpdate` before `status` was listed; the key order is what decides whether the line says what happened or shows an id
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-25: `index::N` counts within the `last::` window, not the session's global turn count

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::3 index::1
```

**Expected behavior:**
- Fixture: 4 single-entry turns, each with a distinct marker
- `last::3` windows to turns 2-4; `index::1` then selects the window's first member (turn 2)
- Output contains turn 2's marker only — turns 1, 3, and 4 are all absent
- Exit code: 0
- Mirrors `.project.show`'s own convention: `index::` counts within whatever window `last::` already produced
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/33_index.md](../../../../docs/cli/param/33_index.md)

---

### INT-26: `index::` out of range names "turns", not "entries"

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::0 index::99
```

**Expected behavior:**
- Fixture: 3 single-entry turns
- stderr contains `index out of range: 99 · 3 turns` — the unit named matches what `.session.tail` actually counts, distinct from the show commands' "entries" wording for the same error
- Exit code: 1
- **Source:** [param/33_index.md](../../../../docs/cli/param/33_index.md)

---

### INT-27: `index::0` rejected as non-positive

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail index::0
```

**Expected behavior:**
- stderr contains `index must be a positive integer (1-based), got 0` — identical wording to the show commands' own check
- Exit code: 1
- **Source:** [param/33_index.md](../../../../docs/cli/param/33_index.md)

---

### INT-28: `fields::` alone projects every entry of every turn in the window

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail fields::timestamp
```

**Expected behavior:**
- Fixture: 2 single-entry turns
- Output contains two `timestamp ·` field lines (one per turn's entry), each prefixed with its own position (`1. Assistant`, `2. Assistant`)
- Zero turn-boundary rule lines (`── `) — field mode replaces `turn_block` rendering outright, not just a single turn within it
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/32_fields.md](../../../../docs/cli/param/32_fields.md)

---

### INT-29: `fields::` + `index::` composed narrows to one turn's entries

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail fields::uuid,model index::1
```

**Expected behavior:**
- Fixture: 3 single-entry turns with distinct `uuid`s (`a-001`, `a-002`, `a-003`)
- `index::1` narrows to the window's first turn; `fields::` then projects only that turn's entry
- Output contains `a-001`; `a-002` and `a-003` are both absent
- Exit code: 0
- **Source:** [param/32_fields.md](../../../../docs/cli/param/32_fields.md), [param/33_index.md](../../../../docs/cli/param/33_index.md)

---

### INT-30: A multi-entry turn renders one field-block per entry, each at its true position

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail fields::uuid
```

**Expected behavior:**
- Fixture: 2 entries sharing one `message.id` (one turn, per Turn Grouping)
- Output contains both `1. Assistant` and `2. Assistant` — the entries' own true global positions, not both labeled with the turn's single ordinal — each with its own distinct `uuid` (`a-001`, `a-002`)
- Exit code: 0
- Proves `fields::` projects entries, not turns: a turn is a rendering-time grouping, not a demotion of its member entries to one block
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/32_fields.md](../../../../docs/cli/param/32_fields.md)

---

### INT-31: `fields::` takes precedence over `compact::`

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail compact::1 fields::timestamp
```

**Expected behavior:**
- Output contains a `timestamp ·` field line — field-block rendering, not a one-line-per-turn compact summary
- Exit code: 0
- Documented precedence: `fields::` overrides `compact::`/`full::` entirely when given, the same way it already overrides the show commands' chat-log rendering regardless of other flags
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/32_fields.md](../../../../docs/cli/param/32_fields.md)

---

### INT-32: `index::` against a zero-turn window reports `(0 turns)`

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail index::1
```

**Expected behavior:**
- Fixture: one user entry holding only a `tool_result` block — absorbed per INT-15's rule, leaving zero turns
- stderr contains `index out of range: 1 · 0 turns`
- Exit code: 1
- Confirms the out-of-range path handles the boundary where every candidate turn was dropped before `index::` ever runs
- **Source:** [param/33_index.md](../../../../docs/cli/param/33_index.md)

---

### INT-33: `fields::all` exposes the full 18-name canonical vocabulary on `.session.tail`

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail fields::all
```

**Expected behavior:**
- Fixture: one user entry, one assistant entry (text + thinking blocks)
- All 17 non-content canonical field labels appear (`uuid`, `parent_uuid`, `timestamp`, `entry_type`, `cwd`, `session_id`, `version`, `git_branch`, `user_type`, `is_sidechain`, `thinking_level`, `thinking_disabled`, `model`, `message_id`, `stop_reason`, `stop_sequence`, `request_id`), plus the bare `content` label (user entry) and `content.text` (assistant entry)
- Labels appear regardless of role-gap value (`—`) — this is a wiring check that nothing was dropped or renamed in the `.session.tail` extension, not a re-test of per-field value semantics (already covered by `.session.show`'s own suite)
- Exit code: 0
- **Source:** [type/15_field_selector.md](../../../../docs/cli/type/15_field_selector.md), [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

### INT-34: Plain `index::N` in default rendering labels the session header with the turn's true global ordinal

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::3 index::2
```

**Expected behavior:**
- Fixture: 4-turn session, no `fields::`/`compact::`
- Only the selected turn's body (turn 3, the window's 2nd member) is shown — turns 1, 2, 4 absent
- The session header reads the singular `"turn 3 of 4"` form, not the pre-narrowing `"turns 2-4 of 4"` — the header must describe what `index::` actually narrowed to, not the `last::`-sliced window before narrowing
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/33_index.md](../../../../docs/cli/param/33_index.md)

### INT-35: `fields::all index::N` renders the identical field-block `.session.show` renders for the same entry

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail fields::all index::1
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.show session_id::<id> fields::all index::1
```

**Expected behavior:**
- Fixture: single-entry session (one assistant entry), run through both commands against the identical underlying session
- The `"1. Assistant"`-headed field-block extracted from each command's output is identical field-for-field — both call sites delegate to the same `field_selector::format_entry_fields`, and only a live side-by-side run proves they pass it the same arguments
- Exit code: 0 on both
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [command/03_project_show.md](../../../../docs/cli/command/03_project_show.md), [param/32_fields.md](../../../../docs/cli/param/32_fields.md)

---

### INT-36: `show_results::1` prints each tool result beneath its call

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::1 show_results::1
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::1
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::1 show_results::0
```

**Expected behavior:**
- Fixture: one `git status --short` call whose result, in a later record, is `RESULTLINEA`, a tab-led `RESULTLINEB`, a blank line and `RESULTLINED`
- `show_results::1`: the `⚙ Bash · git status --short` headline and its `↳ 4 lines` label are unchanged
- Beneath them: `│ RESULTLINEA`, `│ ` and a tab before `RESULTLINEB`, a bare `│`, and `│ RESULTLINED`
- Unset and `show_results::0`: no result line
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-37: A failed call's output prints beneath its `↳ error` label

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail show_results::1
```

**Expected behavior:**
- Fixture: one call whose error result is `cat: missing: No such file` and `second error line`
- `↳ error` is followed by `│ cat: missing: No such file` and `│ second error line`
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-38: An empty result prints no body

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail show_results::1
```

**Expected behavior:**
- Fixture: one turn of two calls: `true`, whose result is empty, and `echo ONLY`, whose result is `ONLY`
- No `│` line follows `↳ empty`; a blank line, then `⚙ Bash · echo ONLY`, its `↳ 1 line` label and `│ ONLY`
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-39: Result lines count toward the fold, and the hint keeps `show_results::1`

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail show_results::1
```

**Expected behavior:**
- Fixture: one call whose result is 20 lines, `RESULT01` to `RESULT20`
- The headline and `RESULT01` to `RESULT07` print; `RESULT08` does not
- The hint reads `⋯ 13 more lines · clg .session.tail …` and carries `show_results::1`; running its call prints `│ RESULT20`
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-40: `full::1 show_results::1` prints a 65-line result whole

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::0 full::1 show_results::1
```

**Expected behavior:**
- Fixture: one call whose result is 65 lines, `RESULT01` to `RESULT65`
- `↳ 65 lines` is followed by `│ RESULT01` through `│ RESULT65`, and no `⋯` hint prints
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-41: `compact::1` and `fields::` win over `show_results::1`

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail compact::1 show_results::1
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail fields::content show_results::1
```

**Expected behavior:**
- Fixture: one call whose result is two lines
- Each prints, byte for byte, what it prints without `show_results::1`
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-42: A result body prints what a terminal would have shown

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail show_results::1
```

**Expected behavior:**
- Fixture: one `cargo build` call whose result holds a progress line, `50%`, a carriage return, an erase-line escape and `100%` with a bell, then `DONE` in colour escapes
- `↳ 2 lines` is followed by `│ 100%` and `│ DONE`
- No escape, carriage return or bell reaches stdout
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-43: Folded, a result line past 304 columns is cut short, and the hint says so

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail show_results::1
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail show_results::1 full::1
```

**Expected behavior:**
- Fixture: one call whose result is a single 1000-character line, `LONG`, 993 `x` and `END`
- Folded: the line prints 304 columns after its `│ ` gutter, ending in `…`, and the hint reads `⋯ 1 line cut short · clg .session.tail …`
- `full::1`: the line prints whole, and no hint prints
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/45_show_results.md](../../../../docs/cli/param/45_show_results.md)

---

### INT-44: A fold hint repeats `path::`, quoted and escaped as a shell needs it

**Command:**
```
cd /tmp/elsewhere && CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail path::/tmp/project-dir
```

**Expected behavior:**
- Fixture: a 20-line turn in the project of a directory whose name holds a space, a `$` and a backtick; the call runs from an unrelated directory
- The hint carries `path::"…"`, the `$` and the backtick escaped
- Running the hint's call through `sh` from the same unrelated directory prints the turn's 20th line
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-45: A fold hint names its session, so it never drifts to a newer one

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail topic::work
```

**Expected behavior:**
- Fixture: a session with a 20-line turn; once its hint has printed, a newer session appears, and then a `-work` session with a 20-line turn
- The recency call's hint, run after the newer session appeared, prints the first session's 20th line and nothing of the newer one
- The `topic::work` call's hint lands on the `-work` session
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-46: `session_id::` selects a session by ID or unique prefix; with `topic::` it is rejected

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail session_id::aaaaaaaa
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail session_id::ffffffff
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail session_id::aaaaaaaa topic::work
```

**Expected behavior:**
- Fixture: an older session `aaaaaaaa-…` and a newer session `bbbbbbbb-…`; with neither parameter, the newer one prints
- `session_id::aaaaaaaa`: exit 0, the older session's text and none of the newer one's
- `session_id::ffffffff`: exit 1, and stderr holds `Session not found: ffffffff`
- `session_id::` with `topic::`: exit 1, and stderr holds `session_id:: and topic:: both name a session`
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md), [param/14_session_id.md](../../../../docs/cli/param/14_session_id.md)

---

### INT-47: A fold hint spells its session's ID out when another session shares its prefix

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: two sessions starting `aaaaaaaa`; the newer one holds a 20-line turn
- The hint carries the shown session's whole ID, not its first 8 characters
- Running the hint's call prints the shown session's 20th line and nothing of the other session
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-48: A fold hint's `index::` is the turn's ordinal in the whole session

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail last::2
```

**Expected behavior:**
- Fixture: three turns: a user turn `FIRSTTURN`, a 20-line assistant turn, and a user turn `LASTTURN`
- `last::2` leaves the first turn out, and the folded middle turn's hint names `last::0 index::2`
- Running the hint's call prints the middle turn's 20th line and not the first turn
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-49: Exit code 2 when `path::` has no project

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail path::/tmp/elsewhere
```

**Expected behavior:**
- Fixture: an empty storage; `path::` names an existing directory that has no project in it
- stderr is exactly `No project found for path: /tmp/elsewhere`, naming the path, not the cwd
- stdout is empty
- Exit code: 2
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)

---

### INT-50: No args falls back past a newer zero-entry session to an older, genuinely resumable one

**Command:**
```
CLAUDE_STORAGE_ROOT=/tmp/test-fixture clg .session.tail
```

**Expected behavior:**
- Fixture: an older session whose one entry reads `real session marker`, and a newer session file holding only a `system` record
- The output shows `real session marker`: the fallback passes over a session with no conversation entries
- Exit code: 0
- **Source:** [command/12_session_tail.md](../../../../docs/cli/command/12_session_tail.md)
