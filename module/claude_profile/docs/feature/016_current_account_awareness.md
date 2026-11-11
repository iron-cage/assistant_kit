# Feature: Current Account Awareness

### Scope

- **Purpose**: Expose the "current account" (the one whose credentials are live in `~/.claude/.credentials.json`) alongside the "active account" (per-machine active marker) in both `.accounts` and `.usage`, with a clear visual indicator when they diverge.
- **Responsibility**: Documents the `is_current` field for `.accounts` and the `*` active-divergence marker for `.usage`, plus the shared token-matching algorithm.
- **In Scope**: `current::` field-presence toggle and `Current:` line in `.accounts`; `*` flag for active-marker-but-not-current accounts in `.usage`; JSON field additions (`is_current` in both commands, `is_active` in `.usage`); graceful degradation when `~/.claude/.credentials.json` is unreadable.
- **Out of Scope**: `.account.limits` (single-account query, no divergence display); `.credentials.status` (live-only, no account store involved).

### Design

Two distinct concepts govern account identity:

| Concept | Source | Managed by |
|---------|--------|-----------|
| **Active account** | `{credential_store}/_active_{hostname}_{user}` file content (per `active_marker_filename()`) | `clp .account.use` |
| **Current account** | `accessToken` match in `~/.claude/.credentials.json` | `claude auth login` or any external credential change |

These diverge when an external actor (`claude auth login`, a direct credential write, or automated rotation) changes `~/.claude/.credentials.json` without going through `clp`. The divergence is a normal operational state that the user needs to see clearly.

**Current account detection algorithm (shared):**
1. Read the session's `accessToken` from `~/.claude/.credentials.json` (`claudeAiOauth`'s, or the top-level one for a redirect key; never an MCP entry's) → live token.
2. For each saved account, read the same token from `{credential_store}/{name}.credentials.json`.
3. The account whose stored token equals the live token is the current account (`is_current = true`). Normally at most one matches: `.account.save`
   refuses to file a live session another slot already holds ([002](002_account_save.md) AC-21, BUG-582). Two can still match: a store written before
   that guard, a token refresh syncing the live session into the slot the active marker names (002's Known limitation), two redirect slots saved
   with the same `api_key::` (a key passed in isn't checked), or a hand-copied file. Both views then warn, naming the matches each one counts (AC-12).
4. When `~/.claude/.credentials.json` is absent or unreadable: `is_current = false` for all accounts (graceful degradation).

**Changes to `.accounts`:**
- New `is_current: bool` per-account field derived from the detection algorithm above.
- `Current:` output line is shown by default; `current::` is REMOVED (returns a hard error directing to `cols::-current` instead).
- Text format: `Current:  yes` / `Current:  no` (same indentation as `Active:`).
- When credentials file unreadable: `Current:` line is suppressed entirely for all accounts (no misleading `no`).
- JSON: new `is_current` boolean field per account object.
- Two or more matches: `Current:  yes` and JSON `is_current` go to the first in list order; the text and table views add the shared-session warning (AC-12).

**Changes to `.usage`:**
- `AccountQuota` internal struct: rename `active` → `is_current`; add `is_active: bool` (from per-machine active marker).
- Flag column semantics (single character, priority order):
  1. `✓` — `is_current = true` (this account is currently in use by Claude)
  2. `*` — `is_active = true` AND `is_current = false` (saved-active but not the live account)
  3. ` ` — none of the above
- When current = active (normal case): only `✓` appears; no `*` on any row.
- When current ≠ active: `✓` on current row, `*` on active row; divergence is immediately visible.
- When credentials file unreadable: no `✓` on any row; `*` still appears for the active account.
- JSON: field `active` renamed to `is_current`; new `is_active` boolean field added per object.
- Two or more matches: every matching row gets `✓` (`is_current = true`), and the text view (which `format::plain` and `live::1` also render) adds the
  shared-session warning under the table (AC-12). Only shown rows count: a row another machine owns is never current, and the opt-in row filters
  (`only_valid::`, `min_5h::`, `count::` and the like) can drop a match.

**Divergence display example (`.accounts`):**

```
alice@acme.com
  Active:  no
  Current: yes    ← live credentials belong to alice
  Sub:     max
  Expires: in 7h

work@acme.com
  Active:  yes    ← active marker points here
  Current: no     ← but alice is actually live
  Sub:     pro
  Expires: in 5h
```

**Divergence display example (`.usage`):**

```
  Account         5h Left  ...  Expires    ~Renews   → Next
✓ alice@acme.com  86%      ...  in 7h 24m  ~in 6d    in 4d 23h +7d   ← current
* work@acme.com   100%     ...  in 5h 02m  ~in 11d   in 6d 14h +7d   ← active marker, not current
  other@acme.com  —        ...  EXPIRED    ?         —
```

### Acceptance Criteria

- **AC-01**: `.accounts` shows `Current:  yes` on the account whose `accessToken` matches `~/.claude/.credentials.json`; all other accounts show `Current:  no`.
- **AC-02**: `.accounts` suppresses the `Current:` line entirely when `~/.claude/.credentials.json` is absent or unreadable.
- **AC-03**: `.accounts` `current::` is REMOVED — passing `current::0` or `current::1` returns a hard error (exit 1) directing callers to `cols::-current` instead; the `Current:` line itself is shown by default with no supported way to suppress it via `current::`.
- **AC-04**: `.accounts` JSON includes an `is_current` boolean field per account object.
- **AC-05**: `.usage` `✓` marks the account whose `accessToken` matches live credentials (NOT the per-machine active marker).
- **AC-06**: `.usage` `*` marks the account with the per-machine active marker when it differs from the current account; no `*` appears when current = active.
- **AC-07**: When `.usage` credentials file is unreadable: no `✓` on any row; `*` still marks the active account.
- **AC-08**: `.usage` JSON output uses `is_current` (replacing the old `active` field) and adds `is_active` per object.
- **AC-09**: When no saved account matches the live token, `.usage` prepends a synthetic current-session row with `✓` and no `*` — provided the derived name (from `~/.claude.json oauthAccount.emailAddress`) does not already appear in the stored-account list. When the derived name collides with an existing stored account name, injection is suppressed; the stored row carries the quota data for that account. Unconditional injection when a collision exists is a defect (BUG-218).
- **AC-10**: `.accounts` `is_current` and `.usage` `is_current` both use the same detection algorithm (token equality, no hashing, no prefix matching).
- **AC-11**: The quota table produced by `fetch_all_quota()` contains at most one row per unique account name. The synthetic-row injection path enforces this via a lookup-then-insert (`results.iter().any(|r| r.name == synthetic_name)`) before calling `results.insert(0, ...)`. This invariant prevents the downstream `apply_refresh` and `apply_touch` phases from processing the same account twice, which would cause spurious double-refresh or double-subprocess spawning against the same credential file.
- **AC-12**: When two or more saved accounts' stored `accessToken` equals the live token, `.usage`'s text output and `.accounts`' text and table output
  add `⚠ N saved accounts hold the live session: a, b — only one owns it; re-login the rest`, naming the matches in list order; `.usage format::plain`
  prints the same line with `!` for `⚠`. `.accounts` checks every saved account, `.usage` only the rows it shows, never one another machine owns. One
  match prints no warning, and `format::json` (or `.usage`'s `format::tsv`) never carries it. (BUG-582.)

### Bugs

| File | Relationship |
|------|--------------|
| BUG-217 | BUG-217 🟢 Fixed: stale `emailAddress` precondition eliminated; `switch_account()` now enforces `emailAddress == name` before insert |
| BUG-218 | BUG-218 🟢 Fixed: `fetch_all_quota()` now guards synthetic-row insertion via `inject_synthetic_if_new()` — suppresses insert when `synthetic_name` already appears in stored-account list |
| BUG-582 | BUG-582 🟢 Fixed: a bare save could copy the live session into a second slot, and both views took the first match silently; save now refuses that (002 AC-21) and both views warn (AC-12) |

### Commands

| File | Relationship |
|------|--------------|
| [command/readme.md](../cli/command/readme.md) | Syntax blocks for `.accounts` and `.usage` |

### Features

| File | Relationship |
|------|--------------|
| [003_account_list.md](003_account_list.md) | `.accounts` base command — field table and AC extended here |
| [009_token_usage.md](009_token_usage.md) | `.usage` base command — flag column and JSON schema extended here |

### Parameters

| File | Relationship |
|------|--------------|
| [cli/param/018_current.md](../cli/param/018_current.md) | `current::` field-presence parameter |

### Referenced Commands

| # | Command | Role |
|---|---------|------|
| 1 | [Command Index](../cli/command/readme.md) | Syntax blocks for `.accounts` and `.usage` |

### Sources

| File | Relationship |
|------|--------------|
| `src/commands/accounts.rs` | `accounts_routine()` — `is_current` detection, `Current:` line, `current::` param |
| `src/usage/fetch.rs` | `fetch_all_quota()` — `is_current` via token matching; `is_active` from per-machine active marker; `*` flag rendering; synthetic-row name-collision guard (AC-09, AC-11) |

### Tests

| File | Relationship |
|------|--------------|
| `tests/cli/accounts_list_test.rs` | IT-26, IT-27, IT-28 — current detection in `.accounts` |
| `tests/cli/usage_core_test.rs` | IT-13..IT-16 — live detection and active divergence in `.usage` |
| `tests/cli/usage_core_test.rs` | `it273_shared_session_warning_names_both_slots` — two ✓ rows and the warning in `.usage` text and plain; none in JSON or TSV (AC-12) |
| `tests/cli/accounts_list_test_b.rs` | `acc52_shared_session_warning_names_both_slots` — the same warning in `.accounts` text and table; none in JSON (AC-12) |
