# API: TOML I/O

### Scope

- **Purpose**: Document the programmatic interface of the claude_core `toml_io` module.
- **Responsibility**: Specify the tiered (project + user) flat-TOML key-value read/write contract.
- **In Scope**: `get_tiered`, `set_user_tier`, `remove_user_tier`.
- **Out of Scope**: Path resolution (→ `paths` module, undocumented at this level), process utilities (→ `process` module, undocumented at this level), flat-JSON KV I/O (→ `settings_io` module, `001_settings_io.md`).

### Abstract

`claude_core::toml_io` is the shared Layer 0 primitive for reading and writing TOML config files (`~/.clr/config.toml`, project-level `.clr.toml`, and similar) across a 2-tier project/user hierarchy. It parses with the `toml` crate — the same grammar `clr run`'s config tier uses — so every reader of the same file agrees on the same value for the same key (BUG-593; before the fix, a hand-rolled line-oriented subset parser silently disagreed with `clr run` on a trailing comment, a literal string, a `[table]` header, or a duplicate key). Only string values are ever returned by the string-typed getter; every other value type (numbers, bools, arrays, inline tables) is preserved through read-modify-write but never surfaced as a string — this is what prevents a targeted single-key write from silently deleting sibling settings of a type this module doesn't interpret. Writes are atomic (temp file + rename). Added for `claude_runner_core::resolve_isolated_default_model()` to resolve a `model` preference across `.clr.toml`/`config.toml` tiers, mirroring `settings_io`'s existing JSON engine's design.

### Operations

#### `get_tiered(project_path: Option<&Path>, user_path: &Path, key: &str) -> Option<String>`

Returns a key's string value, checking `project_path` first (if given) then `user_path`. Missing files are treated as absent, not an error. Returns `None` if the key is absent from both tiers, if its value is present but not a string (numbers, bools, arrays, and inline tables are treated as "no preference" rather than coerced to a string), or if a tier's file fails to parse as TOML (BUG-593: a malformed file is treated as absent, never misread — this is the one case where `get_tiered` does not match `clr run`'s hard failure on the same file; see `## Compatibility Guarantees`).

#### `set_user_tier(user_path: &Path, key: &str, value: &str) -> Result<(), io::Error>`

Writes (or updates) a single key in the user-tier file, creating the file if absent. Every other key's raw value text is preserved unchanged, regardless of its type. Atomic write.

#### `remove_user_tier(user_path: &Path, key: &str) -> Result<(), io::Error>`

Removes a single key from the user-tier file. Every other key's raw value text is preserved unchanged. No-op (no write, no file created) if the key or the file itself is absent — mirrors `settings_io::remove_setting`'s idempotent-reset semantics. Consumers: `.model reset_model::`/`reset_effort_level::` and `.provider.select reset::`. Atomic write.

### Error Handling

`get_tiered` never returns an `Err` — any read failure (missing file, permission error, malformed line) is treated as "no value found" for that tier, consistent with the tiered-lookup contract's `Option<String>` return type. `set_user_tier` and `remove_user_tier` return `Result<(), io::Error>`; a missing file is treated as an empty starting state (for removal: a no-op success) rather than erroring, and the write itself fails loudly if the atomic rename cannot complete.

### Compatibility Guarantees

- `get_tiered` always prefers `project_path` over `user_path` when both provide a value for the same key.
- `set_user_tier` and `remove_user_tier` never alter any key other than the one targeted — sibling keys' value and table placement survive read-modify-write (BUG-593: a sibling `[table]`'s keys are never moved to the top level). Comments and exact formatting are not preserved on write — this was true before BUG-593 too and is unchanged by the fix.
- Only string values are ever returned by `get_tiered`; every other TOML value type is preserved on write but never surfaced as a string.
- `get_tiered` treats a malformed TOML file as absent for that tier (never misread) rather than erroring; `set_user_tier`/`remove_user_tier` error on a malformed *existing* file rather than silently discarding its content. Neither matches `clr run`'s hard failure on a malformed file — see `## Fix Location`'s "Malformed file" item in BUG-593, a deliberately deferred decision, not an oversight.

<!-- BUG-593 — fixed: every reader now parses with the `toml` crate, the same grammar `clr run` uses; a write never flattens a `[table]`'s keys to the top level. -->

### Sources

| File | Relationship |
|------|--------------|
| `../../src/toml_io.rs` | `get_tiered`, `set_user_tier`, `remove_user_tier`; parses/serializes via the `toml` crate (BUG-593) |

### Tests

| File | Relationship |
|------|--------------|
| `../../tests/toml_io_test.rs` | Tier-merge precedence, type-rejection, absent-file, and sibling-key-preservation coverage |
