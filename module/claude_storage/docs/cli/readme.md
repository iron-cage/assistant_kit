# `claude_storage` CLI Documentation

<!-- BUG-650 — output conventions: transcript text is neutralised before it is printed -->
<!-- BUG-651 — the fixed render width is 76 display columns, not 76 characters -->
<!-- BUG-668 — the param count gains `show_results::` -->

### Scope

- **Purpose**: Document the clg command-line interface for Claude Code conversation storage exploration.
- **Responsibility**: Reference documentation for commands, parameters, types, workflows, and test planning.
- **In Scope**: commands, params, types, parameter groups, command groups, dictionary, workflows, format/, user_story/, schema/.
- **Out of Scope**: CLI tool design (→ `../feature/001_cli_tool.md`), quality constraints (→ `invariant/`).

Reference documentation for the `claude_storage` CLI binary — a tool for exploring Claude Code conversation storage. All commands are read-only except `.session_dir.ensure`, which creates the session working directory on disk.

### Responsibility Table

| File | Responsibility |
|------|----------------|
| `command/` | Per-command detail pages with full parameter tables and cross-refs |
| `param/` | Per-parameter detail pages with type, defaults, and command cross-refs |
| `type/` | Per-type constraint and parsing reference (14 type pages) |
| [001_dictionary.md](001_dictionary.md) | Domain vocabulary and term definitions |
| `param_group/` | Per-group detail pages with membership, examples, and cross-refs |
| `command_group/` | Every command partitioned into exactly one group (Total Partition); shared handler + parameter set when multi-member (16 groups, all singletons) |
| [003_workflows.md](003_workflows.md) | Usage scenarios, best practices, complexity matrix |
| `format/` | Output format catalog for export rendering modes |
| [002_env_param.md](002_env_param.md) | Environment variable catalog with precedence rules |
| `user_story/` | User story index covering persona goals and acceptance criteria |
| `pitfall/` | CLI implementation pitfalls and anti-patterns |
| `schema/` | Per-schema field reference for commands' structured output rows |

### Completion Matrix

| File | L1 | L2 | L3 | L4 | L5 | Status |
|------|----|----|----|----|----|----|
| `readme.md` | ✅ | ✅ | ✅ | ✅ | ✅ | L5 |
| `command/readme.md` | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `command/*.md` (16 files) | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `param/readme.md` | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `param/*.md` (44 files) | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| [001_dictionary.md](001_dictionary.md) | ➖ | ✅ | ✅ | ✅ | ✅ | L5 |
| `type/readme.md` | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `type/*.md` (15 files) | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `param_group/readme.md` | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `param_group/*.md` (5 files) | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `command_group/readme.md` (16 singleton groups) | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| [003_workflows.md](003_workflows.md) | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `format/readme.md` | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| `format/*.md` (3 files) | ➖ | ➖ | ✅ | ✅ | ✅ | L5 |
| [002_env_param.md](002_env_param.md) | ✅ | ✅ | ✅ | ➖ | ➖ | L3 |
| `user_story/readme.md` | ✅ | ✅ | ✅ | ✅ | ✅ | L5 |
| `user_story/*.md` (6 files) | ✅ | ✅ | ✅ | ✅ | ✅ | L5 |
| `pitfall/readme.md` | ➖ | ✅ | ✅ | ➖ | ➖ | L3 |
| `pitfall/*.md` (4 files) | ➖ | ➖ | ✅ | ➖ | ➖ | L3 |
| `schema/readme.md` | ➖ | ➖ | ✅ | ➖ | ➖ | L3 |
| `schema/*.md` (1 file) | ➖ | ➖ | ✅ | ➖ | ➖ | L3 |
**Current Level:** L5 (Test Detail Complete)
**Design Completeness:** 100%
**Implementation Status:** 100% (16/16 commands implemented)

### Navigation

- [Commands](command/readme.md) — What operations exist and how to invoke them
- [Parameters](param/readme.md) — What inputs control each command
- [Types](type/readme.md) — Semantic type constraints and validation rules
- [Dictionary](001_dictionary.md) — Domain vocabulary
- [Parameter Groups](param_group/readme.md) — Related parameter sets and their coherence
- [Command Groups](command_group/readme.md) — every command in exactly one group; 16 singleton groups, zero cross-calls found (Total Partition)
- [Workflows](003_workflows.md) — Common usage patterns and best practices
- [Formats](format/readme.md) — Export output format rendering specifications
- [Environment Parameters](002_env_param.md) — Environment variables and precedence rules
- [User Stories](user_story/readme.md) — Persona goals, acceptance criteria, and workflows
- [Pitfalls](pitfall/readme.md) — CLI implementation pitfalls and anti-patterns
- [Schemas](schema/readme.md) — Field-level reference for commands' structured output rows

### Related Documentation

- [`../feature/001_cli_tool.md`](../feature/001_cli_tool.md) — Crate architecture and overall design
- `../readme.md` — User-facing crate overview
- [`contract/claude_code/docs/taxonomy/readme.md`](../../../../contract/claude_code/docs/taxonomy/readme.md) — Four-level taxonomy (Project / Conversation / Session / Entry) — authoritative terminology reference
- [`contract/claude_code/docs/storage/readme.md`](../../../../contract/claude_code/docs/storage/readme.md) — Storage layout (`~/.claude/projects/`)
- `../../unilang.commands.yaml` — Machine-readable command definitions
- [tests/docs/cli/](../../tests/docs/cli/readme.md) — test case planning (commands, params, groups)

### Local Style Conventions

**Doc Instance H1 Title Format:** Doc instance files in `docs/cli/` use the format `# {DocEntityType} :: {N}. {Title}` (e.g., `# User Story :: 1. Audit Session History`). The `::` and `. ` separator is a project-specific convention for typing and sequencing instances within a doc entity; it is not a heading structure violation — the H1/H3-only rule governs heading levels, not title content.

**Output Punctuation and Color Convention (`.project.show`/`.session.show`/`.session.tail` only):** These three commands share one content-block renderer (`render_blocks_impl()` in `src/cli/format.rs`, reached through `render_blocks()` from the show commands and `render_blocks_annotated()` from `.session.tail`) and render with a `·` (middot) separator in place of parenthetical `(...)` or bracket `[...]` annotations — e.g. `Sessions: 3 · Main: 2 · Agent: 1` rather than `Sessions: 3 (Main: 2, Agent: 1)`; `Thinking ·` rather than `[Thinking]`. Output is additionally colorized (speaker labels by role, field-name labels, tool lines, error markers, dimmed chrome) via a small hand-rolled ANSI module — no color crate dependency — that auto-disables on `NO_COLOR` being set or stdout not being a TTY (piped/redirected output, including every integration test spawning the binary via `std::process::Command`, is always plain text). This convention is scoped to `.project.show`/`.session.show`/`.session.tail` only: `.project.list` and every other command keep their own independent, pre-existing `(N entries)`-style punctuation, deliberately untouched. See [`command/03_project_show.md`](command/03_project_show.md) for the field-projection mode (`fields::`/`index::`) that motivated the redesign.

**Structure Is Glyphs, Never Colour:** every structural element in `.session.tail`'s layout — the `──` rule line, the `⚙` tool marker, the `↳` result annotation, the `⋯` fold hint, the `⧉` unmodelled-block marker — is a printable character, not an escape sequence. Colour is decoration layered on top and is stripped under `NO_COLOR` or a non-TTY stdout. The consequence is that piped output has the *same structure* a terminal shows, merely undecorated, so integration tests assert against exactly what a reader sees. Never encode a distinction in colour alone.

**Fixed Render Width:** `.session.tail` lays out against a fixed 76-column nominal width (`RULE_WIDTH` in `src/cli/format.rs`), not a probed terminal size. This crate carries no terminal-size dependency, and a fixed width is what keeps piped output byte-identical to terminal output. Bodies are never hard-wrapped — the terminal soft-wraps them, which is what preserves copy-paste fidelity; only chrome and single-line summaries are width-aware.
