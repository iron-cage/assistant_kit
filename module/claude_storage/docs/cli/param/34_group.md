# Parameter :: 34. `group::`

### Scope

- **Purpose**: Specify the `group::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `group::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Aggregation dimension for [`.usage.aggregate`](../command/14_usage_aggregate.md)'s grouped result set — which sessions collapse into the same row.

**Type:** String enum

**Fundamental Type:** String

**Constraints:**
- Valid values: `session`, `project`, `model`, `day`
- Case-insensitive on input
- Error on invalid: `"group must be session|project|model|day, got {value}"`

**Default:** `session`

**Commands:** [`.usage.aggregate`](../command/14_usage_aggregate.md) — the only command registering this parameter.

**Purpose:** Selects which field rows are aggregated by. `session` (default) is the finest granularity — one row per session, no summing, closest to [`.usage.list`](../command/13_usage_list.md)'s own shape but still sortable/projectable/filterable unlike that fixed command. `project` sums every session under the same recorded `cwd` into one row — the cost-per-project view. `model` sums by recorded model name (`unknown` for sessions with none). `day` sums by `first_timestamp`'s calendar date, UTC as recorded (`unknown` for sessions with no timestamp). Introduced for [`.usage.aggregate`](../command/14_usage_aggregate.md) specifically — no other command in this crate aggregates sessions at all, so no existing parameter's semantics could be reused or extended to cover this. Single-command, constrained-value parameter — no dedicated type doc, matching [`depth::`](26_depth.md)'s and [`limit::`](22_limit.md)'s own precedent of documenting value constraints inline rather than via a separate `type/` file.

**Examples:**
```bash
# Default: one row per session
.usage.aggregate

# Cost per project
.usage.aggregate group::project

# Which model was used most?
.usage.aggregate group::model sort::calls

# Busiest days
.usage.aggregate group::day sort::sessions

# Invalid value
.usage.aggregate group::user        # "group must be session|project|model|day, got user"
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| String enum | Base type | String | `session`, `project`, `model`, `day` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 14 | [`.usage.aggregate`](../command/14_usage_aggregate.md) | `session` | Aggregation dimension for the whole result set |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
