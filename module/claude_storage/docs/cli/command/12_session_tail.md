# Command :: 12. `.session.tail`

<!-- BUG-649 — the fold hint names the `.session.tail` call that prints its turn whole; `session_id::` added -->
<!-- BUG-660 — the exit codes of a missing project and a missing session -->
<!-- BUG-662 — the group note: exit 2 comes from a shared `exit_2_error()`, not a process exit -->
<!-- BUG-664 — its source citations name an item and its file, not a line -->
<!-- BUG-666 — the scan skips, with a warning, a project or session it can't read -->
<!-- BUG-668 — `show_results::` in its parameters, output, examples and groups -->

### Scope

- **Purpose**: Specify the `.session.tail` CLI command.
- **Responsibility**: Syntax, parameters, exit codes, and examples for `.session.tail`.
- **In Scope**: Invocation syntax, accepted parameters, output structure, error conditions.
- **Out of Scope**: Parameter definitions (→ `param/`), type constraints (→ `type/`).

Print the last N conversation turns of the current directory's session. Resolves cwd to its project and, by default, the most recently modified non-agent session, then prints the last 4 turns — no parameters required. Use this for a quick content refresher without running a lookup command first.

**Shortcut:** `.tail`

**Parameters:** `last::`, `full::`, `compact::`, `show_results::`, `path::`, `topic::`, `session_id::`, `fields::`, `index::`

**Exit:** `0` success | `1` argument error, no matching session, or a `session_id::` prefix several sessions share | `2` storage read error or project not found

**Syntax:**
```bash
claude_storage .session.tail
claude_storage .session.tail last::N
claude_storage .session.tail full::1
claude_storage .session.tail compact::1
claude_storage .session.tail show_results::1
claude_storage .session.tail topic::TOPIC
claude_storage .session.tail session_id::ID
claude_storage .session.tail path::PATH last::N topic::TOPIC
claude_storage .session.tail fields::FIELD[,FIELD...]|all [index::N]
```

**Parameters:**

| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `last::` (alias `l::`) | Integer | optional | `4` | Number of trailing turns to print; `0` shows all turns |
| `full::` | Boolean | optional | unset | Print every body line instead of folding turns past 8 lines |
| `compact::` | Boolean | optional | unset | One line per turn instead of full bodies |
| `show_results::` | Boolean | optional | unset | Print each tool result's body beneath the call it answers, not only its `↳` size label |
| `path::` | [`StoragePath`](../type/10_storage_path.md) | optional | cwd | Directory to resolve the project from |
| `topic::` | [`TopicName`](../type/12_topic_name.md) | optional | unset | Session topic suffix to resolve; with neither it nor `session_id::`, falls back to the most recently modified non-agent session |
| `session_id::` | [`SessionId`](../type/09_session_id.md) | optional | unset | Session to print, by full ID or unique prefix, instead of the recency fallback; give this or `topic::`, not both |
| `fields::` | [`FieldSelector`](../type/15_field_selector.md) | optional | — | Attribute-projection field list (18 canonical names, or `all`); switches each in-view turn's entries from chat-log rendering to an explicit field block — overrides `compact::`/`full::` entirely when given |
| `index::` | Integer | optional | — | 1-based position narrowing the in-view turn set — counted within the `last::`-windowed slice, not the session's global turn count — to exactly one turn |

`fields::`/`index::` project **turns**, not raw entries — a turn can bundle several entries sharing one assistant `message.id` (see Turn Grouping), so `index::N` selects the Nth turn in the window and `fields::` (if also given) then renders one field-block per entry *inside* that turn, each labeled with its own true global position in the session. `fields::` alone (no `index::`) projects every entry of every turn still in view. Both are purely additive — omitting them leaves default turn/compact rendering unchanged. See [`fields::`](../param/32_fields.md), [`index::`](../param/33_index.md).

**Algorithm (8 steps):**
1. Resolve `path::` (default cwd) to a project ID
2. Resolve the session: `session_id::` names it by ID or unique prefix and `topic::` as exactly `-{topic}`; giving both is an argument error.
   With neither, fall back to the most recently modified non-agent session in that project, skipping with a warning one it can't read
3. Load session entries; exit `2` if the project is not found, `1` if no session matches or the project has none
4. Index every `tool_result` in the session by the `tool_use` id it answers
5. Group entries into turns and drop the ones that render nothing (see Turn Grouping)
6. Take the last `last::` turns (default `4`); `last::0` takes all turns; fewer available turns than requested yields all available
7. Apply `index::` — narrow the window to the turn at that 1-based position (counted within the window); reject out of range (`"index out of range: {i} · {n} turns"`) or non-positive (`"index must be a positive integer (1-based), got {v}"`)
8. Render the session header, then for each turn still in view: a field-by-field block per entry when `fields::` is given, otherwise the normal compact/full turn rendering

### Turn Grouping

Claude Code writes one JSONL record per content chunk, so a single assistant response routinely occupies several consecutive records that all carry the same `message.id`. `.session.tail` counts turns, not records:

- **Assistant records join** into one turn when consecutive and sharing a `message.id`.
- **User records always stand alone** — they carry no message id, and consecutive user records are genuinely separate events.
- **A turn that renders nothing is dropped**, so it never consumes a `last::` slot. Two cases produce one: a turn whose only content is `tool_result` blocks (their content is folded onto the `⚙` line of the call they answer), and a turn whose only blocks are empty text or empty thinking.

Consequences worth knowing: `.session.tail last::4` and `.project.show last::4` do not select the same amount of history, and turn ordinals in the header (`turns 249-252 of 252`) count displayable turns.
`.session.tail`'s own `index::` (see Parameters above) counts turns too, not entries — a different unit from `.session.show`'s, which addresses one record, though both share a name.
The fold hint relies on that: with `last::0` the window is the whole session, so the hint's `index::` is the turn's ordinal in it.

### Output Structure

Default layout — a session header line, then one block per turn:

```text
claude_storage · feed0009 · turns 249-252 of 252 · last 3h ago

── Claude ─────────────────────────────────────────── 17h ago · 16:40 ──
⚙ Bash · git status --short                                  ↳ 3 lines

── You ────────────────────────────────────────────────  3h ago · 09:40 ──
hello
ultrathink
```

- **Session header** — project label, 8-character session id, the displayed turn span out of the session total, and how long ago the newest displayed turn happened.
- **Rule line** — the turn boundary. A rule, not a blank line: message bodies contain blank lines of their own, so whitespace alone can never be an unambiguous separator. It carries the speaker (`You` / `Claude`), relative age, and wall clock. Storage timestamps are UTC; the wall clock is converted to the machine's local timezone before display.
- **Body** — flush-left, so any line can be copied out without stripping a gutter. Never hard-wrapped; the terminal soft-wraps, which keeps copy-paste faithful.
- **Tool calls** — `⚙ Name · summary`, with the result folded onto the same line as a right-aligned `↳ 3 lines` / `↳ 1 line` / `↳ empty` / `↳ error`. The summary is the tool input's most telling string value (`command` for `Bash`, `file_path` for `Read`/`Edit`/`Write`, `pattern` for `Grep`/`Glob`, `status` for `TaskUpdate`, …); paths elide from the front (`…/src/cli/tail.rs`) since the filename identifies them, everything else from the back. Key precedence matters where a tool carries several: `status` outranks `taskId` because `⚙ TaskUpdate · completed` says what happened and `⚙ TaskUpdate · 42` does not. A tool whose input holds no string worth showing — `TaskList` takes none at all, `TodoWrite` and `AskUserQuestion` carry only structured arrays — renders as a bare `⚙ Name`, which measured at 0.7% of tool calls in the local store.
- **Folding** — a turn longer than 8 body lines prints its first 8, then a hint naming the call that prints the turn whole:
  `⋯ N more lines · clg .session.tail session_id::… last::0 index::N full::1`.
  The hint names its session by the first 8 characters of its ID, or the whole ID when another session starts with them, so a newer session can't capture it.
  It addresses the turn by its ordinal in the whole session, which appends don't change, and repeats `path::` when the call named one, quoted as a shell needs.
  Lifted by `full::1`. Folding never triggers to hide a single line, since the hint would occupy it anyway.
- **Tool results** — with `show_results::1`, each result's body prints beneath its call, behind a muted `│` gutter, with no control characters.
  Its lines count toward the fold, a folded result line past 304 columns is cut short, and the fold hint carries `show_results::1`.
  `compact::1` and `fields::` override it. See [`show_results::`](../param/45_show_results.md).
- **Unmodelled blocks** — a content block whose `type` this tool does not model (`image`, and whatever the format grows next) renders as `⧉ image` rather than dropping the record.

Compact layout (`compact::1`) — one row per turn, oldest-first:

```text
claude_storage · feed0009 · turns 249-252 of 252 · last 3h ago

 249   17h  Claude  ⚙ Bash · git status --short ↳ 3 lines
 250   17h  Claude  Confirmed stable and complete: - Zero conflict markers …
 251    3h  You     hello ultrathink
 252    3h  Claude  Hey — the git conflicts from earlier are all resolved a…
```

**Colour:** speakers are coloured by role (user green, assistant cyan), tool lines yellow, chrome dimmed. All of it auto-disables under `NO_COLOR` or when stdout is not a terminal, so piped and test output is plain text with identical structure — every structural element is a glyph, never an escape sequence.

**Examples:**
```bash
# Print the last 4 turns for the current directory (default)
claude_storage .session.tail

# Print the last 10 turns
claude_storage .session.tail last::10

# Same, using the `l::` alias
claude_storage .session.tail l::10

# Print all turns, oldest-first
claude_storage .session.tail last::0

# Read one long turn in its entirety
claude_storage .session.tail last::1 full::1

# Print each tool result beneath its call
claude_storage .session.tail show_results::1

# Every line of every result, across the whole session
claude_storage .session.tail last::0 full::1 show_results::1

# Scan the last 40 turns, one line each
claude_storage .session.tail compact::1 last::40

# Print the last 4 turns of a non-default topic
claude_storage .session.tail topic::work

# Print the last 4 turns of a given session, by ID or unique prefix
claude_storage .session.tail session_id::feed0009

# Reprint one folded turn whole, as its fold hint names it
claude_storage .session.tail session_id::feed0009 last::0 index::251 full::1

# Resolve a different directory
claude_storage .session.tail path::/home/alice/projects/my-app last::6

# Field-project every entry of every turn in the default window
claude_storage .session.tail fields::timestamp

# Narrow to one turn, then field-project its entries
claude_storage .session.tail fields::all index::2
```

**Notes:**
- Zero-parameter invocation always works: cwd → project → most recently modified non-agent session → last 4 turns (agent sidecar sessions are excluded from this fallback even when they are the newest file — BUG-488)
- `last::0` prints all turns, oldest-first — the full-history equivalent within the resolved session
- Exits `2` when no project is found, matching `.storage.show`'s not-found convention;
  a session that doesn't match, or a project with no session, exits `1`
- Deliberately minimal parameter surface beyond `fields::`/`index::`/`session_id::` — does not expose `project::`;
  use `.session.show` for full session inspection, or `.project.show` for a project overview
- The fold hint reprints its turn with `.session.tail` itself, not `.session.show`, whose `index::` addresses one record while a turn often spans several
- Tool results are indexed across the whole session, not just the displayed window, so a call at the very start of the window still shows what it returned

### Referenced Parameter Groups

| # | Group | Membership | Excluded Params |
|---|-------|------------|-----------------|
| 1 | [Output Control](../param_group/01_output_control.md) | Partial | `show_stat::`, `show_tokens::`, `show_tree::`, `show_topic::` |
| 3 | [Session Identification](../param_group/03_session_identification.md) | Full | — |
| 5 | [Scope Configuration](../param_group/05_scope_configuration.md) | Partial | `scope::` |

### Referenced Parameters

| # | Parameter | Type | Required |
|---|-----------|------|----------|
| 9 | [`path::`](../param/09_path.md) | [`StoragePath`](../type/10_storage_path.md) | optional |
| 17 | [`topic::`](../param/17_topic.md) | [`TopicName`](../type/12_topic_name.md) | optional |
| 14 | [`session_id::`](../param/14_session_id.md) | [`SessionId`](../type/09_session_id.md) | optional |
| 25 | [`last::`](../param/25_last.md) | Integer | optional |
| 42 | [`full::`](../param/42_full.md) | Boolean | optional |
| 43 | [`compact::`](../param/43_compact.md) | Boolean | optional |
| 45 | [`show_results::`](../param/45_show_results.md) | Boolean | optional |
| 32 | [`fields::`](../param/32_fields.md) | [`FieldSelector`](../type/15_field_selector.md) | optional |
| 33 | [`index::`](../param/33_index.md) | Integer | optional |

### Referenced Command Group

Evaluated against `.storage.show` under the strict [command_group](../command_group/readme.md) identity test (same dispatch function, same parameter set) — does not qualify. `tail_routine()` (`src/cli/tail.rs`) has zero cross-calls with `status_routine()` (`src/cli/status.rs`). The exit-2 "not found" convention noted in this doc's Notes section is, per `tail_routine()`'s own doc comment, matched against `.storage.show`: both build that error with `exit_2_error()` (`src/cli/exit_code.rs`), as every routine whose not-found case exits 2 does — a shared helper, not a shared routine. Parameter sets also differ (`.session.tail` adds `last::`/`topic::`/`session_id::`/`full::`/`compact::`/`show_results::`/`fields::`/`index::`; `.storage.show` adds `show_tokens::`). See [`../command_group/readme.md`](../command_group/readme.md) Evaluated, Not Qualifying for the full analysis.

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
