# Parameter :: `--setting-sources`

Edge case tests for the setting-sources parameter (BUG-594). Tests validate value
forwarding, missing-value rejection, and help documentation.

**Source:** [095_setting_sources.md](../../../../docs/cli/param/095_setting_sources.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | `--setting-sources user` → flag forwarded to claude | Behavioral Divergence |
| EC-2 | `--setting-sources` without value → exit 1 | Missing Value |
| EC-3 | `--setting-sources` at end of argv → exit 1 | Boundary Values |
| EC-4 | Any value string accepted (no validation) | Permissive |
| EC-5 | `--help` lists `--setting-sources` | Documentation |
| EC-6 | Without `--setting-sources` → no `--setting-sources` flag in assembled command | Behavioral Divergence |
| EC-7 | `CLR_SETTING_SOURCES=user` env var → forwarded | Env Var |

## Test Coverage Summary

- Behavioral Divergence: 2 tests (EC-1, EC-6)
- Missing Value: 1 test (EC-2)
- Boundary Values: 1 test (EC-3)
- Permissive: 1 test (EC-4)
- Documentation: 1 test (EC-5)
- Env Var: 1 test (EC-7)

**Total:** 7 edge cases

## Test Cases
---

### EC-1: `--setting-sources user` → forwarded to assembled command

- **Given:** clean environment
- **When:** `clr --dry-run --setting-sources user "Fix bug"`
- **Then:** Assembled command contains `--setting-sources user`
- **Exit:** 0
- **Source:** [095_setting_sources.md](../../../../docs/cli/param/095_setting_sources.md)
- **Commands:** run, ask
---

### EC-2: `--setting-sources` without value → exit 1

- **Given:** clean environment
- **When:** `clr --setting-sources`
- **Then:** Exit 1; error about missing `--setting-sources` value
- **Exit:** 1
- **Source:** [095_setting_sources.md](../../../../docs/cli/param/095_setting_sources.md)
- **Commands:** run, ask
---

### EC-3: `--setting-sources` at end of argv → exit 1

- **Given:** clean environment
- **When:** `clr "Fix bug" --setting-sources`
- **Then:** Exit 1; error about missing `--setting-sources` value
- **Exit:** 1
- **Source:** [095_setting_sources.md](../../../../docs/cli/param/095_setting_sources.md)
- **Commands:** run, ask
---

### EC-4: Any value string accepted without validation

- **Given:** clean environment
- **When:** `clr --dry-run --setting-sources user,project "Fix bug"`
- **Then:** Assembled command contains `--setting-sources user,project`; no rejection of unrecognised source names (claude validates at spawn time)
- **Exit:** 0
- **Source:** [095_setting_sources.md](../../../../docs/cli/param/095_setting_sources.md)
- **Commands:** run, ask
---

### EC-5: `--help` lists `--setting-sources`

- **Given:** clean environment
- **When:** `clr --help`
- **Then:** Stdout contains `--setting-sources`
- **Exit:** 0
- **Source:** [command/02_help.md](../../../../docs/cli/command/02_help.md)
- **Commands:** run, ask
---

### EC-6: Without `--setting-sources` → no `--setting-sources` flag in assembled command

- **Given:** clean environment
- **When:** `clr --dry-run "Fix bug"`
- **Then:** Assembled command does NOT contain `--setting-sources`
- **Exit:** 0
- **Source:** [095_setting_sources.md](../../../../docs/cli/param/095_setting_sources.md)
- **Commands:** run, ask
---

### EC-7: `CLR_SETTING_SOURCES=user` env var → forwarded

- **Given:** `CLR_SETTING_SOURCES=user`
- **When:** `clr --dry-run "Fix bug"`
- **Then:** Assembled command contains `--setting-sources user`
- **Exit:** 0
- **Source:** [095_setting_sources.md](../../../../docs/cli/param/095_setting_sources.md)
- **Commands:** run, ask
