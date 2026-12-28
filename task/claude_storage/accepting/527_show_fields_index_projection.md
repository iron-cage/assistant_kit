# Implement fields::/index:: Attribute-Projection and Single-Message Selection for .show

## Execution State

- **Executor Type:** any
- **filed_by:** user1@w002/home/user1/pro/lib/yrd_core/family_assistant_kit/claude_storage/module/claude_storage/src/
- **actor:** independent-verifier-subagent (dispatched, context-free)
- **started_at:** 2026-12-28T04:10:00
- **expires_at:** 2026-12-28T06:10:00
- **round:** 2
- **state:** 🔎 (Accepting)
- **closes:** null
- **unit_type:** module
- **unit:** module/claude_storage
- **verified_by:** user1@w002/home/user1/pro/lib/yrd_core/family_assistant_kit/claude_storage/module/claude_storage/src/
- **verification_date:** 2026-12-28
- **blocked_by:** null

## Goal

`.show` renders every `Entry` attribute unconditionally and always prints the full in-scope entry set. Add a `fields::` selector (project/render a chosen subset of attributes instead of the fixed full set) and an `index::` selector (narrow the in-scope entry set to a single message, by its original display position), composable with each other and with existing `.show` params. Proven by `cargo nextest run` against the new `cli_field_selector_unit_test.rs` and the extended `cli_cmd_show_test.rs`.

## In Scope

- `src/cli/field_selector.rs` — new `FieldSelector` type: `parse(&str) -> Result<Self, String>` (token-list parsing, case-insensitive, whitespace-trimmed, dedup, `all` keyword, rejects empty/invalid/`all`-combined-with-other) and `fields(&self) -> Vec<&str>`
- `src/cli/show.rs` — `fields::`/`index::` CLI params, wired through entry formatting (`format_entry_fields`) and the raw-entries/project-overview/tail-window rendering paths (`.show`'s own internal tail-window renderer, reached via `format_project_output`/`write_tail_window` — not the separate `.tail` command)
- Em-dash rendering for a field requested on an entry role that doesn't carry it (e.g. an assistant-only field on a user entry)

## Out of Scope

- `.tail` (the separate command, `src/cli/tail.rs`) getting `fields::`/`index::` at all — its own doc (`docs/cli/command/12_tail.md`) states a "deliberately minimal parameter surface" that excludes field/index selection by design; tracked only as the already-deferred ".tail parity" item (task 529's F4), not built here
- New `Entry` attributes beyond the existing canonical set — this task projects/selects existing attributes, it does not add new ones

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
| T01 | Single valid field token | `FieldSelector::parse` | Accepted |
| T02 | Multiple tokens | `FieldSelector::parse` | Accepted, request order preserved |
| T03 | `all` token | `FieldSelector::parse` | Expands to full canonical vocabulary |
| T04 | Invalid token | `FieldSelector::parse` | Rejected, error lists all canonical names |
| T05 | `all` combined with another token | `FieldSelector::parse` | Rejected |
| T06 | Mixed-case token | `FieldSelector::parse` | Accepted, case-insensitive |
| T07 | Token with surrounding whitespace | `FieldSelector::parse` | Trimmed, accepted |
| T08 | Duplicate token | `FieldSelector::parse` | Collapses to one occurrence |
| T09 | Empty string | `FieldSelector::parse` | Rejected |
| T10 | `fields::` with one field | `.show` | Every entry renders only that field |
| T11 | `fields::` with multiple fields | `.show` | Renders in request order |
| T12 | `fields::all` | `.show` | Every attribute shown |
| T13 | `fields::` invalid token at CLI level | `.show` | Rejected |
| T14 | `fields::` applied to project-overview/tail window | `.show` | Projection applies there too |
| T15 | Assistant-only field on a user entry | `.show` | Renders em dash, not an error |
| T16 | User-only field on an assistant entry | `.show` | Renders em dash, not an error |
| T17 | `index::` narrows session detail to one message | `.show` | Only that message shown, original position preserved for numbering |
| T18 | `index::` at first/last boundary position | `.show` | Correct single entry, no off-by-one |
| T19 | `index::0` or negative | `.show` | Rejected |
| T20 | `index::` out of range | `.show` | Rejected with clear error |
| T21 | `index::` combined with `fields::` | `.show` | Single message, projected fields |
| T22 | `index::` combined with `entries::` (raw list) | `.show` | Narrows the raw entries list correctly |
| T23 | `index::` counted within `.show`'s own internal tail-window render | `.show` | Counts within the window, not the full session (`index_counts_within_tail_window_not_full_session`) |

## Acceptance Criteria

-   `FieldSelector::parse` handles all 9 parsing edge cases in the Test Matrix
-   `fields::`/`index::` are wired into every `.show` rendering path (entry detail, raw entries list, project overview, internal tail-window render)
-   Every Test Matrix row has a corresponding passing test

## Verification

**Execution:** Independent acceptance verification per `§ Acceptance Verification : Procedure - Execution`.

### Checklist

**`src/cli/field_selector.rs`**
- [x] C1 — Does `FieldSelector::parse` reject `all` combined with any other token?
- [x] C2 — Does an invalid token's error message list all canonical field names?
- [x] C3 — Is token parsing case-insensitive and whitespace-trimmed, with duplicates collapsed?

**`src/cli/show.rs`**
- [x] C4 — Is `fields::` wired into entry detail, raw-entries, project-overview, and `.show`'s own internal tail-window rendering paths (not just one)?
- [x] C5 — Does a field requested on a role that doesn't carry it render an em dash rather than panicking or erroring?

### Measurements

- [x] M1 — unit coverage: `./verb/test_only --test cli_field_selector_unit_test` → 9/9 pass (tc1–tc9) — confirmed 2026-12-28, log `-0006_verb_test_only_field_selector.log`
- [x] M2 — integration coverage: `./verb/test_only --test cli_cmd_show_test -E 'test(fields) or test(index)'` → 22/22 pass (29 skipped = non-matching tests in the same binary) — confirmed 2026-12-28, log `-0007_verb_test_only_show_fields_index.log`

### Invariants

- [x] I1 — test suite: `verb/test` → 0 failures — confirmed via user-run `verb/test` today (2026-12-28): "1026 tests run: 1026 passed, 0 skipped" ×2 (local + workspace-resolved) + doc tests + clippy, 4/4 jobs
- [x] I2 — compiler clean: clippy (`-D warnings`, stricter superset of `cargo check`) → 0 warnings — same run, "Clippy" job passed

### Anti-faking checks

- [x] AF1 — `index::`/`fields::` rejection paths are exercised by a real CLI invocation in the integration tests, not only unit-tested on `FieldSelector` in isolation — confirmed: `int_16_fields_invalid_token_rejected`, `int_18_index_out_of_range_rejected` both passed in M2's real-binary-spawning integration suite
- [x] AF2 — the summary/overview block is structurally independent of field projection: `write_project_summary_block` (show.rs:703) takes no `FieldSelector`/fields parameter at all

**Round 2 note:** the independent verifier's round-1 walk (below) found this file previously claimed `index::` wiring on the separate `.tail` command (old C6/T23/an Acceptance Criteria bullet) — false; `.tail`'s own doc states a deliberately minimal parameter surface that excludes this by design, and `tail_routine` has no such parameter. Struck from In Scope, Out of Scope (reworded), Test Matrix (T23 repointed to the real backing test, which already exercises this against `.show` itself), Acceptance Criteria, and Checklist (C6 removed) above — no code changed, only the false scope claim.

## Verification Record

**Readiness Verification Gate — Dual-Role Self-Check (MAAV Tier 2), 2026-12-28.** Two distinct passes over all 8 dimensions.

| Dimension | Prev | Now | Issues | Fixes |
|---|---|---|---|---|
| 1. Scope Coherence | — | 🟢 | — | — |
| 2. MOST Goal Quality | — | 🟢 | — | — |
| 3. Value/YAGNI | — | 🟢 | — | — |
| 4. Implementation Readiness | — | 🟢 | Adversarial pass found M1/M2 Measurement commands used invalid nextest filter syntax (`-E 'test(binary_name)'` matches test *names*, not binary names — resolved 0/9 and 0/22 on first real attempt) | Corrected to `--test <binary>` form; re-ran both through the container, got real evidence (9/9, 22/22) |
| 5. Execution Scope | — | 🟢 | — | — |
| 6. Crate Scope Unity | — | 🟢 | — | — |
| 7. Crate Locality | — | 🟢 | — | — |
| 8. Crate Single Responsibility | — | 🟢 | — | — |
| **Total** | — | 🟢 | 1 issue found and fixed within this check | 1/1 |

**Confirming pass:** all 8 dimensions read PASS on direct inspection of the task file and source tree.
**Adversarial pass:** attempted to falsify each dimension in turn (see reasoning in conversation record); only dimension 4 yielded a real finding — the Measurement commands as first drafted did not execute what they claimed. Fixed in place (Fix-and-Recheck Loop) and re-verified with real container-run evidence before this record was written.

## History

- **2026-12-28** `FILED` — Task filed (reconstruction). The original task file and `task/` tree were lost — uncommitted working-tree state in a checkout later replaced by a fresh `git clone` (confirmed via `git reflog` and `git log --all` showing zero history for this path; see `../readme.md`). An earlier audit (recorded in prior conversation) found this feature already fully implemented and deeply tested before the loss. Re-verified directly against current source during this reconstruction: `src/cli/field_selector.rs` (76 lines, `FieldSelector` struct, `parse`/`fields` methods), `tests/cli_field_selector_unit_test.rs` (9 named `tc1`–`tc9` tests), and `tests/cli_cmd_show_test.rs` (25+ named `int_N`/`fields_*`/`index_*` integration tests covering composition, boundaries, and rejection paths) — all present and substantive. This file's content (Goal/Scope/Test Matrix/Acceptance Criteria) is a reconstruction grounded in that re-verification, not a byte-exact restoration of the original.
- **2026-12-28** `VERIFY_PASS` — Readiness Verification Gate run (Dual-Role Self-Check, Tier 2). All 8 dimensions PASS on both passes; see `## Verification Record`. Adversarial pass caught one real defect (invalid nextest filter syntax in M1/M2), fixed and re-verified with real container-run evidence before PASS was recorded. Moving to `task/claude_storage/verified/`.
- **2026-12-28** `CLAIM` — Execution claimed. No implementation work required — code, tests, and docs already exist and pass (confirmed in the Readiness Gate above). Proceeding directly to EXEC_COMPLETE.
- **2026-12-28** `EXEC_COMPLETE` — Implementation reported complete (nominal — pre-existing work). Releasing for independent acceptance-review claim.
- **2026-12-28** `CLAIM` (acceptance) — Acceptance review claimed by a dispatched, context-free subagent per Separation of Concerns (executor ≠ verifier). Moving to `task/claude_storage/accepting/` pending PROC16 walk.
- **2026-12-28** `VERIFY_FAIL` — Independent PROC16 walk (dispatched subagent, agent id not retained per this project's privacy convention) returned Checklist C6 FAIL: the task claimed `index::` wiring on the separate `.tail` command, but `tail_routine` never reads an `index` parameter, and `.tail`'s own doc (`docs/cli/command/12_tail.md`) explicitly excludes field/index selection by design — confirmed by direct source read, not contradicted by any test or recent commit. All other items (C1–C5, M1–M2, I1–I2, AF1–AF2) PASSED. Verifier's own recommendation: strike the false claim rather than build the excluded feature. Round 2, back to `task/claude_storage/verified/`.
- **2026-12-28** `CLAIM` — Round 2 execution claimed. Fix: removed the false `.tail`/`index::` claim from In Scope, reworded Out of Scope to state the exclusion is by design, repointed T23 to the real backing test (`index_counts_within_tail_window_not_full_session`, which exercises this against `.show`'s own internal tail-window render, never `.tail`), dropped the corresponding Acceptance Criteria bullet, and removed Checklist C6. No source code changed — the implementation was already correct; only this task file's scope claim was wrong.
- **2026-12-28** `EXEC_COMPLETE` — Fix applied and re-read in full; no remaining reference to `.tail` gaining `index::` anywhere in the file. Releasing for independent acceptance-review claim, round 2.
- **2026-12-28** `CLAIM` (acceptance, round 2) — Acceptance review re-claimed by a freshly dispatched, context-free subagent (not the round-1 agent — no role reuse). Moving to `task/claude_storage/accepting/` pending round-2 PROC16 walk.
