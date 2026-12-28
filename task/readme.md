<!-- task_system_metadata
type: root
version: 1.0
highest_id: 563
last_allocation:
  id: 563
  crate: claude_storage_core
  timestamp: 2026-12-12T00:00:00Z
-->

# Task Management

**Reconstruction notice (2026-12-28):** This entire `task/` tree was lost — it existed only as uncommitted working-tree state in a checkout that was later replaced by a fresh `git clone` (confirmed via `git reflog`; `task/` has zero files in the git tree at any commit, local or `origin/master`). It has been rebuilt from conversation record plus direct re-verification of current source code, scoped to exactly the 4 tasks known with confidence: 527, 528, 529 (crate `claude_storage`) and 563 (crate `claude_storage_core`). No other historical task content (there was more — this registry is known to have held dozens of older completed tasks) has been reconstructed; it is not recoverable and has not been guessed at. `highest_id: 563` reflects only the highest ID among these 4 — treat it as a floor, not a confirmed ceiling, when allocating a new ID.

## Tasks Index (Aggregated - All Workspace Tasks)

**Note:** This aggregated view contains all tasks known across the workspace's two task-bearing crates. For crate-specific views, see the local task systems linked below.

| Order | ID | Crate | Advisability | Value | Easiness | Safety | Priority | State | Executor | UnitType | Unit | Task | Purpose |
|-------|----|-------|---------------|-------|----------|--------|----------|-------|----------|----------|------|------|---------|
| 1 | 527 | claude_storage | 864 | 6 | 9 | 8 | 2 | 🔎 (Accepting) | any | module | module/claude_storage | [Implement fields::/index:: Attribute-Projection and Single-Message Selection for .show](claude_storage/accepting/527_show_fields_index_projection.md) | New FieldSelector type + index:: selector; project/render all Entry attributes, narrow to one message |
| 2 | 528 | claude_storage | 432 | 6 | 6 | 6 | 2 | ❓ (Unverified) | any | module | module/claude_storage | [Colorize .show/.tail Output and Adopt Middot Punctuation Convention](claude_storage/unverified/528_show_color_middot_punctuation.md) | Hand-rolled ANSI module (bin-crate only, NO_COLOR/TTY-gated) + · replaces (...)/[...] in shared formatter |
| 3 | 529 | claude_storage | 300 | 5 | 5 | 6 | 2 | ❓ (Unverified) | any | module | module/claude_storage | [Apply 3-4 Rounds of UX/DX Designer Critique to .show's fields::/index::/Color Feature Set](claude_storage/unverified/529_show_ux_dx_critique_rounds.md) | Operate the shipped feature end-to-end, log friction, land fixes; blocked by 527, 528 |
| 4 | 563 | claude_storage_core | 0 | 8 | 6 | 7 | 0 | ✅ (Completed) | any | module | module/claude_storage_core | [Implement Append-Only Write Path for Entry::to_json_line()](claude_storage_core/completed/563_append_only_write_path.md) | Real JSON serializer mirroring from_json_line; append_entry() flush; round-trip tests |

## Local Task Systems

| Crate | Local Index |
|-------|-------------|
| `claude_storage` | [task/claude_storage/readme.md](claude_storage/readme.md) |
| `claude_storage_core` | [task/claude_storage_core/readme.md](claude_storage_core/readme.md) |
