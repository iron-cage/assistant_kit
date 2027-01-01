# Parameter :: `agent::`

Edge case tests for the `agent::` parameter. Tests validate Boolean parsing, the main/agent session split, project drop-out, and unset semantics.

**Source:** [param/01_agent.md](../../../../docs/cli/param/01_agent.md)

> **Note:** Every case runs on [`.project.list`](../command/07_project_list.md) with `detail::sessions scope::global`; `detail::sessions` is what puts session IDs in its output. EC-1–EC-5 were written against the removed `.list` and keep their meaning. EC-6/EC-7 tested `.list`'s auto-enabled session display, which `.project.list` doesn't have (pass `detail::sessions` explicitly); they were retired with `.list` and the IDs aren't reused. EC-3/EC-4 state the real Boolean parsing: `yes` and `true` are truthy spellings, and any other non-boolean value fails coercion.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Value 0 accepted (main sessions only) | Boundary Values |
| EC-2 | Value 1 accepted (agent sessions only) | Boundary Values |
| EC-3 | Value 2 rejected | Boundary Values |
| EC-4 | String "yes" accepted as truthy | Type Validation |
| EC-5 | Unset returns all session types | Default |
| EC-8 | agent::1 drops projects without agent sessions | Project Filtering |

## Test Coverage Summary

- Boundary Values: 3 tests (EC-1, EC-2, EC-3)
- Type Validation: 1 test (EC-4)
- Default: 1 test (EC-5)
- Project Filtering: 1 test (EC-8)

**Total:** 6 edge cases

**Behavioral Divergence Pair:** EC-1 (agent::0, main sessions only) ↔ EC-2 (agent::1, agent sessions only)

## Test Cases

---

### EC-1: Value 0 accepted (main sessions only)

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding main session `session-main` and agent session `agent-abc123` attached to it
- **When:** `clg .project.list detail::sessions scope::global agent::0`
- **Then:** Only main sessions listed: `session-main` appears, `agent-abc123` doesn't, and the main session's line loses its `[1 agent …]` annotation.; + no trace of the agent session
- **Exit:** 0
- **Source:** [param/01_agent.md](../../../../docs/cli/param/01_agent.md)

---

### EC-2: Value 1 accepted (agent sessions only)

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding main session `session-main` and agent session `agent-abc123` attached to it
- **When:** `clg .project.list detail::sessions scope::global agent::1`
- **Then:** Only agent sessions listed: `agent-abc123` appears, `session-main` doesn't.; + only agent sessions listed
- **Exit:** 0
- **Source:** [param/01_agent.md](../../../../docs/cli/param/01_agent.md)

---

### EC-3: Value 2 rejected

- **Commands:** `.project.list`
- **Given:** clean environment
- **When:** `clg .project.list agent::2`
- **Then:** `Argument Error: Cannot coerce value for argument 'agent' to Boolean. Invalid boolean value`; + error names `agent` and its Boolean type
- **Exit:** 1
- **Source:** [param/01_agent.md](../../../../docs/cli/param/01_agent.md)

---

### EC-4: String "yes" accepted as truthy

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding main session `session-main` and agent session `agent-abc123` attached to it
- **When:** `clg .project.list detail::sessions scope::global agent::yes`
- **Then:** Same listing as `agent::1` — the Boolean parser takes `yes` (like `true`) as a truthy spelling.; + output identical to `agent::1`
- **Exit:** 0
- **Source:** [param/01_agent.md](../../../../docs/cli/param/01_agent.md)

---

### EC-5: Unset returns all session types

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with one project holding main session `session-main` and agent session `agent-abc123` attached to it
- **When:** `clg .project.list detail::sessions scope::global`
- **Then:** Both kinds represented: `session-main` listed, with its agent session counted in a `[1 agent …]` annotation on that line.; + main and agent sessions both present
- **Exit:** 0
- **Source:** [param/01_agent.md](../../../../docs/cli/param/01_agent.md)

---

### EC-8: agent::1 drops projects without agent sessions

- **Commands:** `.project.list`
- **Given:** the EC-1 fixture plus a second project holding only `solo-session`
- **When:** `clg .project.list detail::sessions scope::global agent::1`
- **Then:** Only the project with an agent session is listed; the agent-free project drops out entirely instead of showing as an empty entry.; + second project's path and `solo-session` absent
- **Exit:** 0
- **Source:** [param/01_agent.md](../../../../docs/cli/param/01_agent.md)
