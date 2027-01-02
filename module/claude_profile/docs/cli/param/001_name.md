# Parameter: 1. `name::`

Identifies the target account. Accepted as an explicit `name::EMAIL` pair, as a bare positional argument after the command name (no `name::` prefix required), or as a prefix shortcut (no `@`) that resolves to a saved account by exact local-part match first, then by unambiguous prefix (see Prefix resolution below).

- **Default:** **(required)** on `.account.use`, `.account.delete`;
  **inferred** on `.account.save` (the one saved slot holding the live session first, matched by `refreshToken` or a redirect key's `accessToken`,
  BUG-582; then `oauthAccount.emailAddress` from `~/.claude.json`;
  then the per-machine `_active` marker; exits 1 if none gives a name);
  **optional** on `.accounts` (omit to list all), `.account.limits` (omit for active account), `.account.relogin` (omit for active account), and `.account.inspect` (omit for active account)
- **Constraints:** Resolved value must be a valid email address (non-empty, must contain `@`, non-empty local part and domain); local part must not contain `/`, `\`, or `*` (path-unsafe characters rejected before any filesystem operation). Prefix input (no `@`) must be unambiguous — exits 1 when multiple saved accounts share the prefix. Exception: `.account.save backend::redirect` (Feature 071) drops the email-shape requirement — only the path-unsafe-character check applies (see [AccountName](../type/001_account_name.md)'s `backend: redirect` constraints); every other command listed below still requires email format.
- **Positional syntax:** On `.accounts`, `.account.use`, `.account.delete`, `.account.limits`, `.account.relogin`, and `.account.inspect` a bare argument after the command name is treated as the `name::` value. `clp .account.use alice@home.com` is equivalent to `clp .account.use name::alice@home.com`.
- **Prefix resolution:** When the supplied value contains no `@`, an exact local-part match is tried first — if exactly one saved account's local part (the part before `@`) equals the value, that account is used even when other accounts share the same prefix (Fix(BUG-264); e.g. `i1` resolves to `i1@example.com` exactly even when `i11@example.com` also exists). Otherwise the value is matched as a prefix against all saved account names: exactly one match resolves to that account; zero matches exits 2 (`account 'X' not found`); two or more matches exits 1 (ambiguous prefix).
- **Purpose:** Selects the target credential file at `{credential_store}/{email}.credentials.json`. Name validation matches the library's `account::validate_name()` rules. An invalid name exits 1; a valid but unknown name exits 2.

**Comma-list for batch `owner::` operations (Feature 064):** When used with `owner::USER@MACHINE` or `owner::0`, `name::` accepts a comma-separated list to operate on multiple accounts in one invocation: `name::X,Y,Z`. Each account is resolved independently using the same rules (explicit email, prefix, or bare `@`-containing value). Comma-list is NOT supported for other params — `assignee::` explicitly has no batch mode.

**Examples:**

```text
name::alice@acme.com             → explicit form → {credential_store}/alice@acme.com.credentials.json
alice@acme.com                   → positional form (bare arg after command) → same as above
alice                            → prefix form → resolves to the one saved account starting with "alice" (ambiguous if 2+ match)
car                              → prefix form → resolves to e.g. carol@example.com
name::alice@a.com,bob@b.com,car  → comma-list form (batch owner:: only) → resolves 3 accounts
```

### Referenced Type

| # | Type | Role |
|---|------|------|
| 1 | [AccountName](../type/001_account_name.md) | Post-resolution value type |
| 2 | [AccountSelector](../type/004_account_selector.md) | Pre-resolution adapter type |

### Referenced Commands

| # | Command | Role |
|---|---------|------|
| 1 | [`.accounts`](../command/001_account.md#command-3-accounts) | Optional — filter to named account |
| 2 | [`.account.save`](../command/001_account.md#command-4-accountsave) | Optional/inferred — profile name from email |
| 3 | [`.account.use`](../command/001_account.md#command-5-accountuse) | Required — target account to activate |
| 4 | [`.account.delete`](../command/001_account.md#command-6-accountdelete) | Required — account to remove |
| 5 | [`.account.limits`](../command/001_account.md#command-11-accountlimits) | Optional — defaults to active account |
| 6 | [`.account.relogin`](../command/001_account.md#command-12-accountrelogin) | Optional — defaults to active account |
| 7 | [`.account.renewal`](../command/001_account.md#command-14-accountrenewal) | Required — target account(s) for renewal |
| 8 | [`.account.inspect`](../command/001_account.md#command-15-accountinspect) | Optional — defaults to active account |
| 9 | [`.usage`](../command/006_usage.md#command-9-usage) | Optional — filter to named account (view mode); target account(s) for mutation params `owner::`/`lock::`/`reserve::`/`assignee::` (Feature 037) |

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 1 | [Account Rotation](../user_story/001_account_rotation.md) | Identifies target account for switch and rotation |
| 2 | [Account Onboarding](../user_story/002_onboarding.md) | Identifies profiles during save, delete, and management |
