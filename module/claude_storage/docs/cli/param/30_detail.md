# Parameter :: 30. `detail::`

### Scope

- **Purpose**: Specify the `detail::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `detail::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Output verbosity selector — terse project overview, or full session detail. On `.project.list`, it replaced the removed `.list`'s project-only default view and its `show_sessions::` toggle with one explicit parameter. On `.project.show`, gates the full per-session list beneath the project summary block.

**Type:** [`DetailLevel`](../type/14_detail_level.md)

**Fundamental Type:** String enum wrapper

**Constraints:**
- Valid values: `projects`, `sessions`
- Case-insensitive on input
- Error on invalid: `"detail must be projects|sessions, got {value}"`

**Default:** `projects` for both `.project.list` and `.project.show`

`.project.list` defaulted to `sessions` while `.list` was being absorbed, purely to keep bare `.project.list` behaving as it had pre-consolidation. That rationale expired with `.list`: a command named `.project.list` should answer "which projects?", and on a real machine the session-detail default expands that into thousands of lines. `detail::sessions` is now the opt-in.

**Commands:** [`.project.list`](../command/07_project_list.md), [`.project.show`](../command/03_project_show.md)

**Purpose:** On `.project.list`, `detail::projects` (the default) renders the terse overview — one line per project carrying recency, conversation count, agent count, and path, under a totals summary line. [`show_tree::`](24_show_tree.md) picks the layout: flat recency table by default, directory tree at `show_tree::1`. `detail::sessions` is full family/tree session detail beneath a `Found N projects:` header, one block per project. Session filters (`session::`, `agent::`, `min_entries::`) do not auto-enable session lines — they narrow the counts under `detail::projects` and the visible lines under `detail::sessions`; pass `detail::sessions` explicitly to see individual sessions. On `.project.show`, the same two values gate the full per-session list beneath the summary block and `last::`-windowed messages — `detail::projects` (also the default there) omits it, `detail::sessions` appends it.

**Examples:**
```bash
# Terse overview (default) — one line per project
.project.list

# Same rows, nested by directory
.project.list show_tree::1

# Full session detail beneath each project
.project.list detail::sessions

# Terse overview narrowed by scope and filter
.project.list scope::global filter::assistant

# Project overview, summary + tail messages only (default on .project.show)
.project.show

# Project overview, also list every session
.project.show detail::sessions
```

**Group:** None — like `filter::`, `type::`, `ids::`, and `count::`, this parameter (on `.project.list` and `.project.show`) has no cross-command pattern to document via a group. Not [Output Control](../param_group/01_output_control.md): that group's own "Why NOT `detail::`" rationale excludes tier-visibility toggles (show/hide the whole session block) as a different semantic level from optional-block toggles (add one extra line within an existing block).

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| [`DetailLevel`](../type/14_detail_level.md) | String enum wrapper | String | `projects`, `sessions` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 3 | [`.project.show`](../command/03_project_show.md) | `projects` | Gates the full per-session list beneath the summary block |
| 7 | [`.project.list`](../command/07_project_list.md) | `projects` | Terse overview; `show_tree::` picks flat table vs directory tree |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
