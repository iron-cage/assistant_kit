# Pitfall Tests: Ownership Gate Pitfalls

Test cases verifying that each guard documented in `docs/pitfall/005_ownership_gate_pitfalls.md`
is in place and prevents the described ownership gate failure mode.

**Source:** [docs/pitfall/005_ownership_gate_pitfalls.md](../../../docs/pitfall/005_ownership_gate_pitfalls.md)
**Case prefix:** `PP-` (Pitfall Protection)

### Pitfall Guard Index

| ID | Pitfall | Bug | Guard Verified By |
|----|---------|-----|-------------------|
| PP-1 | Refresh G2 gate: `!is_owned OR is_occupied_elsewhere` (not just `!is_owned`) | BUG-303 | `mre_bug306_refresh_trace_reason_occupied_elsewhere` |
| PP-2 | Touch G4 gate: `!is_owned OR is_occupied_elsewhere` (not just `!is_owned`) | BUG-302 | `ft_touch_skips_occupied_elsewhere_with_trace` |
| PP-3 | Fetch G1b gate: occupied-elsewhere → approximate, not live fetch | BUG-305 | `mre_bug305_fetch_skips_occupied_elsewhere_with_trace` in usage_solo_test.rs |
| PP-4 | `reason_label()` covers occupied-elsewhere trace path | BUG-306 | `mre_bug306_refresh_trace_reason_occupied_elsewhere` |
| PP-5 | Fetch G1b gate's occupied-elsewhere skip lapses past a staleness bound — a dead remote watchdog does not freeze the account forever | task 592 | `bug592_t02_occupied_past_bound_takes_one_get`, `bug592_t09_boundary_pair_minus_and_plus_60s` in usage_solo_test.rs |

---

### PP-1: Refresh gate (G2) must check BOTH `!is_owned` AND `is_occupied_elsewhere`

- **Given:** An account that is owned by this machine (`is_owned = true`) but is actively
  in use on another machine (`is_occupied_elsewhere = true`).
- **When:** `should_refresh(aq)` (G2) is evaluated.
- **Then:** Refresh is skipped — `is_occupied_elsewhere = true` triggers the skip path
  regardless of `is_owned`. Fix BUG-303: the pre-fix gate only checked `!is_owned`, allowing
  refreshes that overwrote live session tokens on the other machine.
- **Rule:** All operation gates (refresh, touch, fetch) must guard: `!is_owned OR
  is_occupied_elsewhere`. Missing `is_occupied_elsewhere` allows competing with a remote
  session that could invalidate its tokens mid-session.
- **Source fn:** `mre_bug306_refresh_trace_reason_occupied_elsewhere` in
  `tests/usage/refresh_tests_b.rs`
- **Source:** [pitfall/005_ownership_gate_pitfalls.md §P1](../../../docs/pitfall/005_ownership_gate_pitfalls.md)

---

### PP-2: Touch gate (G4) must check BOTH `!is_owned` AND `is_occupied_elsewhere`

- **Given:** An account that is owned by this machine but is actively occupied on another
  machine.
- **When:** `apply_touch` (G4) is evaluated.
- **Then:** Touch subprocess is skipped — `is_occupied_elsewhere = true` triggers the skip.
  Fix BUG-302: the pre-fix gate checked only `!is_owned`, allowing a touch subprocess that
  competes with the remote session.
- **Rule:** Same as PP-1 — both conditions required for all operation gates.
- **Source fn:** `ft_touch_skips_occupied_elsewhere_with_trace` in
  `tests/usage/touch_tests.rs`; `ft07_touch_skips_non_owned_with_trace` tests the
  `!is_owned` half
- **Source:** [pitfall/005_ownership_gate_pitfalls.md §P2](../../../docs/pitfall/005_ownership_gate_pitfalls.md)

---

### PP-3: Fetch gate (G1b) routes occupied-elsewhere to approximation

- **Given:** An account with `is_owned = true` (local credential store holds its own files,
  no foreign `owner` tag) but `is_occupied_elsewhere = true` (a remote
  `_active_{host}_{user}` marker names this account).
- **When:** `.usage trace::1` runs (`fetch_quota_for_list` executes the G1b gate, which fires
  after G1 non-owned and after `is_current` is resolved).
- **Then:** Live `fetch_oauth_usage()` is NOT called for the occupied account — no
  credential-read trace line appears for it; the `"occupied elsewhere"` skip-trace is emitted
  instead, and `approximate_quota()` is used. Fix BUG-305: the pre-fix fetch gate had no
  explicit occupied-elsewhere path for owned accounts; they proceeded to live fetch and
  competed with the remote session's HTTP traffic.
- **Rule:** The occupied-elsewhere check must appear explicitly for owned accounts, not just
  for non-owned accounts.
- **Source fn:** `mre_bug305_fetch_skips_occupied_elsewhere_with_trace` in
  `tests/cli/usage_solo_test.rs`
- **Source:** [pitfall/005_ownership_gate_pitfalls.md §P3](../../../docs/pitfall/005_ownership_gate_pitfalls.md)

---

### PP-4: `reason_label()` correctly identifies occupied-elsewhere skip reason

- **Given:** `apply_refresh` encounters an account that is occupied on another machine.
- **When:** The skip reason is computed via `reason_label(aq)`.
- **Then:** The emitted trace string contains `"occupied elsewhere"` — not a generic
  `"not_owned"` or silent skip. Fix BUG-306: the original `reason_label()` had no
  occupied-elsewhere branch; the trace always showed `"not_owned"` even for occupied
  accounts, hiding the true skip reason.
- **Rule:** Each distinct skip reason must have its own `reason_label()` branch. Generic
  labels obscure which guard fired and make debugging harder.
- **Source fn:** `mre_bug306_refresh_trace_reason_occupied_elsewhere`,
  `reason_label_not_owned` in `tests/usage/refresh_tests_b.rs`
- **Source:** [pitfall/005_ownership_gate_pitfalls.md §P4](../../../docs/pitfall/005_ownership_gate_pitfalls.md)

---

### PP-5: Fetch gate (G1b) skip must lapse past a staleness bound, not persist forever

- **Given:** An account with `is_owned = true`, `is_occupied_elsewhere = true`, `is_current =
  false`, whose newest recorded attempt (`fetched_at`/`last_error_at`/`last_attempt_at`, the
  newest of the three) is older than `G1B_STALENESS_BOUND_SECS` (600s).
- **When:** `fetch_quota_for_list()` evaluates G1b for this account.
- **Then:** G1b does NOT skip — the account takes the ordinary read-only live-fetch path once,
  using its stored, unexpired access token. A boundary-pair test confirms the exact threshold:
  60s before the bound still skips (0 GETs); 60s past it fetches (exactly 1 GET).
- **Rule:** An occupancy-based skip that never re-evaluates its own precondition is
  indistinguishable, from the skipped account's perspective, from a permanently broken gate —
  if the occupying machine's watchdog has genuinely gone quiet, every *other* machine's G1b
  must eventually try again rather than skip on the strength of a marker file that may no
  longer reflect a live session. The follow-on pitfall BUG-305's own fix did not anticipate:
  an unconditional skip has no expiry, so a dead remote watchdog freezes the account's quota
  display indefinitely on every other machine.
- **Source fn:** `bug592_t02_occupied_past_bound_takes_one_get`,
  `bug592_t09_boundary_pair_minus_and_plus_60s` in `tests/cli/usage_solo_test.rs`
- **Source:** [pitfall/005_ownership_gate_pitfalls.md §P3 follow-on](../../../docs/pitfall/005_ownership_gate_pitfalls.md)
