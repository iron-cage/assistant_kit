# src/cli/

CLI command routines for `claude_storage`. Each file owns one command (or a
closely related cluster of commands), keeping individual files focused and
navigable.

## Responsibility Table

| File | Responsibility |
|------|----------------|
| `mod.rs` | Module declarations and public re-exports |
| `storage.rs` | Shared storage factory, path resolution, project + session address helpers |
| `scope.rs` | Shared `scope::`/`path::` validation and project resolution |
| `color.rs` | Hand-rolled ANSI color helpers for `.project.show`/`.session.show`/`.session.tail` output |
| `format.rs` | Content-block rendering, relative/absolute time formatting, width-aware eliding |
| `liveness.rs` | Attached-process detection — which sessions have a Claude Code process running |
| `field_selector.rs` | `FieldSelector` type — `fields::` attribute-projection parsing/validation |
| `status.rs` | `.storage.show` command — project stats for a path |
| `show.rs` | `.project.show` and `.session.show` commands — project overview and session viewer |
| `count.rs` | `.storage.count` command — fast entry/session/project/conversation counters |
| `search.rs` | `.session.search` command — full-text search across session content |
| `export.rs` | `.session.export` command — session export to markdown/JSON/text |
| `projects.rs` | `.project.list` command — agent-aware session-first view; family/conversation types |
| `projects_overview.rs` | `.project.list` terse rendering — flat recency table and directory tree |
| `session.rs` | `.project.locate`, `.project.exists`, `.session_dir.locate`, `.session_dir.ensure`, `.session.locate` commands |
| `tail.rs` | `.session.tail` command — last N conversation turns of a session |
| `usage.rs` | `.usage.list` command — per-session usage table (turns, tokens, duration, dir) |
| `rollup.rs` | `.usage.aggregate` command — flexible grouped/filtered/sorted/projected token-usage rollup |
| `cost.rs` | `.usage.price` command — per-conversation cost table with agent fold-in and pricing |
| `exit_code.rs` | The exit code a failed one-shot command ends with |
