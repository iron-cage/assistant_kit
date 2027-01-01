# Schemas

### Scope

- **Purpose**: Document the field-level shape of commands' structured output rows.
- **Responsibility**: Per-schema field reference (name, kind, optionality, provenance) for CLI output rows.
- **In Scope**: All documented output row shapes, their `unilang::data::Kind` typing, and command cross-refs.
- **Out of Scope**: Command invocation syntax (→ `command/`), parameter specifications (→ `param/`), type constraints (→ `type/`).

A command's output row shape, named and typed in `unilang`'s `Kind` vocabulary — the same vocabulary `unilang::data::OutputSchema`/`OutputFieldDefinition` use. This directory exists because output shape was previously only prose inside each command's own doc instance, with no dedicated, cross-referenceable home — see [`command/07_project_list.md`](../command/07_project_list.md)'s history.

**Documentation-only today:** every schema instance here describes a row shape a command's *text* output already renders one-field-at-a-time; none of them back a live, declared `output_schema:` in `unilang.commands.yaml` yet, because no command in this crate has a structured (JSON) output mode to declare one against. A schema instance is added when a command's output is table/row-shaped and worth naming precisely — not retrofitted onto every command speculatively (see [`procedure.md`](procedure.md)).

### Responsibility Table

| File | Responsibility |
|------|----------------|
| `procedure.md` | Add, update, and remove schema doc instances |
| `01_overview_row.md` | OverviewRow — one row of `.project.list`'s terse `detail::projects` overview |

### Schema Index

| # | Schema | Command | Fields |
|---|--------|---------|--------|
| 1 | [`OverviewRow`](01_overview_row.md) | [`.project.list`](../command/07_project_list.md) (`detail::projects`) | 7 (4 stored, 3 computed) |

### Navigation

- [OverviewRow](01_overview_row.md)
