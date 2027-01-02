# Parameter :: 9. `path::`

<!-- BUG-658 — a blank value is rejected by every command that takes `path::` -->

### Scope

- **Purpose**: Specify the `path::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `path::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Path argument. Semantics differ by command — see command sections for exact behavior.

**Type:** [`StoragePath`](../type/10_storage_path.md)

**Fundamental Type:** String

**Constraints:** Non-empty — every command rejects an empty or spaces-only value with `path must be non-empty`; the rest is command-dependent (see table below)

**Default:** Command-dependent

**Commands:** `.storage.show`, `.project.list`, `.storage.count`, `.session.show`, `.session.search`, `.session.export`, `.project.locate`, `.project.exists`, `.session_dir.locate`, `.session_dir.ensure`, `.session.tail`, `.usage.list`, `.usage.aggregate`, `.usage.price`, `.session.locate` — registered.

**Per-command semantics:**

| Command | Type | Default | Semantics |
|---------|------|---------|-----------|
| `.storage.show` | StoragePath | `~/.claude/` | Storage root override |
| `.project.list` | StoragePath | cwd | Scope anchor path (implemented) |
| `.storage.count` | String | `~/.claude/` | Storage root override — not a scope anchor; `.storage.count` narrows via `scope::` alone (no `path::` anchor role) |
| `.session.search` | StoragePath | cwd | Scope anchor path for `scope::`-resolved project search when `project::` is absent (implemented) |
| `.session.show` | StoragePath | cwd | Scope anchor path for `scope::`-resolved session lookup when `project::` is absent (implemented) |
| `.session.export` | StoragePath | cwd | Scope anchor path for `scope::`-resolved source-session lookup when `project::` is absent (implemented) |
| `.project.locate` | StoragePath | cwd | Directory to compute storage path for |
| `.project.exists` | StoragePath | cwd | Directory to check for history |
| `.session_dir.locate` | StoragePath | cwd | Base directory |
| `.session_dir.ensure` | StoragePath | cwd | Base directory |
| `.session.tail` | StoragePath | cwd | Directory to resolve project from |
| `.usage.list` | StoragePath | cwd | Scope anchor path (implemented) |
| `.usage.aggregate` | StoragePath | cwd | Scope anchor path — identical role to `.usage.list` (implemented) |
| `.usage.price` | StoragePath | cwd | Project selector for default conversation resolution when `session_ids::` is omitted — not a scope anchor (implemented) |
| `.session.locate` | StoragePath | cwd | Base directory whose storage holds the session file (canonicalized before encoding) |

**Purpose:** Provides a path context appropriate to each command. In `.project.exists`, `.project.locate`, `.session_dir.locate`, `.session_dir.ensure`, and `.session.locate`, it is a filesystem path to process. Path-substring filtering of projects is a separate parameter, `.project.list`'s [`filter::`](29_filter.md). In `.storage.show` and `.storage.count`, it overrides the storage root entirely. In `.project.list`, `.session.search`, `.session.show`, `.session.export`, [`.usage.list`](../command/13_usage_list.md), and [`.usage.aggregate`](../command/14_usage_aggregate.md), it anchors the scope discovery when paired with `scope::` (all six implemented). In [`.usage.price`](../command/15_usage_price.md), it selects the project whose most recent session becomes the default conversation when `session_ids::` is omitted — a project-selector role like `.session.tail`'s, not a scope anchor (`.usage.price` registers no `scope::`).

**Examples:**
```bash
# .storage.show: storage root override
.storage.show path::~/.claude/

# .project.exists: directory check
.project.exists path::/home/user/project

# .project.locate: storage path computation
.project.locate path::/home/user/project

# .session_dir.locate / .session_dir.ensure: base directory (cwd when omitted)
.session_dir.locate path::/home/user/project
.session_dir.ensure path::/home/user/project

# .project.list: scope anchor (one of six commands implementing this role)
.project.list scope::under path::/home/alice/projects

# .session.search / .session.show / .session.export: scope anchor for scope::-resolved lookups
.session.search query::error scope::under path::/home/alice/projects
.session.show session_id::abc123 scope::under path::/home/alice/projects
.session.export session_id::abc123 output::out.md scope::under path::/home/alice/projects

# .storage.count: storage root override (not a scope anchor — .storage.count narrows via scope:: alone)
.storage.count path::/alt/storage/root

# .session.tail: directory to resolve project from
.session.tail path::/home/alice/projects/my-app

# .usage.aggregate: scope anchor, identical role to .usage.list
.usage.aggregate scope::under path::/home/alice/projects
```

**Group (scope anchor context):** [Scope Configuration](../param_group/05_scope_configuration.md) — `path::` acts as the scope anchor paired with `scope::` in `.project.list`, `.session.search`, `.session.show`, `.session.export`, [`.usage.list`](../command/13_usage_list.md), and [`.usage.aggregate`](../command/14_usage_aggregate.md) (all implemented). `.storage.count` is a Partial member of this group via `scope::` alone — its own `path::` keeps a separate storage-root-override role, not the anchor role. `path::`'s role in `.storage.show`, `.project.exists`, `.project.locate`, `.session_dir.locate`, and `.session_dir.ensure` is independent and not part of this group.

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| [`StoragePath`](../type/10_storage_path.md) | String (filesystem path) | String | Filesystem path; `~` expansion supported |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 5 | [Scope Configuration](../param_group/05_scope_configuration.md) | Partial — anchor role implemented via `.project.list`, `.session.search`, `.session.show`, `.session.export`, `.usage.list`, `.usage.aggregate` | `scope::` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 1 | [`.storage.show`](../command/01_storage_show.md) | `~/.claude/` | Storage root override |
| 4 | [`.storage.count`](../command/04_storage_count.md) | `~/.claude/` | Storage root override, not a scope anchor — `.storage.count` narrows via `scope::` alone |
| 5 | [`.session.search`](../command/05_session_search.md) | cwd | Scope anchor path — implemented |
| 6 | [`.session.export`](../command/06_session_export.md) | cwd | Scope anchor path — implemented |
| 7 | [`.project.list`](../command/07_project_list.md) | cwd | Scope anchor path — implemented |
| 8 | [`.project.locate`](../command/08_project_locate.md) | cwd | Directory to compute storage path for |
| 9 | [`.project.exists`](../command/09_project_exists.md) | cwd | Directory to check for history |
| 10 | [`.session_dir.locate`](../command/10_session_dir_locate.md) | cwd | Base directory |
| 11 | [`.session_dir.ensure`](../command/11_session_dir_ensure.md) | cwd | Base directory |
| 12 | [`.session.tail`](../command/12_session_tail.md) | cwd | Directory to resolve project from |
| 13 | [`.usage.list`](../command/13_usage_list.md) | cwd | Scope anchor path — implemented |
| 14 | [`.usage.aggregate`](../command/14_usage_aggregate.md) | cwd | Scope anchor path — implemented |
| 15 | [`.usage.price`](../command/15_usage_price.md) | cwd | Project selector for default conversation resolution (no `scope::` pairing) |
| 16 | [`.session.locate`](../command/16_session_locate.md) | cwd | Base directory whose storage holds the session file |
| 17 | [`.session.show`](../command/17_session_show.md) | cwd | Scope anchor path — implemented |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
| 3 | [Export Session for Review](../user_story/003_export_session_for_review.md) | developer |
| 4 | [Query Storage Programmatically](../user_story/004_query_storage_programmatically.md) | developer |
| 5 | [Resume Claude Session](../user_story/005_resume_claude_session.md) | developer |
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
