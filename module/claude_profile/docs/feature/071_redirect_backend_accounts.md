# Feature: Redirect Backend Accounts

### Scope

- **Purpose**: Let `.account.save` create accounts that point Claude Code at a foreign, Anthropic-API-compatible endpoint (e.g. Moonshot Kimi K3) via a static API key, instead of capturing an Anthropic OAuth session — while leaving every existing Anthropic-backend account and workflow completely unaffected.
- **Responsibility**: Documents the `backend`/`base_url`/`redirect_model` fields in `{name}.json`; the `accessToken`-only `{name}.credentials.json` shape for redirect accounts; the new `static` state_machine state; the `backend::`/`base_url::`/`api_key::`/`redirect_model::` CLI params and the `AccountBackend` type; `apply_model_override()`'s redirect bypass; `.account.use`'s new responsibility to write/clear `settings.json`'s `env.*` keys and to skip quota-fetch/touch entirely for redirect targets; the Anthropic-only operation guard on `.account.limits`/`.account.inspect`; the `backend` column surfaced by `.accounts` and the `Token: static` classification that signals backend on `.credentials.status`; and the per-row quota-fetch skip for redirect accounts in `.usage`/`.accounts`'s shared fetch pipeline.
- **In Scope**: `backend: AccountBackend` (enum, default `anthropic`, fixed per save call), `base_url: Option<String>`, `redirect_model: Option<String>` fields in `{name}.json`; `accessToken`-only `{name}.credentials.json` for redirect accounts (no `refreshToken`/`expiresAt` keys — genuinely absent, not null); `backend::`, `base_url::`, `api_key::`, `redirect_model::` params, currently scoped to `.account.save`; `AccountBackend` enum type; new `static` state_machine state (terminal-stable, checked before any expiry threshold math); `TokenStatus::Static` classification; `apply_model_override()` redirect no-op bypass; `.account.use` writing `env.ANTHROPIC_BASE_URL`/`env.ANTHROPIC_AUTH_TOKEN`/`env.ANTHROPIC_MODEL` into `settings.json` on switch-to-redirect and removing exactly those three keys on switch-to-anthropic; top-level `model` pin removal on switch-to-redirect and the anthropic-only gate on `save()`'s model snapshot (redirect saves never write `model` into `{name}.json` and strip a stray pre-gate one); `pre_switch_touch_ctx()`'s unconditional skip of quota-fetch/touch for redirect targets; `.account.limits`/`.account.inspect`'s Anthropic-only guard; `backend` column addition to `.accounts` and `Token: static` signaling on `.credentials.status`; a redirect-bypass gate in `fetch_quota_for_list()` (shared by `.usage`/`.accounts`) producing a per-row `Err`-result placeholder with no HTTP call.
- **Out of Scope**: Any provisioning flow for foreign API keys — a raw `api_key::` string is the only supported input, no OAuth-like exchange for redirect backends. Wire-format translation or proxying between Anthropic's API shape and a foreign provider's own — `base_url` must already be Anthropic-API-compatible; this is a redirect, not an adapter. Usage/quota telemetry for redirect accounts — no Anthropic quota endpoint exists for a foreign backend, so `.usage`/`.account.limits` cannot report real utilization (see Anthropic-only guard, which rejects rather than approximates). Changing `backend` on an existing account in place — `backend` is fixed per save call; switching requires re-running `.account.save` with the same `name::`, which rewrites the account from scratch rather than partially updating it.

### Design

**Why not model this as a differently-configured Anthropic account:** existing accounts assume Anthropic OAuth end-to-end — a `refreshToken`, an `expiresAt`, a live quota/usage API. A foreign endpoint has none of these: no refresh flow, no expiry on `clp`'s clock, no Anthropic quota data to report. Rather than force these absent concepts into optional/nullable fields on the existing shape, redirect accounts are modeled as a distinct `backend` discriminator with their own minimal field set — `base_url`/`redirect_model` are meaningless for `backend: anthropic`, and `refreshToken`/`expiresAt` are meaningless for `backend: redirect`.

**How Claude Code actually picks up the foreign endpoint:** `clp` never sets process environment variables directly — those would not persist to a later, independently-launched `claude` process. Instead, `.account.use` writes an `env` object into `~/.claude/settings.json` (`env.ANTHROPIC_BASE_URL`, `env.ANTHROPIC_AUTH_TOKEN`, `env.ANTHROPIC_MODEL`), which the Claude binary reads natively at its own startup — the same mechanism a user would otherwise configure by hand.

**No settings.json formatter changes needed:** `claude_core::settings_io` already provides `set_env_var()`/`remove_env_var()` (built for the pre-existing `DISABLE_AUTOUPDATER`/`DISABLE_UPDATES` auto-updater toggles), which read-modify-write a single key inside the nested `env` sub-object while preserving every other `env` sub-key and every other top-level `settings.json` field — `json_serialize_flat_object`'s `infer_type()` already classifies any value starting with `{`/`[` as `StoredAs::Raw` and emits it verbatim, so a pre-serialized nested object round-trips through the "flat" formatter unchanged (see [schema/006](../schema/006_settings_json.md)). `switch_account()` reuses these existing, already-tested primitives directly — three `set_env_var()`/`remove_env_var()` calls per switch direction — with zero new code in `claude_core`. The one genuinely new behavior is dropping the outer `env` key entirely when the switch-to-anthropic direction removes its last remaining sub-key (AC-07) — `remove_env_var()` alone leaves `"env": {}` behind, so `switch_account()` (in `claude_profile_core`) additionally checks post-removal emptiness via the already-public `get_setting()`/`remove_setting()` and prunes `env` itself when empty; this composition lives entirely in `claude_profile_core`, not in the shared formatter.

**Field/responsibility map:**

| Property | Type | Storage | Purpose | Set via | Governs |
|---|---|---|---|---|---|
| `backend` | `AccountBackend` (enum) | `{name}.json` | Discriminates `anthropic` (OAuth) vs `redirect` (foreign endpoint) accounts | `.account.save backend::` | Write-path branch in `.account.save`; bypass in `apply_model_override()`; guard in `.account.limits`/`.account.inspect`; `static` state entry in `refresh_account_token()`/`.credentials.status` |
| `base_url` | `Option<String>` | `{name}.json` | Foreign endpoint's API base URL | `.account.save base_url::` | `.account.use` → `settings.json`'s `env.ANTHROPIC_BASE_URL` |
| `redirect_model` | `Option<String>` | `{name}.json` | Foreign endpoint's own model identifier | `.account.save redirect_model::` | `.account.use` → `settings.json`'s `env.ANTHROPIC_MODEL` |
| `accessToken` (redirect) | `string` | `{name}.credentials.json` | Static API key, stored verbatim | `.account.save api_key::` | `.account.use` → `settings.json`'s `env.ANTHROPIC_AUTH_TOKEN` |
| `refreshToken`/`expiresAt` (redirect) | *(absent)* | `{name}.credentials.json` | N/A — no OAuth session for a foreign backend | n/a | `static` state entry: absence of `expiresAt` is the trigger |

**`static` state — checked first, no transitions:** `refresh_account_token()`, `.credentials.status`, and `.account.use`'s expiry probe all check `backend == redirect` (equivalently, `expiresAt` absence) before any threshold math — a redirect account is always classified `static`, never `valid`/`expiring_soon`/`expired`. `static` is terminal-stable: no transition moves an account into or out of it except re-running `.account.save`, which rewrites the account rather than transitioning its state.

**`apply_model_override()` redirect bypass:** checks `backend` first; when `backend == redirect`, returns as a no-op, writing neither `model` nor `effortLevel`. The Sonnet-vs-Opus quota tradeoff this function otherwise resolves has no meaning for a foreign backend, whose own model is fixed by `redirect_model` and written directly to `env.ANTHROPIC_MODEL` on switch.

**Anthropic-only operation guard:** `.account.limits` and `.account.inspect` reject (non-zero exit, explanatory stderr) when invoked against a `backend: redirect` account — both query live Anthropic-only endpoints (rate-limit headers, org/identity data) that do not exist for a foreign provider. No approximation or partial output is attempted; the guard is a hard rejection.

**`.account.save`'s redirect write path:** when `backend::redirect`, `.account.save` does NOT copy `~/.claude/.credentials.json` — there is no active OAuth session to capture for a foreign backend. Instead it writes `{name}.credentials.json` containing only `accessToken` (from `api_key::`), and stores `base_url`/`redirect_model` alongside `backend` in `{name}.json`.

**Redirect accounts drop the email-shape name requirement:** `validate_name()`'s `@`-requirement exists to unambiguously match the account name to the Claude account owner's Anthropic OAuth identity — a `backend: redirect` account has no such identity (it is an arbitrary local label for a foreign API key), so `.account.save backend::redirect` validates the name via `validate_redirect_name()` instead, which enforces only the underlying filesystem-safety constraint (non-empty, no `/`, `\`, `*`). This is what makes a bare label like `kimi` (used throughout this doc's examples) a valid `backend: redirect` account name; `backend: anthropic` accounts are unaffected and still require full email format (see [type/001](../cli/type/001_account_name.md)).

**`.account.use`'s redirect write/clear responsibility:** switching TO a `backend: redirect` account writes all three `env.*` sub-keys into `settings.json` from that account's `base_url`/`accessToken`/`redirect_model`, and removes the top-level `model` key if present — a redirect seat's only model routing is `env.ANTHROPIC_MODEL`; a leftover explicit pin (e.g. a `/model` pick from a prior anthropic session) would take over whenever the env block is absent and shows as a pinned pick in the `/model` UI. Switching TO a `backend: anthropic` account removes exactly those three sub-keys (removing `env` entirely if it becomes empty as a result), while preserving any other unrelated `env` sub-key and every other unrelated `settings.json` top-level field.

**Model snapshot gate on save:** `save()`'s model-preference capture (Feature 002/BUG-222 — snapshot the live `settings.json` `model` into `{name}.json`) is anthropic-only. For `backend: redirect` the live pin belongs to whichever account was previously active on the machine, so a redirect save never writes `model` into `{name}.json` and removes (not merely skips) any stray `model` field left by a save that predates this gate — a re-save self-heals the account file. Correspondingly, `switch_account()`'s model restore never reads `model` from redirect meta.

**`.account.use`'s quota-fetch/touch skip for redirect targets:** `pre_switch_touch_ctx()` checks the target account's `backend` before attempting any quota-fetch or touch subprocess step (Feature 027); when `backend == redirect`, the entire step is skipped unconditionally — no HTTP call is attempted and no failure is recorded, since no Anthropic quota endpoint exists to touch. This differs from the existing quota-fetch-fails-then-skips path: here there is no attempt at all, not a failed one.

**`fetch_quota_for_list()`'s redirect bypass (`.usage`/`.accounts`):** the shared multi-account quota-fetch pipeline (Feature 037) checks each account's `backend` before its existing non-owned gate; a `backend: redirect` account produces an `AccountQuota` row with `result: Err(REDIRECT_NO_QUOTA_REASON)` (canonical const, `"redirect backend — no Anthropic quota"`) and no HTTP call. The row's `is_current` uses the same live-token comparison as the main path (local file reads only), so the active redirect seat carries its `✓` flag. Downstream consumers recognize the placeholder via `AccountQuota::is_redirect_backend()` and render a dedicated neutral tier instead of the error tier: `⚪` status (text; `static` in TSV/`no_color::1`), `static` in the `Expires` column (a static API key has no OAuth expiry), and `apply_touch()` skips the row with its own trace reason (`skipped (reason: redirect backend)`, checked before the generic error guard). `should_refresh()` never matches the placeholder — a refresh attempt would overwrite it and break every `is_redirect_backend()`-keyed gate. Quota columns keep `—`; the last visible quota cell carries the compact `(redirect)` note in the text table (BUG-538 — the full 40-char descriptor is a permanent state label, not a transient error, and with `auto_wrap` disabled it widened that column for every row), while the TSV surface keeps the full canonical reason string (machine consumers key on it; tabs carry no width coupling). The `~Renews` cell renders `—` on both surfaces (BUG-538 — a redirect account has no Anthropic billing org by design; the `?` unknown-marker asserted missing data where "no renewal" is the known fact).

### Acceptance Criteria

- **AC-01**: `clp .account.save name::kimi backend::redirect base_url::https://api.moonshot.ai/anthropic api_key::sk-test redirect_model::kimi-k3` exits 0; writes `kimi.json` with `backend: "redirect"`, `base_url`, `redirect_model`; writes `kimi.credentials.json` containing only `accessToken: "sk-test"` — no `refreshToken`/`expiresAt` keys present at all.
- **AC-02**: The same command missing any one of `base_url::`/`api_key::`/`redirect_model::` exits 1, stderr names the specific missing parameter(s); no files written.
- **AC-03**: `clp .account.save name::alice@acme.com base_url::https://x` (no `backend::redirect`) exits 1 — `base_url::` is redirect-only and rejected outside that context.
- **AC-04**: `clp .account.save name::alice@acme.com` (no `backend::` at all) preserves existing behavior exactly — copies `~/.claude/.credentials.json`; writes `alice@acme.com.json` with `backend: "anthropic"`.
- **AC-05**: A pre-existing account file saved before Feature 071 (no `backend` key at all) is read back and treated as `backend: anthropic` — `.accounts`/`.credentials.status`/etc. neither error nor misclassify it.
- **AC-06**: `clp .account.use name::kimi` writes `env.ANTHROPIC_BASE_URL`, `env.ANTHROPIC_AUTH_TOKEN`, `env.ANTHROPIC_MODEL` into `settings.json` matching `kimi.json`/`kimi.credentials.json`'s stored values; a pre-existing top-level `model` key is removed (stale explicit pin — see AC-18); `effortLevel` and every other unrelated top-level field are left untouched.
- **AC-07**: `clp .account.use name::alice@acme.com` (switching to an anthropic account) after a prior redirect switch removes exactly `env.ANTHROPIC_BASE_URL`/`env.ANTHROPIC_AUTH_TOKEN`/`env.ANTHROPIC_MODEL` from `settings.json`; `env` itself is removed if it becomes empty as a result; any other unrelated `env.*` sub-key present before the switch is preserved unchanged.
- **AC-08**: Superseded by AC-14 — this criterion originally targeted the now-removed `.token.status` command; `.credentials.status`'s `Token: static` classification (AC-14) is the single surviving criterion for this behavior.
- **AC-09**: `refresh_account_token()` invoked against a `backend: redirect` account is a no-op — no refresh subprocess spawned, no credential write-back.
- **AC-10**: `apply_model_override()` invoked while the active account is `backend: redirect` writes neither `model` nor `effortLevel` to `settings.json` — confirmed byte-for-byte unchanged aside from the unrelated `env.*` keys AC-06 already covers.
- **AC-11**: `clp .account.limits name::kimi` exits non-zero with a message naming the operation as Anthropic-only; no HTTP request is made.
- **AC-12**: `clp .account.inspect name::kimi` exits non-zero with the same Anthropic-only guard message; no HTTP request is made.
- **AC-13**: `clp .accounts cols::+backend` shows a `backend` column with `anthropic`/`redirect` per account; `format::json` always includes the `backend` field regardless of `cols::` (existing json-always-includes-all-fields rule).
- **AC-14**: `clp .credentials.status name::kimi` reports `Token: static` (never `valid`/`expiring_soon`/`expired`) for the active redirect account — no separate `backend` field is needed on this single-account command, since the `Token:` line's classification already signals it; `refreshToken`/`expiresAt`-derived fields report absent/N/A rather than erroring.
- **AC-15**: Re-running `clp .account.save name::kimi backend::anthropic` (same name, different backend) rewrites `kimi.json`/`kimi.credentials.json` from scratch per the anthropic path (captures current `~/.claude/.credentials.json`) — a single save call cannot mix fields from both backends, but the account name itself is not permanently locked to one backend.
  When another saved slot already holds the live session, the save exits 2 before the reset, and `kimi.json` and its key stay as they were ([002](002_account_save.md) AC-21, BUG-582).
- **AC-16**: `clp .account.use name::kimi` (target `backend: redirect`, default `touch::1`) skips quota-fetch and the touch subprocess entirely — exits 0 with zero HTTP calls attempted; behaviorally distinct from `touch::0` (a param-driven skip) since this skip is backend-driven and unconditional.
- **AC-17**: `clp .usage` / `clp .accounts refresh::1` with a `backend: redirect` account present in the account list renders that account's row with no HTTP call made for that row,
  using the neutral redirect tier: `⚪` status (`static` in TSV and under `no_color::1` — never `🔴`/`err`), `static` in the `Expires` column (never `EXPIRED`),
  `—` in the `~Renews` column (never `?` — no Anthropic billing org exists by design; BUG-538),
  `—` in the `Sub` column when enabled via `cols::+sub` (never `?` — no Anthropic subscription exists by design; BUG-540),
  `—` quota columns with the compact `(redirect)` note in the last visible quota cell of the text table (never the full 40-char descriptor,
  which widened that column for every row under `auto_wrap(false)`; BUG-538) while TSV keeps the full canonical reason string (`redirect backend — no Anthropic quota`),
  and the `✓` current flag when the live credentials token equals the account's stored key (same comparison as anthropic rows).
  The `get::` field extractors return the same values as the corresponding table cells — `get::sub` and `get::renews` emit `—` for a redirect row, never `?` (BUG-540).
  Under `trace::1` the fetch stage names the row with `fetch  <name>  skipped (reason: redirect backend)`, like every other fetch skip (BUG-587);
  touch skips the row with trace `skipped (reason: redirect backend)` (not `error account`); the refresh predicate never fires for the placeholder.
  Other `backend: anthropic` rows in the same listing are unaffected.
- **AC-18**: `clp .account.save name::kimi backend::redirect ...` while `settings.json` contains a top-level `model` writes NO `model` field into `kimi.json`; re-saving a redirect account whose `{name}.json` carries a stray pre-gate `model` field removes it; anthropic saves still snapshot the live `model` per Feature 002/AC-18.
- **AC-19**: `clp .account.save name::kimi` carrying **no mutation** (no `backend::`, no `preset::`, and none of `host::`/`role::`/`base_url::`/`api_key::`/`redirect_model::`/`inference_provider::` — i.e. `name::`/`dry::`/`trace::` only; `role::`/`tags::` are unregistered on `.account.save`, task 534/Feature 075, so they can never actually be passed here) when `kimi.json` holds `backend: redirect` exits 0 WITHOUT touching either store file — stdout reports the skip (`'kimi' is a redirect account (static credentials) — nothing to snapshot; save skipped`), `trace::1` adds `skipped (reason: redirect backend — static credentials, nothing to snapshot)`. Rationale: a redirect account's credential is a static key already in the store; the live-OAuth-session snapshot a bare save performs does not apply, and defaulting the absent `backend::` to anthropic would ride AC-15's delete-and-rewrite, destroying `base_url`/`redirect_model`/`inference_provider`/`claim_lock` (BUG-549 — triggered automatically by the watchdog's per-tick bare save whenever a redirect account is active). Explicit `backend::redirect ...` re-saves and explicit `backend::anthropic` re-backends (AC-15) are deliberate acts and remain unaffected. Same backend-driven unconditional-skip family as AC-16. The mutation-carrying case is AC-20 — the skip is scoped to inert calls precisely because it exits 0, and an exit-0 skip must never be reachable by a call the operator intended to change something.
- **AC-20**: the same call **carrying a mutation** exits 1 — never the AC-19 skip (BUG-554). `base_url::`/`api_key::`/`redirect_model::` fall through to the existing redirect-only rejection (`api_key:: redirect-only — requires backend::redirect`); `role::`/`tags::` are unregistered on `.account.save` (task 534/Feature 075) and hit the generic framework "unknown parameter" rejection instead. `host::`/`inference_provider::` are legal on an anthropic-backend save and therefore have no rejection of their own, so the gate refuses them itself, naming the offending parameter and requiring an explicit `backend::` (`'kimi' is a redirect account — host:: needs an explicit backend:: to apply; pass backend::redirect to modify the redirect record (api_key:: required) or backend::anthropic to convert it to an OAuth account`). Rationale: intent is genuinely ambiguous here and must not be guessed — defaulting the absent `backend::` to the *stored* `redirect` is not a safe alternative either, because `save()`'s redirect branch writes `accessToken` from the (absent) `api_key::` bytes and would clobber the stored static key with an empty string. A rejected save leaves both store files byte-identical.
- **AC-21**: `clp .account.relogin name::kimi` when `kimi.json` holds `backend: redirect` exits 1 without switching the live session, without spawning `claude`, and without writing either store file — stdout/stderr name the account and the redirect backend and point at the key-rotation form (`.account.save name::kimi backend::redirect api_key::<new-key>`); `trace::1` adds `refused (reason: redirect backend — static credentials, no OAuth session)`. `dry::1` reports the same refusal rather than `[dry-run] would re-authenticate`. Rationale: relogin's terminal step saves unconditionally as `backend: anthropic`, which stamps that discriminator over a redirect record and replaces its static key with the live OAuth session (BUG-556). This is not AC-15's delete-and-rewrite — that deletion is a command-layer step relogin never executes, and the save itself read-merges, so `base_url`/`redirect_model`/`inference_provider`/`claim_lock` survive as stale fields on an anthropic-labelled record. The resulting self-inconsistency is the harder failure to spot, since nothing is visibly missing. The refusal must precede `switch_account()` so the operator is never made to complete a browser login for a command that cannot serve the target. `force::1` governs the G7 ownership gate only and does not bypass this refusal.

### Bugs

| ID | Summary | Status |
|----|---------|--------|
| BUG-537 | R1 redirect branch hardcoded `is_current: false` — a switched-to redirect account never rendered `✓` despite the AC-02 live-token match; fixed via the shared `is_token_current()` helper (also eliminates the synthetic-row guaranteed-401 side call). MRE: `mre_bug537_redirect_account_is_current_when_token_matches_live` | ✅ Fixed |
| BUG-538 | `claim_lock` had zero render consumers and the redirect row rode the generic `Err` arm — 40-char note widening the table, false `EXPIRED`, bare `?` renews; fixed via 🔒/`(locked)` name suffix, compact `(redirect)` note, neutral ⚪/`static` tier, `—` renews. MRE: `t22_usage_text_redirect_row_compact_note_no_question_mark` | ✅ Fixed |
| BUG-549 | Bare `.account.save` (no `backend::`/`preset::`) on a stored-redirect target defaulted the absent `backend::` to anthropic and rode AC-15's delete-and-rewrite — watchdog's per-tick save destroyed the redirect record (fields + lock) and captured a foreign live session over it; fixed via the AC-19 skip. MRE: `mre_bug549_bare_save_preserves_redirect_account` | ✅ Fixed |
| BUG-540 | Redirect rows leaked `?` through the `Sub` cell (`cols::+sub`, text + TSV) and the `get::sub`/`get::renews` extractors — the known-absence predicate was duplicated per call site; fixed via aq-aware `sub_cell_for`/`renews_cell_for` in `format.rs`. MRE: `t23_usage_sub_and_get_fields_redirect_known_absence` | ✅ Fixed |
| BUG-554 | AC-19's gate tested `backend::`/`preset::` alone and sat upstream of every other parameter's validation, so any mutation-bearing save on a stored-redirect target (`api_key::` rotation, `tags::` write, …) exited 0 with `save skipped` having written nothing — a deliberate operator mutation discarded under a success exit code; fixed by narrowing the gate to inert calls only, per AC-20. MRE: `mre_bug554_mutating_save_on_redirect_target_is_not_swallowed` | ✅ Fixed |
| BUG-556 | `.account.relogin` persisted with a hardcoded `AccountBackend::Anthropic`, flipping a redirect target's `backend` to `anthropic` and replacing its static key with a foreign live OAuth session — after the operator had already switched sessions and completed a browser login. Not AC-15's delete-and-rewrite (a command-layer path relogin never executes): the save read-merges, so `base_url`/`redirect_model` survive as stale fields, leaving a self-inconsistent record rather than a destroyed one. Fixed by refusing redirect targets ahead of `switch_account()`, per AC-21. MRE: `mre_bug556_relogin_refuses_redirect_account_before_switch` | ✅ Fixed |
| BUG-587 | Under `trace::1` the R1 bypass `continue`d before any trace line, so a redirect account showed in refresh and touch but never in fetch; it now traces its skip first, per AC-17 (MRE: T28) | ✅ Fixed |
| BUG-582 | AC-15's re-save could file the live session under a second slot; `save()` refuses that now, and the reset runs the same check first, so a refused re-save keeps `kimi.json` | ✅ Fixed |

### Features

| File | Relationship |
|------|--------------|
| [002_account_save.md](002_account_save.md) | `.account.save` gains the `backend::redirect` write path — bypasses OAuth credential capture |
| [004_account_use.md](004_account_use.md) | `.account.use` gains the `env.*` write/clear responsibility in `settings.json` |
| [006_token_status.md](006_token_status.md) | Token classification gains the new `static` value alongside Valid/ExpiringSoon/Expired |
| [011_account_status_by_name.md](011_account_status_by_name.md) | `.credentials.status` (by name) surfaces the `static` classification for redirect accounts |
| [012_live_credentials_status.md](012_live_credentials_status.md) | `.credentials.status` gains the `backend` field and graceful absent-field handling |
| [013_account_limits.md](013_account_limits.md) | `.account.limits` gains the Anthropic-only guard, rejecting redirect accounts |
| [017_token_refresh.md](017_token_refresh.md) | `refresh_account_token()` gains the redirect no-op bypass, checked before threshold math |
| [024_session_touch.md](024_session_touch.md) | Touch subprocess is entirely skipped for redirect targets — no idle-window activation to attempt |
| [027_account_use_post_switch_touch.md](027_account_use_post_switch_touch.md) | `pre_switch_touch_ctx()` gains the redirect backend check — skips quota-fetch/subprocess unconditionally |
| [031_account_inspect.md](031_account_inspect.md) | `.account.inspect` gains the same Anthropic-only guard as `.account.limits` |
| [034_explicit_session_model_override.md](034_explicit_session_model_override.md) | `apply_model_override()` gains the redirect no-op bypass |

### Parameters

| File | Relationship |
|------|--------------|
| [cli/param/069_backend.md](../cli/param/069_backend.md) | `backend::` — discriminates `anthropic`/`redirect` at save time |
| [cli/param/070_base_url.md](../cli/param/070_base_url.md) | `base_url::` — redirect target's API base URL |
| [cli/param/071_api_key.md](../cli/param/071_api_key.md) | `api_key::` — redirect target's static API key |
| [cli/param/072_redirect_model.md](../cli/param/072_redirect_model.md) | `redirect_model::` — redirect target's own model identifier |
| [cli/param/001_name.md](../cli/param/001_name.md) | `name::` — target account identifier for `.account.save` |

### Commands

| File | Relationship |
|------|--------------|
| [cli/command/001_account.md](../cli/command/001_account.md) | `.account.save` (redirect write path), `.account.use` (env.* write/clear), `.account.limits` (Anthropic-only guard), `.account.inspect` (Anthropic-only guard) |
| [cli/command/002_credentials.md](../cli/command/002_credentials.md) | `.credentials.status` — new `backend` field; new `static` classification |
| [cli/command/006_usage.md](../cli/command/006_usage.md) | `.usage`/`.accounts`' shared quota-fetch pipeline — per-row redirect bypass, no HTTP call, `—` quota columns |

### Algorithm Docs

| File | Relationship |
|------|--------------|
| [algorithm/002_session_model_override.md](../algorithm/002_session_model_override.md) | Redirect bypass — `apply_model_override()` no-op when `backend == redirect` |

### Schema

| File | Relationship |
|------|--------------|
| [schema/002_account_json.md](../schema/002_account_json.md) | `backend`, `base_url`, `redirect_model` fields in `{name}.json` |
| [schema/001_credentials_json.md](../schema/001_credentials_json.md) | `accessToken`-only shape for redirect accounts; absent `refreshToken`/`expiresAt` |
| [schema/006_settings_json.md](../schema/006_settings_json.md) | `env.ANTHROPIC_BASE_URL`/`env.ANTHROPIC_AUTH_TOKEN`/`env.ANTHROPIC_MODEL`; nested-object formatter exception |

### State Machines

| File | Relationship |
|------|--------------|
| [state_machine/002_oauth_token_lifecycle.md](../state_machine/002_oauth_token_lifecycle.md) | `static` state — terminal-stable, no transitions to/from Anthropic states |

### Sources

| File | Relationship |
|------|--------------|
| `claude_profile_core/src/account/` | `Account` struct — new `backend: AccountBackend`, `base_url: Option<String>`, `redirect_model: Option<String>` fields; new `AccountBackend` enum; `save()` (existing 8-param fn) — new redirect-specific write path bypassing `~/.claude/.credentials.json` capture; `switch_account()` — new responsibility to write/clear `settings.json`'s `env.*` keys via `claude_core::settings_io`'s existing `set_env_var()`/`remove_env_var()`, plus new empty-`env`-pruning logic (AC-07) composed from the existing `get_setting()`/`remove_setting()`; `refresh_account_token()` — new redirect no-op bypass, checked before any refresh-threshold math (AC-09) |
| `claude_profile_core/src/token.rs` | `TokenStatus` enum — new `Static` variant |
| `claude_profile/src/commands/account_ops.rs` | `account_save_routine()` — new parsing/validation for `backend::`/`base_url::`/`api_key::`/`redirect_model::` and dispatch to the redirect write path; `account_use_routine()` — call site for `switch_account()`'s new `env.*` responsibility |
| `src/usage/api_switch.rs` | `apply_model_override()` — new `backend` check, returns as a no-op when `backend == redirect`; `pre_switch_touch_ctx()` — new `backend` check, skips quota-fetch/touch unconditionally when `backend == redirect` |
| `src/usage/fetch.rs` | `fetch_quota_for_list()` — new redirect-bypass gate, checked before the existing non-owned gate; produces an `Err`-result placeholder row with no HTTP call |
| `src/commands/limits.rs` | `account_limits_routine()` — new Anthropic-only guard rejecting `backend: redirect` accounts |
| `src/commands/account_inspect.rs` | `account_inspect_routine()` — new Anthropic-only guard rejecting `backend: redirect` accounts |
| `src/commands/credentials.rs` | `credentials_status_routine()` — new `backend` field in output; graceful absence handling for `refreshToken`/`expiresAt`-derived fields; new `Static` classification branch, checked before existing threshold math |
| `src/commands/accounts_render.rs` | New `backend` column rendering for `.accounts` table/json output |

### Tests

| File | Relationship |
|------|--------------|
| `tests/cli/account_redirect_backend_test.rs` | AC-01–AC-07, AC-11–AC-16, AC-18 (CLI surface) — redirect save (happy path + missing-param errors), anthropic-path non-regression, pre-existing-account default, env.* write/clear on switch (with unrelated-key preservation), limits/inspect guards, backend column, static classification, re-save backend change, touch/quota-fetch skip, model-pin removal on switch + model snapshot gate/self-heal on save (T19/T20) |
| `claude_profile_core/tests/account_backend_test.rs` | `ft01`–`ft12_071` — `AccountBackend` parsing/defaults (absent/unrecognized/corrupt → `anthropic`), redirect save minimal credentials + live-file untouched, switch env write/clear/empty-`env`-prune/unrelated-subkey-preserve |
| `claude_profile_core/tests/account_refresh_test.rs` | `ft26_071` — AC-09 `refresh_account_token()` redirect no-op, credentials byte-for-byte unchanged |
| `tests/usage/api_tests_a.rs` | `ft22_071` — AC-10 `apply_model_override()` redirect no-op |
| `tests/usage/fetch_tests.rs` | `ft14`/`ft14b_071` — AC-17 redirect-row placeholder with no HTTP call, bypass ordered before the non-owned gate; `ft14c_071` — AC-17 `is_current` by live-token comparison |
| `tests/usage/format_tests.rs` | `test_status_emoji_redirect_neutral_not_error`, `test_expires_cell_for_redirect_static` — AC-17 ⚪ status tier and `static` expires cell |
| `tests/usage/touch_tests_b.rs` | `test_touch_skip_reason_redirect_backend_not_error_account` — AC-17 dedicated touch-skip reason, ordered before the error guard |
| `tests/usage/refresh_predicate_tests.rs` | `sr15_071_redirect_placeholder_never_refreshes` — AC-17 placeholder never matches a refresh arm (would be overwritten otherwise) |
| `tests/cli/account_redirect_backend_test.rs` (T21) | AC-17 end-to-end: `.usage format::tsv` after switch-to-redirect shows `✓`/`static`/`static`; `no_color::1` maps ⚪ → `static` |
| `tests/cli/account_redirect_backend_test.rs` (T22) | AC-17 / BUG-538 reproducer: text table carries compact `(redirect)` + `—` renews (no 40-char note, no `?`); TSV keeps the full canonical reason and `—` renews |
| `tests/cli/account_redirect_backend_test.rs` (T23) | AC-17 / BUG-540 reproducer: `cols::+sub` cell (text + TSV) and the `get::sub`/`get::renews` extractors emit `—`, never `?` — extractor output matches the table cells |
| `tests/cli/account_redirect_backend_test.rs` (T28) | AC-17 / BUG-587 reproducer: `.usage trace::1` prints exactly one `fetch  kimi  skipped (reason: redirect backend)` line, and the anthropic row keeps its own fetch-stage line |
| `tests/cli/account_redirect_backend_test.rs` (`mre_bug549_…`) | AC-19 / BUG-549 reproducer: a bare save on a stored-redirect target skips — record intact, static key intact, loud skip notice |
| `tests/cli/account_redirect_backend_test.rs` (`mre_bug554_…`) | AC-20 / BUG-554 reproducer: `api_key::` falls through to the redirect-only rejection and `host::` to the gate's own refusal (task 534: `tags::`, the original example param, was removed along with the tag system) — both exit 1 leaving the store byte-identical, while a genuinely bare save still takes the AC-19 skip |
| `tests/cli/account_relogin_test_b.rs` (`mre_bug556_…`) | AC-21 / BUG-556 reproducer: `.account.relogin` on a redirect target exits 1 with the active marker untouched (proving the refusal precedes `switch_account`), record intact, and `dry::1` refusing rather than promising a re-authentication |
| `tests/cli/account_relogin_test_b.rs` (`bug_582_refused_rebackend_…`) | AC-15 / BUG-582: a `backend::anthropic` re-save refused because another slot holds the live session keeps the redirect record and its key |
