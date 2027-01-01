# Command Tests

### Scope

- **Purpose**: Document integration test cases for each clg command.
- **Responsibility**: Index of per-command integration test case files covering command-level behavior.
- **In Scope**: All 16 clg command test files.
- **Out of Scope**: Per-parameter edge cases (→ `param/`), parameter group interactions (→ `param_group/`).

### Responsibility Table

| Name | Purpose | Status |
|------|---------|--------|
| `procedure.md` | Add and remove command test specs | — |
| 01_storage_show.md | Integration tests for `.storage.show` command | ✅ |
| 03_project_show.md | Integration tests for `.project.show` command | ✅ |
| 04_storage_count.md | Integration tests for `.storage.count` command | ✅ |
| 05_session_search.md | Integration tests for `.session.search` command | ✅ |
| 06_session_export.md | Integration tests for `.session.export` command | ✅ |
| 07_project_list.md | Integration tests for `.project.list` command | ✅ |
| 08_project_locate.md | Integration tests for `.project.locate` command | ✅ |
| 09_project_exists.md | Integration tests for `.project.exists` command | ✅ |
| 10_session_dir_locate.md | Integration tests for `.session_dir.locate` command | ✅ |
| 11_session_dir_ensure.md | Integration tests for `.session_dir.ensure` command | ✅ |
| 12_session_tail.md | Integration tests for `.session.tail` command | ✅ |
| 13_usage_list.md | Integration tests for `.usage.list` command | ✅ |
| 14_usage_aggregate.md | Integration tests for `.usage.aggregate` command | ✅ |
| 15_usage_price.md | Integration tests for `.usage.price` command | ✅ |
| 16_session_locate.md | Integration tests for `.session.locate` command | ✅ |
| 17_session_show.md | Integration tests for `.session.show` command | ✅ |

### Cross-Command Dispatch Coverage

Not every test file maps to exactly one command row above. `tests/command_help_space_form_test.rs` covers the space-separated `<command> help` interception (`BUG-005`) — a pre-dispatch mechanism in `src/cli_main.rs` applying uniformly to every registered command, exercised here against `.project.list`/`.session.show`/`.session.search` as representative cases (T01-T11). It has no dedicated row since its subject is dispatch-level, not any single command's own behavior; see `docs/feature/001_cli_tool.md`'s Help rendering paragraph for the cross-cutting behavioral spec this file tests against.

`tests/command_naming_test.rs` and `tests/command_shortcut_test.rs` are dispatch-level in the same way. The first covers canonical `.subject.verb` dispatch for all 16 commands, namespace help for each bare subject token, the subject-grouped `clg .` listing, and the exit-1 rejection of removed names. The second covers each one-word shortcut resolving to its canonical command with byte-identical output in one-shot, REPL, `.x.help`, and `.x help` forms. Their spec is the Test Matrix of task 633 (`.subject.verb` command names).
