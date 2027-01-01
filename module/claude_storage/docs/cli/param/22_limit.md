# Parameter :: 22. `limit::`

### Scope

- **Purpose**: Specify the `limit::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `limit::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Maximum number of rows to display. Zero means unlimited. Scope of the cap (per-project, flat across the whole result set, or after grouping) is command-dependent — see the table below.

**Type:** Integer

**Fundamental Type:** Integer

**Constraints:**
- Must be a non-negative integer
- `0` means no cap (all sessions shown)
- Error on negative: `"limit must be non-negative"`

**Default:** `0` (unlimited)

**Commands:** `.project.list`, [`.usage.list`](../command/13_usage_list.md), [`.usage.aggregate`](../command/14_usage_aggregate.md)

**Purpose:** Caps how many rows are shown, largest/most-recent first. Three distinct scopes exist across the three implementers — none share the same cap semantics: In `.project.list`, the cap applies **per project** under `detail::sessions` — useful when a project has many sessions and you only want a preview; it does not apply in `show_tree::1` mode, and it is a no-op under the default `detail::projects`, whose overview has no per-session lines to cap. In `.usage.list`, the cap applies **flat across the whole result set** (after `scope::`/`depth::` filtering, before rendering) — there is no per-project grouping to cap within, so every session competes for the same N slots. In [`.usage.aggregate`](../command/14_usage_aggregate.md), the cap applies **after [`group::`](34_group.md) aggregation and [`sort::`](35_sort.md)/[`order::`](36_order.md) ranking** — a third distinct scope: `group::project limit::10` keeps the 10 highest-ranked *projects* (each already a sum of potentially many sessions), not the 10 most recent raw sessions [`.usage.list`](../command/13_usage_list.md)'s own `limit::` would have kept from the same data.

**Examples:**
```bash
# Show at most 5 sessions per project
.project.list limit::5

# No cap (default)
.project.list limit::0

# Combined with scope
.project.list scope::global limit::3

# .usage.list: cap the flat result set to 20 most-recent sessions
.usage.list scope::global limit::20

# .usage.aggregate: cap the GROUPED row count, not raw sessions — top 10 projects by total tokens
.usage.aggregate scope::global group::project limit::10
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Integer | Base type | Integer | Non-negative (≥ 0); `0` means no cap |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 7 | [`.project.list`](../command/07_project_list.md) | `0` | Caps sessions per project under `detail::sessions`; no-op under the default `detail::projects` |
| 13 | [`.usage.list`](../command/13_usage_list.md) | `0` | Caps the flat result set (not per-project) |
| 14 | [`.usage.aggregate`](../command/14_usage_aggregate.md) | `0` | Caps the grouped row count, applied after sort — a third distinct scope from the two above |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
