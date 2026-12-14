# Feature: Account Ownership

### Scope

- **Purpose**: Allow a saved account to declare which host/user identity owns it, so that non-owner machines can safely read cached quota but never touch, refresh, switch to, delete, or re-authenticate the account's credentials.
- **Responsibility**: Documents the `owner` field in `{name}.json`, identity resolution via `current_identity()`, the `write_owner()` API for explicit ownership assignment and release, nine enforcement gates (G1, G1b, G2–G8), and the `is_owned` flag propagated to `AccountQuota` and `format::json` output.
- **In Scope**: `owner` field in `{name}.json`; `current_identity()` resolution (`$USER@<hostname>` via `resolve_hostname()`); `write_owner(name, store, identity)` — explicit ownership assignment; `write_owner(name, store, "")` — ownership release (`.accounts owner::0 name::X` path — Feature 064; formerly `unclaim::1`); `.account.save` is ownership-neutral — `account_save_routine()` passes `owner: None` to `save()`, does not call `write_owner()`; `.accounts assignee::USER@MACHINE` is also ownership-neutral (Feature 065; formerly `assign::1`/`active::`) — does not call `write_owner()`; background refresh callers also pass `owner: None` to `save()` (all callers preserve existing); `is_owned(account)` predicate; G1 quota-fetch gate (bypass token read + HTTP for non-owned, use cache directly via `read_cached_quota()`); G1b quota-fetch gate (bypass token read + HTTP for owned accounts active on another machine — `is_occupied_elsewhere && !is_current` — use `approximate_quota()` instead of live fetch; emit `... · fetch  <name>  skipped (reason: occupied elsewhere)` when `trace::1`); G2 `should_refresh()` early-false for non-owned or occupied-elsewhere (`!is_owned || is_occupied_elsewhere`); G3 `apply_refresh` loop skip with matching trace reason; G4 `apply_touch` skip for non-owned or occupied-elsewhere (`!is_owned || is_occupied_elsewhere`) with matching trace reason; G5 `.account.use` ownership guard; G6 `.account.delete` ownership guard; G7 `.account.relogin` ownership guard; G8 `.accounts owner::0` and `owner::USER@MACHINE` ownership guards (Feature 064; formerly `unclaim::1`); `AccountQuota.is_owned` flag; `is_owned` field in `format::json` output.
- **Out of Scope**: Credential file access control (enforcement is logical, not filesystem-level); shared-store cross-machine sync mechanism (out of scope for this project); `host::` display label (remains user-settable; see [029_account_host_metadata.md](029_account_host_metadata.md)). ~~Owner display column~~ — moved to Feature 037: Owner column now visible by default on both `.accounts` and `.usage`.

> **CLI surface migration (Feature 037 — shipped):** `.account.unclaim` was absorbed into `.accounts` as `unclaim::1` parameter; the standalone command is **fully removed**. **Feature 064 (shipped):** `unclaim::1` is further replaced by `owner::0` sentinel; `unclaim::` is now a REMOVED_TOGGLE — any invocation exits 1 with migration message `"REMOVED — use owner::0 name::X instead"`. All G8 enforcement below applies via `clp .accounts owner::0 name::X`. Batch clear (no `name::`, applies to filtered set owned accounts) remains available. See [037_accounts_usage_param_unification.md](037_accounts_usage_param_unification.md) and [064_active_marker_and_owner_redesign.md](064_active_marker_and_owner_redesign.md).

### Design

**Ownership model:** Each saved account optionally carries an `owner` field in `{name}.json`. An empty or absent `owner` means no enforcement — the account behaves exactly as before this feature (backward compatible). A non-empty `owner` identifies the single `USER@MACHINE` identity that may operate on the account's credentials. All other identities may only read the quota cache.

**Identity resolution:** `current_identity() = "$USER@<hostname>"` where hostname is resolved via `resolve_hostname()` — the same fallback chain as `active_marker_filename()` in Feature 025: `$HOSTNAME` env → `/etc/hostname` file → `"local"`. The components are NOT sanitized (unlike `active_marker_filename()`): `$USER` and hostname are used as-is. This makes `current_identity()` round-trip with the auto-captured `owner` value without requiring sanitization at comparison time.

**Ownership predicate:**
```
is_owned(account) = account.owner.is_empty() || account.owner == current_identity()
```
An account is "owned by this machine" when: (a) owner is empty or absent (no enforcement — all identities pass), or (b) the stored owner string exactly matches `current_identity()`. Any other value means "owned by someone else" — enforcement gates apply.

**Owner capture — explicit only:** Ownership is never stamped implicitly. `account_save_routine()` passes `owner: None` to `save()` — `.account.save` does not write to the `owner` field. All write paths to the `owner` field are explicit: `write_owner(name, store, identity)` for assignment via `owner::USER@MACHINE`; `write_owner(name, store, "")` for release via `owner::0`. The CLI-exposed release path is `.accounts owner::0` or `.accounts owner::0 name::X` (Feature 064 — replaces former `unclaim::1`). **Both `.account.save` and `.accounts assignee::USER@MACHINE` are ownership-neutral — neither calls `write_owner()` or modifies the `owner` field.**

**`save()` owner handling:** `save()` accepts an `owner: Option<&str>` parameter. When `Some(s)`, the value is written to `{name}.json`. When `None`, the existing `owner` field in `{name}.json` is preserved — read-merge semantics identical to `host` and `role`. All callers — `account_save_routine()`, background refresh via `refresh_account_token()` — pass `owner: None`, preserving any existing owner field. Ownership can be set via `owner::USER@MACHINE` ([Feature 063](063_explicit_ownership_claim.md)) and released via `owner::0` ([Feature 064](064_active_marker_and_owner_redesign.md)).

**Enforcement gates (G1, G1b, G2–G8):**

| Gate | Location | Condition | Action | `force::1` bypass |
|------|----------|-----------|--------|-------------------|
| G1 | `fetch_quota_for_list()` in `fetch.rs` | `!is_owned` | Skip `read_token()` and HTTP fetch; call `read_cached_quota()` — reads cache and applies Feature 040 polynomial approximation when history is available; set `aq.is_owned = false` | No bypass — read-side gate |
| G1b | `fetch_quota_for_list()` in `fetch.rs` | `is_owned && is_occupied_elsewhere && !is_current` AND the account's newest attempt is within `G1B_STALENESS_BOUND_SECS` (600s — Fix BUG-305; bound added task 592) | Skip `read_token()` and HTTP fetch; call `approximate_quota()` — returns cached or polynomial-approximated data; emit `... · fetch  <name>  skipped (reason: occupied elsewhere) (age: Ns)` when `trace::1`. Past the bound, the skip does not fire — the account takes the ordinary read-only fetch path once, using its stored, unexpired access token (refresh/touch, G2/G4, stay closed regardless) | No bypass — read-side gate |
| G2 | `should_refresh()` in `refresh_predicate.rs` | `!is_owned \|\| is_occupied_elsewhere` (Fix BUG-303) | Return `false` early — no refresh attempt | No bypass — read-side gate |
| G3 | `apply_refresh()` loop in `refresh.rs` | via G2 (Fix BUG-295, BUG-298, BUG-306) | Skip account; emit `... · refresh  <name>  should_retry=false (reason: <reason>)` where reason mirrors the gate that fired (`"not owned"` / `"cached-expired"` / `"cached"` / `"occupied elsewhere"` / result-derived) | No bypass — read-side gate |
| G4 | `apply_touch()` in `touch.rs` | `!is_owned \|\| is_occupied_elsewhere` (Fix BUG-302) | Skip account; emit `... · touch  <name>  skipped (reason: not owned)` or `skipped (reason: occupied elsewhere)` when `trace::1` | No bypass — read-side gate |
| G5 | `account_use_routine()` in `account_ops.rs` | `!is_owned` | Exit 1 with `"ownership violation: this account is owned by {owner}"` | Yes — `force::1` skips gate; proceeds to `switch_account()` |
| G6 | `account_delete_routine()` in `account_ops.rs` | `!is_owned` | Exit 1 with `"ownership violation: this account is owned by {owner}"` | Yes — `force::1` skips gate; proceeds to deletion |
| G7 | `account_relogin_routine()` in `account_relogin.rs` | `!is_owned` | Exit 1 with `"ownership violation: this account is owned by {owner}"` | Yes — `force::1` skips gate; proceeds to 6-step relogin |
| G8 | `accounts_routine()` (`owner::0` and `owner::USER@MACHINE` paths) in `commands/accounts.rs` (Feature 064) | `!is_owned` | Exit 1 with `"ownership violation: this account is owned by {owner}"` | Yes — `force::1` skips gate; proceeds to `write_owner(name, store, "")` or `write_owner(name, store, identity)` |

**G1 detail (cache-as-primary for non-owned accounts):** When `is_owned = false`, `fetch_quota_for_list()` skips `read_token()` (avoids touching the credential file) and skips the HTTP call to `fetch_oauth_usage`. Instead, it calls `read_cached_quota(credential_store, name, now_secs)` — a centralized function that reads the quota cache via `read_quota_cache()` (merged read: freshest candidate across host subtrees `cache/*/{name}.json` and the legacy gitignored `-cache/{name}.json`, legacy tracked `cache{}` fallback — Feature 033, TSK-502; the occupying host's fetches arrive via git sync, so this primary source now carries real cross-host data), then reads the stored history and applies Feature 040 polynomial approximation independently for each period when 2+ history entries are available. When history is sufficient, the returned utilization values are approximated (more accurate than raw stale cache); when history is absent, raw cached values are returned. The row is rendered with `~` prefix and age indicator identical to the cache-fallback path. If no cache exists, the row shows `—` for all quota columns. `aq.is_owned = false` is set in all cases. `aq.cached = true` is set when cache data is used.

**G1b detail (cache-as-primary for occupied-elsewhere owned accounts — Fix BUG-305):** When `is_owned = true` and `is_occupied_elsewhere = true` and `!is_current`, `fetch_quota_for_list()` skips `read_token()` and the HTTP call and instead calls `approximate_quota(acct, credential_store, is_current, is_occupied_elsewhere, now_secs)` — the same helper used by the solo gate (Feature 061). `approximate_quota()` reads the quota cache (merged freshest-wins read across host subtrees — Feature 033, TSK-502) and applies Feature 040 polynomial approximation when the stored history has 2+ entries; falls back to raw cached values when history is absent; returns an `AccountQuota` with `cached=true` and `cache_age_secs` set when cache exists. When `trace::1`, emits `... · fetch  <name>  skipped (reason: occupied elsewhere) (age: Ns)` before calling `approximate_quota()`. G1b fires AFTER G1 (owned accounts only) and AFTER `is_current` is resolved. The `is_current` account is never skipped by G1b (it is the live session on this machine and must have accurate data). This gate mirrors the occupancy guards in G2 (refresh predicate) and G4 (touch), completing the per-phase occupancy coverage for all three pipeline phases.

**G1b staleness bound (task 592):** the skip above is bounded — it applies only while `newest_attempt_age_secs()` (the age of `max(fetched_at, last_error_at, last_attempt_at)`, never `fetched_at` alone) is `<= G1B_STALENESS_BOUND_SECS` (`fetch.rs`, 600s — roughly 3× the watchdog's own ~150-210s tick cadence, so a single occupied account cannot cross the bound between consecutive ticks of its own watchdog, while a genuinely idle or down watchdog still surfaces a real fetch within a bounded window instead of skipping forever). Past the bound, G1b does not fire: the account falls through to the ordinary read-only live-fetch path once, using its stored, already-valid access token — the BUG-233 locally-expired-token pre-flight and the BUG-296 401/403-excluded-from-cache-fallback behavior apply exactly as they would for any other live fetch, unchanged. Refresh (G2) and touch (G4) stay closed regardless of the bound — only the fetch itself is admitted. `select_stalest()` (`stalest.rs`) applies the identical bound via the same `newest_attempt_age_secs()` helper, so an occupied account past the bound is also eligible to win a `stalest::K` slot (whereas, inside the bound, it is excluded exactly as BUG-583 fixed). `solo::1` preempts G1b unconditionally — the bound is never reached when solo is set, since the solo gate's own `!is_current` check fires first.

**`AccountQuota.is_owned` field:** New `bool` field on `AccountQuota`. Set to `true` when `is_owned(account)` at fetch time; `false` otherwise. Propagated to `format::json` output as `"is_owned": bool`. Not used for display column — ownership is operational, not display.

**Backward compatibility:** Any `{name}.json` without an `owner` field (or with `owner: ""`) behaves identically to the pre-feature behavior. No migration needed. All existing accounts are effectively unowned after the feature ships.

**No `host::` collision:** The `host::` parameter (Feature 029) is a user-customizable display label (e.g., `"workstation"`, `"laptop"`). It is independent of `owner`. The `owner` field is managed via `write_owner()` — set via `.accounts owner::USER@MACHINE` ([Feature 063](063_explicit_ownership_claim.md)) and released via `.accounts owner::0` ([Feature 064](064_active_marker_and_owner_redesign.md); formerly `unclaim::1`). Both fields coexist in `{name}.json` without ambiguity.

**`force::` bypass:** All commands enforcing G5–G8 accept a `force::1` parameter that bypasses the ownership check. When `force::1` is present, the gate is skipped regardless of whether `current_identity() == owner`. `force::1` does not affect G1–G4 (read-side gates — touch and refresh are intentionally suppressed for non-owned accounts even with force). `force::1` always runs BEFORE `dry::1` evaluation — when both are set, the ownership check is bypassed but the mutation is still previewed without file writes.

**Dry-run interaction:** G5, G6, G7, G8 check ownership BEFORE evaluating `dry::1` — ownership violation exits 1 even in dry-run mode (unless `force::1` is also set). This prevents information leakage (a dry-run would still reveal that a switch is possible, which is incorrect if the caller isn't the owner).

**Trace interaction:** Trace messages mirror the gate that fired — reason string is never derived from `aq.result` when a non-result gate caused the skip.

- **G1 (not owned):** `... · fetch  <name>  skipped (reason: not owned)` — Fix(BUG-295): reason from ownership gate, not `aq.result`.
- **G1b (occupied elsewhere):** `... · fetch  <name>  skipped (reason: occupied elsewhere)` — Fix(BUG-305): occupancy gate, not `aq.result`.
- **G3 (via G2):** `... · refresh  <name>  should_retry=false (reason: <reason>)` where reason is derived in a dedicated `reason_label(aq, now_secs)` function that mirrors all G2 gate branches — `"not owned"` (Fix BUG-295), `"occupied elsewhere"` (Fix BUG-306, checked before `cached` per Fix BUG-333), `"cached-expired"` when cached AND token expired (Fix BUG-298), `"cached"` when cached but token still valid (rate-limited), or `aq.result.err().map_or("ok", ...)` when no gate fired.
- **G4 (not owned or occupied):** `... · touch  <name>  skipped (reason: not owned)` when `!is_owned`; `... · touch  <name>  skipped (reason: occupied elsewhere)` when `is_occupied_elsewhere`.

**Predicate–reason contract:** Every early-return gate in `should_refresh()` (`refresh_predicate.rs`) must have a corresponding branch in `reason_label(aq, now_secs)` (`refresh.rs`). The function is extracted specifically to enforce this contract and make the 1:1 mapping testable directly. When a new predicate gate is added, the matching reason branch is a mandatory co-change.

### Token Operation Matrix

The tables below show which token operations fire per account state across all CLI contexts. The two foreign-account states are mutually exclusive in the automatic pipeline: G1 fires before G1b, so G1b applies only to `is_owned=true` accounts.

**Token operation legend:**
- **Token read** — reads `accessToken` from `{name}.credentials.json`
- **Quota API** — HTTP GET to `/api/oauth/usage`
- **Account API** — HTTP GET to `/api/oauth/account` (billing/subscription info)
- **Refresh sub** — OAuth token refresh subprocess; no Claude API quota consumed
- **Touch sub** — Claude API request subprocess; opens 5h window; **consumes Claude API quota**
- **Cred copy** — copies `{name}.credentials.json` to `~/.claude/.credentials.json`

#### Automatic pipeline (`.usage`, `.accounts`, `live::1`)

| Token operation | Location | Normal (`is_owned=true`) | Non-owned (`is_owned=false`) | Occupied-elsewhere (`is_owned=true`, `is_occ=true`) |
|---|---|---|---|---|
| Token read for `is_current` comparison | `fetch.rs:131` | ✅ | ❌ G1 fires first | ✅ comparison only — no network use ¹ |
| Quota API | `fetch_oauth_usage()` | ✅ | ❌ G1 | ❌ G1b inside the bound; ✅ once past `G1B_STALENESS_BOUND_SECS` (task 592) ² |
| Account API | `fetch_oauth_account()` | ✅ | ❌ G1 | ❌ G1b inside the bound; ✅ once past the bound (fires alongside Quota API on the same live fetch) |
| Cache read (`{name}.json`) | G1/G1b fallback | conditional | ✅ always — `read_cached_quota()` | ✅ inside the bound — `approximate_quota()`; past the bound, read only as the ordinary live-fetch fallback (AC-02/033) |
| Refresh sub | `apply_refresh()` via G2 | conditional | ❌ G2: `!is_owned` | ❌ G2: `is_occupied_elsewhere` |
| Touch sub (Claude API quota) | `apply_touch()` via G4 | conditional | ❌ G4: `!is_owned` | ❌ G4: `is_occupied_elsewhere` |
| Token read inside touch | `touch.rs:150` | conditional | ❌ G4 | ❌ G4 |
| Quota API re-fetch after touch | `touch.rs:151` | conditional | ❌ G4 | ❌ G4 |
| Account API re-fetch after touch | `touch.rs:167` | conditional | ❌ G4 | ❌ G4 |

¹ Code comment at `fetch.rs:141-142`: *"the read here is token-comparison only, not credential-consuming in the network sense."*

² Past the bound, `fetch_oauth_account()` still fires unconditionally alongside any successful live Quota API call (parallel spawned thread) — this is pre-existing behavior on every live fetch, not specific to the occupied-elsewhere case, and is never counted toward G1b's own HTTP-call gating.

#### Display and recommendation

| Operation | Context | Normal | Non-owned | Occupied-elsewhere |
|---|---|---|---|---|
| Shown in display output | render | ✅ live data | ✅ cached (`~` prefix) or `—` | ✅ approximated |
| Footer "Next (strategy):" line | `render.rs:280` `gate_ownership` param (`false` unless `rotate::1` set — Fix BUG-320) | N/A | ✅ ownership not checked (default; gated like auto-switch when `rotate::1` set — see Fix BUG-320 below) | ❌ Gate 3 unconditional |

Fix(BUG-320): footer previously hardcoded `gate_ownership=false` regardless of `rotate::1`, while auto-switch used `gate_ownership=!params.force` (`api.rs:306`) — a non-owned account could appear as the footer recommendation during `.usage rotate::1` even though auto-switch selected a different (owned) account. `render_text()` gained a `gate_ownership` parameter (`render.rs:59`); the `.usage` footer call site (`api.rs:284`) now passes `params.rotate && !params.force`, matching auto-switch's own gate whenever `rotate::1` is set.

#### Auto-switch (`.usage rotate::1`)

| Token operation | Gate | Normal | Non-owned | Occupied-elsewhere |
|---|---|---|---|---|
| `only_next::1` filter selection | `api.rs:188` `gate_ownership=rotate && !force` | ✅ | ❌ when `rotate::1` | ❌ Gate 3 always |
| Auto-switch winner selection | `api.rs:290` `gate_ownership=!force` | ✅ | ❌ Gate 8 rejects | ❌ Gate 3 always — unconditional |
| Selected as winner with `force::1` | Gate 8 bypassed | ✅ | ✅ | ❌ Gate 3 still fires — `force::1` does not bypass Gate 3 |
| Cred copy on winner | `switch_account()` | ✅ | ❌ never winner | ❌ never winner |
| Touch sub on winner (`solo::1` off) | `apply_touch()` on winner | conditional | ❌ | ❌ |
| Touch sub on winner (`solo::1` on) | N/A — `rotate::1 solo::1` rejected at parse time | — | — | — |
| Post-switch cred re-sync | `std::fs::copy` store→live | ✅ | ❌ | ❌ |

Note: `rotate::1 solo::1` is rejected at parse time by `parse_usage_params()` (`params.rs:65-74`) with `ArgumentTypeMismatch` — the combination never reaches `switch_account()` or `apply_touch()`. The row above is unreachable in practice.

#### Explicit account commands

| Token operation | Gate | Normal | Non-owned | Occupied-elsewhere |
|---|---|---|---|---|
| `.account.use` — cred copy | G5: `!is_owned` | ✅ | ❌ exit 1 | ✅ G5 passes (`is_owned=true`) |
| `.account.use force::1` | G5 bypassed | ✅ | ✅ | ✅ |
| `.account.delete` — cred deletion | G6: `!is_owned` | ✅ | ❌ exit 1 | ✅ G6 passes |
| `.account.delete force::1` | G6 bypassed | ✅ | ✅ | ✅ |
| `.account.relogin` — re-auth | G7: `!is_owned` | ✅ | ❌ exit 1 | ✅ G7 passes |
| `.account.relogin force::1` | G7 bypassed | ✅ | ✅ | ✅ |

#### Metadata writes

| Token operation | Gate | Normal | Non-owned | Occupied-elsewhere |
|---|---|---|---|---|
| `.accounts assignee::` — marker write | none | ✅ | ✅ | ✅ |
| `.accounts owner::0` / `owner::USER@MACHINE` | G8: `!is_owned` | ✅ | ❌ exit 1 | ✅ G8 passes |
| `.accounts owner::* force::1` | G8 bypassed | ✅ | ✅ | ✅ |

#### Key asymmetries

**Non-owned accounts in footer vs auto-switch (Fixed — BUG-320):** `render.rs:280` calls `find_next_for_strategy` with the `gate_ownership` parameter; the `.usage` footer call site (`api.rs:284`) now passes `params.rotate && !params.force`, matching auto-switch's own `gate_ownership = !params.force` (`api.rs:306`) whenever `rotate::1` is set. A non-owned account no longer appears as the footer "Next" recommendation during `.usage rotate::1` when auto-switch would reject it.

**`force::1` does not unblock occupied-elsewhere for auto-switch:** Gate 3 (`is_occupied_elsewhere → continue`) in `find_first_eligible` is unconditional — not part of the `extra` predicate controlled by `gate_ownership`. `force::1` bypasses Gate 8 only. An occupied-elsewhere account cannot be auto-switched to under any parameter combination.

**Occupied-elsewhere accounts are fully mutable via explicit commands:** G5/G6/G7/G8 check only `!is_owned`. Since occupied-elsewhere accounts have `is_owned=true`, all explicit commands (`.account.use`, `.account.delete`, `.account.relogin`, owner writes) proceed without restriction — only the automatic pipeline and `find_first_eligible` Gate 3 protect them.

### Acceptance Criteria

- **AC-01**: `clp .account.save name::X` does NOT modify the `owner` field in `{name}.json` — `account_save_routine()` passes `owner: None` to `save()`, preserving any existing value via read-merge. `clp .accounts assignee::user@host name::X` also does NOT modify `owner` (marker-only — no `write_owner()` call). Both paths are ownership-neutral.
- **AC-02**: `clp .accounts owner::0 name::X` exits 0 and writes `owner: ""` to `{name}.json` via `write_owner(name, store, "")`. Credentials are NOT touched (no `save()` call, no credential file read or write). After ownership release, all G1–G8 enforcement gates pass (account behaves as unowned — no enforcement). (Feature 064: formerly `unclaim::1 name::X`.)
- **AC-03**: `owner::VALUE name::X` (where VALUE ≠ `"0"`) sets the `owner` field to `VALUE` via `write_owner()` ([Feature 063](063_explicit_ownership_claim.md)). `owner::0 name::X` releases ownership (writes `""`). Ownership release is via `.accounts owner::0` (Feature 064). `.accounts assignee::USER@MACHINE` is marker-only — does NOT call `write_owner()`, does NOT touch the `owner` field in `{name}.json`.
- **AC-04**: For an account where `is_owned = false`, `fetch_quota_for_list()` does NOT read the credential file and does NOT call `fetch_oauth_usage`. It calls `read_cached_quota(credential_store, name, now_secs)` which reads the quota cache (merged local/legacy read — Feature 033, TSK-500) and applies Feature 040 polynomial approximation when the stored history has 2+ entries. Returns approximated quota when history is sufficient; returns raw cached values when history is absent; returns dashes when no cache exists. `aq.is_owned = false` is always set.
- **AC-05**: Non-owned accounts in `.usage` output show quota values with `~` prefix and `(Xm ago)` age indicator when cache is present — identical to Feature 033 cache-fallback display. When no cache exists, columns show `—`.
- **AC-06**: `should_refresh()` returns `false` when `aq.is_owned == false` OR when `aq.is_occupied_elsewhere == true`. No refresh subprocess is spawned for non-owned or occupied-elsewhere accounts regardless of token state. Gate condition: `!aq.is_owned || aq.is_occupied_elsewhere`.
- **AC-07**: `apply_touch()` skips accounts where `aq.is_owned == false` OR where `aq.is_occupied_elsewhere == true`. When `trace::1`, emits `... · touch  <name>  skipped (reason: not owned)` when `!is_owned`; emits `... · touch  <name>  skipped (reason: occupied elsewhere)` when `is_occupied_elsewhere`. Gate condition: `!aq.is_owned || aq.is_occupied_elsewhere`.
- **AC-08**: `clp .account.use name::alice@other.com` when `alice@other.com`'s owner ≠ `current_identity()` exits 1 with message `"ownership violation: this account is owned by {owner}"`. Ownership check runs before `switch_account()`.
- **AC-09**: `clp .account.delete name::alice@other.com` when `alice@other.com`'s owner ≠ `current_identity()` exits 1 with message `"ownership violation: this account is owned by {owner}"`. Ownership check runs before any deletion.
- **AC-10**: `clp .account.relogin name::alice@other.com` when `alice@other.com`'s owner ≠ `current_identity()` exits 1 with message `"ownership violation: this account is owned by {owner}"`. Ownership check runs before step 1 of the 6-step relogin procedure.
- **AC-11**: Accounts without `owner` field in `{name}.json`, or with `owner: ""`, pass all G1–G8 gates — behavior is byte-identical to pre-feature operation. No regression.
- **AC-12**: `format::json` output includes `"is_owned": true` or `"is_owned": false` per account object. Value matches the `is_owned(account)` predicate at fetch time.
- **AC-13**: `dry::1` on `.account.use`, `.account.delete`, `.account.relogin`, or `.accounts owner::0 name::X` does NOT skip the ownership check — G5/G6/G7/G8 exit 1 before printing the dry-run message when not owned. (`.account.unclaim` standalone command was removed in Feature 037; `unclaim::1` param removed in Feature 064 — G8 now applies via `owner::0`.)
- **AC-14**: `account_save_routine()` passes `owner: None` to `save()` — ownership-neutral, preserves existing `owner` field. Background refresh callers also pass `owner: None`. The `.accounts owner::0 name::X` path calls `write_owner(name, store, "")` to clear ownership (Feature 064). The `.accounts owner::USER@MACHINE name::X` path calls `write_owner(name, store, identity)` to set ownership ([Feature 063](063_explicit_ownership_claim.md)). The `.accounts assignee::USER@MACHINE` path does NOT call `write_owner()` and does NOT modify the `owner` field. Both `owner::0` and `owner::USER@MACHINE` share the G8 gate and `force::` bypass.
- **AC-15**: `clp .account.save name::X` does NOT modify `owner` in `{name}.json` — passes `owner: None`. `clp .accounts owner::0 name::X` writes `owner: ""` to `{name}.json` via `write_owner()` — credentials NOT touched (Feature 064). `.account.save` rejects `owner::` (exits 1 on unknown parameter). `clp .accounts assignee::user@host name::X` writes only the per-machine marker file `_active_{machine}_{user}` — the `owner` field in `{name}.json` is untouched.
- **AC-16**: `clp .accounts owner::0 name::X` evaluates G8 ownership gate: `read_owner()` → `is_owned()`. If non-owner → exit 1 with `"ownership violation: this account is owned by {owner}"`. Gate runs BEFORE `dry::1` check. If account is unowned (`owner == ""`), gate passes — `write_owner()` writes `""` again (idempotent no-op). (Feature 064: formerly `unclaim::1 name::X`.)
- **AC-17**: `clp .accounts owner::0 name::X dry::1` prints `[dry-run] would clear owner of X` and exits 0. No files modified. G8 gate still runs before dry-run check — non-owner gets exit 1 even in dry-run mode. (Feature 064: formerly `unclaim::1 name::X dry::1`.)
- **AC-18**: `clp .account.use name::X force::1` when `X` is owned by a different identity bypasses G5 — proceeds to `switch_account()` and exits 0. `force::1` is registered on `.account.use` as a `bool` param defaulting to `0`.
- **AC-19**: `clp .account.delete name::X force::1` when `X` is owned by a different identity bypasses G6 — proceeds with deletion and exits 0. `force::1` is registered on `.account.delete` as a `bool` param defaulting to `0`.
- **AC-20**: `clp .account.relogin name::X force::1` when `X` is owned by a different identity bypasses G7 — proceeds with the 6-step relogin procedure and exits 0. `force::1` is registered on `.account.relogin` as a `bool` param defaulting to `0`.
- **AC-21**: `force::1` with `dry::1` on any G5–G8 command bypasses the ownership gate (no exit 1) but still previews without writing — `[dry-run]` message is printed and exits 0. Ownership check is bypassed; write suppression is not.
- **AC-22**: `apply_refresh()` emits `... · refresh  <name>  should_retry=false (reason: not owned)` when `trace::1` is set and `aq.is_owned == false`. The reason string is `"not owned"` — derived from the ownership gate decision, not from `aq.result`. Consistent with AC-07 (`apply_touch` trace pattern).
- **AC-23**: For an owned account where `is_occupied_elsewhere == true`, `is_current == false`, and the account's newest attempt is within `G1B_STALENESS_BOUND_SECS`, `fetch_quota_for_list()` does NOT read the credential file and does NOT call `fetch_oauth_usage`. It calls `approximate_quota()` to return cached or polynomial-approximated data (same path as solo gate, Feature 061). When `trace::1`, emits `... · fetch  <name>  skipped (reason: occupied elsewhere) (age: Ns)` before calling `approximate_quota()`. The `is_current` account is never skipped by G1b. Gate condition: `is_owned && is_occupied_elsewhere && !is_current && newest_attempt_age_secs(...) <= G1B_STALENESS_BOUND_SECS` (i.e., after G1 passes, check occupancy and the bound before token read). Fix(BUG-305); bound added task 592 (see AC-26).
- **AC-26** (task 592): `G1B_STALENESS_BOUND_SECS = 600` (a plain `fetch.rs` constant, not a `.usage` CLI parameter — roughly 3× the watchdog's own ~150-210s tick cadence, documented inline at the constant's definition site). The age an account is measured against is `newest_attempt_age_secs()` = `now - max(fetched_at, last_error_at, last_attempt_at)`, never `fetched_at` alone. Once an owned, occupied-elsewhere, non-current account's newest attempt exceeds the bound, G1b no longer skips it: `fetch_quota_for_list()` takes the ordinary read-only fetch path once, using the account's stored, unexpired access token — exactly one usage GET, carrying that account's own token, written to this host's `cache/{host}_{user}/{name}.json` (Feature 033, TSK-502) on success. A locally-expired token still hits the BUG-233 pre-flight skip (no GET, no refresh); a 401/403 or 429 response is not retried by this gate and leaves the account's newest-attempt stamp refreshed, so the very next invocation falls back inside the bound and skips again. Refresh (G2) and touch (G4) are unaffected by the bound — both stay closed for any occupied-elsewhere account regardless of age. `select_stalest()` (`stalest.rs`) ranks accounts using the identical `newest_attempt_age_secs()` helper via `passes_fetch_gates()`, so an occupied account past the bound is also eligible to win a `stalest::K` slot — complementing, not replacing, the BUG-583 fix that excludes it while still inside the bound. `solo::1` preempts G1b (and its bound) unconditionally.
- **AC-24**: `apply_refresh()` emits `... · refresh  <name>  should_retry=false (reason: occupied elsewhere)` when `trace::1` is set, `aq.is_owned == true`, and `aq.is_occupied_elsewhere == true` — regardless of `aq.cached` (Fix BUG-333, see AC-25). The `reason_label(aq, now_secs)` function is extracted from `apply_refresh()` and returns `"occupied elsewhere"` for this combination — the second branch, checked immediately after `"not owned"` and before `"cached-expired"`/`"cached"` and the `else` result-derived branch. The function is directly testable. Fix(BUG-306); reordered ahead of `cached` by Fix(BUG-333).
- **AC-25**: `reason_label(aq, now_secs)` test coverage must include every combination of its branch conditions that can co-occur in production, not just each condition in isolation — per BUG-333, `aq.cached == true` AND `aq.is_occupied_elsewhere == true` is the near-universal state for any occupied-elsewhere account with a prior cache entry (G1b routes such accounts through `approximate_quota()`, which sets both flags independently), yet no test constructed this combination before BUG-333. A test asserting `reason_label`'s output for `cached: true, is_occupied_elsewhere: true` (and any other producible flag combination for this function) must exist and must not be satisfied merely by tests covering each flag individually. `mre_bug333_occupied_elsewhere_not_masked_by_cached` (`tests/usage/refresh_tests_b.rs`, added 2026-07-08) now satisfies this for the `cached ∧ is_occupied_elsewhere` combination. See invariant/012 and pitfall/007 for the general requirement and full recurrence history.

### Bugs

| File | Relationship |
|------|--------------|
| BUG-295 🟢 Fixed | `apply_refresh` emitted `reason: ok` instead of `reason: not owned` for non-owned accounts. Fixed: `!aq.is_owned` guard added to reason derivation at `refresh.rs` |
| BUG-304 🟢 Fixed (TSK-316) | G1 non-owned cache read path bypassed Feature 040 polynomial approximation — stale data in multi-machine setups. Fixed: centralized `read_cached_quota()` function replaces all 3 inline cache-read paths |
| BUG-305 🟢 Fixed (TSK-317) | `fetch_quota_for_list` performed full HTTP fetch for owned+occupied-elsewhere accounts. Fixed: G1b gate added after solo gate — `!is_current && occupied_elsewhere.contains(&acct.name)` → `approximate_quota()` |
| BUG-306 🟢 Fixed (TSK-317) | `apply_refresh` trace emitted `reason: ok` for owned+non-cached+occupied-elsewhere accounts. Fixed: `reason_label()` extracted with `is_occupied_elsewhere` branch |
| BUG-320 🟢 Fixed | Footer "Next" recommendation previously hardcoded `gate_ownership=false` while auto-switch passed `gate_ownership=!params.force` (`api.rs:306`) — during `.usage rotate::1 force::0`, footer could recommend a non-owned account while auto-switch selected an owned account. Fixed: `render_text()` gained a `gate_ownership` parameter (`render.rs:59`); the `.usage` footer call site now passes `params.rotate && !params.force` (`api.rs:284`), matching auto-switch whenever `rotate::1` is set. |

### Features

| File | Relationship |
|------|--------------|
| [003_account_list.md](003_account_list.md) | `.accounts` — `owner` and `is_owned` fields in design table and `format::json`; AC-20 |
| [002_account_save.md](002_account_save.md) | `.account.save` — ownership-neutral; `account_save_routine()` passes `owner: None`; does NOT modify `owner` field |
| [032_account_assign.md](032_account_assign.md) | `.accounts assignee::USER@MACHINE` — marker-only write; does NOT call `write_owner()` |
| [004_account_use.md](004_account_use.md) | G5: `.account.use` ownership guard |
| [005_account_delete.md](005_account_delete.md) | G6: `.account.delete` ownership guard |
| [009_token_usage.md](009_token_usage.md) | `.usage` — non-owned accounts use G1 cache path; `is_owned` JSON field |
| [017_token_refresh.md](017_token_refresh.md) | G2/G3: non-owned accounts skip `should_refresh()` and `apply_refresh()` |
| [019_account_relogin.md](019_account_relogin.md) | G7: `.account.relogin` ownership guard |
| [024_session_touch.md](024_session_touch.md) | G4: `apply_touch()` skips non-owned accounts |
| [025_per_machine_active_marker.md](025_per_machine_active_marker.md) | `resolve_hostname()` — shared fallback chain for `current_identity()` |
| [029_account_host_metadata.md](029_account_host_metadata.md) | `{name}.json` structure — `owner` field extends the same file; `host::` is display label, not ownership |
| [033_quota_cache.md](033_quota_cache.md) | G1 non-owned path uses quota cache as primary source; same display as cache-fallback |
| [040_quota_measurement_history.md](040_quota_measurement_history.md) | Non-owned accounts skip history append (G1 gate) |
| [061_solo_token_conservation.md](061_solo_token_conservation.md) | Solo gate extends G1/G2/G4 with `is_current` check; non-current+owned accounts use `approximate_quota()` instead of live fetch |
| [063_explicit_ownership_claim.md](063_explicit_ownership_claim.md) | `owner::` param — set path (`owner::USER@MACHINE`); G8 gate; `force::` bypass; `owner::0` release sentinel and batch comma-list via Feature 064 |
| [070_account_claim_and_reservation_control.md](070_account_claim_and_reservation_control.md) | `claim_lock`/`reserve` — new orthogonal, non-ownership fields; contrast with `owner`/`is_owned` |

### Parameters

| File | Relationship |
|------|--------------|
| [cli/param/058_force.md](../cli/param/058_force.md) | `force::` — bypass G5–G8 ownership enforcement on mutation commands |
| [cli/param/060_solo.md](../cli/param/060_solo.md) | `solo::` — extends G1/G2/G4 with `is_current` check; non-current+owned accounts use `approximate_quota()` instead of live fetch |

### Commands

| File | Relationship |
|------|--------------|
| [cli/command/001_account.md](../cli/command/001_account.md) | `.account.save` — Command 4; `.account.use` (G5 + force::); `.account.delete` (G6 + force::); `.account.relogin` (G7 + force::) |

### Sources

| File | Relationship |
|------|--------------|
| `src/usage/fetch.rs` | G1: `fetch_quota_for_list()` — ownership check; skip token read + HTTP; cache-as-primary path; `aq.is_owned` assignment |
| `src/usage/refresh_predicate.rs` | G2: `should_refresh()` — early `false` when `!aq.is_owned` |
| `src/usage/refresh.rs` | G3: `apply_refresh()` loop — non-owned skip (via G2 predicate) |
| `src/usage/touch.rs` | G4: `apply_touch()` — non-owned skip with trace |
| `src/commands/account_ops.rs` | G5/G6: `account_use_routine()` / `account_delete_routine()` — ownership guard before mutation; `account_save_routine()` — ownership-neutral (passes `owner: None`) |
| `src/commands/accounts.rs` | G8: `accounts_routine()` `owner::0` path — ownership guard before `write_owner(name, store, "")`; `owner::USER@MACHINE` path — ownership guard before `write_owner(name, store, identity)`; `assignee::` path — marker-only write; does NOT call `write_owner()` |
| `claude_profile_core/src/account/` | `save()` with `owner: Option<&str>` — writes when `Some`, preserves when `None`; `current_identity()`; `read_owner()`; `is_owned()`; `write_owner()` — used by `account_unclaim_routine()` for direct owner writes |
| `src/commands/account_relogin.rs` | G7: `account_relogin_routine()` — ownership guard before 6-step procedure |
| `src/usage/types.rs` | `AccountQuota.is_owned: bool` field |

### Algorithm Docs

| File | Relationship |
|------|-------------|
| [algorithm/004_eligibility_gates.md](../algorithm/004_eligibility_gates.md) | Gate 8 Context — `gate_ownership` values per call site (footer=false, auto-switch=!force); Gate 3 vs Gate 8 `force::1` scope distinction |

### Schema / State Machine / Pitfall Docs

| File | Relationship |
|------|-------------|
| [schema/002_account_json.md](../schema/002_account_json.md) | `owner` field in `{name}.json` |
| [state_machine/004_ownership_lifecycle.md](../state_machine/004_ownership_lifecycle.md) | Ownership states: unclaimed → owned_here → owned_elsewhere |
| [pitfall/005_ownership_gate_pitfalls.md](../pitfall/005_ownership_gate_pitfalls.md) | BUG-302/303/305/306/320 — missing `is_occupied_elsewhere` guards; footer `gate_ownership` inconsistency |
