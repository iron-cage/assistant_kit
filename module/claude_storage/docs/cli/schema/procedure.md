# Schema Documentation Operations

- **Actor:** Developer
- **Trigger:** A command's output row shape is identified, named, or changed.
- **Emits:** —

**Note (corrected 2026-12-12):** this entity was first written with a note claiming
`cli_doc_des.rulebook.md` could not be found on disk. That was wrong — it exists at
`/home/user1/pro/genai/dev/doc/cli_doc_des.rulebook.md`; the earlier search just never looked in
`$GENAI`. Having since read it: `schema` is not one of its 14 canonical global entity types
(`§ Completion Levels : Docs CLI Entities Table · OC081`), each of which carries a dedicated
`Add`/`Remove` operation reached via the full `§ Architecture : Entity Type Extension Protocol ·
OC144` (12 steps: class assignment, NxN matrix row, Attributes Table, canonical operations, etc.)
— that heavier protocol governs adding a *global* entity type usable by every project on this
rulebook. `schema` is a **project-specific entity**, registered the way OC081's own sentinel row
(`—`) specifies: "in `readme.md` Responsibility Table." This crate already has direct precedent for
exactly that lighter path — `pitfall/` is also absent from the canonical 14 and was integrated the
same way (a `readme.md` Responsibility Table row, an `../readme.md`/`entity.md`/`doc_graph.yml`
registration, no local Class/NxN-matrix/Attributes-Table apparatus anywhere in this crate's docs,
confirmed by grep). `schema/`'s own registration mirrors `pitfall/`'s exactly. This file's steps
stay self-contained rather than citing `Add {X}`/`Remove {X}` operation anchors, because no such
canonical, OC-numbered operation exists for a project-specific entity — inventing one would
misrepresent this as a global entity type when it is not.

A command is a candidate for a schema instance when its output is genuinely row/record-shaped
(one entry per X, with named fields) and that shape is worth naming precisely — not retrofitted
onto every command speculatively. A command whose output is free-form text, a tree, or a bare
scalar does not need one.

## Add Schema Documentation

1. Assign the next `#` (check the Schema Index in `readme.md`), create `NN_{snake_case_name}.md`
   — name it after the real backing struct/type when one exists (verify in source; do not invent
   a name), or after the command + view when it doesn't (e.g. `{command}_{view}_row`)
2. Register in `readme.md`: add a Responsibility Table row and a Schema Index row
3. Register in `../readme.md`: Responsibility Table row (once, on first instance), Completion
   Matrix rows (`schema/readme.md` and `schema/*.md (N files)`), Navigation bullet, Scope's
   "In Scope" list
4. Register in `../../entity.md`: add/increment the `cli/schema/` row in the Master Doc Entities
   Table, and add a Master Doc Instances Table row
5. Register in `../../doc_graph.yml`: add the node under a new `# cli/schema/ entity (N)` comment
   block, bump `meta.node_count`. A schema node needs an edge only when a design-level doc
   (`feature/`, `invariant/`, `algorithm/`, `operation/`, `pitfall/`) or a `user_story/` instance
   references it — the command<->param<->type<->schema CLI-reference web is excluded from this
   graph by its own stated derivation rule (see the file's `meta.derivation`). Absent such a
   reference, add it as its own isolated 1-node component (mirror the `type/` entries' format)
   and bump `meta.component_count`; `meta.edge_count` is unchanged.
6. Add the reciprocal back-reference: the referencing command instance gains a `### Referenced
   Schema` section (singular header; a command rarely has more than one schema-shaped view), and
   the new schema file's own `### Referenced Commands` section is filled from that same
   relationship
7. **No mirror test spec.** Unlike `type/`/`param/` instances, a schema instance documents no
   live-parsed or live-validated input — there is no runtime behavior to pin a test against until
   a command actually declares a real `unilang::data::OutputSchema` and emits matching structured
   output. Add a `tests/docs/cli/schema/` mirror only once that becomes true for at least one
   instance; do not create it speculatively.

## Update Schema Documentation

1. Edit the target `NN_*.md` file
2. If a field was added, removed, renamed, or its `Kind`/optionality/provenance changed: re-verify
   against the actual backing struct (or render-time computation) in source before editing — do
   not edit from memory of a prior reading
3. If name or purpose changed: update the `readme.md` Responsibility Table and Schema Index rows
   and the `../../entity.md` instance row
4. If cross-references changed: update the `../../doc_graph.yml` edges (if any existed) and
   `meta.edge_count`

## Remove Schema Documentation

1. A schema with any command still referencing it is not removable; retarget or remove that
   command's `### Referenced Schema` section first
2. Reverse every registration from Add steps 2-5; keep the ID reserved
3. Remove the reciprocal `### Referenced Schema`/`### Referenced Commands` entries the deleted
   file had claimed
