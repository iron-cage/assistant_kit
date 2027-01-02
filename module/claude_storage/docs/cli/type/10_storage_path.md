# Type :: 10. `StoragePath`

<!-- BUG-658 — every command that reads a `StoragePath` rejects an empty or spaces-only path as documented -->

### Scope

- **Purpose**: Specify the `StoragePath` semantic type.
- **Responsibility**: Validation rules, fundamental type, and parameter mapping for `StoragePath`.
- **In Scope**: Parsing rules, valid/invalid values, error messages.
- **Out of Scope**: Parameter usage (→ `param/`), command context (→ `command/`).

**Purpose:** Filesystem path string for storage operations. Accepts both absolute and `~`-prefixed paths.

**Fundamental Type:** Wrapper around string (filesystem path)

**Constants:**
- DEFAULT_ROOT = `~/.claude/` (for `.storage.show`)
- DEFAULT_CWD = current working directory (for `.project.exists`, `.project.list`)

**Constraints:**
- Non-empty string; spaces only counts as empty, while a path's own spaces are kept
- `~` prefix is shell-expanded to the home directory
- Parent directory must exist for write operations (`output::`)
- Error on empty or spaces only: `"path must be non-empty"`

**Parsing:**
```
Validate and normalize path:
  Input: "/absolute/path"   → StoragePath("/absolute/path")
  Input: "~/relative/path"  → StoragePath(expand("~/relative/path"))
  Input: "relative/path"    → StoragePath(relative/path)
  Input: ""                 → Error("path must be non-empty")
  Input: "   "              → Error("path must be non-empty")
```

**Methods:**
- `get() -> string` — Raw path string
- `expanded() -> string` — Returns path with `~` expanded
- `exists() -> boolean` — True when path exists on filesystem

**Commands:** `.storage.show`, `.session.show`, `.storage.count`, `.session.search`, `.project.list`, `.project.locate`, `.project.exists`, `.session_dir.locate`, `.session_dir.ensure`, `.session.tail`, `.usage.list`, `.usage.aggregate`, `.usage.price`, `.session.locate` (via `path::`); `.session.export` (via both `output::` and `path::`)

### Referenced Commands

| # | Command | Via Parameter |
|---|---------|---------------|
| 1 | [`.storage.show`](../command/01_storage_show.md) | `path::` |
| 4 | [`.storage.count`](../command/04_storage_count.md) | `path::` |
| 5 | [`.session.search`](../command/05_session_search.md) | `path::` |
| 6 | [`.session.export`](../command/06_session_export.md) | `output::`, `path::` |
| 7 | [`.project.list`](../command/07_project_list.md) | `path::` |
| 8 | [`.project.locate`](../command/08_project_locate.md) | `path::` |
| 9 | [`.project.exists`](../command/09_project_exists.md) | `path::` |
| 10 | [`.session_dir.locate`](../command/10_session_dir_locate.md) | `path::` |
| 11 | [`.session_dir.ensure`](../command/11_session_dir_ensure.md) | `path::` |
| 12 | [`.session.tail`](../command/12_session_tail.md) | `path::` |
| 13 | [`.usage.list`](../command/13_usage_list.md) | `path::` |
| 14 | [`.usage.aggregate`](../command/14_usage_aggregate.md) | `path::` |
| 15 | [`.usage.price`](../command/15_usage_price.md) | `path::` |
| 16 | [`.session.locate`](../command/16_session_locate.md) | `path::` |
| 17 | [`.session.show`](../command/17_session_show.md) | `path::` |

### Referenced Parameters

| # | Parameter | Commands |
|---|-----------|----------|
| 8 | [`output::`](../param/08_output.md) | 1 |
| 9 | [`path::`](../param/09_path.md) | 15 |
