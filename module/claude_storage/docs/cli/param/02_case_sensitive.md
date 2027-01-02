# Parameter :: 2. `case_sensitive::`

<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Specify the `case_sensitive::` CLI parameter.
- **Responsibility**: Type, defaults, valid values, and command usage for `case_sensitive::`.
- **In Scope**: Value constraints, default behavior, command interactions.
- **Out of Scope**: Type definitions (→ `type/`), command behavior (→ `command/`).

Enable case-sensitive matching in search operations.

**Type:** Boolean

**Fundamental Type:** Boolean flag

**Constraints:**
- Valid values: `1`, `true` or `yes` turn it on; `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)
- `0` = case-insensitive (default)
- `1` = case-sensitive

**Default:** `0` (case-insensitive)

**Commands:** `.session.search`

**Purpose:** Controls whether search matches are case-sensitive. Default case-insensitive mode is practical for most searches; enable case-sensitive when searching for identifiers, variable names, or other case-significant strings.

**Examples:**
```bash
# Valid values
case_sensitive::0     # Case-insensitive (default)
case_sensitive::1     # Case-sensitive
case_sensitive::true  # Case-sensitive, as case_sensitive::1

# Invalid values
case_sensitive::abc   # Argument Error: Cannot coerce value for argument 'case_sensitive' to Boolean. Invalid boolean value
```

### Referenced Type
| Type | Kind | Fundamental | Key Constraint |
|------|------|-------------|----------------|
| Boolean | Base type | Boolean flag | `1`, `true`, `yes` on; `0`, `false`, `no` off |

### Referenced Commands
| # | Command | Default | Notes |
|---|---------|---------|-------|
| 5 | [`.session.search`](../command/05_session_search.md) | `0` | Enables case-sensitive matching |

### Referenced User Stories
| # | User Story | Persona |
|---|------------|---------|
| 2 | [Find Past Conversation](../user_story/002_find_past_conversation.md) | developer |
