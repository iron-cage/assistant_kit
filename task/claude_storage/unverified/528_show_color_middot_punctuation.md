# Colorize .show/.tail Output and Adopt Middot Punctuation Convention

## Execution State

- **Executor Type:** any
- **filed_by:** user1@w002/home/user1/pro/lib/yrd_core/family_assistant_kit/claude_storage/module/claude_storage/src/
- **actor:** null
- **started_at:** null
- **expires_at:** null
- **round:** 1
- **state:** ❓ (Unverified)
- **closes:** null
- **unit_type:** module
- **unit:** module/claude_storage
- **verified_by:** null
- **verification_date:** null
- **blocked_by:** null

## Goal

`.show`/`.tail` output is already colorized via a hand-rolled, dependency-free ANSI module (`src/cli/color.rs`, `NO_COLOR`/TTY-gated) and the middot (`·`) convention already replaces bracket/paren punctuation in the shared formatter — both landed correctly. What's missing is the test coverage the task's own Test Matrix calls for: the color module is private and has no seam a test can use to force color on, so direct unit testing is currently impossible; `NO_COLOR` has no integration test; the bracket→middot change has only a negative (empty-case) test, no positive case; and the `.projects` regression guard is scattered substring checks, not the byte-exact golden-fixture diff the Anti-faking check calls for. Close those four gaps.

## In Scope

- `src/cli/mod.rs` — change `mod color;` to `#[ doc( hidden ) ] pub mod color;`, matching the sibling-module pattern (`format`, `field_selector`) so `tests/` can reach it
- `src/cli/color.rs` — give the color-emission decision a testable seam: `wrap(code, text, enabled: bool)` becomes `pub` and takes `enabled` explicitly instead of calling the private auto-detecting `enabled()` itself; the six role-specific helpers (`role`, `field_name`, etc.) keep their existing `pub(super)`, zero-arg public signatures unchanged — they now just pass `enabled()` through to `wrap` internally, so no call site outside `color.rs` changes
- New test file `tests/cli_color_unit_test.rs`: two unit tests calling `color::wrap` directly with `enabled` forced `false`/`true` (T02/T03), asserting plain-text-unchanged and ANSI-wrapped-with-reset respectively
- New test in `tests/cli_cmd_tail_test.rs`: a normal non-empty `Thinking` block renders the `Thinking ·` header followed by its body (T05) — today only the empty-case negative exists (`INT-16`)
- New test in `tests/cli_cmd_tail_test.rs`: `NO_COLOR=1` integration test asserting zero `\u{1b}` bytes in stdout (T01)
- Upgraded `ov_8_empty_storage_renders_summary_only` in `tests/projects_overview_test.rs` from three `contains()` substring checks to one byte-exact `assert_eq!` against the full output (AF2) — this specific fixture (empty storage) was chosen because it has neither of this crate's two genuinely non-deterministic output fields (relative time, absolute temp-dir path), so a literal full-string match is safe here without needing to normalize anything

## Out of Scope

- Changing the actual ANSI color choices, the middot punctuation convention itself, or any other already-landed rendering behavior — this task adds missing test coverage and the visibility/seam needed to write it, it does not redesign the feature
- `.tail`'s own `fields::` depth parity with `.show` — tracked separately (task 529's F4)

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
| T01 | `NO_COLOR=1` set, real CLI invocation via `std::process::Command` | `.tail` | stdout contains zero `\u{1b}` bytes |
| T02 | `wrap(code, text, false)` | `color::wrap` (direct call, now `pub`) | Returns `text` unchanged, no ANSI codes |
| T03 | `wrap(code, text, true)` | `color::wrap` (direct call, now `pub`) | Returns `{code}{text}{RESET}` |
| T04 | Empty `Thinking` block | `.tail` | No `Thinking ·` label printed (already covered: `INT-16`) |
| T05 | Non-empty `Thinking` block | `.tail` | Renders `Thinking ·` header followed by the reasoning text |
| T06 | Empty storage, zero projects | `.projects` | Byte-exact match: `"0 projects · 0 conversations\n\n"` |

## Acceptance Criteria

-   `src/cli/mod.rs`'s `color` module is `#[ doc( hidden ) ] pub mod`, reachable from `tests/`
-   `color::wrap` takes `enabled: bool` explicitly and is `pub`, independent of real env/TTY state; the six role-specific callers keep their existing public signatures
-   T01, T02, T03, T05, T06 all have passing tests; T04 remains passing (already covered)
-   `ov_8`'s `.projects` check is byte-exact, not a substring spot-check

## Verification

**Execution:** Independent acceptance verification per `§ Acceptance Verification : Procedure - Execution`.

### Checklist

**`src/cli/mod.rs`**
- [ ] C1 — Is `color` declared `#[ doc( hidden ) ] pub mod`, matching `format`/`field_selector`'s visibility pattern?

**`src/cli/color.rs`**
- [ ] C2 — Does `wrap` accept `enabled: bool` explicitly, rather than calling the private env/TTY-gated `enabled()` itself?
- [ ] C3 — Do all six role-specific callers (`role`, `field_name`, `error_marker`, `speaker`, `muted`, `tool`) still have their original zero-arg public signatures, now just forwarding `enabled()` into `wrap`?

**New tests**
- [ ] C4 — Does the `NO_COLOR=1` integration test spawn the real binary (not an in-process call), matching this crate's existing integration-test style?
- [ ] C5 — Does the non-empty-`Thinking` test assert the exact `Thinking ·\nREASONINGTEXT` sequence, not just a loose substring?

**Out of Scope confirmation**
- [ ] C6 — Are the actual ANSI color codes and the middot convention itself unchanged by this task? (`git diff` on `color.rs`'s `const` color codes and `format.rs`'s middot logic shows no edits beyond the new `wrap` seam)

### Measurements

- [ ] M1 — unit coverage: `./verb/test_only --test cli_color_unit_test` → 2/2 pass
- [ ] M2 — integration coverage: `./verb/test_only --test cli_cmd_tail_test -E 'test(t01) or test(t05)'` → 2/2 pass
- [ ] M3 — golden-fixture check: `./verb/test_only --test projects_overview_test ov_8` → 1/1 pass, exact string match

### Invariants

- [ ] I1 — test suite: `verb/test` → 0 failures
- [ ] I2 — compiler clean: `RUSTFLAGS="-D warnings" cargo check` → 0 warnings

### Anti-faking checks

- [ ] AF1 — the new unit tests (T02/T03) call `color::wrap` itself, not a copy-pasted reimplementation of the ANSI wrapping logic inside the test file
- [ ] AF2 — `ov_8` asserts the full output string exactly, not a handful of `contains()` substring checks

## History

- **2026-12-28** `FILED` — Task filed (reconstruction). The original task file and `task/` tree were lost — uncommitted working-tree state in a checkout later replaced by a fresh `git clone` (confirmed via `git reflog` and `git log --all` showing zero history for this path; see `../readme.md`). An earlier audit (recorded in prior conversation) found the color/middot feature itself correctly implemented, but flagged 4 real test-matrix gaps (T01, T03, T05, AF2) plus the private-module visibility blocker underlying T03. Re-verified directly against current source during this reconstruction: `src/cli/mod.rs:24` still reads `mod color;` (private, unlike sibling `pub mod format`/`field_selector`); `src/cli/color.rs` still has no `enabled: bool`-parameterized seam; `grep -rn "NO_COLOR" tests/` finds zero matches; `tests/cli_cmd_tail_test.rs:835`'s `INT-16` covers only the empty-`Thinking` negative case, no positive case exists; no golden-fixture/byte-diff test exists for `.projects`. All four gaps confirmed still open — this is genuine remaining work, not bookkeeping.
