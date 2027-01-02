# Parameter :: 33. `index::`

<!-- BUG-652 — `.session.show`'s `index::` counts records while its header counts messages (unit undecided) -->

### Scope

- **Purpose**: Specify the `index::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `index::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Single-message selector for `.project.show` and `.session.show`, and single-**turn** selector for `.session.tail` — narrows whatever set was about to be rendered down to exactly the one unit at this 1-based position: one message for the show commands (`.session.show`'s full entry list, or `.project.show`'s tail window), one **turn** for `.session.tail` (within its `last::`-windowed slice — see Turn Grouping in [`.session.tail`](../command/12_session_tail.md)). The other half of "total control over... filtering": seeing only one specific message, or one specific turn.

**Type:** Integer

**Fundamental Type:** Integer

**Constraints:**
- Must be a positive integer (1-based — matches the existing entry-numbering convention used by `show_entries::1`'s raw list)
- Error on non-positive: `"index must be a positive integer (1-based), got {value}"` — identical wording on all three commands
- Error on out-of-range: `"index out of range: {value} · {n} entries"` on `.project.show` and `.session.show`, where `{n}` is the count of the in-scope entry set (post-`last::`-windowing on `.project.show`); `"index out of range: {value} · {n} turns"` on `.session.tail`, where `{n}` is the count of turns in the `last::`-windowed slice — the unit named in the message always matches what was actually counted. Middot-punctuated (not parenthetical), matching the `.session.show`/`.session.tail` output convention (see [`docs/cli/readme.md`](../readme.md) § Output Punctuation and Color Convention) — corrected 2026-12-28 from the original parenthetical form, which predated that convention and was missed by its rollout

**Default:** — (omitted) — every in-scope message (`.project.show`, `.session.show`) or turn (`.session.tail`) is shown, unchanged

**Commands:** [`.project.show`](../command/03_project_show.md), [`.session.show`](../command/17_session_show.md), [`.session.tail`](../command/12_session_tail.md)

**Purpose:** Applied after any windowing already in effect. On `.project.show`, `index::` counts within the `last::`-sliced window (1 = the first message of that window), not the session's full history; on `.session.show`, it counts within the session's complete entry list. On `.session.tail`: `index::` always counts within the `last::`-sliced window of turns (1 = the window's first turn) — `.session.tail` has no session-detail-style "full history" branch to count against instead. Composes with [`fields::`](32_fields.md): on the show commands, projects specific attributes from just that one message; on `.session.tail`, narrows to one turn, then projects every entry *inside* that turn (a turn can bundle several). Stands alone on any of the three — the show commands then show that one message's normal chat-log content (or its one raw-list line under `show_entries::1`); `.session.tail` shows that one turn in its normal compact/full rendering, and its session header switches from the window's full span (`"turns 2-4 of 4"`) to that one turn's own singular, true-global-ordinal form (`"turn 3 of 4"`) — the header always names what was actually narrowed to, never the pre-narrowing window (corrected 2026-12-31; see [`command/12_session_tail.md`](../command/12_session_tail.md) INT-34).

**Examples:**
```bash
# The 3rd message of the session, full chat-log format
.session.show session_id::abc123 index::3

# The 3rd message's uuid and model only
.session.show session_id::abc123 fields::uuid,model index::3

# The 1st message of the project overview's tail window
.project.show last::10 index::1

# Out of range (session has 5 entries) — errors, does not clamp
.session.show session_id::abc123 index::99

# .session.tail: the 2nd turn of the default last::4 window, normal rendering
.session.tail index::2

# .session.tail: that same turn's entries, field-projected
.session.tail fields::all index::2
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Integer | Base type | Integer | Positive (≥ 1); 1-based position within the in-scope entry set (`.project.show`, `.session.show`) or turn window (`.session.tail`) |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 3 | [`.project.show`](../command/03_project_show.md) | — (all in-scope messages shown) | Counts within the `last::`-windowed slice |
| 12 | [`.session.tail`](../command/12_session_tail.md) | — (all in-view turns shown) | Counts turns, not entries, always within the `last::`-windowed slice — error text says "turns" |
| 17 | [`.session.show`](../command/17_session_show.md) | — (all entries shown) | Counts within the session's full entry list |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
