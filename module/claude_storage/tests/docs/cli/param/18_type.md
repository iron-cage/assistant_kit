# Parameter :: `type::`

Edge case tests for the `type::` parameter. Tests validate enum parsing and project filtering behavior.

**Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md) | [type/06_project_type.md](../../../../docs/cli/type/06_project_type.md)

> **Note:** Every case runs on [`.project.list`](../command/07_project_list.md), the parameter's only command, with `detail::sessions scope::global`. EC-1–EC-7 were written against the removed `.list` and keep their meaning: the same `uuid`/`path`/`all` values and `all` default. `.list`'s fourth value `conversation` has no equivalent on `type::` — that capability is the separate `ids::` parameter (see [`31_ids.md`](../../../../docs/cli/param/31_ids.md)), orthogonal to naming-scheme filtering.

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Value "uuid" accepted | Enum Values |
| EC-2 | Value "path" accepted | Enum Values |
| EC-3 | Value "all" accepted | Enum Values |
| EC-4 | Value "PATH" accepted (case-insensitive) | Case Insensitivity |
| EC-5 | Invalid value "both" rejected with error | Error Handling |
| EC-6 | Omitted defaults to "all" | Default |
| EC-7 | type::uuid returns only UUID-named projects | Behavior |

## Test Coverage Summary

- Enum Values: 3 tests (EC-1, EC-2, EC-3)
- Case Insensitivity: 1 test (EC-4)
- Error Handling: 1 test (EC-5)
- Default: 1 test (EC-6)
- Behavior: 1 test (EC-7)

**Total:** 7 edge cases

**Behavioral Divergence Pair:** EC-1 (type::uuid) ↔ EC-2 (type::path)

## Test Cases

---

### EC-1: Value "uuid" accepted

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a UUID-named project (session `uuidsess`) and a path-encoded project (session `pathsess`)
- **When:** `clg .project.list detail::sessions scope::global type::uuid`
- **Then:** Accepted; the UUID-named project is listed.; + `uuidsess` listed
- **Exit:** 0
- **Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md)

---

### EC-2: Value "path" accepted

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a UUID-named project (session `uuidsess`) and a path-encoded project (session `pathsess`)
- **When:** `clg .project.list detail::sessions scope::global type::path`
- **Then:** Only path-encoded projects listed: `pathsess` appears, `uuidsess` doesn't.; + UUID-named project dropped
- **Exit:** 0
- **Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md)

---

### EC-3: Value "all" accepted

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a UUID-named project (session `uuidsess`) and a path-encoded project (session `pathsess`)
- **When:** `clg .project.list detail::sessions scope::global type::all`
- **Then:** Both project kinds listed.; + `uuidsess` and `pathsess` listed
- **Exit:** 0
- **Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md)

---

### EC-4: Value "PATH" accepted (case-insensitive)

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a UUID-named project (session `uuidsess`) and a path-encoded project (session `pathsess`)
- **When:** `clg .project.list detail::sessions scope::global type::PATH`
- **Then:** Same listing as `type::path` — values match case-insensitively.; + output identical to `type::path`
- **Exit:** 0
- **Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md)

---

### EC-5: Invalid value "both" rejected with error

- **Commands:** `.project.list`
- **Given:** clean environment
- **When:** `clg .project.list type::both`
- **Then:** `type must be uuid|path|all, got both`; + error names the valid set and the rejected value
- **Exit:** 1
- **Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md)

---

### EC-6: Omitted defaults to "all"

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a UUID-named project (session `uuidsess`) and a path-encoded project (session `pathsess`)
- **When:** `clg .project.list detail::sessions scope::global`
- **Then:** Both project kinds listed, as with `type::all`.; + `uuidsess` and `pathsess` listed
- **Exit:** 0
- **Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md)

---

### EC-7: type::uuid returns only UUID-named projects

- **Commands:** `.project.list`
- **Given:** `export CLAUDE_STORAGE_ROOT=/tmp/test-fixture` with a UUID-named project (session `uuidsess`) and a path-encoded project (session `pathsess`)
- **When:** `clg .project.list detail::sessions scope::global type::uuid`
- **Then:** Only UUID-named projects remain: `pathsess` and its project are absent, and the header reports one project.; + `Found 1 project`
- **Exit:** 0
- **Source:** [param/18_type.md](../../../../docs/cli/param/18_type.md)
