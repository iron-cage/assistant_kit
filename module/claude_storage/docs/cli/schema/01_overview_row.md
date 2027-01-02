# Schema :: 1. `OverviewRow`

<!-- BUG-664 — its source citations name an item and its file, not a line -->

### Scope

- **Purpose**: Specify the `OverviewRow` output schema.
- **Responsibility**: Field names, kinds, optionality, provenance, and command cross-refs for `OverviewRow`.
- **In Scope**: Field definitions, stored-vs-computed provenance, `unilang::data::Kind` typing.
- **Out of Scope**: Command invocation syntax (→ `command/`), parameter definitions (→ `param/`), type constraints (→ `type/`).

One row of `.project.list`'s default (`detail::projects`) terse overview — one entry per project. The first four fields are the stored struct `OverviewRow` (`src/cli/projects_overview.rs`); the last three are computed at render time (via `Liveness`, `path_is_present()`, and a cwd comparison — see `src/cli/liveness.rs`, `src/cli/projects_overview.rs`) rather than stored on the row, but are part of the output a reader sees and so are included here. Named and typed in `unilang`'s `Kind` vocabulary (the same vocabulary `unilang::data::OutputSchema`/`OutputFieldDefinition` use):

| Field | Kind | Optional | Stored on `OverviewRow`? | Description |
|-------|------|----------|--------------------------|--------------|
| `display_path` | `String` | required | yes | Full decoded project path (the `PROJECT` column) |
| `last_mtime` | `DateTime` | required | yes | Timestamp of the most recent non-zero-byte session (the `LAST` column renders this as a relative age, e.g. `2h ago`) |
| `conversations` | `Integer` | required | yes | Root conversation count (the `CONV` column) |
| `agents` | `Integer` | required | yes | Agent session count across those conversations (the `AGENTS` column; `0` renders as `·`) |
| `status` | `Enum(working,waiting)` | optional | no — computed | Attached-process state (the `STATUS` column); absent means no process was detected, never "confirmed not running" — see [`command/07_project_list.md` § Session Liveness](../command/07_project_list.md#session-liveness) |
| `path_exists` | `Boolean` | optional | no — computed | Whether the decoded path names a directory that still exists; `false` is the `⚠ gone` marker. Absent/`true` is the common case and is never rendered |
| `is_current` | `Boolean` | optional | no — computed | Whether this row's path equals the current working directory (the `▸` gutter); `false`/absent is never rendered |

As a `unilang::data::OutputSchema`, the whole `detail::projects` result is `kind: List(Object)` with the seven fields above — see `unilang`'s `docs/invariant/007_kind_description_language.md` (as of this writing, a local, not-yet-published addition to the `unilang` repo at `/home/user1/pro/lib/yrd_core/unilang/dev/module/unilang/`) for what `List(Object)` means in that vocabulary.

**This table is documentation only** — it names the schema `.project.list` *could* declare, not one it does today. `.project.list` always returns `OutputData::new(output, "text")` (`src/cli/projects.rs`, all 4 call sites); there is no JSON/structured output mode for any of its four shapes (`detail::projects`/`detail::sessions`, flat/tree). Declaring `output_schema:` in `unilang.commands.yaml` without first adding a matching structured-output mode would describe data the command doesn't actually produce. Adding that mode (and then the real `output_schema:` declaration) is a separate, not-yet-decided feature change.

### Referenced Commands

| # | Command | View | Status |
|---|---------|------|--------|
| 7 | [`.project.list`](../command/07_project_list.md) | `detail::projects` (default) | Documentation only — no structured output mode exists yet |
