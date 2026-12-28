# Apply 3-4 Rounds of UX/DX Designer Critique to .show's fields::/index::/Color Feature Set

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
- **blocked_by:** 527, 528

## Goal

Tasks 527 (`fields::`/`index::` projection) and 528 (color/middot) shipped real, user-facing CLI surface. Operate that surface end-to-end as a real user would — not just run its unit/integration tests — using the `tst_dx_ux` walkthrough-critique procedure (`dx_ux_evaluation.rulebook.md`), log friction points as Findings, land fixes for whatever surfaces, and repeat until a round finds nothing material or round 4 completes, whichever comes first.

## In Scope

- Live CLI walkthroughs of `.show`/`.tail` exercising `fields::`, `index::`, and color output together, as `tst_dx_ux`'s Walkthrough → Findings → Adversarial Verification → Report sequence
- Fixes for whatever Findings a round surfaces, each with its own regression test
- At least one additional round beyond round 1 (minimum 3 total per the original Acceptance Criteria's stopping rule); up to round 4 if still warranted

## Out of Scope

- F4 (`.tail` `fields::` parity with `.show`) stays deferred — an explicitly-flagged scope-expansion question for whoever reviews this task, not decided here. Resurface it only if a new round's Findings bring it back up.
- Any UX/DX critique of surface area outside `fields::`/`index::`/color (e.g. unrelated `.show` params) — out of this task's bounded scope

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

*(Populated per-round, as each round's Findings produce fixes needing regression tests — not fully known upfront, since the Findings themselves are the output of the walkthrough, not a pre-specified input.)*

| # | Input Scenario | Config Under Test | Expected Behavior |
|---|---------------|-------------------|-------------------|
| T01 | Round ≥2 walkthrough surfaces a Finding | Whatever surface the Finding names | Finding is fixed; regression test added for that specific fix |

## Acceptance Criteria

-   At least 2 more rounds run (round 1 already recorded as done before the tracking-data loss; exact round-1 Findings are not recoverable — see History)
-   Each round's Findings (if any) are fixed, each fix backed by a regression test
-   Stop when a round reports no material Finding, or after round 4, whichever comes first
-   F4 (`.tail` parity) remains deferred unless a new round's Findings resurface it

## Verification

**Execution:** Independent acceptance verification per `§ Acceptance Verification : Procedure - Execution`.

### Checklist

**Round execution**
- [ ] C1 — Did each round follow `tst_dx_ux`'s full Walkthrough → Findings → Adversarial Verification → Report sequence, not a shortened pass?
- [ ] C2 — Is the stopping point (no material Finding, or round 4) explicitly justified in this file's History, not just asserted?

**Fixes**
- [ ] C3 — Does every landed fix have its own regression test, added before/with the fix?

**Out of Scope confirmation**
- [ ] C4 — Is F4 (`.tail` parity) still absent from this task's delivered changes unless a round's Findings explicitly reopened it?

### Measurements

- [ ] M1 — round count: History shows ≥3 total rounds (round 1 plus ≥2 recorded here), or an explicit early-stop justification
- [ ] M2 — fix/test pairing: every fix committed under this task has a corresponding new or modified test, confirmed via `git diff --stat` on the task's own commits

### Anti-faking checks

- [ ] AF1 — Findings are logged before fixes are written (walkthrough-first), not reverse-engineered from fixes already decided on

## History

- **2026-12-28** `FILED` — Task filed (reconstruction). The original task file and `task/` tree were lost — uncommitted working-tree state in a checkout later replaced by a fresh `git clone` (confirmed via `git reflog` and `git log --all` showing zero history for this path; see `../readme.md`). Prior conversation record confirms round 1 of this task's walkthrough was already run and recorded before the loss, but its specific Findings, fixes, and Report content are not recoverable — only the fact that it happened and that F4 (`.tail` parity) was one deferred item it raised. This task remains `blocked_by: 527, 528` (both still ❓ Unverified as of this reconstruction) — its own Readiness Gate may run independent of that block, but the execution-claim (🎯→⚙️) cannot fire until both reach a terminal state. Round-count resets effectively to "round 1 of unknown content, ≥2 more needed" rather than carrying forward specific round-1 Findings that no longer exist anywhere.
