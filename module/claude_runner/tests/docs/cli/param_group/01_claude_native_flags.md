# Parameter Group :: Claude-Native Flags

Interaction tests for Group 1 (Claude-Native Flags): `--print`, `--model`, `--verbose`,
`--effort`, `--no-persist`, `--json-schema`, `--mcp-config`, plus 7 new passthrough params
`--output-format`, `--max-turns`, `--allowed-tools`, `--disallowed-tools`, `--max-budget-usd`,
`--add-dir`, `--fallback-model`, `--input-format` (14th member; per-parameter coverage in
[081_input_format.md](../param/081_input_format.md), no combined-forwarding corner case yet),
and `--setting-sources` (15th member; BUG-594).
Tests validate these flags coexist correctly and are forwarded to the claude subprocess.

**Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| CC-1 | All seven claude-native flags forwarded together | Combined |
| CC-2 | `--model` + `--verbose` coexist without conflict | Interaction |
| CC-3 | `--verbose` + `--effort max` → both in assembled command | Interaction |
| CC-4 | None of the group flags set → only defaults injected | Default |
| CC-5 | `--no-persist` + `--json-schema` + `--mcp-config` → all forwarded | Combined |
| CC-6 | All 7 new passthrough params forwarded together | Combined |
| CC-7 | `--setting-sources` coexists with `--model` (BUG-594) | Interaction |

## Test Coverage Summary

- Combined: 3 tests (CC-1, CC-5, CC-6)
- Interaction: 3 tests (CC-2, CC-3, CC-7)
- Default: 1 test (CC-4)

**Total:** 7 corner cases

## Test Cases
---

### CC-1: All seven claude-native flags forwarded together

- **Given:** clean environment
- **When:** `clr --dry-run --print --model sonnet --verbose --effort high --no-persist --json-schema '{"type":"string"}' --mcp-config /tmp/mcp.json "Fix bug"`
- **Then:** Assembled command contains `--print`, `--model sonnet`, `--verbose`, `--effort high`, `--no-session-persistence`, `--json-schema`, and `--mcp-config /tmp/mcp.json`
- **Exit:** 0
- **Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)
- **Commands:** run, ask
---

### CC-2: `--model` + `--verbose` coexist

- **Given:** clean environment
- **When:** `clr --dry-run --model opus --verbose "Fix bug"`
- **Then:** Assembled command contains both `--model opus` and `--verbose`; no conflict
- **Exit:** 0
- **Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)
- **Commands:** run, ask
---

### CC-3: `--verbose` + `--effort max` → both present

- **Given:** clean environment
- **When:** `clr --dry-run --verbose --effort max "Fix bug"`
- **Then:** Assembled command contains both `--verbose` and `--effort max`
- **Exit:** 0
- **Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)
- **Commands:** run, ask
---

### CC-4: No group flags → only defaults injected

- **Given:** clean environment (no `CLR_MODEL`, no config-file `model`, no `env.ANTHROPIC_MODEL` in `~/.claude/settings.json`)
- **When:** `clr --dry-run "Fix bug"`
- **Then:** Assembled command has defaults `--effort max`, `--model claude-sonnet-5` (built-in `DEFAULT_MODEL`), and `--print`; no `--verbose`, `--no-session-persistence`, `--json-schema`, or `--mcp-config`
- **Exit:** 0
- **Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)
- **Commands:** run, ask
---

### CC-5: `--no-persist` + `--json-schema` + `--mcp-config` → all forwarded

- **Given:** clean environment
- **When:** `clr --dry-run --no-persist --json-schema '{"type":"object"}' --mcp-config /tmp/servers.json "Fix bug"`
- **Then:** Assembled command contains `--no-session-persistence`, `--json-schema`, and `--mcp-config /tmp/servers.json`; all three new members coexist without conflict
- **Exit:** 0
- **Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)
- **Commands:** run, ask
---

### CC-6: All 7 new passthrough params forwarded together

- **Given:** clean environment
- **When:** `clr --dry-run --output-format json --max-turns 5 --allowed-tools "Read,Edit" --disallowed-tools "Bash" --max-budget-usd 5.00 --add-dir /tmp --fallback-model sonnet "Fix bug"`
- **Then:** Assembled command contains `--output-format json`, `--max-turns 5`, `--allowed-tools Read,Edit`, `--disallowed-tools Bash`, `--max-budget-usd 5.00`, `--add-dir /tmp`, and `--fallback-model sonnet`; all seven coexist without conflict
- **Exit:** 0
- **Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)
- **Commands:** run, ask
---

### CC-7: `--setting-sources` coexists with `--model` (BUG-594)

- **Given:** clean environment
- **When:** `clr --dry-run --setting-sources user --model opus "Fix bug"`
- **Then:** Assembled command contains both `--setting-sources user` and `--model opus`; no conflict
- **Exit:** 0
- **Source:** [param_group/01_claude_native_flags.md](../../../../docs/cli/param_group/01_claude_native_flags.md)
- **Commands:** run, ask
