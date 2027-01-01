# Parameter :: 25. `last::`

### Scope

- **Purpose**: Specify the `last::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `last::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Number of trailing turns to print for `.session.tail`, or trailing messages shown by `.project.show`. Zero means show all.

**Type:** Integer

**Fundamental Type:** Integer

**Constraints:**
- Must be a non-negative integer
- `0` means no cap (all turns/messages shown)
- Error on negative: `"last must be non-negative"`

**Default:** `4` for `.session.tail`; `10` for `.project.show` (see Referenced Commands)

**Commands:** `.session.tail`, `.project.show`

**Alias:** `l`

**Purpose:** Caps how many trailing conversation units are printed. Mirrors `limit::`'s "0 = unlimited" convention, applied within a single resolved session rather than to sessions within a project. On `.session.tail`, counts **turns** — displayable groups of records, not raw JSONL records (see [`../command/12_session_tail.md`](../command/12_session_tail.md)'s Turn Grouping). On `.project.show`, caps the messages shown from the project's most-recently-active session, beneath the project summary block (see [`../command/03_project_show.md`](../command/03_project_show.md)).

**Unit differs by command:** `.session.tail`'s unit is a turn; `.project.show`'s is a raw entry. One assistant response commonly spans several records, so `.session.tail last::4` and `.project.show last::4` do not select the same amount of history.

**Examples:**
```bash
# Print the last 4 turns (default)
.session.tail

# Print the last 10 turns
.session.tail last::10

# Same, using the alias
.session.tail l::10

# Print all turns
.session.tail last::0

# Project overview with the default last 10 messages
.project.show

# Project overview with the last 25 messages instead
.project.show last::25
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Integer | Base type | Integer | Non-negative (≥ 0); `0` means no cap |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 3 | [`.project.show`](../command/03_project_show.md) | `10` | Caps trailing messages shown from the most-recently-active session |
| 12 | [`.session.tail`](../command/12_session_tail.md) | `4` | Caps trailing **turns** printed — not raw entries |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 6 | [Quick Context Refresh](../user_story/006_quick_context_refresh.md) | developer |
