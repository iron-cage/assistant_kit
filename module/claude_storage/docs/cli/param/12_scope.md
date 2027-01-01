# Parameter :: 12. `scope::`

### Scope

- **Purpose**: Specify the `scope::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `scope::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Discovery scope for session and project operations.

**Type:** [`ScopeValue`](../type/07_scope_value.md)

**Fundamental Type:** String enum wrapper

**Constraints:**
- Valid values: `relevant`, `local`, `under`, `global`, `around`
- Case-insensitive on input
- Error on invalid: `"scope must be relevant|local|under|global|around, got {value}"`

**Default:** varies by command (see table below)

**Commands:** [`.project.list`](../command/07_project_list.md), [`.storage.count`](../command/04_storage_count.md), [`.session.search`](../command/05_session_search.md), [`.session.show`](../command/17_session_show.md), [`.session.export`](../command/06_session_export.md), [`.usage.list`](../command/13_usage_list.md), [`.usage.aggregate`](../command/14_usage_aggregate.md) — all seven implemented, each genuinely narrowing its discovery/search/count/lookup behavior per the semantics below. See the Status column below and [Scope Configuration](../param_group/05_scope_configuration.md) for the full per-command breakdown.

**Purpose:** Controls which projects are searched or counted. `local` is the narrowest (current project only); `global` is the broadest (all projects). `relevant` walks the ancestor chain from cwd upward to `/`; `under` descends into the subtree; `around` combines both for a full neighborhood view — models "what governs this work and what lives under it."

**Per-command semantics (specified design):**

| Command | Default | Scope semantics | Status |
|---------|---------|-----------------|--------|
| `.storage.count` | `global` | Boundary for `target::projects` and the `target::sessions`-without-`project::` sum; `target::entries`/`target::conversations` and the no-argument cwd-shortcut ignore it | Implemented |
| `.session.search` | `global` | Boundary for project discovery when `project::` is absent — narrows which projects are searched for `session::`, or searched directly when neither `project::` nor `session::` is given | Implemented |
| `.session.show` | `local` | Session search scope when `project::` is absent (current project + topic variants at the default); no scope used when `project::` is given | Implemented |
| `.session.export` | `local` | Project search boundary for source session lookup when `project::` is absent | Implemented |
| `.project.list` | `around` | Session discovery scope (ancestors + current + descendants) | Implemented |
| `.usage.list` | `local` | Which sessions' stats are aggregated into the usage table | Implemented |
| `.usage.aggregate` | `local` | Which sessions' stats are aggregated into the grouped table — identical boundary to `.usage.list`, different rendering afterward | Implemented |

**Examples:**
```bash
# Valid values
scope::local      # Current project only
scope::relevant   # All ancestor projects up to /
scope::under      # All projects under path
scope::global     # All projects in storage
scope::around     # Ancestors + current + descendants (default for .project.list)

# Invalid values
scope::all        # "scope must be relevant|local|under|global|around, got all"
```

**Group:** [Scope Configuration](../param_group/05_scope_configuration.md)

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| [`ScopeValue`](../type/07_scope_value.md) | String enum wrapper | String | `relevant`, `local`, `under`, `global`, `around` |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 5 | [Scope Configuration](../param_group/05_scope_configuration.md) | Full | `path::` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 4 | [`.storage.count`](../command/04_storage_count.md) | `global` | Boundary for `target::projects`/`target::sessions`-without-`project::` — implemented |
| 5 | [`.session.search`](../command/05_session_search.md) | `global` | Boundary for project discovery when `project::` is absent — implemented |
| 6 | [`.session.export`](../command/06_session_export.md) | `local` | Project search boundary for source session lookup — implemented |
| 7 | [`.project.list`](../command/07_project_list.md) | `around` | Session discovery scope — implemented |
| 13 | [`.usage.list`](../command/13_usage_list.md) | `local` | Usage table aggregation boundary — implemented |
| 14 | [`.usage.aggregate`](../command/14_usage_aggregate.md) | `local` | Grouped table aggregation boundary, same as `.usage.list` — implemented |
| 17 | [`.session.show`](../command/17_session_show.md) | `local` | Session search scope when `project::` is absent — implemented |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
| 4 | [Query Storage Programmatically](../user_story/004_query_storage_programmatically.md) | developer |
