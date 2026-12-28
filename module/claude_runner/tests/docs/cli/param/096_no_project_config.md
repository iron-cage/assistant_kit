# Param :: `--no-project-config`

Edge case tests for the `--no-project-config` flag (env: `CLR_NO_PROJECT_CONFIG`), which
skips the working directory's `.clr.toml` for this run while leaving the user tier
(and every higher-precedence tier) unaffected (BUG-595).

**Source:** [param/096_no_project_config.md](../../../../docs/cli/param/096_no_project_config.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | `--no-project-config` skips the project file, user tier still applies | Guard |
| EC-2 | `CLR_NO_PROJECT_CONFIG=1` env var equivalent to the flag | EnvFallback |

## Test Coverage Summary

- Guard: 1 test (EC-1)
- EnvFallback: 1 test (EC-2)

**Total:** 2 edge cases

## Test Cases

---

### EC-1: `--no-project-config` skips the project file, user tier still applies

- **Given:** a project `.clr.toml` (cwd) setting `model = "model-chosen-by-the-clone"`; a user `config.toml` (redirected via `CLR_CONFIG_DIR`) setting `model = "model-chosen-by-the-user"`
- **When:** `clr --dry-run --no-project-config "x"` run from the project directory
- **Then:** dry-run output contains the user's model, not the project's — the project `.clr.toml` is skipped outright, the user tier is unaffected. (Control, not a separate case: without the flag the project file still wins by default, mirroring T02.)
- **Exit:** 0
- **Source:** [param/096_no_project_config.md](../../../../docs/cli/param/096_no_project_config.md)
- **Implemented by:** `config_file_test.rs::t25_no_project_config_opt_out_flag_and_env_var`

---

### EC-2: `CLR_NO_PROJECT_CONFIG=1` env var equivalent to the flag

- **Given:** same project/user config split as EC-1; `CLR_NO_PROJECT_CONFIG=1` in the environment; no `--no-project-config` on the CLI
- **When:** `clr --dry-run "x"` run from the project directory
- **Then:** dry-run output contains the user's model, not the project's — the env var skips the project file exactly as the flag does
- **Exit:** 0
- **Source:** [param/096_no_project_config.md](../../../../docs/cli/param/096_no_project_config.md)
- **Implemented by:** `config_file_test.rs::t25_no_project_config_opt_out_flag_and_env_var`
