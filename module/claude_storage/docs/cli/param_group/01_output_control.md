# Parameter Group :: 1. Output Control

<!-- BUG-668 — `show_results::` joins the group -->

### Scope

- **Purpose**: Specify the Output Control parameter group.
- **Responsibility**: Member parameters, coherence semantics, and command usage for Output Control.
- **In Scope**: Group membership, shared behavior, command interactions.
- **Out of Scope**: Individual parameter specs (→ `param/`), type constraints (→ `type/`).

**Parameters:** `show_stat::`, `show_tokens::`, `show_tree::`, `show_topic::`, `show_results::`

**Pattern:** Per-block boolean toggles for optional output sections

**Purpose:** Controls which optional information blocks are included in command output. Each parameter independently enables one additional section; the default output is always the standard summary.

**Used By:** `.session.show` (show_stat, show_tokens), `.storage.show` (show_tokens), `.project.list` (show_tree, show_topic), `.session.tail` (show_results) — 4 commands total

**Semantic Coherence Test:**
- "Does each parameter toggle a specific optional output block?" → YES

**Why NOT `show_entries::` and `show_metadata::`:**
- `show_entries::` controls *what content* is shown (all entries vs summary), not an optional extra block
- `show_metadata::` is a mode switch (suppresses content), not an additive block
- Different semantic purpose: display mode vs optional section visibility

**Why NOT `detail::`:**
- [`detail::`](../param/30_detail.md) controls whether the session tier is shown at all — a tier-visibility selector for the entire session display tier, as the removed `show_sessions::` toggle was before it
- Different semantic level: tier visibility vs optional section within a tier

**Parameter Details:**

| Parameter | Type | Description | Commands |
|-----------|------|-------------|----------|
| `show_stat::` | Boolean | Append statistics footer (entry counts, timestamps) | `.session.show` |
| `show_tokens::` | Boolean | Include token usage section | `.session.show`, `.storage.show` |
| `show_tree::` | Boolean | Tree-indent agent sessions under root sessions | `.project.list` |
| `show_topic::` | Boolean | Append first user message text to session lines | `.project.list` |
| `show_results::` | Boolean | Print each tool result beneath the call it answers | `.session.tail` |

**Examples:**
```bash
.session.show session_id::abc123 show_stat::1
.session.show session_id::abc123 show_tokens::1
.storage.show show_tokens::1
.project.list show_tree::1
.project.list show_topic::1
.session.tail show_results::1
```

### Referenced Commands

| # | Command | Parameters |
|---|---------|------------|
| 1 | [`.storage.show`](../command/01_storage_show.md) | `show_tokens::` |
| 7 | [`.project.list`](../command/07_project_list.md) | `show_tree::`, `show_topic::` |
| 12 | [`.session.tail`](../command/12_session_tail.md) | `show_results::` |
| 17 | [`.session.show`](../command/17_session_show.md) | `show_stat::`, `show_tokens::` |

### Referenced Parameters

| # | Parameter | Type | Default | Role in Group |
|---|-----------|------|---------|---------------|
| 19 | [`show_stat::`](../param/19_show_stat.md) | Boolean | `0` | Statistics footer in `.session.show` content mode |
| 23 | [`show_tokens::`](../param/23_show_tokens.md) | Boolean | `0` | Token usage section in `.session.show` and `.storage.show` |
| 24 | [`show_tree::`](../param/24_show_tree.md) | Boolean | `0` | Tree-indented agent display in `.project.list` |
| 28 | [`show_topic::`](../param/28_show_topic.md) | Boolean | `0` | First user message on session lines in `.project.list` |
| 45 | [`show_results::`](../param/45_show_results.md) | Boolean | unset | Tool result bodies beneath their calls in `.session.tail` |

### Referenced User Stories

| # | User Story | Persona |
|---|------------|---------|
| 1 | [Audit Session History](../user_story/001_audit_session_history.md) | developer |
