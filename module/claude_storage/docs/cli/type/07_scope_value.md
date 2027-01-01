# Type :: 7. `ScopeValue`

### Scope

- **Purpose**: Specify the `ScopeValue` semantic type.
- **Responsibility**: Validation rules, fundamental type, and parameter mapping for `ScopeValue`.
- **In Scope**: Parsing rules, valid/invalid values, error messages.
- **Out of Scope**: Parameter usage (→ `param/`), command context (→ `command/`).

**Purpose:** Controls the discovery boundary for session/project listing across the Scope Configuration group's specified commands (`.storage.count`, `.session.search`, `.session.show`, `.session.export`, `.project.list`, `.usage.list`, `.usage.aggregate` — see Commands below). Defines how broadly to search for matching projects relative to a filesystem anchor path.

**Fundamental Type:** Wrapper around string enum

**Constants:**
- LOCAL = `"local"` (current project only)
- RELEVANT = `"relevant"` (ancestor chain up to `/`)
- UNDER = `"under"` (descendant subtree)
- GLOBAL = `"global"` (all projects)
- AROUND = `"around"` (ancestors + current + descendants — bidirectional) **(default)**
- DEFAULT = AROUND

**Constraints:**
- Valid values: `relevant`, `local`, `under`, `global`, `around`
- Case-insensitive on parse
- Error on invalid: `"scope must be relevant|local|under|global|around, got {value}"`

**Parsing:**
```
Parse string to enum variant (case-insensitive):
  Input: "local"    → ScopeValue::Local
  Input: "relevant" → ScopeValue::Relevant
  Input: "under"    → ScopeValue::Under
  Input: "global"   → ScopeValue::Global
  Input: "around"   → ScopeValue::Around
  Error: "scope must be relevant|local|under|global|around, got {value}"
```

**Methods:**
- `get() -> string` — Canonical lowercase variant name
- `is_default() -> boolean` — True when scope is Around
- `requires_path() -> boolean` — True for Under and Around scopes (path:: optional anchor)
- `ignores_path() -> boolean` — True for Global scope

**Scope comparison:**

| Variant | Direction | Breadth | Composition |
|---------|-----------|---------|-------------|
| `local` | — | 1 project | Exact match of CWD only |
| `relevant` | Up ↑ (ancestors) | N projects | Ancestor walk from CWD to `/` |
| `under` | Down ↓ (descendants) | N projects | Subtree rooted at CWD |
| `around` | Bidirectional ↑↓ | N projects | `relevant` ∪ `under` (deduplicated) |
| `global` | — | All projects | All projects regardless of path |

**`around` semantics:** Union of `relevant` and `under` with deduplication. Ancestor results listed first (CWD → `/`), then descendant results below CWD. Projects appearing in both (including CWD itself) appear once. Models the "project neighborhood" — what governs this work and what lives under it.

**Commands:** `.storage.count`, `.session.search`, `.session.show`, `.session.export`, `.project.list`, `.usage.list`, `.usage.aggregate`; all seven implemented — see Referenced Commands below for per-command status.

### Referenced Commands

| # | Command | Via Parameter | Status |
|---|---------|---------------|--------|
| 4 | [`.storage.count`](../command/04_storage_count.md) | `scope::` | Implemented |
| 5 | [`.session.search`](../command/05_session_search.md) | `scope::` | Implemented |
| 6 | [`.session.export`](../command/06_session_export.md) | `scope::` | Implemented |
| 7 | [`.project.list`](../command/07_project_list.md) | `scope::` | Implemented |
| 13 | [`.usage.list`](../command/13_usage_list.md) | `scope::` | Implemented |
| 14 | [`.usage.aggregate`](../command/14_usage_aggregate.md) | `scope::` | Implemented |
| 17 | [`.session.show`](../command/17_session_show.md) | `scope::` | Implemented |

### Referenced Parameters

| # | Parameter | Commands |
|---|-----------|----------|
| 12 | [`scope::`](../param/12_scope.md) | 7 |
