# Commands

<!-- BUG-649 — `.session.tail`'s parameter count gains `session_id::` -->
<!-- BUG-668 — `.session.tail`'s parameter count gains `show_results::` -->

### Scope

- **Purpose**: Document all CLI commands for the `claude_storage` binary.
- **Responsibility**: Per-command detail pages with full parameter tables and cross-refs.
- **In Scope**: All 16 registered commands with syntax, parameters, examples, and exit codes.
- **Out of Scope**: Parameter definitions (→ `param/`), type constraints (→ `type/`), parameter groups (→ `param_group/`).

All commands for the `claude_storage` CLI. Every command is named `.subject.verb` under one of five subjects — `storage`, `project`, `session`, `session_dir`, `usage` — and a bare subject token (`claude_storage .session`) prints that subject's commands. Parameters use `param::value` syntax. All commands are read-only except `.session_dir.ensure`, which creates the session working directory on disk.

A **Shortcut** is a one-word alias for exactly one canonical command, with byte-identical output (`claude_storage .tail` ≡ `claude_storage .session.tail`). Shortcuts appear only in the table below, on each command's own page, and in help output; every other doc and example uses the canonical name.

See [param/readme.md](../param/readme.md) for full parameter specs and [type/readme.md](../type/readme.md) for type definitions.

### Responsibility Table

| File | Responsibility |
|------|----------------|
| `procedure.md` | Add, update, and remove command doc instances |
| `01_storage_show.md` | .storage.show — storage overview and statistics |
| `03_project_show.md` | .project.show — project overview with the latest session's tail |
| `04_storage_count.md` | .storage.count — fast counting of items |
| `05_session_search.md` | .session.search — search session content by query |
| `06_session_export.md` | .session.export — export session to file |
| `07_project_list.md` | .project.list — scoped project list with conversation grouping |
| `08_project_locate.md` | .project.locate — compute Claude storage path for a directory |
| `09_project_exists.md` | .project.exists — check conversation history exists |
| `10_session_dir_locate.md` | .session_dir.locate — compute session working directory path |
| `11_session_dir_ensure.md` | .session_dir.ensure — ensure session directory exists |
| `12_session_tail.md` | .session.tail — print last N conversation turns for current directory |
| `13_usage_list.md` | .usage.list — per-session usage table (turns/tokens/cache/duration/dir) |
| `14_usage_aggregate.md` | .usage.aggregate — grouped/filtered/sorted/projected token-usage table |
| `15_usage_price.md` | .usage.price — per-conversation cost table with agent fold-in |
| `16_session_locate.md` | .session.locate — resolve a session's absolute transcript file path |
| `17_session_show.md` | .session.show — display one session's entries |

### Commands Table

| # | Command | Shortcut | Purpose | Params | Example |
|---|---------|----------|---------|--------|---------|
| 1 | [`.storage.show`](01_storage_show.md) | `.status` | Show storage overview and statistics | 2 | `claude_storage .storage.show` |
| 3 | [`.project.show`](03_project_show.md) | `.show` | Show a project overview: summary plus the latest session's tail | 6 | `claude_storage .project.show` |
| 4 | [`.storage.count`](04_storage_count.md) | `.count` | Fast counting of items | 5 | `claude_storage .storage.count` |
| 5 | [`.session.search`](05_session_search.md) | `.search` | Search session content by query | 7 | `claude_storage .session.search query::QUERY` |
| 6 | [`.session.export`](06_session_export.md) | — | Export session to file | 6 | `claude_storage .session.export session_id::ID output::PATH` |
| 7 | [`.project.list`](07_project_list.md) | `.projects` | Scoped project list with per-project conversation listing | 16 | `claude_storage .project.list` |
| 8 | [`.project.locate`](08_project_locate.md) | — | Compute Claude storage path for a directory | 2 | `claude_storage .project.locate` |
| 9 | [`.project.exists`](09_project_exists.md) | — | Check conversation history exists (exits 1 when absent) | 2 | `claude_storage .project.exists` |
| 10 | [`.session_dir.locate`](10_session_dir_locate.md) | — | Compute session working directory path | 2 | `claude_storage .session_dir.locate` |
| 11 | [`.session_dir.ensure`](11_session_dir_ensure.md) | — | Ensure session directory exists, report resume strategy | 3 | `claude_storage .session_dir.ensure` |
| 12 | [`.session.tail`](12_session_tail.md) | `.tail` | Print last N conversation turns for current directory | 9 | `claude_storage .session.tail` |
| 13 | [`.usage.list`](13_usage_list.md) | — | Per-session usage table — turns, tokens, cache, duration, dir | 4 | `claude_storage .usage.list` |
| 14 | [`.usage.aggregate`](14_usage_aggregate.md) | `.rollup` | Grouped/filtered/sorted/projected token-usage table | 9 | `claude_storage .usage.aggregate` |
| 15 | [`.usage.price`](15_usage_price.md) | `.cost` | Per-conversation cost table with agent sessions folded in | 3 | `claude_storage .usage.price` |
| 16 | [`.session.locate`](16_session_locate.md) | — | Resolve a session's absolute transcript file path | 4 | `claude_storage .session.locate` |
| 17 | [`.session.show`](17_session_show.md) | — | Display one session's entries | 10 | `claude_storage .session.show session_id::ID` |

**Total:** 16 commands registered, 8 with a shortcut. #2 is reserved: it belonged to `.list`, removed once `.project.list` absorbed its capabilities (see [`../command_group/readme.md`](../command_group/readme.md) § Command Removal).
