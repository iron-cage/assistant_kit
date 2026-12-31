# Test: `context`

Integration test planning for the `context` command. See [command/19_context.md](../../../../docs/cli/command/19_context.md) for specification.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| IT-1 | `--format text` renders Blocks/Paths/Layers tables | Happy Path |
| IT-2 | `--format json --redact off` matches fixture field-for-field | Correctness |
| IT-3 | `--format md` renders `##` headings and pipe tables | Happy Path |
| IT-4 | Different sessions produce different JSON (no canned response) | Correctness |
| IT-5 | No session anywhere under `--dir`, `--session` omitted → exit 1 | Error Handling |
| IT-6 | Explicit `--session` naming no real transcript → exit 1 | Error Handling |
| IT-7 | `--session` omitted, a session exists → auto-resolves to most recent | Default Behavior |
| IT-8 | `--table blocks` restricts JSON to the `blocks` key alone | Flag Behavior |
| IT-9 | Repeated `--table blocks --table paths` unions the selection | Flag Behavior |
| IT-10 | `--bands` is echoed into the JSON legend, distinct from default | Flag Behavior |
| IT-11 | Unknown `--format` value → exit 3 | Error Handling |
| IT-12 | Unknown `--redact` level → exit 3 | Error Handling |
| IT-13 | Unknown `--table` name → exit 3 | Error Handling |
| IT-14 | Malformed `--bands` spec → exit 3 | Error Handling |
| IT-15 | `--format json` block count equals `--table blocks --format md` row count | Invariant |
| IT-16 | `--table all` (explicit) selects every table, same as the zero-flags default | Flag Behavior |
| IT-17 | `--dir /` is unresolvable (encodes to zero path components) → exit 3 | Error Handling |
| IT-18 | Transcript path exists but is a directory, not a file → exit 2 | Error Handling |

## Test Coverage Summary

- Happy Path: 2 tests
- Correctness: 2 tests
- Error Handling: 8 tests
- Default Behavior: 1 test
- Flag Behavior: 4 tests
- Invariant: 1 test

**Total:** 18 tests (`tests/context_command_test.rs`)

---

### IT-1: `--format text` renders Blocks/Paths/Layers tables

- **Command:** `clr context --session <id> --dir <path> --format text`
- **Expected behavior:** stdout contains "Blocks", "Paths", "Layers" section labels, the session id in the header, and a mode block label
- **Exit:** 0
- **Source:** `tests/context_command_test.rs::it1_format_text_renders_blocks_paths_and_layers`

---

### IT-2: `--format json --redact off` matches fixture field-for-field

- **Command:** `clr context --session <id> --dir <path> --format json --redact off`
- **Expected behavior:** parsed JSON's `session_id`, `blocks` array (4 entries from 4 fixture lines, with `position`/`src` fields matching), and `paths` array (1 entry, correct `row`/`path`) match the known fixture exactly
- **Exit:** 0
- **Source:** `tests/context_command_test.rs::it2_format_json_matches_fixture_field_for_field`

---

### IT-3: `--format md` renders `##` headings and pipe tables

- **Command:** `clr context --session <id> --dir <path> --format md`
- **Expected behavior:** stdout contains `# Context Report` and `## Blocks`/`## Paths`/`## Layers` headings, plus at least one Markdown pipe-table row (`|`-prefixed line)
- **Exit:** 0
- **Source:** `tests/context_command_test.rs::it3_format_md_renders_headings_and_pipe_tables`

---

### IT-4: Different sessions produce different JSON

- **Command:** `clr context --session <id> --dir <path> --format json`, run once per session against two sessions with different fixture content
- **Expected behavior:** the two JSON outputs are not equal, and each has the block count matching its own fixture (4 vs 2) — forecloses a canned/constant response regardless of which session is queried
- **Exit:** 0 (both)
- **Source:** `tests/context_command_test.rs::it4_different_sessions_produce_different_json`

---

### IT-5: No session anywhere under `--dir`, `--session` omitted → exit 1

- **Command:** `clr context --dir <empty-dir>`
- **Expected behavior:** stderr contains "no session"
- **Exit:** 1
- **Source:** `tests/context_command_test.rs::it5_no_session_under_dir_exits_1_with_clear_error`

---

### IT-6: Explicit `--session` naming no real transcript → exit 1

- **Command:** `clr context --session <nonexistent-uuid> --dir <path>`
- **Expected behavior:** stderr contains "no transcript" — distinct wording from IT-5's auto-resolve case
- **Exit:** 1
- **Source:** `tests/context_command_test.rs::it6_unknown_session_exits_1_with_clear_error`

---

### IT-7: `--session` omitted, a session exists → auto-resolves to most recent

- **Command:** `clr context --dir <path> --format json` (one session under `--dir`)
- **Expected behavior:** `session_id` in the JSON output equals the only session under `--dir`
- **Exit:** 0
- **Source:** `tests/context_command_test.rs::it7_omitted_session_auto_resolves_most_recent_under_dir`

---

### IT-8: `--table blocks` restricts JSON to the `blocks` key alone

- **Command:** `clr context --session <id> --dir <path> --format json --table blocks`
- **Expected behavior:** `blocks` key present; `paths`/`layers`/`corrections` keys absent entirely (not emitted empty)
- **Exit:** 0
- **Source:** `tests/context_command_test.rs::it8_table_flag_restricts_json_to_selected_key`

---

### IT-9: Repeated `--table blocks --table paths` unions the selection

- **Command:** `clr context --session <id> --dir <path> --format json --table blocks --table paths`
- **Expected behavior:** `blocks` and `paths` keys present; `layers`/`corrections` keys still absent
- **Exit:** 0
- **Source:** `tests/context_command_test.rs::it9_table_flag_repeatable_unions_selection`

---

### IT-10: `--bands` is echoed into the JSON legend, distinct from default

- **Command:** `clr context --session <id> --dir <path> --format json --bands 1,2,3,4` vs. the same without `--bands`
- **Expected behavior:** `legend.bands` in the custom-bands output equals `[1,2,3,4]`; differs from the default-bands output's `legend.bands`
- **Exit:** 0 (both)
- **Source:** `tests/context_command_test.rs::it10_bands_flag_is_echoed_into_legend`

---

### IT-11: Unknown `--format` value → exit 3

- **Command:** `clr context --format yaml`
- **Expected behavior:** arguments-invalid exit
- **Exit:** 3
- **Source:** `tests/context_command_test.rs::it11_unknown_format_exits_3`

---

### IT-12: Unknown `--redact` level → exit 3

- **Command:** `clr context --redact medium`
- **Expected behavior:** arguments-invalid exit
- **Exit:** 3
- **Source:** `tests/context_command_test.rs::it12_unknown_redact_level_exits_3`

---

### IT-13: Unknown `--table` name → exit 3

- **Command:** `clr context --table bogus`
- **Expected behavior:** arguments-invalid exit
- **Exit:** 3
- **Source:** `tests/context_command_test.rs::it13_unknown_table_name_exits_3`

---

### IT-14: Malformed `--bands` spec → exit 3

- **Command:** `clr context --bands not-a-spec`
- **Expected behavior:** arguments-invalid exit
- **Exit:** 3
- **Source:** `tests/context_command_test.rs::it14_malformed_bands_spec_exits_3`

---

### IT-15: `--format json` block count equals `--table blocks --format md` row count

- **Command:** `clr context --session <id> --dir <path> --format json` vs. `clr context --session <id> --dir <path> --table blocks --format md`
- **Expected behavior:** JSON `.blocks` array length equals the Markdown table's row count (pipe-prefixed lines minus header and separator rows) — encodes `docs/feature/002_cli_contract.md`'s own mandated cross-check (§ Worked Invocations : Verification) as a portable, self-contained test
- **Exit:** 0 (both)
- **Source:** `tests/context_command_test.rs::it15_json_block_count_matches_table_md_row_count`

---

### IT-16: `--table all` (explicit) selects every table, same as the zero-flags default

- **Command:** `clr context --session <id> --dir <path> --format json --table all`
- **Expected behavior:** `blocks`, `paths`, `layers`, and `corrections` keys all present
- **Exit:** 0
- **Source:** `tests/context_command_test.rs::it16_table_all_explicit_selects_every_table`

---

### IT-17: `--dir /` is unresolvable → exit 3

- **Command:** `clr context --dir /`
- **Expected behavior:** stderr contains "will not encode" — `/` normalises to zero path components, which `claude_storage_core::path::encode_path` rejects before touching the filesystem
- **Exit:** 3
- **Source:** `tests/context_command_test.rs::it17_unresolvable_dir_exits_3`

---

### IT-18: Transcript path exists but is a directory, not a file → exit 2

- **Command:** `clr context --session <id> --dir <path>` (a directory sits where the `.jsonl` transcript would be)
- **Expected behavior:** "exists but unreadable" is a fault, distinct from IT-5/IT-6's "not written yet"
- **Exit:** 2
- **Source:** `tests/context_command_test.rs::it18_unreadable_transcript_exits_2`
