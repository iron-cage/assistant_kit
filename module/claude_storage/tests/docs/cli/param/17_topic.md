# Parameter :: `topic::`

<!-- BUG-659 — EC-2 gives `topic::""`, which reaches the check -->

Edge case tests for the `topic::` parameter. Tests validate non-empty constraint, no-slash constraint, leading-hyphen handling, and default values.

**Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md) | [type/12_topic_name.md](../../../../docs/cli/type/12_topic_name.md)

## Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| EC-1 | Valid simple name accepted | Behavioral Divergence |
| EC-2 | Empty value rejected | Boundary Values |
| EC-3 | Slash in value rejected | Boundary Values |
| EC-4 | Backslash in value rejected | Boundary Values |
| EC-5 | Default (absent) uses default_topic in .session_dir.locate | Default |
| EC-6 | Default (absent) uses default_topic in .session_dir.ensure | Default |
| EC-7 | Absent in .path produces no suffix | Default |
| EC-8 | Absent in .project.exists checks base path storage | Default |
| EC-9 | Value with hyphen accepted | Behavioral Divergence |
| EC-10 | Value with underscore accepted | Type Validation |

## Test Coverage Summary

- Behavioral Divergence: 2 tests (EC-1, EC-9)
- Type Validation: 1 test (EC-10)
- Boundary Values: 3 tests (EC-2, EC-3, EC-4)
- Default: 4 tests (EC-5, EC-6, EC-7, EC-8)

**Total:** 10 edge cases

**Behavioral Divergence Pair:** EC-1 (topic::work → /-work path suffix) ↔ EC-9 (topic::my-topic → /-my-topic path suffix)

## Test Cases

---

### EC-1: Valid simple name accepted

- **Commands:** `.session_dir.locate`
- **Given:** clean environment
- **When:** `clg .session_dir.locate path::/tmp/base topic::work`
- **Then:** `/tmp/base/-work`; exit code 0.; correct path suffix
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-2: Empty value rejected

- **Commands:** `.session_dir.locate`
- **Given:** clean environment
- **When:** `clg .session_dir.locate path::/tmp/base 'topic::""'`
- **Then:** error message `topic must be non-empty`; a bare `topic::` is a parse error instead
- **Exit:** 1
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-3: Slash in value rejected

- **Commands:** `.session_dir.locate`
- **Given:** clean environment
- **When:** `clg .session_dir.locate path::/tmp/base topic::sub/dir`
- **Then:** Error about path separators; exit code 1.; + error about slash
- **Exit:** 1
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-4: Backslash in value rejected

- **Commands:** `.session_dir.locate`
- **Given:** clean environment
- **When:** `clg .session_dir.locate path::/tmp/base topic::sub\\dir`
- **Then:** Either accepted as-is (backslash is valid on Unix) or rejected; key is that `/` must be rejected per EC-3 — this tests the forward-slash constraint is directional.; documented behavior — error for `/`, any behavior for `\`
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-5: Default (absent) uses default_topic in .session_dir.locate

- **Commands:** `.session_dir.locate`
- **Given:** clean environment
- **When:** `clg .session_dir.locate path::/tmp/base`
- **Then:** `/tmp/base/-default_topic`; + `default_topic` is the default topic
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-6: Default (absent) uses default_topic in .session_dir.ensure

- **Commands:** `.session_dir.ensure`
- **Given:** TempDir as HOME; base directory exists.
- **When:** `clg .session_dir.ensure path::{base}`
- **Then:** Line 1 ends with `/-default_topic`.; + `default_topic` is the default topic in `.session_dir.ensure`
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-7: Absent in .path produces no suffix

- **Commands:** `.project.locate`
- **Given:** clean environment
- **When:** `clg .project.locate path::/tmp/base`
- **Then:** Storage path for `/tmp/base` with NO `--` topic suffix.; + no topic suffix in output
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-8: Absent in .project.exists checks base path storage

- **Commands:** `.project.exists`
- **Given:** Create a TempDir as HOME with storage for the base path but not for any topic.
- **When:** `clg .project.exists path::{base}`
- **Then:** `"sessions exist\n"` (checks base storage, which exists); exit code 0.; — base storage checked when topic absent
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-9: Value with hyphen accepted

- **Commands:** `.session_dir.locate`
- **Given:** clean environment
- **When:** `clg .session_dir.locate path::/tmp/base topic::my-topic`
- **Then:** `/tmp/base/-my-topic`; exit code 0.; + hyphen in topic accepted
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)

---

### EC-10: Value with underscore accepted

- **Commands:** `.session_dir.locate`
- **Given:** clean environment
- **When:** `clg .session_dir.locate path::/tmp/base topic::default_topic`
- **Then:** `/tmp/base/-default_topic`; exit code 0.; + underscore in topic accepted
- **Exit:** 0
- **Source:** [param/17_topic.md](../../../../docs/cli/param/17_topic.md)
