# Parameter :: 33. `index::`

### Scope

- **Purpose**: Specify the `index::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `index::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Single-message selector for `.show`, and single-**turn** selector for `.tail` — narrows whatever set was about to be rendered down to exactly the one unit at this 1-based position: one message for `.show` (a session's full entry list, or the project-overview tail window), one **turn** for `.tail` (within its `last::`-windowed slice — see Turn Grouping in [`.tail`](../command/12_tail.md)). The other half of "total control over... filtering": seeing only one specific message, or one specific turn.

**Type:** Integer

**Fundamental Type:** Integer

**Constraints:**
- Must be a positive integer (1-based — matches the existing entry-numbering convention used by `show_entries::1`'s raw list)
- Error on non-positive: `"index must be a positive integer (1-based), got {value}"` — identical wording on both commands
- Error on out-of-range: `"index out of range: {value} · {n} entries"` on `.show`, where `{n}` is the count of the in-scope entry set (post-`last::`-windowing in project-overview branches); `"index out of range: {value} · {n} turns"` on `.tail`, where `{n}` is the count of turns in the `last::`-windowed slice — the unit named in the message always matches what was actually counted. Middot-punctuated (not parenthetical), matching the `.show`/`.tail` output convention (see [`docs/cli/readme.md`](../readme.md) § Output Punctuation and Color Convention) — corrected 2026-12-28 from the original parenthetical form, which predated that convention and was missed by its rollout

**Default:** — (omitted) — every in-scope message (`.show`) or turn (`.tail`) is shown, unchanged

**Commands:** [`.show`](../command/03_show.md), [`.tail`](../command/12_tail.md)

**Purpose:** Applied after any windowing already in effect. On `.show`: in project-overview branches, `index::` counts within the `last::`-sliced window (1 = the first message of that window), not the session's full history; in session-detail branches, `index::` counts within the session's complete entry list. On `.tail`: `index::` always counts within the `last::`-sliced window of turns (1 = the window's first turn) — `.tail` has no session-detail-style "full history" branch to count against instead. Composes with [`fields::`](32_fields.md): on `.show`, projects specific attributes from just that one message; on `.tail`, narrows to one turn, then projects every entry *inside* that turn (a turn can bundle several). Stands alone on either command — `.show` then shows that one message's normal chat-log content (or its one raw-list line under `show_entries::1`); `.tail` shows that one turn in its normal compact/full rendering, and its session header switches from the window's full span (`"turns 2-4 of 4"`) to that one turn's own singular, true-global-ordinal form (`"turn 3 of 4"`) — the header always names what was actually narrowed to, never the pre-narrowing window (corrected 2026-12-31; see [`command/12_tail.md`](../command/12_tail.md) INT-34).

**Examples:**
```bash
# The 3rd message of the session, full chat-log format
.show session_id::abc123 index::3

# The 3rd message's uuid and model only
.show session_id::abc123 fields::uuid,model index::3

# The 1st message of the tail window (project overview)
.show last::10 index::1

# Out of range (session has 5 entries) — errors, does not clamp
.show session_id::abc123 index::99

# .tail: the 2nd turn of the default last::4 window, normal rendering
.tail index::2

# .tail: that same turn's entries, field-projected
.tail fields::all index::2
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Integer | Base type | Integer | Positive (≥ 1); 1-based position within the in-scope entry set (`.show`) or turn window (`.tail`) |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 3 | [`.show`](../command/03_show.md) | — (all in-scope messages shown) | Counts within the `last::`-windowed slice in project-overview branches, or the full entry list in session-detail branches |
| 12 | [`.tail`](../command/12_tail.md) | — (all in-view turns shown) | Counts turns, not entries, always within the `last::`-windowed slice — error text says "turns" |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
