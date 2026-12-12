# Invariant: Safety Guarantees

### Scope

- **Purpose**: Prevent data corruption in Claude Code's append-only JSONL storage through safe write patterns and format validation.
- **Responsibility**: Documents the three safety guarantees: append-only semantics, atomic writes, and format validation.
- **In Scope**: Append-only write contract, temp-file-rename atomic pattern, JSONL structure validation on read.
- **Out of Scope**: Performance constraints (→ `invariant/002_performance.md`), path encoding safety (→ `algorithm/001_path_encoding.md`).

### Invariant Statement

For all write operations: the library NEVER modifies or deletes existing JSONL entries. New entries are appended only. Write failures leave existing data intact. Every read validates JSONL structure before returning data.

### Enforcement Mechanism

**Append-only writes:** `Session::append_entry()` opens the session file in append mode only. No existing bytes are overwritten.

**Atomic write pattern (not currently implemented):** this section originally described a three-step temp-file-rename sequence — (1) write to a temporary file in the same directory, (2) `fsync` it, (3) rename it over the target — as an enforced mechanism. A full-crate grep (`rename\(`, `fsync`, `sync_all`/`sync_data`) during task 563 (re-verifying the write-path docs) found no such sequence anywhere in `src/`: `Session::append_entry()`, the crate's only session-write path, uses plain append-mode writes (see **Append-only writes** above); `export.rs`'s one `sync_all()` call is for export output, unrelated to session storage. Whether to implement temp-file-rename for some write path, or remove this invariant, is an open decision outside task 563's scope — left here as a flagged, not silently fixed, gap.

**Format validation:** All JSON parsing validates structure and syntax. A line with invalid JSON syntax is silently skipped line-by-line, not surfaced with a warning (BUG-489). A line that fails to decode as UTF-8 (e.g. a crash-truncated write) is silently skipped the same way by every JSONL reader in this crate: `Session::search()` and `export::export_json()` (BUG-503), plus `Session::load_entries()`, `Session::count_entries()`, and `Session::stats()` (BUG-508) — all five now stream per-line via `BufReader::lines()` rather than validating UTF-8 across the whole file at once with `fs::read_to_string()`. The library never panics on corrupted input.

**Path safety:** `encode_path()` and `decode_path()` prevent path traversal by normalizing separators. Raw paths are never interpolated into filesystem operations without encoding.

### Violation Consequences

An append-only violation (accidental truncation or overwrite) would silently destroy conversation history with no recovery path (there is no backup mechanism). An atomic write failure leaving a partially written file would corrupt the session, causing parse errors and data loss for that session. Format validation failure (panic on corrupted input) would crash the application.

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| source | `../../src/session.rs` | append_entry() implementation (append-only; no temp-file-rename step exists here) |
| source | `../../src/json.rs` | Format validation during JSONL parse |
| doc | `../data_structure/001_storage_hierarchy.md` | Session type that enforces append-only semantics |
| doc | `../algorithm/001_path_encoding.md` | encode_path()/decode_path() — path safety mechanism referenced above |

### Sources

| File | Notes |
|------|-------|
| `spec.md` (deleted — migrated here) | Combined specification; safety guarantees section extracted here |
