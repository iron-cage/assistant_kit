# API: TOML I/O

### Scope

- **Purpose**: Document the programmatic interface of the claude_core `toml_io` module.
- **Responsibility**: Specify the tiered (project + user) flat-TOML key-value read/write contract.
- **In Scope**: `get_tiered`, `set_user_tier`, `remove_user_tier`.
- **Out of Scope**: Path resolution (→ `paths` module, undocumented at this level), process utilities (→ `process` module, undocumented at this level), flat-JSON KV I/O (→ `settings_io` module, `001_settings_io.md`).

### Abstract

`claude_core::toml_io` is the shared Layer 0 primitive for reading and writing TOML config files (`~/.clr/config.toml`, project-level `.clr.toml`, and similar) across a 2-tier project/user hierarchy. Fix(BUG-593): it parses with the `toml` crate — the same grammar `clr run` uses (`claude_runner::cli::config::read_toml_table`) — so every reader of one of these files agrees on the same key's value, or refuses the file the same way; a prior hand-rolled line-oriented subset silently diverged from real TOML on trailing comments, literal strings, `[table]` headers, and duplicate keys. Only plain string values at the document's top level are returned; every other top-level key and every table's own contents survive a write untouched (comments do not — see `src/toml_io.rs`'s module doc). Writes are atomic (temp file + rename). Added for `claude_runner_core::resolve_isolated_default_model()` to resolve a `model` preference across `.clr.toml`/`config.toml` tiers, mirroring `settings_io`'s existing JSON engine's design.

### Operations

#### `get_tiered(project_path: Option<&Path>, user_path: &Path, key: &str) -> Option<String>`

Returns a key's string value, checking `project_path` first (if given) then `user_path`. Missing files are treated as absent, not an error. Returns `None` if the key is absent from both tiers, if its value is present but not a plain string, or if its value lives inside a `[table]` rather than at the document's top level (numbers, bools, arrays, inline tables, and nested-table values are all treated as "no preference" rather than coerced to a string).

#### `set_user_tier(user_path: &Path, key: &str, value: &str) -> Result<(), io::Error>`

Writes (or updates) a single top-level key in the user-tier file, creating the file if absent. Every other top-level key and every table's own contents are preserved unchanged (comments are not — see `src/toml_io.rs`'s module doc). Atomic write.

#### `remove_user_tier(user_path: &Path, key: &str) -> Result<(), io::Error>`

Removes a single top-level key from the user-tier file. Every other top-level key and every table's own contents are preserved unchanged. No-op (no write, no file created) if the key or the file itself is absent — mirrors `settings_io::remove_setting`'s idempotent-reset semantics. Consumers: `.model reset_model::`/`reset_effort_level::` and `.provider.select reset::`. Atomic write.

### Error Handling

`get_tiered` never returns an `Err` — any read failure (missing file, permission error, malformed TOML) is treated as "no value found" for that tier, consistent with the tiered-lookup contract's `Option<String>` return type. `set_user_tier` and `remove_user_tier` return `Result<(), io::Error>`; a missing file is treated as an empty starting state (for removal: a no-op success), an existing file that fails to parse as TOML is a loud `Err` (never silently overwritten), and the write itself fails loudly if serialization or the atomic rename cannot complete.

### Compatibility Guarantees

- `get_tiered` always prefers `project_path` over `user_path` when both provide a value for the same key.
- `set_user_tier` and `remove_user_tier` never alter any top-level key other than the one targeted, and never move a key into or out of a table — but a write re-serializes the whole document, so exact formatting (comments, quote style, key order) is not guaranteed to survive byte-for-byte, only values and table structure.
- Any plain TOML string (basic double-quoted or literal single-quoted) at the document's top level is returned by `get_tiered`; every other TOML value type and shape (including a value nested inside a table) is preserved on write but never surfaced as a string by `get_tiered`.

### Sources

| File | Relationship |
|------|--------------|
| `../../src/toml_io.rs` | `get_tiered`, `set_user_tier`, `remove_user_tier` — built on the `toml` crate, not a hand-rolled parser (Fix(BUG-593)) |

### Tests

| File | Relationship |
|------|--------------|
| `../../tests/toml_io_test.rs` | Tier-merge precedence, type-rejection, absent-file, and sibling-key-preservation coverage |
