# Parameter :: 45. `show_results::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `show_results::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `show_results::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Print each tool result's body beneath the call it answers, instead of only the call's `↳` size label.

**Type:** Boolean

**Fundamental Type:** Boolean

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)
- Absent is equivalent to `show_results::0`

**Default:** unset (only the `↳` size label)

**Commands:** `.session.tail`

**Alias:** none

**Purpose:** `.session.tail` folds a tool result onto its call's `⚙` line as a size label — `↳ 65 lines`, `↳ 1 line`,
`↳ empty`, `↳ error` — which says how much came back, not what. `show_results::1` prints the result's body beneath the call,
each line behind a muted `│` gutter, so what a command printed, a file read returned, or a failed call reported reads in place.
A blank result line prints as a bare `│`; an empty result adds nothing, since `↳ empty` already says it.

The body prints what a terminal would have shown: a progress line redrawn with carriage returns keeps only the text it settled on,
and colour escapes and other control characters never reach the output.

**Interaction with the fold:** result lines count toward a turn's 8 body lines like any other, and while the turn is folded a
result line wider than 304 display columns (four rows of the 76-column layout) is cut short with `…`. The fold hint says what it
left out — `⋯ 13 more lines`, `1 line cut short` — and its call carries `show_results::1`, so following it prints the lines it
promised. `full::1` lifts both the fold and the cut.

**Interaction with `compact::` and `fields::`:** `compact::1` prints one line per turn and `fields::` an exact attribute view;
neither has room for result bodies, so both win and `show_results::1` has no effect alongside them.

`show_results::1` never changes which turns are shown: a result prints under its call, in the call's turn, so turn ordinals and
`last::` counts are the same with or without it.

**Examples:**
```bash
# Only the size label (default)
.session.tail

# Each result beneath its call, long turns folded
.session.tail show_results::1

# Every line of every result, across the whole session
.session.tail last::0 full::1 show_results::1

# One turn of a given session, its results in full, as a fold hint names it
.session.tail session_id::feed0009 last::0 index::3 full::1 show_results::1
```

**Group:** [Output Control](../param_group/01_output_control.md)

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean | `1`, `true`, `yes` enable; absent, `0`, `false`, `no` disable |

### Referenced Parameter Groups
| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 1 | [Output Control](../param_group/01_output_control.md) | Full | `show_stat::`, `show_tokens::`, `show_tree::`, `show_topic::` |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 12 | [`.session.tail`](../command/12_session_tail.md) | unset | Prints each tool result beneath its call |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
