# Command :: 3. `.project.show`

<!-- BUG-661 — the show routines share `parse_projection()` and `load_project_for_param()` -->
<!-- BUG-664 — its source citations name an item and its file, not a line -->
<!-- BUG-665 — the Exit line gives 2 for a storage read error -->
<!-- BUG-666 — the scan skips, with a warning, a project or session it can't read -->

### Scope

- **Purpose**: Specify the `.project.show` CLI command.
- **Responsibility**: Syntax, parameters, exit codes, and examples for `.project.show`.
- **In Scope**: Invocation syntax, accepted parameters, output structure, error conditions.
- **Out of Scope**: Parameter definitions (→ `param/`), type constraints (→ `type/`), one session's entries (→ [`.session.show`](17_session_show.md)).

Show a project overview: a compact summary block — session counts, total entries, timestamp range — followed by the last `last::` messages (default `10`) from the project's most-recently-active session. Resolves to the current directory's project unless `project::` names another; pass `detail::sessions` to also enumerate every session. Use this for a quick-glance summary of a project's activity; for one session's full content use [`.session.show`](17_session_show.md).

**Shortcut:** `.show`

**Parameters:** `project::`, `show_entries::`, `last::`, `detail::`, `fields::`, `index::`

`detail::` (default `projects`) and `last::` (default `10`) shape the overview (see [`detail::`](../param/30_detail.md), [`last::`](../param/25_last.md)). `detail::projects` shows the summary block and last `last::` messages only; `detail::sessions` additionally appends the full per-session list. `last::0` shows all messages from the most-recently-active session instead of capping at 10.

`fields::` (default: unset) and `index::` (default: unset) give attribute-level projection and single-message selection within the `last::`-windowed tail (see [`fields::`](../param/32_fields.md), [`index::`](../param/33_index.md)). `fields::` swaps the default chat-log content format for an explicit field-by-field block naming exactly the requested attributes (any of 18 canonical names, or `all` for every attribute the entry carries, including ones the default view never shows — `parent_uuid`, `cwd`, `version`, `git_branch`, user thinking-settings `thinking_level`/`thinking_disabled`, tool-call IDs and full input, successful tool results, thinking signatures). `index::` narrows the windowed slice down to exactly the message at that 1-based position. Both are purely additive — omitting them leaves the default rendering unchanged in content, and neither affects the summary block itself.

**Exit:** `0` success | `1` error (invalid arguments, or no project in cwd) | `2` storage read error

**Syntax:**
```bash
claude_storage .project.show
claude_storage .project.show project::PROJECT
claude_storage .project.show [project::PROJECT] [detail::sessions] [last::N]
claude_storage .project.show [last::N] fields::FIELD[,FIELD...]|all [index::N]
```

**Parameters:**

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `project::` | [`ProjectId`](../type/05_project_id.md) | optional | current dir | Project to show |
| `show_entries::` | Boolean | optional | `0` | Render the tail window as a raw index/type/uuid/timestamp list instead of formatted content |
| `last::` (alias `l::`) | Integer | optional | `10` | Trailing messages shown from the most-recently-active session (`0` = all) |
| `detail::` | [`DetailLevel`](../type/14_detail_level.md) | optional | `projects` | Overview verbosity: summary only, or also enumerate every session |
| `fields::` | [`FieldSelector`](../type/15_field_selector.md) | optional | — | Attribute-projection field list (18 canonical names, or `all`); switches per-entry rendering from chat-log content to an explicit field block |
| `index::` | Integer | optional | — | 1-based position narrowing the tail window to exactly one message |

`project::` belongs to the [Project Scope](../param_group/02_project_scope.md) group. `show_entries::`, `detail::`, `last::`, `fields::`, and `index::` are not members of a parameter group (see their own param pages for per-command defaults).

**Algorithm (5 steps):**
1. Parse and validate parameters — validate `fields::` tokens against the canonical vocabulary and `index::` as a positive integer (see [`FieldSelector`](../type/15_field_selector.md)), `last::` as non-negative, and `detail::` as `projects`|`sessions` — all before any storage access
2. Resolve the project — the one `project::` names, else the current directory's project
3. Load the project's sessions and find the most-recently-active one; a session it can't read is skipped, with a warning
4. Format the overview — compact key:val summary block (path, storage dir, session counts, total entries, first/last timestamp) followed by the last `last::` messages (default `10`) from the most-recently-active session; `show_entries::1` renders that window as a raw index/type/uuid/timestamp list instead of formatted content; `detail::sessions` additionally appends the full per-session list (default `detail::projects` omits it)
5. Apply `fields::`/`index::` projection to the tail window — `index::N` narrows it to position `N` (1-based, counted after `last::` windowing); `fields::` replaces that rendering with an explicit field-by-field block for exactly the requested attributes, `all` covering every attribute the entry carries. Both are no-ops when omitted.

**Examples:**
```bash
# Show the current project's overview (summary + last 10 messages)
claude_storage .project.show

# Show a specific project's overview with the full session list
claude_storage .project.show project::/path/to/project detail::sessions

# Show the last 25 messages instead of the default 10
claude_storage .project.show last::25

# Same, using the `l::` alias
claude_storage .project.show l::25

# Just the timestamp of each message in the tail window
claude_storage .project.show fields::timestamp

# Every attribute of the 3rd message in the tail window
claude_storage .project.show fields::all index::3
```

**Notes:**
- Resolves to the current directory's project unless `project::` names another; exits with `1` if cwd has no project in storage
- Defaults to `detail::projects` (summary block + last `last::` messages only, `last::` default `10`) rather than enumerating every session; pass `detail::sessions` to also list every session, or `last::0` to show all messages from the most-recently-active session instead of capping at 10
- `show_entries::1` renders the `last::`-windowed message view as a raw index/type/uuid/timestamp list instead of formatted content
- A session file containing a malformed JSONL line no longer breaks the overview (BUG-489): the corrupted line is skipped and the rest of the session's stats are computed normally. Before the fix, one bad line in one session's file could abort the entire project overview, not just that session's own row.
- `fields::` and `index::` compose: `index::` first narrows the tail window to one message, then `fields::` (if also given) projects that one message's requested attributes; `fields::` alone projects every message in the window; `index::` alone narrows to one message still shown in its normal format (chat-log content, or one raw-list line under `show_entries::1`)
- Message bodies render exactly as in [`.session.show`](17_session_show.md) — the same per-entry content formatter, with the same treatment of suppressed tool results (see its Notes)
- For one session's full content, metadata, or token usage, use [`.session.show`](17_session_show.md); this command has no `session_id::` and rejects it

### Referenced Parameter Groups

| # | Group | Membership | Excluded Params |
|---|-------|------------|-----------------|
| 2 | [Project Scope](../param_group/02_project_scope.md) | Full | — |

### Referenced Parameters

| # | Parameter | Type | Required |
|---|-----------|------|----------|
| 3 | [`show_entries::`](../param/03_entries.md) | Boolean | optional |
| 10 | [`project::`](../param/10_project.md) | [`ProjectId`](../type/05_project_id.md) | optional |
| 25 | [`last::`](../param/25_last.md) | Integer | optional |
| 30 | [`detail::`](../param/30_detail.md) | [`DetailLevel`](../type/14_detail_level.md) | optional |
| 32 | [`fields::`](../param/32_fields.md) | [`FieldSelector`](../type/15_field_selector.md) | optional |
| 33 | [`index::`](../param/33_index.md) | Integer | optional |

### Referenced Command Group

Singleton group 3, evaluated under the strict [command_group](../command_group/readme.md) identity test (same dispatch function, same parameter set) against its two nearest commands — qualifies with neither:

- **`.session.show`** — the other half of the former `.show`, split by subject under the `.subject.verb` naming rule. `project_show_routine()` (`src/cli/show.rs`) and `session_show_routine()` (`src/cli/show.rs`) never call each other; they share only private helpers (`parse_projection()`, `load_project_for_param()`), ordinary code reuse rather than command identity (fails criterion 1). Their parameter sets overlap on `project::`, `show_entries::`, `fields::`, and `index::` only — `last::`/`detail::` exist only here, `session_id::`/`show_metadata::`/`show_stat::`/`show_tokens::`/`scope::`/`path::` only on `.session.show` (fails criterion 2). Command Group Minimization outcome: **(2) Keep separate, documented** — re-absorbing either half as a Preset of the other would bring back the two-subject overload the split removed.
- **`.session.tail`** — `tail_routine()` (`src/cli/tail.rs`) has zero cross-calls with `project_show_routine()`. Both validate `last::` the same way — `parse_tail_count()`'s own doc comment says it mirrors `.session.tail`'s validation shape "independently" — and both render content blocks through the shared renderer in `src/cli/format.rs`, ordinary code reuse (fails criterion 1). Parameter sets overlap on `last::`, `fields::`, and `index::`; `project::`/`show_entries::`/`detail::` exist only here and `path::`/`topic::`/`full::`/`compact::` only on `.session.tail` (fails criterion 2). Command Group Minimization outcome: **(2) Keep separate, documented**.

See [`../command_group/readme.md`](../command_group/readme.md) Evaluated, Not Qualifying for the full analysis.

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
