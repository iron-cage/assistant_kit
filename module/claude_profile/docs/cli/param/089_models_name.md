# Parameter: 89. `name::` (`.models` model-ID filter)

Substring filter on the model `id` field for `.models`. Case-insensitive; matches against the raw catalog entry's `id`, never `display_name`.

- **Default:** `""` (empty — no filtering, all models shown)
- **Constraints:** Any string; empty string is equivalent to omitting the parameter. Matches as a case-insensitive substring of `ModelInfo.id`, not `display_name`.
- **Purpose:** Narrow a potentially large catalog (live or offline) down to models matching a known ID fragment, without needing the exact full ID string.

**Examples:**

```bash
clp .models name::claude-opus         # live catalog, filtered
clp .models offline::1 name::haiku    # offline catalog, filtered
clp .models name::HAIKU               # case-insensitive — same result as name::haiku
```

**Notes:**
- Unrelated to the cross-command account-identity parameter of the same bare name — see [001_name.md](001_name.md) for `name::` as used on `.accounts`/`.account.*`. The two share only the parameter keyword; semantics, value shape, and accepted commands are entirely disjoint.
- Filters after fetch/load, not at the API/catalog level — `.models` always retrieves the full list first (live or offline), then applies this filter client-side.

### Referenced Type

- **Fundamental Type:** `string`

### Referenced Parameter Groups

*(ungrouped — `.models`-specific parameter)*

### Referenced Commands

| # | Command | Role |
|---|---------|------|
| 1 | [`.models`](../command/008_models.md) | Substring filter on model ID |
