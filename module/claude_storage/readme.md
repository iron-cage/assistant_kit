# claude_storage

<!-- BUG-660 — the exit codes a script can meet include 2 -->
<!-- BUG-668 — `agent::` and `live::` take a Boolean's other spellings too -->

CLI tool for exploring and analyzing Claude Code's filesystem-based conversation storage.

## Files

| File | Responsibility |
|------|----------------|
| `Cargo.toml` | Crate manifest: deps, features, build script |
| `build.rs` | Transforms YAML command definitions to static PHF registry |
| `unilang.commands.yaml` | Command definitions (16 commands) |
| `src/` | CLI pipeline, command routines, binary entry points |
| `tests/` | Integration and parameter validation tests |
| `docs/` | Behavioral requirements: features, CLI reference, operation docs |
| `examples/` | Usage examples for storage API |
| `changelog.md` | Notable changes by version |
| `license` | MIT license text (`license.workspace = true` in `Cargo.toml`) |
| `verb/` | Shell scripts for each `do` protocol verb. |

## overview

This crate provides a command-line interface for querying Claude Code's conversation storage at `~/.claude/`. It wraps the `claude_storage_core` library with an interactive REPL and one-shot command interface.

**v1.0 Status**: Core library (`claude_storage_core`) is production-ready with comprehensive validation (188 tests, production session parsing). CLI wrapper commands `.storage.show` and `.storage.count` are fully validated (as was `.list`, since consolidated into `.project.list`). For programmatic access or advanced usage, we recommend using the `claude_storage_core` library API directly (see "library api" section below).

**Extraction context**: This is the CLI-focused crate after extracting core library functionality to `claude_storage_core` (2025-11-29).

## installation

```bash
cargo install --path . --features cli
```

Or run directly:
```bash
cargo run --features cli
```

## usage

### repl mode (interactive)

```bash
cargo run --features cli
```

```text
> .storage.show
Storage: /home/user/.claude
Projects: 230 (UUID: 14, Path: 216)
Sessions: 7546 (Main: 1061, Agent: 6485)

> .storage.count target::projects
230

> exit
```

### one-shot mode (scripting)

```bash
# Get storage statistics
cargo run --features cli -- .storage.show

# Count projects
cargo run --features cli -- .storage.count target::projects

# List projects with filtering
cargo run --features cli -- .project.list scope::global filter::storage

# Show session details
cargo run --features cli -- .session.show session_id::abc123
```

## commands

### .storage.show

Show storage statistics (projects, sessions, entries, tokens).

**Parameters**:
- `path::{value}` (optional, default: `~/.claude/`) - Custom storage path
- `show_tokens::1` (optional, default: 0) - Show token usage statistics (triggers full JSONL parse — slow for large storage)

**Example**:
```bash
.storage.show show_tokens::1
```

### .project.show

Show a project overview: a summary block (session counts, total entries, timestamp range) followed by the last `last::` messages of the project's most-recently-active session. Resolves to the current directory's project unless `project::` names another.

**Parameters**:
- `project::{path-or-id}` (optional, default: current directory) - Project path or UUID
- `last::{n}` (optional, default: 10, alias `l::`) - Trailing messages from the most-recently-active session (0 = all)
- `detail::projects|sessions` (optional, default: projects) - Summary only, or also list every session
- `show_entries::1` (optional) - Render the tail window as a raw index/type/uuid/timestamp list instead of formatted content
- `index::{n}` (optional) - 1-based position narrowing the tail window to exactly one message
- `fields::{list}` (optional) - Attribute projection: comma-separated names from the 18 canonical fields, or `all`; switches per-entry rendering to an explicit field block

**Examples**:
```bash
# Show current directory project
cd /home/user/project
.project.show

# Another project, with every session listed
.project.show project::/home/user/other detail::sessions
```

### .session.show

Display one session with **conversation content by default** (REQ-011: Content-First Display).

**Parameters**:
- `session_id::{uuid-or-agent-id}` (required) - Session UUID (full or unique prefix) or agent-{hex}
- `project::{path-or-id}` (optional) - Project to look the session up in; when given, `scope::`/`path::` are ignored
- `show_entries::1` (optional) - Show all entries (backward compat with old UUID list format); only has an effect combined with `show_metadata::1`
- `show_metadata::1` (optional) - Show metadata only (old behavior, no conversation content)
- `show_stat::1` (optional) - Accepted for backward compatibility; has no effect (content mode already shows entry counts and timestamps unconditionally)
- `show_tokens::1` (optional) - Show token usage section
- `index::{n}` (optional) - 1-based position narrowing the session's entries to exactly one message
- `fields::{list}` (optional) - Attribute projection: comma-separated names from the 18 canonical fields, or `all`; switches per-entry rendering to an explicit field block
- `scope::{value}` (optional, default: local) - Project search boundary when `project::` is not given
- `path::{value}` (optional, default: current directory) - Base path for scope resolution when `project::` is not given

**Default Behavior**:
Shows actual conversation content in readable chat-log format. `session_id::` is the only parameter needed to read messages.

**Examples**:
```bash
# Show session with conversation content (default)
.session.show session_id::abc123

# Show session in different project
.session.show session_id::abc123 project::/home/user/project

# Metadata only (old behavior)
.session.show session_id::abc123 show_metadata::1

# Show token usage alongside metadata
.session.show session_id::abc123 show_metadata::1 show_tokens::1
```

**Content Format**:
```text
Session: feed0002... · 2893 entries
Path: /home/user/.claude/projects/-home-user-project/feed0002-....jsonl
Agent Session: false
Total Entries: 2893
User Entries: 1447
Assistant Entries: 1446
First Entry: 2025-12-01T08:15:23.000Z
Last Entry: 2025-12-02T09:57:00.000Z

2025-12-02 09:57 · User:
last 3 biig tasks solved in this context?

2025-12-02 09:57 · Assistant:
I'll analyze the recent conversation history...

**Recent Major Tasks Completed:**
1. **tree_fmt Standardization**
2. **Path Filter Bug Investigation**
3. **Test Suite Fixes**
```

### .storage.count

Fast counting operations (projects, sessions, entries).

**Parameters**:
- `target::projects|sessions|entries` (required)
- `project::{id}` (for sessions/entries)
- `session::{id}` (for entries)
- `scope::{value}` (optional, default: global) - Boundary for what gets counted under `target::projects` or `target::sessions` without `project::`
- `path::{value}` (optional, default: `~/.claude/`) - Custom storage root path

**Examples**:
```bash
.storage.count target::projects
.storage.count target::sessions project::-home-user-pro
.storage.count target::entries session::abc123
```

### .session.search

Search session content for query string.

**Parameters**:
- `query::{text}` (required) - Search query (case-insensitive by default)
- `project::{id}` (optional) - Limit search to specific project
- `session::{id}` (optional) - Limit search to specific session
- `case_sensitive::1` (optional) - Enable case-sensitive matching
- `entry_type::user|assistant` (optional) - Filter by entry type
- `scope::{value}` (optional, default: global) - Project search boundary when `project::` is not given
- `path::{value}` (optional, default: current directory) - Base path for scope resolution when `project::` is not given

**Examples**:
```bash
.session.search query::error
.session.search query::"session management" case_sensitive::1
.session.search query::implement project::-home-user-pro
```

### .session.export

Export session to file (markdown, JSON, or text).

**Parameters**:
- `session_id::{id}` (required) - Session ID to export
- `output::{path}` (required) - Output file path
- `format::markdown|json|text` (optional, default: markdown) - Export format
- `project::{id}` (optional) - Project ID if not in current directory
- `scope::{value}` (optional, default: local) - Project search boundary for source session lookup when `project::` is not given
- `path::{value}` (optional, default: current directory) - Base path for scope resolution when `project::` is not given

**Formats**:
- **markdown** (.md) - Human-readable with metadata and formatted entries
- **json** (.json) - Machine-readable structured format
- **text** (.txt) - Simple conversation transcript

**Examples**:
```bash
.session.export session_id::-default_topic output::conversation.md
.session.export session_id::abc123 format::json output::session.json
.session.export session_id::xyz789 format::text output::transcript.txt project::-home-user-pro
```

**Note**: Sessions may contain non-conversation metadata entries (queue-operation, summary) which are automatically skipped during export. Only conversation entries (user/assistant messages) are included in the exported output.

### .project.list

Scoped project list with per-project session aggregation.

**Parameters**:
- `scope::local|relevant|under|global|around` (optional, default: around) - Project discovery scope
- `path::{value}` (optional, default: current directory) - Base path for scope resolution; accepts `.`, `..`, `~`, `~/subdir`, relative and absolute paths
- `filter::{text}` (optional) - Filter resolved projects by decoded path substring (case-insensitive)
- `type::uuid|path|all` (optional) - Project naming filter
- `detail::projects|sessions` (optional, default: projects) - One line per project, or every session listed
- `session::{id}` (optional) - Filter sessions by ID substring (case-insensitive)
- `agent::0|1` (optional; `false`/`true` and `no`/`yes` work too) - Session type filter (0 = main only, 1 = agent only, unset = all)
- `min_entries::{n}` (optional) - Filter by minimum entry count
- `since_days::{n}` (optional) - Only sessions modified within the last N days (0 = last 24 hours)
- `limit::{n}` (optional, default: 0) - Max main sessions per project (0 = unlimited)
- `show_tree::1` (optional) - Nest projects by directory, or agents under their root session
- `show_topic::1` (optional) - Append each conversation's first user message to its line
- `live::0|1` (optional; `false`/`true` and `no`/`yes` work too) - Filter by attached Claude Code process (unset = all)
- `ids::1` (optional) - Output raw conversation IDs for `project::` (scripting mode)
- `project::{id}` (optional) - Project ID; scopes `ids::` output (required with `ids::1`)
- `count::1` (optional) - With `ids::1`, output only the count as a bare integer

**Examples**:
```bash
.project.list                                   # Around the current directory
.project.list scope::global show_tree::1        # Every project, nested by directory
.project.list detail::sessions since_days::7    # Sessions touched in the last week
.project.list scope::global live::1             # Only projects with a process attached
.project.list ids::1 project::-home-user-pro    # Conversation IDs, one per line
.project.list scope::global filter::assistant   # Projects whose path contains "assistant"
.project.list detail::sessions agent::1         # Agent sessions only
```

**Note**: `live::` infers attachment from the process table and `history.jsonl` — it
can only report positives. A blank `STATUS` column means nothing was detected, which
is not the same as nothing running. See `docs/algorithm/002_session_liveness.md`.

### .project.locate

Compute the Claude storage path for a project directory. Pure computation — the
path need not exist.

**Parameters**:
- `path::{dir}` (optional, default: current directory) - Directory to compute the storage path for
- `topic::{name}` (optional) - Session topic name, appended as `-{topic}`

**Examples**:
```bash
.project.locate
.project.locate path::/home/user/pro/app
.project.locate topic::review
```

### .project.exists

Check whether a project directory has existing conversation history.

**Parameters**:
- `path::{dir}` (optional, default: current directory) - Directory to check
- `topic::{name}` (optional) - Session topic name, appended as `-{topic}`

**Exit codes**: `0` = history exists, `1` = it does not, or the check couldn't run: a blank or unresolvable `path::`, a cwd that no longer exists, or an empty `topic::` or one holding `/`.

**Examples**:
```bash
.project.exists
if clg .project.exists path::/home/user/pro/app; then echo "has history"; fi
```

### .session_dir.locate

Compute the session working directory path. Does not create it.

**Parameters**:
- `path::{dir}` (optional, default: current directory) - Project directory
- `topic::{name}` (optional, default: default_topic) - Session topic name

**Examples**:
```bash
.session_dir.locate
.session_dir.locate path::/home/user/pro/app topic::review
```

### .session_dir.ensure

Ensure the session directory exists and report whether to resume or start fresh.

**Parameters**:
- `path::{dir}` (optional, default: current directory) - Project directory
- `topic::{name}` (optional, default: default_topic) - Session topic name
- `strategy::resume|fresh` (optional) - Force a strategy instead of inferring one

**Examples**:
```bash
.session_dir.ensure
.session_dir.ensure topic::review strategy::fresh
```

### .session.locate

Print the absolute session `.jsonl` file path for a directory.

**Parameters**:
- `path::{dir}` (optional, default: current directory) - Project directory the session belongs to
- `latest::1` (optional) - Most recent qualifying session — the default selector
- `session::{uuid}` (optional) - Explicit session UUID; pure computation, the file need not exist
- `topic::{name}` (optional) - Fork-mode topic name resolved via the shared UUIDv5 rule

`latest::`, `session::`, and `topic::` are mutually exclusive.

**Exit codes**: `2` when `latest::` is selected and the storage has no qualifying session.

**Note**: `topic::` here means something different from every other command's
`topic::`. Elsewhere it is the `-{topic}` directory suffix; here it is a fork-mode
name hashed through UUIDv5 against the canonical physical directory, byte-identical
to `clr topics --file NAME`.

**Examples**:
```bash
.session.locate
.session.locate session::bff63952-8a23-4794-ad56-3a8e4fc4e9a9
.session.locate topic::review
```

### .session.tail

Print the last N conversation turns of the current directory's session.

**Parameters**:
- `last::{n}` (optional, default: 4) - Number of trailing turns (0 = all)
- `full::1` (optional) - Print every body line instead of folding long turns after 8 lines
- `compact::1` (optional) - One line per turn: ordinal, age, speaker, elided first line
- `path::{dir}` (optional, default: current directory) - Directory to resolve the project from
- `topic::{name}` (optional) - Session topic name; unset falls back to the most recently modified session

**Examples**:
```bash
.session.tail
.session.tail last::20 full::1
.session.tail compact::1 last::0
```

### .usage.list

Per-session usage table: turns, token totals, wall-clock duration, and working
directory, most recent first.

**Parameters**:
- `scope::local|relevant|under|global|around` (optional, default: local) - Project selection scope
- `path::{dir}` (optional, default: current directory) - Anchor directory for scope resolution
- `depth::{n}` (optional, default: 3) - Component-distance cap for under/relevant/around (0 = unbounded)
- `limit::{n}` (optional, default: 0) - Max rows across the whole result set (0 = all)

**Examples**:
```bash
.usage.list
.usage.list scope::global limit::20
.usage.list scope::under depth::0
```

### .usage.aggregate

Token-usage rollup: group by session, project, model, or day; filter by model;
sort by any column; project only the columns you want.

**Parameters**:
- `group::session|project|model|day` (optional, default: session) - Grouping dimension
- `sort::total|input|output|cache|max_context|calls|sessions|group` (optional, default: total) - Sort column
- `order::asc|desc` (optional, default: desc) - Sort direction
- `model::{text}` (optional) - Model substring filter, applied before grouping
- `columns::{list}` (optional) - Comma-separated projection from `group,sessions,calls,input,output,cache,max_context,total,percent,first,last`
- `scope::local|relevant|under|global|around` (optional, default: local) - Project selection scope
- `path::{dir}` (optional, default: current directory) - Anchor directory for scope resolution
- `depth::{n}` (optional, default: 3) - Component-distance cap for under/relevant/around (0 = unbounded)
- `limit::{n}` (optional, default: 0) - Max rows after sorting (0 = all)

**Examples**:
```bash
.usage.aggregate
.usage.aggregate group::model sort::total order::desc
.usage.aggregate group::day scope::global limit::30
.usage.aggregate group::project columns::group,sessions,total,percent
```

### .usage.price

Per-conversation cost table: exact token counts, cache read/write split,
compactions, max context, and estimated USD cost.

**Parameters**:
- `session_ids::{list}` (optional) - Comma-separated session IDs or unique ID prefixes, searched across all projects; defaults to the most recent session of the current directory's project
- `path::{dir}` (optional, default: current directory) - Directory whose project anchors default session resolution
- `agents::0|1` (optional, default: 1) - Fold agent (subagent) sessions into each conversation's row

**Examples**:
```bash
.usage.price
.usage.price session_ids::bff63952,98da5af5
.usage.price agents::0
```

## scripting integration

**Exit codes**:
- 0: Success
- 1: Error, such as an invalid argument
- 2: A storage read or write error, or for some commands a project or session not found; each command's `Exit` line in [`docs/cli/command/`](docs/cli/command/readme.md) says which

**Examples**:
```bash
# Get project count
PROJECT_COUNT=$(clg .storage.count target::projects | grep -oP '\d+')

# Check if session exists
if clg .session.show session_id::abc123 &>/dev/null; then
  echo "Session exists"
fi

# Export statistics
clg .storage.show show_tokens::1 > storage_stats.txt

# Conversation IDs for a project, one per line
clg .project.list ids::1 project::-home-user-pro

# Absolute path of the latest session file
SESSION_FILE=$(clg .session.locate)
```

## library api

For programmatic access to Claude Code storage, use `claude_storage_core` directly:

```toml
[dependencies]
claude_storage_core = "1.5.1"
# Or for local development:
# claude_storage_core = { path = "../claude_storage_core" }
```

```rust,no_run
use claude_storage_core::{ Storage, ProjectId };

fn main() -> claude_storage_core::Result< () >
{
  let storage = Storage::new()?;
  for project in storage.list_projects()?
  {
    println!( "Project: {:?}", project.id() );
  }
  Ok( () )
}
```

## architecture

**Dependencies**:
- `claude_storage_core` - Core library for all storage operations
- `unilang` - CLI framework for command parsing
- `phf` - Perfect hash functions for static command registry

**Build system**:
- `build.rs` - Transforms YAML command definitions to static PHF registry
- `unilang.commands.yaml` - Command definitions (16 commands)
- Generated code: Static command map with O(1) lookup

**Command routines** (`src/cli/`):
- `status_routine` - Global statistics aggregation
- `project_show_routine` - Project overview with the latest session's tail
- `session_show_routine` - Session detail display
- `count_routine` - Fast counting
- `search_routine` - Content search
- `export_routine` - Session export
- `projects_routine` - Project discovery and listing
- `project_path_routine` - Resolve project ID to filesystem path
- `project_exists_routine` - Check project existence
- `session_dir_routine` - Resolve session working directory
- `session_ensure_routine` - Create session working directory
- `session_path_routine` - Resolve session ID to filesystem path
- `tail_routine` - Live-tail session content
- `usage_routine` - Token usage aggregation
- `rollup_routine` - Cross-session rollup summary
- `cost_routine` - Cost estimation from token usage

## documentation

- **Documentation**: `docs/` - Behavioral requirements, CLI reference, feature docs
- **Format docs**: `docs/` - Storage organization, file formats, advanced topics

## testing

**Container tests**: Run via `./verb/test` from the crate directory.

**Core library tests**: 188 tests in `claude_storage_core` crate
- Entry parsing and validation
- Path encoding/decoding
- JSON parser
- Filtering system
- Content search
- Export functionality (markdown, JSON, text)
- Statistics aggregation
- Bug reproducers with comprehensive documentation

**CLI tests**: 1025 tests across 99 integration test files
- Storage operations tests (global stats, project listing)
- Session operations tests (show, stats, entry counts)
- Counting operations tests (projects, sessions, entries)
- Full workflow integration test
- CLI sanity tests (build, features)

**Targeted run**: `./verb/test_only <name_substring>` from the crate directory.

## license

MIT
