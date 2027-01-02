# Type :: 5. `ProjectId`

<!-- BUG-658 — every command that reads a `ProjectId` rejects an empty or spaces-only value as documented -->
<!-- BUG-661 — the message for a project that doesn't exist -->

### Scope

- **Purpose**: Specify the `ProjectId` semantic type.
- **Responsibility**: Validation rules, fundamental type, and parameter mapping for `ProjectId`.
- **In Scope**: Parsing rules, valid/invalid values, error messages.
- **Out of Scope**: Parameter usage (→ `param/`), command context (→ `command/`).

**Purpose:** Multi-format project identifier. Claude Code uses different naming schemes for projects; this type accepts all of them and resolves to the internal path-encoded key.

**Fundamental Type:** Wrapper around string (multi-format)

**Constants:**
- DEFAULT = current working directory (resolved at runtime)

**Accepted Formats:**
- Absolute path: `/home/alice/projects/my-app`
- Path-encoded ID: `-home-alice-projects-my-app`
- UUID: `feed0001-0000-4000-8000-000000000001`
- Debug form, as the removed `.list` printed it: `Path("/home/alice/projects/my-app")`

**Constraints:**
- Non-empty string; spaces only counts as empty: `"project must be non-empty"`
- Error if project not found after resolution: `"Failed to load project {value}: Project not found: {dir}"`, naming the value as given;
  `{dir}` is the directory looked for under `projects/`

**Parsing:**
```
Detect format and resolve to internal key:
  Input empty or spaces   → Error("project must be non-empty")
  Input starts with "/"  → treat as absolute path, encode to path ID
  Input starts with "-"  → treat as path-encoded ID directly
  Input is UUID pattern  → treat as UUID project name
  Input starts with "Path(" → extract path from Path(...) form, encode
  Resolve → Error("Failed to load project {input}: Project not found: {dir}") if not in storage
```

**Methods:**
- `get() -> string` — Raw input value
- `path_encoded() -> string` — Resolved path-encoded form
- `is_uuid() -> boolean` — True when project uses UUID naming

**Commands:** `.project.show`, `.session.show`, `.storage.count`, `.session.search`, `.session.export`, `.project.list`

### Referenced Commands

| # | Command | Via Parameter |
|---|---------|---------------|
| 3 | [`.project.show`](../command/03_project_show.md) | `project::` |
| 4 | [`.storage.count`](../command/04_storage_count.md) | `project::` |
| 5 | [`.session.search`](../command/05_session_search.md) | `project::` |
| 6 | [`.session.export`](../command/06_session_export.md) | `project::` |
| 7 | [`.project.list`](../command/07_project_list.md) | `project::` |
| 17 | [`.session.show`](../command/17_session_show.md) | `project::` |

### Referenced Parameters

| # | Parameter | Commands |
|---|-----------|----------|
| 10 | [`project::`](../param/10_project.md) | 6 |
