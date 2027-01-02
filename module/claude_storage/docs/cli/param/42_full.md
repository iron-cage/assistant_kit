# Parameter :: 42. `full::`

<!-- BUG-649 — the fold hint this parameter answers now names `.session.tail … full::1` -->
<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `full::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `full::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Print every body line of every turn instead of folding long turns behind a continuation hint.

**Type:** Boolean

**Fundamental Type:** Boolean

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)
- Absent is equivalent to `full::0`

**Default:** unset (folding active)

**Commands:** `.session.tail`

**Alias:** none

**Purpose:** `.session.tail` folds any turn longer than 8 body lines, printing the first 8 and replacing the remainder with `⋯ N more lines · clg .session.tail session_id::… last::0 index::N full::1`, the call that prints the turn whole. That keeps one long answer from pushing the rest of the window off screen, but it is the wrong default when the long turn is precisely what is being read. `full::1` lifts the cap for every turn in the window.

The fold counts **body lines as written**, not as wrapped by the terminal — a single 900-character paragraph is one line and is never folded. `full::1` therefore changes nothing for prose-heavy turns and everything for list-, diff-, or code-heavy ones.

**Interaction with `compact::`:** `compact::1` prints one line per turn regardless, so `full::1` has no effect alongside it — compact wins.

**Examples:**
```bash
# Fold long turns (default)
.session.tail

# Print every line of the last 4 turns
.session.tail full::1

# Read one long turn in its entirety
.session.tail last::1 full::1
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean | `1`, `true`, `yes` enable; absent, `0`, `false`, `no` disable |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 12 | [`.session.tail`](../command/12_session_tail.md) | unset | Disables the 8-line per-turn fold |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
