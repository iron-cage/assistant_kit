# Pitfall: Parameter Validation Not Implied By Default

<!-- BUG-658 — a path or project id is rejected when blank, but never trimmed -->
<!-- BUG-659 — an empty-value test gives `param::""`; the bare form never reaches the routine -->
<!-- BUG-664 — its source citations name an item and its file, not a line -->
<!-- BUG-668 — a Boolean needs no check of its own: unilang's parse takes its six spellings -->

### Scope

- **Purpose**: Document the parameter validation pitfall.
- **Responsibility**: Why default values do not substitute for explicit validation.
- **In Scope**: Parameter validation requirement for all constrained parameters.
- **Out of Scope**: Type system guarantees, unilang dispatch behaviour.

### Pitfall

Default parameter values **do not prevent invalid input**. A parameter with a default of `0`
(boolean false) still accepts `"banana"` if the command routine does not explicitly validate it.
This was documented as Finding #010 after observing inconsistent validation across command routines.

### Trigger

Adding a new parameter with a documented default value and assuming unilang will reject
out-of-range input. Unilang checks a value only against its declared kind: it parses a
Boolean or an Integer, and every other constraint is the command routine's to check.

### Required Pattern

Every parameter with value constraints must include explicit validation:

- **Boolean**: nothing to add; unilang's parse takes `1`, `true` or `yes` and `0`, `false` or `no`, in any case, and rejects anything else (exit 1)
- **Integer** (`min_entries::`, `limit::`): unilang parses it; reject negative values or values outside range
- **Enum** (`target::`, `entry_type::`): match arms must be exhaustive against the param/ spec; include a catch-all arm that returns an argument error
- **Non-empty string** (`query::`): trim and reject whitespace-only values.
  A path (`path::`, `output::`) or project id is rejected when blank but never trimmed: read it through `storage_path_param` or `project_id_param`

Apply these validation patterns uniformly — copy from an existing command routine that already validates the same type.

Test each check with a value that reaches it, `param::""` (in a shell, `'param::""'`) or spaces where the value is trimmed, and assert the check's own message.
A bare `param::` is the parser's error, which names the parameter too, so a test asserting only a failure passes without the check.

### Source Reference

`src/cli/mod.rs` — `## Known Pitfalls § Parameter Validation Consistency (Finding #010)`

### Referenced Commands

| # | Command | Notes |
|---|---------|-------|
| All 16 | *(all commands)* | Applies to every command accepting constrained parameters |

### Sources

- `src/cli/mod.rs` — Finding #010, in the module doc comment's Known Pitfalls
- `search_routine()` (`src/cli/search.rs`) — explicit trim-and-reject pattern example, on `query::`
- `search_routine()` (`src/cli/search.rs`) — exhaustive enum match arm pattern example: its `entry_type::` match rejects any value it doesn't name
- `storage_path_param()` (`src/cli/storage.rs`) — the blank check every `StoragePath` read goes through
