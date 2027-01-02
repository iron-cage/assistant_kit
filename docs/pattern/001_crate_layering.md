# Pattern: Crate Layering

### Scope

- **Purpose**: Document the four-layer crate dependency hierarchy governing the assistant workspace.
- **Responsibility**: Describe the layer definitions, Layer Invariant, permitted dep directions, and crate-to-layer assignments.
- **In Scope**: Layer 0–3 definitions, Layer Invariant (no cross-layer-N deps) and its known deviations, dependency table, Layer * position (claude_storage_core, claude_auth, claude_quota, claude_journal, svg_chart, json_redact, claude_pty_core, claude_terminal_core — outside hierarchy).
- **Out of Scope**: Cross-workspace integration (→ `integration/001_consumer_integration.md`), privacy invariant (→ `invariant/001_privacy_invariant.md`).

### Problem

A workspace with 28 crates that have varying responsibilities risks uncontrolled dependency graphs — any crate can depend on any other, creating cycles and tight coupling. Without explicit layer rules, adding a dependency that "just works" today can create a cycle that prevents future refactoring or publishing.

### Solution

Strict four-layer hierarchy with one rule: **dependencies flow downward only**. No Layer N crate may depend on another Layer N crate.

```
Layer 3: assistant · assistant_kit                                   (cli + lib — not claude_-prefixed by design)
             ↓
Layer 2: dream                                                      (lib — not claude_-prefixed by design)
         claude_assets · claude_version · claude_runner · claude_profile · claude_storage · claude_journal_viewer  (cli)
             ↓
Layer 1: claude_assets_core · claude_profile_core † · claude_version_core · claude_runner_core · claude_journal_charts
         claude_daemon_core · claude_topic_core
             ↓
Layer 0: claude_core                                                  (zero workspace deps — ClaudePaths + process utilities)
         claude_session_core                                            (live-session registry; deps only on Layer * claude_storage_core)
         claude_context_report_core ‡                                   (context report model; deps only on Layer * claude_storage_core + json_redact)
         daemon_kit                                                     (zero workspace deps — generic single-instance daemon skeleton)
         child_supervisor                                               (PTY-child bookkeeping; deps only on Layer * claude_pty_core)
*        claude_storage_core                                            (zero-dep JSONL parser — no claude_core dep)
*        claude_auth                                                    (zero workspace deps — OAuth token refresh transport)
*        claude_quota                                                   (zero workspace deps — API rate-limit HTTP transport)
*        claude_journal                                                  (zero workspace deps — append-only event journal library)
*        svg_chart                                                       (zero workspace deps — SVG line/bar chart renderer)
*        json_redact                                                     (zero workspace deps — sensitive-value redaction)
*        claude_pty_core                                                 (zero workspace deps — pseudo-terminal session mechanics)
*        claude_terminal_core                                            (zero workspace deps — terminal output → readable plain text)
```

`†` participates in the one sanctioned same-layer exception — see **Sanctioned Same-Layer Exception** below.

`‡` docs-only planned crate — specified, no manifest, not a workspace member. Its layer is fixed in advance because the placement is load-bearing: see **Layer 0 By Dependency Shape** below.

**Dependencies per crate:**

| Layer | Crate | Kind | Binaries |
|-------|-------|------|----------|
| 0 | `claude_core` | lib | — |
| 0 | `claude_session_core` | lib | — |
| 0 | `claude_context_report_core` ‡ | lib (planned) | — |
| 0 | `daemon_kit` | lib | — |
| 0 | `child_supervisor` | lib | — |
| * | `claude_storage_core` | lib | — |
| * | `claude_auth` | lib | — |
| * | `claude_quota` | lib | — |
| * | `claude_journal` | lib | — |
| * | `svg_chart` | lib | — |
| * | `json_redact` | lib | — |
| * | `claude_pty_core` | lib | — |
| * | `claude_terminal_core` | lib | — |
| 1 | `claude_assets_core` | lib | — |
| 1 | `claude_profile_core` † | lib | — |
| 1 | `claude_version_core` | lib | — |
| 1 | `claude_runner_core` | lib | — |
| 1 | `claude_journal_charts` | lib | — |
| 1 | `claude_daemon_core` | lib | — |
| 1 | `claude_topic_core` | lib | — |
| 2 | `dream` | lib | — |
| 2 | `claude_assets` | cli | `claude_assets`, `cla` |
| 2 | `claude_profile` | cli | `clp`, `claude_profile` |
| 2 | `claude_storage` | cli | `clg`, `claude_storage` |
| 2 | `claude_runner` | cli | `clr`, `c`, `claude_runner` |
| 2 | `claude_version` | cli | `clv`, `claude_version` |
| 2 | `claude_journal_viewer` | cli | `clj` |
| 3 | `assistant` | cli | `ast`, `assistant` |
| 3 | `assistant_kit` | lib | — |

`*` = outside layer hierarchy.

**Layer `*` position:** Eight crates sit outside the numbered layer hierarchy. They have no workspace dependencies (only external crate deps):
- `claude_storage_core` — zero-dep JSONL parsing primitive; uses env-var paths, not `ClaudePaths`; wrapped by Layer 2's `claude_storage`
- `claude_auth` — OAuth token refresh transport; standalone primitive usable without any workspace dep
- `claude_quota` — API rate-limit HTTP transport; standalone primitive usable without any workspace dep
- `claude_journal` — append-only event journal library; zero workspace deps; wrapped by Layer 2's `claude_journal_viewer`
- `svg_chart` — SVG line/bar chart renderer wrapping `plotters`; zero workspace deps; wrapped by Layer 1's `claude_journal_charts`
- `json_redact` — domain-agnostic sensitive-value redaction; zero workspace deps; consumed by Layer 2's `claude_profile`
- `claude_pty_core` — pseudo-terminal session mechanics; zero workspace deps; consumed by Layer 1's `claude_daemon_core` and `claude_runner_core` (feature `pty`), and Layer 2's `claude_runner`
- `claude_terminal_core` — interprets a terminal output stream as readable plain text; zero workspace deps; consumed by Layer 2's `claude_runner`. Note it is *not* consumed by `claude_daemon_core`, which hosts the terminals: rendering their bytes needs neither a daemon nor a pty, so the daemon has no reason to depend on it

### Layer 0 By Dependency Shape

A crate whose *only* workspace dependencies are Layer `*` primitives belongs at **Layer 0**, not Layer 1. Layer `*` sits outside the numbered hierarchy, so depending on it consumes no layer budget — such a crate is as close to the root as `claude_core`, which has no workspace deps at all.

Four crates hold this position:

| Crate | Layer `*` deps | Consumed by |
|-------|----------------|-------------|
| `claude_session_core` | `claude_storage_core` | `claude_daemon_core` (Layer 1) |
| `claude_context_report_core` ‡ | `claude_storage_core`, `json_redact` | `claude_daemon_core` (Layer 1), `claude_runner` (Layer 2) |
| `daemon_kit` | none (zero workspace deps) | `claude_daemon_core` (Layer 1) |
| `child_supervisor` | `claude_pty_core` | `claude_daemon_core` (Layer 1) |

**The placement is load-bearing, not cosmetic.** Both crates have a Layer 1 consumer. Placing either at Layer 1 — the intuitive spot for "domain logic over a primitive" — would make that edge a same-layer dependency, which the Layer Invariant forbids and `cl1_no_same_layer_deps` fails. The alternative would be a second sanctioned exception, buying with a permanent hole in the invariant what the correct layer assignment gives for free.

The test to apply when adding a crate is therefore mechanical: **list its workspace deps; if every one is Layer `*`, it is Layer 0.** Reaching for Layer 1 because the crate "feels like domain logic" is how a same-layer edge gets proposed.

### Sanctioned Same-Layer Exception

The Layer Invariant admits exactly one exception, registered in `ALLOWED_SAME_LAYER_DEPS` in `module/assistant/tests/workspace_invariants.rs` and enforced by the `cl1_no_same_layer_deps` test — any same-layer edge not on that list fails the suite.

| Edge | Both at | Conditionality | Status |
|------|---------|----------------|--------|
| `claude_profile_core` → `claude_runner_core` | Layer 1 | `optional = true`; activates only when the `enabled` feature is requested | Sanctioned |

It creates no build cycle precisely because it is optional: the dependency is absent unless a consumer asks for `enabled`. Adding any further same-layer edge requires both a new `ALLOWED_SAME_LAYER_DEPS` entry with a justification comment and a corresponding row here — the test is the enforcement point, this table is its documentation counterpart.

**The daemon stack introduces no exception.** `claude_daemon_core` (Layer 1) depends on `claude_session_core`, which is Layer 0 — its only workspace dependency is Layer `*`'s `claude_storage_core`, so it sits alongside `claude_core` rather than in Layer 1. `claude_pty_core` has zero workspace dependencies and is Layer `*`. The same reasoning places `daemon_kit` (zero workspace deps) and `child_supervisor` (its only workspace dep is Layer `*`'s `claude_pty_core`) at Layer 0 rather than Layer 1, even though both exist solely to be split out of, and depended on by, `claude_daemon_core` — single-consumer status doesn't change the by-dependency-shape test. Every daemon-stack edge therefore flows strictly downward and is verified by `cl2_deps_flow_downward_only`.

### Applicability

This pattern applies when:
- Multiple related crates need clear ownership boundaries
- Higher-layer crates must be able to compose lower-layer crates without circular deps
- Individual crates in lower layers must be publishable and usable independently

### Consequences

**Benefits:**
- Layer Invariant prevents circular dependencies at compile time
- Lower-layer crates (Layer 0, 1) are publishable and usable without upper-layer overhead
- Adding a new crate only requires deciding which layer it belongs to

**Costs:**
- Breaking Layer Invariant requires refactoring to introduce a new layer or extract shared code
- Same-layer crates that need to share logic must move shared code down a layer

### Features

| File | Relationship |
|------|--------------|
| [feature/001_workspace_design.md](../feature/001_workspace_design.md) | Crate inventory that follows this pattern |

### Invariants

| File | Relationship |
|------|--------------|
| [invariant/001_privacy_invariant.md](../invariant/001_privacy_invariant.md) | Privacy constraint: no private consumer workspace deps |

### Sources

| File | Relationship |
|------|--------------|
| `../../Cargo.toml` | Workspace manifest enforcing member deps |

### Provenance

| File | Relationship |
|------|--------------|
| `spec.md` (deleted — migrated here) | Four-Layer Crate Architecture section |
