# Implement Append-Only Write Path for Entry::to_json_line()

## Execution State

- **Executor Type:** any
- **filed_by:** user1@w002/home/user1/pro/lib/yrd_core/family_assistant_kit/claude_storage/module/claude_storage/src/
- **actor:** null
- **started_at:** null
- **expires_at:** null
- **round:** 1
- **state:** ✅ (Completed)
- **closes:** null
- **unit_type:** module
- **unit:** module/claude_storage_core
- **verified_by:** user1@w002/home/user1/pro/lib/yrd_core/family_assistant_kit/claude_storage/module/claude_storage/src/
- **verification_date:** 2026-12-12
- **blocked_by:** null

## Goal

`Entry::to_json_line()` was a hardcoded stub that unconditionally returned `Err` — no JSON writer existed anywhere in `claude_storage_core` (`json.rs` only parses). `Session::append_entry()` was already a correct open-append-write, but every call failed one level down at serialization. Implement a real `to_json_line()` that mirrors `from_json_line()`'s exact field mapping, so an `Entry` written via `append_entry()` and read back via `Session::entries()` round-trips losslessly, proven by a runnable test.

## In Scope

- `Entry::to_json_line()` — real serializer: `uuid`, `parentUuid`, `timestamp`, `type`, `cwd`, `sessionId`, `version`, `gitBranch`, `userType`, `isSidechain`, role-shaped `message`, assistant-only `requestId`
- A small recursive `JsonValue → text` helper (needed for `ContentBlock::ToolUse.input`) with correct JSON string escaping (control chars, quotes, backslashes, multibyte Unicode)
- `file.flush()` after `writeln!` in `Session::append_entry()`
- Correcting the false atomic-rename claims in `docs/invariant/001_safety_guarantees.md`, `docs/data_structure/001_storage_hierarchy.md`, `docs/api/001_public_api.md` to describe the real (simple append-mode) implementation

## Out of Scope

- An atomic temp-file-rename write mechanism — the three docs claimed this existed; it never did anywhere in the crate (confirmed by a full-crate grep for `rename(`/`fsync`/`sync_all`/`sync_data` during this task). Building it was never part of this task's own request; the docs are corrected to describe reality, not extended to build the aspirational mechanism.
- New `ContentBlock` schema fields — `ContentBlock::Other{kind}` round-trips only `{"type":"<kind>"}`, which is correct given the existing schema, not a gap to fill.

## Requirements

-   All work must strictly adhere to all applicable rulebooks
    (discover via `kbase .rulebooks`)

## Delivery Requirements

-   All work must strictly adhere to all applicable rulebooks
    (discover via `kbase .rulebooks`)
-   Test Matrix populated before any test code
-   Every Test Matrix case is backed by a test that failed before its implementing change landed
-   Minimum code to satisfy Test Matrix — no features beyond requirements
-   `verb/test` passes with zero failures and zero warnings
-   No function exceeds 50 lines; no duplication; public items have `///` doc comments
-   Independent verification passes per `§ Acceptance Verification : Procedure - Execution`
-   Task state updated to ✅ on verification pass; file moved to `task/completed/`

## Test Matrix

| # | Input Scenario | Config Under Test | Expected Behavior |
|---|---------------|-------------------|-------------------|
| T01 | User entry, single `Text` block | `to_json_line()` → `append_entry()` → `Session::entries()` | Every field round-trips equal |
| T02 | Assistant entry with `Thinking`, `ToolUse`, `ToolResult`, `Text` blocks + `requestId` | same | Every field round-trips equal, including top-level `requestId` |
| T03 | `ContentBlock::Other{kind}` | same | Round-trips `{"type":"<kind>"}` only |
| T04 | Multibyte Unicode (accented Latin, CJK, non-BMP emoji) and embedded `\n`/`\t`/`"`/`\` in text content | same | Round-trips without corrupting the one-line-per-entry JSONL invariant |
| T05 | 3 sequential `append_entry()` calls on one `Session` | same | File contains all 3 entries, in order — append-only, not overwrite |

## Acceptance Criteria

-   `Entry::to_json_line()` is a real serializer, not a stub
-   `Session::append_entry()` flushes after write
-   All 5 Test Matrix rows have a corresponding passing test
-   The 3 doc files no longer claim an atomic temp-file-rename mechanism that doesn't exist

## Verification

**Execution:** Independent acceptance verification per `§ Acceptance Verification : Procedure - Execution`.

### Checklist

**`src/entry.rs`**
- [x] C1 — Does `to_json_line()` produce real JSON, never an `Err` for a well-formed `Entry`?
- [x] C2 — Does the field mapping mirror `from_json_line()` exactly (same field names, same optionality)?
- [x] C3 — Does the `ToolUse.input` recursive helper handle nested objects/arrays/strings correctly?

**`src/session.rs`**
- [x] C4 — Does `append_entry()` call `file.flush()` after `writeln!`?

**Docs**
- [x] C5 — Do all 3 doc files describe the real append-only implementation, with no atomic-rename claim presented as implemented?

**Out of Scope confirmation**
- [x] C6 — Is an atomic temp-file-rename mechanism absent from `src/`, confirmed by the Out-of-Scope decision rather than silently built?

### Measurements

- [x] M1 — round-trip equality: `cargo nextest run append_entry_round_trips` → all pass (was: `to_json_line` always `Err`, 0 could pass)
- [x] M2 — `ContentBlock::Other` round-trip: `cargo nextest run append_entry_round_trips_content_block_other` → pass
- [x] M3 — 3 sequential writes preserve order: `cargo nextest run append_entry_is_append_only_not_overwrite` → pass

### Invariants

- [x] I1 — test suite: `verb/test` → 0 failures
- [x] I2 — compiler clean: `RUSTFLAGS="-D warnings" cargo check` → 0 warnings

### Anti-faking checks

- [x] AF1 — no new schema fields added to satisfy Out-of-Scope item: `git diff` on `ContentBlock` enum definition → unchanged variant set
- [x] AF2 — round-trip reads back through the crate's real reader (`Session::entries()` → `Entry::from_json_line()`), never a parallel test-only parser
- [x] AF3 — append-only proven by reading the file after 3 writes and asserting all 3 entries present in order, not just that the 3rd write succeeded

## Outcomes

Implemented a real `to_json_line()` mirroring `from_json_line()`'s field mapping exactly, added a recursive `JsonValue → text` helper for `ToolUse.input`, added `file.flush()` to `append_entry()`, and corrected all 3 doc files' false atomic-rename claims to describe the real append-mode implementation (confirmed directly in this reconstruction: `docs/invariant/001_safety_guarantees.md` even names this task by number when explaining the correction). 5 named round-trip tests exist in `tests/append_entry_round_trip_test.rs`, covering user entries, assistant entries with all `ContentBlock` kinds plus `requestId`, `ContentBlock::Other`, multibyte/control-character escaping, and append-only ordering across 3 sequential writes — all re-verified present and substantive during this reconstruction (2026-12-28).

**Deviation from original plan:** the actual landed implementation uses a different code-style than originally drafted in an earlier, interrupted session — re-implemented independently (by an actor whose identity was lost along with the original task-tracking files) rather than carrying forward that draft.

## History

- **2026-12-12** `FILED` — Task filed. Goal: real JSON write path for `Entry::to_json_line()`, replacing the hardcoded stub.
- **2026-12-12** `COMPLETED` — Round-trip write path implemented, 5 tests added, 3 docs corrected. Verified via Tier 2 self-check (per this record's best-available reconstruction of the original History).
- **2026-12-28** `RECONSTRUCTED` — This task file, and the entire `task/` tree, were lost (uncommitted working-tree state in a checkout later replaced by a fresh `git clone` — confirmed via `git reflog` and `git log --all` showing zero history for this path). Rebuilt from conversation record plus direct re-verification of current source (`src/entry.rs:541`'s `to_json_line()`, `src/session.rs:240`'s `flush()`, all 3 docs, and `tests/append_entry_round_trip_test.rs`'s 5 test functions and doc comment, which itself cites this task by number and lists Acceptance Criteria IDs M1–M3/AF2–AF3 matching this reconstruction). Exact original prose, dates of individual sub-steps, and original filer/verifier identity are not recoverable; this file records verified current reality, not a byte-exact restoration.
