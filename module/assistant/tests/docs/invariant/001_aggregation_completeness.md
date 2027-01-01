# 01_aggregation_completeness

## Overview

| Case ID | Category | Status |
|---------|----------|--------|
| IC-1 | Invariant holds — normal | ✅ |
| IC-2 | Invariant holds — boundary | ✅ |

## Cases

### IC-1: All Layer 2 crates satisfy the register_commands contract

- **Given:** Current 5-crate set (claude_assets, claude_version, claude_profile, claude_runner, claude_storage) all included via `build_registry()` in `src/lib.rs`
- **When:** `ast` binary is compiled with `--features enabled` and a representative command from each crate is invoked
- **Then:** Compilation succeeds (register_commands() exists in every crate); all 5 crates' commands are reachable; no unknown-command exit code 1

### IC-2: No orphan commands across Layer 2 crates

- **Given:** `ast` built with `--features enabled`, each command run in its own empty temp HOME
- **When:** `ast <name>` runs for every `- name:` in `claude_storage/unilang.commands.yaml`, read at test time, plus the runner stubs `.claude` and `.claude.help`.
  `.session.show`, `.session.search` and `.session.export` get their required parameters, since a missing argument also exits 1
- **Then:** At least 16 storage names are parsed, and no invocation exits 1 or reports "was not found".
  So no storage YAML command is defined but unreachable from `ast`, and a storage command added without a routine key fails here.
  No `.journal.*` key is dispatched, because `.journal.tail` and `.journal.serve` block
