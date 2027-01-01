# 01_super_app_aggregation

### Scope

- **Purpose**: FT- test cases verifying Layer 2 command registration, first-wins precedence, and static YAML aggregation in the `ast` binary.
- **Responsibility**: Acceptance criteria confirming every Layer 2 crate is reachable through the aggregated registry with correct precedence and routing.
- **In Scope**: `build_registry()` completeness across all five Layer 2 crates, `.status` ownership, static YAML PHF dispatch, `.claude` stub redirect behavior,
  the routed storage surface (former names unregistered, help's Storage Query group, each key reaching its own routine, `.usage` kept apart from `.usage.*`).
- **Out of Scope**: Aggregation completeness invariant (-> `../../../docs/invariant/001_aggregation_completeness.md`), publish sandbox safety invariant (-> `../../../docs/invariant/002_publish_sandbox_safety.md`).

## Overview

| Case ID | Category | Status |
|---------|----------|--------|
| FT-1 | L2 registration completeness | ✅ |
| FT-2 | `.status` ownership | ✅ |
| FT-3 | Static YAML command registration | ✅ |
| FT-4 | .claude stub routing | ✅ |
| FT-5 | Former storage names unregistered | ✅ |
| FT-6 | Storage Query help group | ✅ |
| FT-7 | Storage keys reach their own routines | ✅ |
| FT-8 | `.usage` ownership | ✅ |
| FT-9 | Help tells `.usage` from `.usage.*` | ✅ |

## Cases

### FT-1: All five Layer 2 crates contribute commands to ast

- **Given:** Default `ast` binary built with `--features enabled`
- **When:** A representative command from each Layer 2 crate is invoked: `.kinds` (assets), `.version.show` (version), `.paths` (profile), `.claude` (runner), `.project.show` (storage)
- **Then:** Each command is found in the registry and dispatched; exit code is 0 or 2 (runtime error acceptable for missing data), never 1 (unknown command)

### FT-2: `.status` resolves to claude_version

- **Given:** `claude_version` registers `.status`. `claude_storage`'s YAML no longer defines it: storage's status command is `.storage.show`, and `.status` survives only as `clg`'s one-word shortcut, which `ast` does not rewrite
- **When:** `ast .status` is invoked in a temp HOME
- **Then:** The command resolves to `claude_version`'s system status implementation: stdout carries its `Processes:` line and no `Storage:` header; exit code 0

### FT-3: Static YAML commands reachable through PHF map

- **Given:** `build.rs` aggregated YAML from `claude_runner` and `claude_storage` into `static_commands.rs`
- **When:** YAML-backed commands are invoked: `ast .project.show`, `ast .storage.count`, `ast .session.search`, `ast .session.export`
- **Then:** Each command is dispatched via the `register_static_commands()` PHF routine map; exit code 0 or 2 (missing data acceptable)

### FT-4: .claude stub prints redirect instead of executing

- **Given:** `ast` binary (not `clr`)
- **When:** `ast .claude` is invoked
- **Then:** stdout contains "For Claude Code execution, use clr directly"; exit code 0; no subprocess spawned

### FT-5: Former storage command names are not registered

- **Given:** `claude_storage`'s commands carry `.subject.verb` names, and `register_static_commands()` keys only those canonical names
- **When:** Each former name is invoked in a temp HOME: `ast .show`, `ast .projects`, `ast .count`, `ast .search`, `ast .export`, `ast .project.path`, `ast .session.dir`, `ast .session.ensure`
- **Then:** Each exits 1 with unilang's unknown-command error (`The command '<name>' was not found`). `clg`'s one-word shortcuts among them don't resolve in `ast`, which has no shortcut rewrite

### FT-6: Help's Storage Query group lists the routed storage commands

- **Given:** `print_usage()`'s "Storage Query" group and the storage keys of `register_static_commands()`
- **When:** `ast .help` is invoked
- **Then:** Exit code 0. The Storage Query group lists exactly these 16 names, in this order:
  `.storage.show`, `.storage.count`, `.project.list`, `.project.show`, `.project.locate`, `.project.exists`,
  `.session.show`, `.session.tail`, `.session.search`, `.session.export`, `.session.locate`,
  `.session_dir.locate`, `.session_dir.ensure`, `.usage.list`, `.usage.aggregate`, `.usage.price`.
  No former name or shortcut is listed

### FT-7: `.session.locate`, `.session.tail` and `.usage.*` each reach their own routine

- **Given:** One seeded session in a temp HOME's own project: a user prompt, then an assistant reply with token usage
- **When:** `ast .session.locate`, `.session.tail`, `.usage.list`, `.usage.aggregate` and `.usage.price` each run with that HOME as the working directory
- **Then:** Each exits 0 and prints its own routine's marker, and none of the other 4's.
  The markers are the session file name, the assistant reply, and the `Turns`, `Sessions` and `Conversation` table headers.
  A key wired to a sibling's routine fails here, though IC-2 would still pass

### FT-8: `.usage` stays `claude_profile`'s live-quota command

- **Given:** A temp HOME with no saved accounts
- **When:** `ast .usage` is invoked
- **Then:** Exit code 0 and `claude_profile`'s own empty quota report: `Quota`, then `(no accounts configured)`.
  No "was not found", and none of storage's `.usage.*` table headers

### FT-9: Help tells `.usage` apart from the `.usage.*` tables

- **Given:** `print_usage()`'s Token & Model and Storage Query groups, and the `hint:` values in `claude_storage/unilang.commands.yaml`
- **When:** `ast .help` is invoked
- **Then:** Exit code 0. Token & Model's `.usage` entry reads "Show live rate-limit quota for all saved accounts".
  Each of Storage Query's `.usage.*` entries carries its YAML `hint:`
