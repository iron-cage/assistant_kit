<!-- task_system_metadata
type: local
version: 1.0
crate: claude_storage
root: ../readme.md
last_sync: 2026-12-28T00:00:00Z
-->

# Task Management - claude_storage

**Reconstruction notice (2026-12-28):** Rebuilt after the prior `task/` tree was lost (see `../readme.md` for details). Only tasks 527, 528, 529 are represented — older entries that once populated this index are not recoverable and have not been guessed at.

## Tasks Index

| Order | ID | Advisability | Value | Easiness | Safety | Priority | State | Executor | UnitType | Unit | Task | Purpose |
|-------|----|----|---|---|---|---|---|---|---|---|---|---|
| 1 | 527 | 864 | 6 | 9 | 8 | 2 | 🔎 (Accepting) | any | module | module/claude_storage | [Implement fields::/index:: Attribute-Projection and Single-Message Selection for .show](accepting/527_show_fields_index_projection.md) | New FieldSelector type + index:: selector; project/render all Entry attributes, narrow to one message |
| 2 | 528 | 432 | 6 | 6 | 6 | 2 | ❓ (Unverified) | any | module | module/claude_storage | [Colorize .show/.tail Output and Adopt Middot Punctuation Convention](unverified/528_show_color_middot_punctuation.md) | Hand-rolled ANSI module (bin-crate only, NO_COLOR/TTY-gated) + · replaces (...)/[...] in shared formatter |
| 3 | 529 | 300 | 5 | 5 | 6 | 2 | ❓ (Unverified) | any | module | module/claude_storage | [Apply 3-4 Rounds of UX/DX Designer Critique to .show's fields::/index::/Color Feature Set](unverified/529_show_ux_dx_critique_rounds.md) | Operate the shipped feature end-to-end, log friction, land fixes; blocked by 527, 528 |
