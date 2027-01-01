# Invariant: Session Family

### Scope

- **Purpose**: Define the session family grouping contract.
- **Responsibility**: What constitutes a family, flat vs hierarchical storage layouts.
- **In Scope**: Root session identification, agent session association, both storage layouts.
- **Out of Scope**: Entry parsing, token counting, display formatting.

### Statement

A **Session Family** is a root session plus all agent sessions it spawned. Agent sessions
are always subordinate to exactly one root session. The family grouping is invariant
regardless of storage layout (flat or hierarchical).

### Storage Layouts

| Layout | Detection | Agent Location |
|--------|-----------|----------------|
| Flat (older, B7) | No `{uuid}/` subdirectory present | `agent-{id}.jsonl` at project root |
| Hierarchical (newer, B13) | `{uuid}/subagents/` directory exists | `{uuid}/subagents/agent-{id}.jsonl` |

Both layouts coexist within a single project directory. Neither is deprecated.

### Contract

- Every `agent-*.jsonl` file belongs to exactly one root session
- Root sessions are identified by UUID-format filenames (`{uuid}.jsonl`)
- In flat layout: agent-to-root mapping is established via the `sessionId` field in the first agent entry
- In hierarchical layout: agent-to-root mapping is established by directory structure (`{uuid}/subagents/`)
- Both layouts must be discovered and supported simultaneously
- Agent entries thread internally via `parentUuid`: the first entry has `parentUuid: null`, subsequent entries reference the previous entry within the same agent session — never a root-session entry
- Agent metadata sidecars (`.meta.json`) may be empty (0 bytes); parsers must treat this as absent metadata, not a parse error
- All agents spawned from the same parent session share an identical `slug` value (three hyphenated words, e.g. `jaunty-painting-hinton`) — a human-friendly Session Family identifier

### Violation Conditions

- Treating agent sessions as top-level conversations (breaks family grouping)
- Assuming only one storage layout exists per project (both coexist)
- Using `sessionId` in hierarchical agents to establish family membership (use directory structure instead)
- Displaying root and agent sessions as siblings without family grouping

### Algorithms

| File | Relationship |
|------|-------------|
| `../algorithm/001_agent_session_tracking.md` | Layout examples and detection algorithms |

### Referenced Commands

| # | Command | Context |
|---|---------|---------|
| 7 | [`.project.list`](../cli/command/07_project_list.md) | Groups sessions into families for tree display |
| 15 | [`.usage.price`](../cli/command/15_usage_price.md) | Folds agent sessions into per-conversation cost totals (`agents::1`) |
| 17 | [`.session.show`](../cli/command/17_session_show.md) | Displays a single session (root or agent) |

### Sources

| File | Relationship |
|------|--------------|
| `claude_storage_core/src/family.rs` | `SessionFamily` Domain Type definition and `find_family()` discovery across both layouts |
