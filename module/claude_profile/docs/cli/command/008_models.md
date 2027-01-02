# Commands: Models

Model discovery command.

---

### Command: 19. `.models`

List available Claude API models with capabilities. By default queries the live `GET /v1/models` endpoint using the current account's OAuth token. Use `offline::1` for the static workspace catalog when no credentials are active.

-- **Parameters:** [`format::`](../param/002_format.md), [`offline::`](../param/065_offline.md), [`name::`](../param/089_models_name.md)
-- **Exit:** 0 (success) | 2 (runtime: no active account; active account has no valid access token; active account's saved token is locally expired; live API rejects the token with `HTTP 401`; other API failure)

**Syntax:**

```bash
clp .models                       # live API, table format (default)
clp .models format::json          # json output
clp .models format::text          # one ID per line
clp .models offline::1            # static catalog, no network
clp .models name::claude-opus     # filter by ID substring
```

| Parameter | Type | Default | Purpose |
|-----------|------|---------|---------|
| [`format::`](../param/002_format.md) | [`OutputFormat`](../type/002_output_format.md) | `table` | Output format: text / json / table |
| [`offline::`](../param/065_offline.md) | `bool` | `0` | Use static embedded model catalog; no network call |
| [`name::`](../param/089_models_name.md) | `string` | *(empty)* | Substring filter on model ID (case-insensitive) |

**Algorithm (live mode, 3 steps):**
1. Obtain the active account's token via `fetch_active_token()` (`src/commands/models.rs`): resolve the active account name, read `{name}.credentials.json` from the persistent store, and compare its `expiresAt` against the current time BEFORE returning — a locally-expired token short-circuits with an actionable message (`.usage refresh::1` or `offline::1`) instead of reaching the network call.
2. Call `claude_quota::fetch_models(token)` — HTTP GET to `https://api.anthropic.com/v1/models`; collect all pages (limit=1000 per page). A live `HTTP 401` (token rejected despite passing the local expiry check — clock skew, server-side revocation) gets the same actionable message rather than a bare passthrough.
3. Apply `name::` filter if set; render in `format::`.

**Algorithm (offline mode, 2 steps):**
1. Load `STATIC_MODELS` constant from `claude_quota`.
2. Apply `name::` filter if set; render in `format::`.

**Table output columns:**

| Column | Source |
|--------|--------|
| `ID` | `ModelInfo.id` |
| `Display Name` | `ModelInfo.display_name` |
| `Context` | `ModelInfo.max_input_tokens` (formatted as `200k`, `1M`) |
| `Max Out` | `ModelInfo.max_tokens` |
| `Ext Think` | `"extended-thinking"` present in `ModelInfo.capabilities` |

**Examples:**

```bash
clp .models offline::1 format::text
# claude-opus-5-5
# claude-opus-4-8
# claude-sonnet-5
# claude-haiku-4-5-20251001
# claude-opus-4-5-20251101
# claude-sonnet-4-5-20250929

clp .models offline::1 name::haiku format::table
# ID                        | Display Name     | Context | Max Out | Ext Think
# ------------------------- + ---------------- + ------- + ------- + ----------
# claude-haiku-4-5-20251001 | Claude Haiku 4.5 | 200K    | 32K     | no

clp .models offline::1 format::json
# [{"id":"claude-opus-5-5","display_name":"Claude Opus 5.5","created_at":null,"max_input_tokens":1000000,"max_tokens":128000,"capabilities":[]}, ...]
```

**Notes:**
- Live mode requires an active account credential with a locally-unexpired token. Without an active account, without a valid access token, or with a token whose own `expiresAt` has already passed, exit 2 with a message naming `.usage refresh::1` and `offline::1` as remediations (BUG-602).
- Live mode shows invite-only models accessible to the token-holder's account (e.g., `claude-fable-5` if the account has access). Offline mode shows only the static workspace catalog.
- `name::` on `.models` filters on the model `id` field, not `display_name`.
- `.models` is read-only; use `.model scope::subprocess model::VALUE` to pin a model for clr subprocesses.

### Referenced Features

| # | Feature | Role |
|---|---------|------|
| 1 | [Models List Command](../../feature/068_models_list_command.md) | Full specification for this command |

### Referenced Parameter Groups

| # | Group | Parameters Used |
|---|-------|-----------------|
| 1 | [Output Control](../param_group/001_output_control.md) | `format::` |
