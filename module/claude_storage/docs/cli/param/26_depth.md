# Parameter :: 26. `depth::`

<!-- BUG-664 — each command's own copy of the depth walk, in the files that declare it -->

### Scope

- **Purpose**: Specify the `depth::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `depth::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Maximum path-component distance a `scope::under`/`relevant`/`around` walk may travel away from `path::` before a candidate project is dropped.

**Type:** Integer

**Fundamental Type:** Integer

**Constraints:**
- Must be a non-negative integer
- `0` means unbounded (no depth cap)
- Error on negative: `"depth must be non-negative"`

**Default:** `3`

**Commands:** [`.usage.list`](../command/13_usage_list.md), [`.usage.aggregate`](../command/14_usage_aggregate.md) — two commands register this parameter with one rule: each validates it and walks depth with its own identical copy of the code (`beyond_depth`/`component_distance` in `src/cli/usage.rs` and again in `src/cli/rollup.rs`), over the scope resolution both share from `src/cli/scope.rs`; [`.usage.aggregate`](../command/14_usage_aggregate.md) does not redefine or extend the semantics below in any way.

**Purpose:** Bounds how far a tree-walking `scope::` value (`under`, `relevant`, `around`) may travel from `path::` before a candidate project is excluded, counted in filesystem path components (e.g. `/a/b/c` is depth 3 from `/`). Introduced for [`.usage.list`](../command/13_usage_list.md) specifically — the other `scope::`/`path::` implementers (e.g. [`.project.list`](../command/07_project_list.md)) walk their ancestor/descendant trees uncapped, because they only list sessions (filesystem-cheap). `.usage.list` must open and parse every candidate session to compute its stats table, a materially higher per-candidate cost that justifies a depth safety-valve `.project.list` doesn't need. [`.usage.aggregate`](../command/14_usage_aggregate.md) inherits the exact same justification unchanged — it walks and parses the same candidate sessions `.usage.list` does, just aggregates them differently afterward. Ignored when `scope::` is `local` (single project, no walk) or `global` (whole storage, no anchor to measure distance from).

**Examples:**
```bash
# Default depth (3 path components from path::)
.usage.list scope::under path::/data/repos/yrd_review

# Shallower walk — only direct children/parents
.usage.list scope::around depth::1

# Unbounded walk
.usage.list scope::relevant depth::0

# Ignored — scope::local has no tree to walk
.usage.list scope::local depth::5

# Same depth semantics on .usage.aggregate
.usage.aggregate scope::under path::/data/repos/yrd_review depth::1
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Integer | Base type | Integer | Non-negative (≥ 0); `0` means unbounded |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 5 | [Scope Configuration](../param_group/05_scope_configuration.md) | Not a formal member — companion to `scope::`/`path::` for [`.usage.list`](../command/13_usage_list.md) and [`.usage.aggregate`](../command/14_usage_aggregate.md) only | `scope::`, `path::` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 13 | [`.usage.list`](../command/13_usage_list.md) | `3` | Applies to `under`/`relevant`/`around` scopes only |
| 14 | [`.usage.aggregate`](../command/14_usage_aggregate.md) | `3` | Identical semantics to `.usage.list`, reused unchanged |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
