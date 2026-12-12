# Parameter: 51. `clear::`

Removes the stored override the host command manages — the `_renewal_at` billing override on `.account.renewal`. A second role, clearing the Identity's Tag Filter file on `.identity.filter`, is **REMOVED** (task 534, 2026-12-12) along with that command — superseded by `claim_lock` ([Feature 070](../../feature/070_account_claim_and_reservation_control.md)).

- **Default:** `0`
- **Purpose:** Revert previously stored per-account state, restoring default behavior.

**Per-command behavior:**

| Command | Clears | Mutually exclusive with | After clearing |
|---------|--------|-------------------------|----------------|
| `.account.renewal` | `_renewal_at` key in `{name}.json` | `at::`, `from_now::` | `.usage` reverts to the `~`-prefixed estimate from `org_created_at` |

**Usage:**

```bash
clp .account.renewal name::alice@acme.com clear::1
clp .account.renewal name::all clear::1
clp .account.renewal name::alice@acme.com clear::1 dry::1
```

**See Also:** [feature/030_account_renewal_override.md](../../feature/030_account_renewal_override.md) for the `_renewal_at` lifecycle.

### Referenced Type

- **Fundamental Type:** `bool`

### Referenced Commands

| # | Command | Role |
|---|---------|------|
| 1 | [`.account.renewal`](../command/001_account.md#command-14-accountrenewal) | Remove billing renewal override |

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 1 | [Account Onboarding](../user_story/002_onboarding.md) | Revert renewal override during account profile management |
