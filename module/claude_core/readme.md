# claude_core

Layer 0 shared primitives for the assistant workspace. Zero internal workspace-crate
dependencies. One external dependency, `toml` (BUG-593): `toml_io` must parse the same
grammar `clr run` does, and `toml` is already a workspace dependency — see
`docs/api/002_toml_io.md`.

## Responsibility Table

| File | Responsibility |
|------|---------------|
| `Cargo.toml` | Crate manifest: zero internal-crate deps; `toml` (external) for `toml_io` |
| `src/` | `ClaudePaths`, process scanner/signal utilities, atomic file I/O with trace redaction, atomic settings/config I/O (JSON + TOML) |
| `docs/` | Public API contracts for `settings_io`, `toml_io`, and `file_io` |
| `tests/` | Unit tests for paths, process scanning, file I/O, settings/TOML I/O |
| `verb/` | Shell scripts for each `do` protocol verb. |
