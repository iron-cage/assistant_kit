# Group: 5. Display Control

**Parameters:** `cols::`, `count::`, `offset::`, `only_active::`, `only_next::`, `min_5h::`, `min_7d::`, `only_valid::`, `exclude_exhausted::`, `no_color::`, `who::`, `alert::`
**Pattern:** Column visibility, row filtering, and display modifiers for `.usage` and `.accounts`
**Purpose:** Controls which columns appear, which rows survive filtering, pagination/truncation, and display rendering (color stripping) for the `.usage` and `.accounts` quota tables.

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| [`cols::`](../param/033_cols.md) | `string` | (default set) | Comma-separated `+col_id` / `-col_id` modifiers relative to the default column set |
| [`count::`](../param/037_count.md) | `u64` | `0` (all) | Limit rows to N after all filtering; `0` = no limit |
| [`offset::`](../param/038_offset.md) | `u64` | `0` | Skip first N rows before applying `count::` |
| [`only_active::`](../param/039_only_active.md) | `bool` | `0` | Keep only the currently active account row |
| [`only_next::`](../param/040_only_next.md) | `bool` | `0` | Keep only the recommended next account row |
| [`min_5h::`](../param/041_min_5h.md) | `u8` | `0` | Keep only rows with 5h quota ≥ N% |
| [`min_7d::`](../param/042_min_7d.md) | `u8` | `0` | Keep only rows with 7d quota ≥ N% |
| [`only_valid::`](../param/043_only_valid.md) | `bool` | `0` | Keep only 🟢 rows (non-exhausted, non-expired) |
| [`exclude_exhausted::`](../param/044_exclude_exhausted.md) | `bool` | `0` | Remove 🔴 exhausted rows |
| [`no_color::`](../param/047_no_color.md) | `bool` | `0` | Strip emoji and ANSI sequences from output |
| [`who::`](../param/061_who.md) | `bool` | auto | Sessions table visibility in `.usage` output; omit = auto (>1 active marker → shown) |
| [`alert::`](../param/088_alert.md) | `u64` | `15` | Burn-rate alert horizon in minutes for `.usage` footer warnings; `0` = off |

### Referenced Commands

| # | Command | Role |
|---|---------|------|
| 1 | [`.usage`](../command/006_usage.md#command-9-usage) | All 12 display and filter params |
| 2 | [`.accounts`](../command/001_account.md#command-3-accounts) | All 12 registered; `cols::`/`count::`/`offset::`/`only_active::`/`no_color::` real (same as `.usage`); `only_next::`/`min_5h::`/`min_7d::`/`only_valid::`/`exclude_exhausted::`/`who::`/`alert::` rejected when set truthy/nonzero — require live quota data |

**Typical Patterns:**

```bash
# Show Sub column (off by default)
clp .usage cols::+sub

# Filter to healthy accounts only
clp .usage only_valid::1

# Scripting: get next recommended account's 7d quota
clp .usage only_next::1 get::7d_left

# Top 3 accounts by sort order
clp .usage count::3

# Paginate: skip first account, show next 2
clp .usage offset::1 count::2

# Non-TTY output (logs, CI)
clp .usage no_color::1
```

**Semantic Coherence Test**

> "Does parameter X control **what rows appear, which columns are visible, or how values are rendered** in the `.usage` or `.accounts` quota table?"

All 10 members pass:
- `cols::` — controls which columns are visible
- `count::` / `offset::` — control row window (pagination/truncation)
- `only_active::`, `only_next::`, `min_5h::`, `min_7d::`, `only_valid::`, `exclude_exhausted::` — filter which rows survive
- `no_color::` — controls symbol rendering (emoji/ANSI vs plain text)

Parameters that fail: `sort::` (ordering strategy + recommendation, not display); `format::` (serialization format, not row selection); `live::`, `refresh::` (fetch behavior, not display).

**Invariants**

- `cols::` cannot remove structural `flag` and `account` columns.
- `cols::` has no effect on `format::json` output — JSON always includes all schema fields.
- `Sub` and `7d Son Reset` columns are off by default; `host` and `role` columns are off by default; all other quota columns are on by default.
- Invalid `cols::` column IDs cause exit 1 with an error naming the valid column IDs.
- Row filters combine with AND logic — a row must pass ALL active filters to survive.
- `count::` and `offset::` are applied last (after all row filters and sorting).
- `no_color::` has no effect on `format::json` output.

**Cross-References**

- [../004_parameter_interactions.md](../004_parameter_interactions.md) — Interaction 8: `cols::` does not affect `format::json` output
- [../../feature/009_token_usage.md](../../feature/009_token_usage.md) — column definitions, AC-22, AC-23; four-group status partition
- [../../feature/028_usage_row_filtering.md](../../feature/028_usage_row_filtering.md) — row filter evaluation order and AND-composition rules
- [../param/033_cols.md](../param/033_cols.md) — complete column registry with IDs and defaults

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 1 | [Multi-Account Quota Monitoring](../user_story/003_quota_monitoring.md) | `cols::`, `count::`, `min_5h::` for quota table customization |
| 2 | [Scripted Pipeline Automation](../user_story/004_scripted_automation.md) | `only_next::`, `no_color::` for pipeline extraction |
| 3 | [Account Rotation](../user_story/001_account_rotation.md) | `only_next::`, `only_active::` for rotation targeting |
