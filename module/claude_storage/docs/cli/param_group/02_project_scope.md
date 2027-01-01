# Parameter Group :: 2. Project Scope

### Scope

- **Purpose**: Specify the Project Scope parameter group.
- **Responsibility**: Member parameters, coherence semantics, and command usage for Project Scope.
- **In Scope**: Group membership, shared behavior, command interactions.
- **Out of Scope**: Individual parameter specs (→ `param/`), type constraints (→ `type/`).

**Parameters:** `project::`

**Pattern:** Project-level scope restriction

**Purpose:** Restricts an operation to a specific project, identified by multiple accepted formats.

**Used By:** `.project.show`, `.session.show`, `.storage.count`, `.session.search`, `.session.export`, `.project.list` (6 commands total) — `.project.list` uses `project::` to pin the `ids::` scripting path (see [`../param/31_ids.md`](../param/31_ids.md))

**Semantic Coherence Test:**
- "Does `project::` control which project is operated on?" → YES

**Why NOT `path::`:**
- `path::` anchors scope discovery or names a directory to process — it sets where a lookup starts, not which single project is the scope
- The path-substring filter on project listings, once the removed `.list`'s `path::`, is now `.project.list`'s [`filter::`](../param/29_filter.md) — also a different semantic purpose from `project::`'s scope pin

**Why NOT `session_id::`:**
- `session_id::` identifies a session within a project, not the project itself
- Different semantic level: sub-project identifier vs project identifier

**Parameter Details:**

| Parameter | Type | Description | Default |
|-----------|------|-------------|---------|
| `project::` | [`ProjectId`](../type/05_project_id.md) | Project identifier (path, encoded ID, UUID, or Path(...) form) | current dir |

**Accepted formats:**
```bash
project::/home/alice/projects/my-app         # Absolute path
project::-home-alice-projects-my-app         # Path-encoded ID
project::feed0001-0000-4000-8000-000000000001  # UUID
project::Path("/home/alice/projects/my-app") # Debug form, as the removed .list printed it
```

### Referenced Commands

| # | Command | Membership | Excluded Params |
|---|---------|------------|-----------------|
| 3 | [`.project.show`](../command/03_project_show.md) | Full | — |
| 4 | [`.storage.count`](../command/04_storage_count.md) | Full | — |
| 5 | [`.session.search`](../command/05_session_search.md) | Full | — |
| 6 | [`.session.export`](../command/06_session_export.md) | Full | — |
| 7 | [`.project.list`](../command/07_project_list.md) | Full | — |
| 17 | [`.session.show`](../command/17_session_show.md) | Full | — |

### Referenced Parameters

| # | Parameter | Type | Default | Role in Group |
|---|-----------|------|---------|---------------|
| 10 | [`project::`](../param/10_project.md) | [`ProjectId`](../type/05_project_id.md) | current dir | Project scope pin |

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
