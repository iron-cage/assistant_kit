# Command :: 17. `.session.show`

<!-- BUG-652 — the header's entry count and `index::`'s range count different units (unit undecided) -->
<!-- BUG-661 — the show routines share `parse_projection()` and `load_project_for_param()` -->
<!-- BUG-664 — its source citations name an item and its file, not a line -->
<!-- BUG-665 — the Exit line gives 2 for a storage read error -->
<!-- BUG-668 — Output Control's excluded params gain `show_results::` -->

### Scope

- **Purpose**: Specify the `.session.show` CLI command.
- **Responsibility**: Syntax, parameters, exit codes, and examples for `.session.show`.
- **In Scope**: Invocation syntax, accepted parameters, output structure, error conditions.
- **Out of Scope**: Parameter definitions (→ `param/`), type constraints (→ `type/`), the project overview (→ [`.project.show`](03_project_show.md)).

Display one session's entries. Without `project::`, the session is looked up in the `scope::`-resolved projects (default `local` — the current project and all its topic variants, e.g. `--commit`, `--default-topic`); with `project::`, in that project only. Use this when you need the content of one conversation; for a quick-glance summary of a project's activity use [`.project.show`](03_project_show.md).

**Parameters:** `session_id::`, `project::`, `show_entries::`, `show_metadata::`, `show_stat::`, `show_tokens::`, `scope::`, `path::`, `fields::`, `index::`

`scope::` (default `local`) and `path::` (default cwd) narrow the session lookup when `project::` is not given (see [Scope Configuration](../param_group/05_scope_configuration.md)) — `local` reproduces the original cwd-project-and-topic-variants lookup exactly. An explicit `project::` makes both a no-op.

`fields::` (default: unset) and `index::` (default: unset) give attribute-level projection and single-message selection over the session's entries (see [`fields::`](../param/32_fields.md), [`index::`](../param/33_index.md)). `fields::` swaps the default chat-log content format for an explicit field-by-field block naming exactly the requested attributes (any of 18 canonical names, or `all` for every attribute the entry carries, including ones the default view never shows — `parent_uuid`, `cwd`, `version`, `git_branch`, user thinking-settings `thinking_level`/`thinking_disabled`, tool-call IDs and full input, successful tool results, thinking signatures). `index::` narrows the session's entries down to exactly the message at that 1-based position. Both are purely additive — omitting them leaves every mode's default rendering unchanged in content. `fields::`/`index::` have no effect on the `show_metadata::1` summary block itself, only on any per-entry rendering it includes.

**Exit:** `0` success | `1` error (missing or blank `session_id::`, invalid arguments, or session not found) | `2` storage read error

**Syntax:**
```bash
claude_storage .session.show session_id::ID
claude_storage .session.show session_id::ID [show_metadata::1] [show_entries::1] [show_tokens::1]
claude_storage .session.show session_id::ID project::PROJECT
claude_storage .session.show session_id::ID [scope::SCOPE] [path::PATH]
claude_storage .session.show session_id::ID fields::FIELD[,FIELD...]|all [index::N]
```

**Parameters:**

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `session_id::` | [`SessionId`](../type/09_session_id.md) | required | — | Session to display (full ID or unique prefix) |
| `project::` | [`ProjectId`](../type/05_project_id.md) | optional | — | Project to look the session up in; when given, `scope::`/`path::` are ignored |
| `show_entries::` | Boolean | optional | `0` | In metadata mode, append a raw UUID/type/timestamp entries list; no effect in content mode |
| `show_metadata::` | Boolean | optional | `0` | Show metadata only (suppresses content) |
| `show_stat::` | Boolean | optional | `0` | Accepted for backward compatibility; no effect on output |
| `show_tokens::` | Boolean | optional | `0` | Include token usage section |
| `scope::` | [`ScopeValue`](../type/07_scope_value.md) | optional | `local` | Project search boundary when `project::` is not given |
| `path::` | [`StoragePath`](../type/10_storage_path.md) | optional | current dir | Anchor path for `scope::` resolution |
| `fields::` | [`FieldSelector`](../type/15_field_selector.md) | optional | — | Attribute-projection field list (18 canonical names, or `all`); switches per-entry rendering from chat-log content to an explicit field block |
| `index::` | Integer | optional | — | 1-based position narrowing the session's entries to exactly one message |

`session_id::` belongs to the [Session Identification](../param_group/03_session_identification.md) group and `project::` to [Project Scope](../param_group/02_project_scope.md). `scope::` and `path::` belong to the [Scope Configuration group](../param_group/05_scope_configuration.md) and narrow the session lookup as described above when `project::` is not given. `show_stat::` and `show_tokens::` belong to the [Output Control group](../param_group/01_output_control.md). `show_entries::`, `show_metadata::`, `fields::`, and `index::` are not members of a parameter group.

**Algorithm (5 steps):**
1. Parse and validate parameters — reject a missing or whitespace-only `session_id::`; validate `fields::` tokens against the canonical vocabulary and `index::` as a positive integer (see [`FieldSelector`](../type/15_field_selector.md))
2. Resolve where to look — the project `project::` names (`scope::`/`path::` ignored), else the `scope::`-resolved projects anchored at `path::` (default `local`, reproducing the cwd-project-and-topic-variants lookup)
3. Find the session — prefix matching for partial UUIDs (Git-style 8-char prefix); the first project holding a match wins
4. Format the output — metadata mode (`show_metadata::1`: structured fields, optionally + raw entries list via `show_entries::1`) or content mode (default: key:val attribute block, then the full conversation chat-log); `show_stat::1` has no effect; token usage appended via `show_tokens::1`
5. Apply `fields::`/`index::` projection to the entry rendering — `index::N` narrows the entries to position `N` (1-based); `fields::` replaces that rendering with an explicit field-by-field block for exactly the requested attributes, `all` covering every attribute the entry carries. Both are no-ops when omitted.

**Examples:**
```bash
# Show a session — searches the current project and its topic variants (scope::local, the default)
claude_storage .session.show session_id::-default_topic

# Show session metadata only (no content)
claude_storage .session.show session_id::abc123 show_metadata::1

# Show a session in a specific project only (skips scope::/path:: resolution)
claude_storage .session.show session_id::ID project::/path/to/project

# Show a session anywhere in storage (scope::global)
claude_storage .session.show session_id::abc123 scope::global

# Just the timestamp of every message in a session
claude_storage .session.show session_id::abc123 fields::timestamp

# Every attribute of one specific message (3rd in the session)
claude_storage .session.show session_id::abc123 fields::all index::3
```

**Notes:**
- `session_id::` is required — without it the command exits `1` naming the missing argument. The project overview that `.show` used to print when `session_id::` was absent is its own command now, [`.project.show`](03_project_show.md)
- Without `project::`, `scope::`-resolved projects are searched (default `local` — the current project and all its topic variants, reproducing the original lookup exactly); use `scope::global`/`under`/`relevant`/`around` with `path::` to broaden the search boundary. Supplying `project::` restricts lookup to one specific project and makes `scope::`/`path::` a no-op.
- `show_metadata::1` selects metadata-only mode; `show_entries::1` appends a raw UUID/type/timestamp entries list within that mode. It is a no-op in content mode (without `show_metadata::1`), which always shows full formatted entry content regardless.
- `show_stat::1` has no effect in either mode — both already show the equivalent counts and timestamp range unconditionally
- `session_id::` matches a leading prefix of the session ID, never a substring found elsewhere in the ID — a matching predicate shared with `.session.export`/`.session.search`/`.session.tail` that briefly matched substrings anywhere in the ID (risking a silent match on the wrong session) is fixed (BUG-490)
- `fields::` and `index::` compose: `index::` first narrows the session's entries to one message, then `fields::` (if also given) projects that one message's requested attributes; `fields::` alone projects every entry; `index::` alone narrows to one message still shown in its normal format (chat-log content, or one raw-list line under `show_entries::1`)
- `.session.show` and `.project.show` share their per-entry content formatter (`format_entry_content` in `src/cli/format.rs`), and `.session.tail` renders content blocks through the same renderer — the middot-punctuation and color conventions described in [`../readme.md` § Local Style Conventions](../readme.md) apply to all three identically; `.project.list` and every other command keep their own independent output punctuation, unaffected by this convention
- Chat-log mode suppresses successful `tool_result` blocks, which shows what was asked rather than what came back. When that leaves an entry with nothing to print — typically a user record holding only tool results — the body reads `↳ tool result` rather than nothing: a header standing over a blank line costs two lines, says nothing, and gives the reader no way to tell an empty entry from a broken one. `.session.tail` has no equivalent case, since it folds each result onto the `⚙` line of the call it answers and drops turns that render nothing (see [`12_session_tail.md` § Turn Grouping](12_session_tail.md))

### Referenced Parameter Groups

| # | Group | Membership | Excluded Params |
|---|-------|------------|-----------------|
| 1 | [Output Control](../param_group/01_output_control.md) | Partial | `show_tree::`, `show_topic::`, `show_results::` |
| 2 | [Project Scope](../param_group/02_project_scope.md) | Full | — |
| 3 | [Session Identification](../param_group/03_session_identification.md) | Full | — |
| 5 | [Scope Configuration](../param_group/05_scope_configuration.md) | Full | — |

### Referenced Parameters

| # | Parameter | Type | Required |
|---|-----------|------|----------|
| 3 | [`show_entries::`](../param/03_entries.md) | Boolean | optional |
| 6 | [`show_metadata::`](../param/06_metadata.md) | Boolean | optional |
| 9 | [`path::`](../param/09_path.md) | [`StoragePath`](../type/10_storage_path.md) | optional |
| 10 | [`project::`](../param/10_project.md) | [`ProjectId`](../type/05_project_id.md) | optional |
| 12 | [`scope::`](../param/12_scope.md) | [`ScopeValue`](../type/07_scope_value.md) | optional |
| 14 | [`session_id::`](../param/14_session_id.md) | [`SessionId`](../type/09_session_id.md) | required |
| 19 | [`show_stat::`](../param/19_show_stat.md) | Boolean | optional |
| 23 | [`show_tokens::`](../param/23_show_tokens.md) | Boolean | optional |
| 32 | [`fields::`](../param/32_fields.md) | [`FieldSelector`](../type/15_field_selector.md) | optional |
| 33 | [`index::`](../param/33_index.md) | Integer | optional |

### Referenced Command Group

Singleton group 17. This command was added by splitting `.show` by subject under the `.subject.verb` naming rule (`l0_gov.rulebook.md § CV034`), so the mandatory pre-addition Representation Absorption Test was run against its three nearest commands under the strict [command_group](../command_group/readme.md) identity test (same dispatch function, same parameter set) — it qualifies with none:

- **`.project.show`** — the other half of the former `.show`. `session_show_routine()` (`src/cli/show.rs`) and `project_show_routine()` (`src/cli/show.rs`) never call each other; they share only private helpers (`parse_projection()`, `load_project_for_param()`), ordinary code reuse rather than command identity (fails criterion 1). Parameter sets overlap on `project::`, `show_entries::`, `fields::`, and `index::` only (fails criterion 2). Command Group Minimization outcome: **(2) Keep separate, documented** — re-absorbing either half as a Preset of the other would bring back the two-subject overload the split removed, with `session_id::` once again a mode switch instead of a required identifier.
- **`.session.export`** — the same session lookup: required `session_id::`, then `project::`, else `scope::` (default `local`) resolved from `path::` through the shared `resolve_scoped_projects()`. But `export_routine()` (`src/cli/export.rs`) and `session_show_routine()` never call each other (fails criterion 1), and the parameter sets diverge beyond the lookup — `format::`/`output::` exist only on `.session.export`, the `show_*`/`fields::`/`index::` display controls only here (fails criterion 2). Command Group Minimization outcome: **(2) Keep separate, documented** — one writes a whole session to a file in a chosen format, the other renders it to stdout with display controls; a shared Preset would couple two output contracts.
- **`.session.tail`** — `tail_routine()` (`src/cli/tail.rs`) has zero cross-calls with `session_show_routine()`; they share only the content-block renderer in `src/cli/format.rs` (fails criterion 1). Parameter sets overlap on `path::`, `fields::`, and `index::`, and `path::` is a false cognate: here it anchors `scope::` resolution via `resolve_scoped_projects()`, while `.session.tail`'s `path::` selects a project directly via `resolve_path_parameter()`, and `.session.tail` has no `scope::` at all (fails criterion 2). Command Group Minimization outcome: **(2) Keep separate, documented** — the `path::` role divergence is load-bearing.

See [`../command_group/readme.md`](../command_group/readme.md) Evaluated, Not Qualifying for the full analysis.

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
