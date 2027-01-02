# Invariant: NFR Conformance

### Scope

- **Purpose**: Document the non-functional constraints that claude_runner_core must always satisfy.
- **Responsibility**: State dependency count limits, performance targets, type-safety requirements, and feature flag structure.
- **In Scope**: Minimal dependencies (NFR-1), fast execution setup (NFR-2), type safety (NFR-3), no deprecated API (NFR-5), feature flag conformance (NFR-7).
- **Out of Scope**: Single execution point rule (→ `invariant/001_single_execution_point.md`), API contracts (→ `api/001_execution_api.md`).

### Invariant Statement

claude_runner_core must satisfy all of the following constraints simultaneously. Violation of any constraint is a conformance failure.

### Enforcement Mechanism

#### NFR-1: Minimal Dependencies

**Fix(BUG-628):** this section originally claimed zero crates.io dependencies and no workspace-crate dependencies beyond `error_tools` — true at the crate's `init` commit, but the dependency footprint has since grown deliberately as features were added. The constraint below reflects the current, intentional footprint rather than the original zero-dependency ideal.

claude_runner_core's actual dependencies (`Cargo.toml`):
- `claude_core` (workspace crate, **non-optional**) — shared process/path primitives used throughout the crate.
- `tempfile` (crates.io, **non-optional**) — backs `create_isolated_home()`'s random-suffixed, permission-hardened temp-HOME creation (see `docs/feature/004_run_isolated.md`, BUG-627).
- `error_tools` (crates.io, optional, feature-gated under `enabled`) — as originally documented.
- `serde` / `serde_json` (crates.io, optional, feature-gated under `enabled`) — structured JSON handling for the control protocol / session data.
- `claude_storage_core` (workspace crate, optional, feature-gated under `ps_table` only) — session-table data for `render_active_sessions_table`.
- `data_fmt` (crates.io, optional, feature-gated under `ps_table` only) — table-rendering helpers for process listings, deliberately kept out of `enabled` so plain consumers never pull it in (see `Cargo.toml`'s own comment on this line).
- `claude_pty_core` (workspace crate, optional, feature-gated under `pty` only) — backs `spawn_pty()`, claude on a fresh pty for a caller relaying to the operator's real terminal (BUG-674); kept out of `enabled` for the same reason as `data_fmt`.

No dependency beyond this list may be added without updating this invariant. Any new optional dependency must be feature-gated (never unconditionally pulled into `default`/`enabled` unless genuinely needed by every consumer).

The `enabled` feature must activate both `"error_tools/enabled"` and `"error_tools/error_untyped"`. Without explicit propagation, `error_tools::Result` and `error_tools::Error` (from anyhow) are unavailable, causing compile failure. This is required because `error_tools` is published with `default-features = false`.

**Enforced by:** `Cargo.toml` structure; `cargo +nightly udeps` detects unused dependencies.

#### NFR-2: Fast Execution Setup

Builder construction and `Command` setup must complete in under 10ms. Process execution time (waiting for Claude Code to finish) is excluded from this constraint.

**Enforced by:** Performance benchmark test.

#### NFR-3: Type Safety

Configuration parameters that have a fixed value set must use enum types, not raw strings:
- Tool approval: `ActionMode` (not `&str`)
- Logging: `LogLevel` (not `&str`)
- Output: `OutputFormat` (not `&str`)
- Input: `InputFormat` (not `&str`)
- Permissions: `PermissionMode` (not `&str`)
- Effort: `EffortLevel` (not `&str`)

Negative token limits are prevented by using `u32` or similar unsigned types where applicable.

**Enforced by:** Type signatures in `src/types.rs` and `src/command/mod.rs`.

#### NFR-5: No Deprecated API

The following methods must not exist in this crate:
- `ClaudeCommand::generate()` (old factory method)
- `execute_non_interactive()` (old execution method)

Their absence is proven by compile-time absence and verified by `tests/verification_negative_criteria_test.rs`.

#### NFR-7: Feature Flag Structure

**Fix(BUG-628):** this section's `enabled` list and feature count are stale — corrected below to match `Cargo.toml`.

`Cargo.toml` must declare exactly these 4 features:
```
default  = ["enabled"]
full     = ["enabled"]
enabled  = ["dep:error_tools", "error_tools/enabled", "error_tools/error_untyped", "dep:serde", "dep:serde_json"]
ps_table = ["dep:data_fmt", "data_fmt/enabled", "data_fmt/terminal_size", "dep:claude_storage_core", "claude_storage_core/enabled"]
```

`ps_table` is additive, opt-in, and deliberately excluded from `enabled`/`default`/`full` — it exists so process-listing table rendering (`render_ps_table`, `render_active_sessions_table`) is available to consumers that want it without forcing `data_fmt`/`claude_storage_core` onto every consumer of the crate's core execution API.

This structure follows the assistant workspace standard and ensures correct error type availability.

### Violation Consequences

- **NFR-1 violation:** Introduces transitive dependency risk and binary bloat; `cargo udeps` fails
- **NFR-2 violation:** Automation workflows pay unexpected CPU overhead on every command construction
- **NFR-3 violation:** Callers can pass invalid string values; bugs surface at runtime not compile time
- **NFR-5 violation:** Old API re-introduced breaks the verified migration; verification tests fail
- **NFR-7 violation:** Compilation fails when `error_tools::Result`/`Error` are referenced

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| doc | [invariant/001_single_execution_point.md](001_single_execution_point.md) | Complementary structural invariant |
| doc | [data_structure/001_command_types.md](../data_structure/001_command_types.md) | Type-safe enums that satisfy NFR-3 |
| source | `../../Cargo.toml` | Dependency and feature flag definitions |
| source | `../../src/types.rs` | Enum type definitions |
| test | `../../tests/verification_negative_criteria_test.rs` | NFR-5 enforcement |

### Sources

| File | Notes |
|------|-------|
| `spec.md` (deleted — migrated here) | NFR-1 through NFR-7, External Dependencies (error_tools feature propagation rationale), Conformance Checklist (NFR section) |
