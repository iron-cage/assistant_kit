# User Story :: 4. Query Storage Programmatically

<!-- BUG-663 — the examples' binary -->

**Persona:** developer
**Goal:** Query Claude Code storage from a script to get machine-readable output for integration with other tools.
**Benefit:** Embed storage statistics and session data in dashboards, monitoring scripts, or data pipelines without parsing human-readable terminal output.
**Priority:** Medium

### Acceptance Criteria
- [ ] `.storage.show` outputs parseable plain-text storage summary
- [ ] `.storage.count` outputs a bare integer with no decorations
- [ ] Can query count for a specific target (projects, sessions, entries)
- [ ] Can scope queries to a specific storage root via `path::` or `CLAUDE_STORAGE_ROOT`
- [ ] All commands exit 0 on success and non-zero on error

### Referenced Commands
| # | Command | Role |
|---|---------|------|
| 1 | [`.storage.show`](../command/01_storage_show.md) | Plain-text storage summary (parseable) |
| 7 | [`.project.list`](../command/07_project_list.md) | Enumerate projects for scripted iteration; `ids::`+`project::` for raw conversation-ID output |
| 4 | [`.storage.count`](../command/04_storage_count.md) | Bare integer count output for comparison and thresholds |
| 16 | [`.session.locate`](../command/16_session_locate.md) | Resolve a session transcript file path for direct tool consumption (`jq`, `tail`) |

### Referenced Formats
| # | Format | Role |
|---|--------|------|
| 2 | [json](../format/02_json.md) | Machine-parseable session export for pipeline integration |

### Referenced Parameter Groups
| # | Parameter Group | Role |
|---|-----------------|------|
| 5 | [Scope Configuration](../param_group/05_scope_configuration.md) | path:: and scope:: for integration targets |

### Referenced Parameters
| # | Parameter | Role |
|---|-----------|------|
| 9 | [`path::`](../param/09_path.md) | Point to a specific storage root |
| 12 | [`scope::`](../param/12_scope.md) | Constrain discovery to a project or subtree |
| 16 | [`target::`](../param/16_target.md) | Specify what to count (projects, sessions, entries) |
| 21 | [`count::`](../param/21_count.md) | Output count only as bare integer for scripting |
| 31 | [`ids::`](../param/31_ids.md) | Raw conversation-ID output for scripted iteration over a project's conversations |
| 41 | [`latest::`](../param/41_latest.md) | Explicit most-recent-session selector for `.session.locate` in scripts |

### Related User Stories
| # | User Story | Relationship |
|---|------------|--------------|
| 1 | [Audit Session History](001_audit_session_history.md) | Same commands used in interactive context |

### Workflow Steps

**Step 1: Get storage summary**
```bash
clg .storage.show
# Storage: ~/.claude/
# Projects: 42 (UUID: 10, Path: 32)
# Sessions: 187 (Main: 164, Agent: 23)
```

**Step 2: Count sessions for a threshold check**
```bash
session_count=$(clg .storage.count target::sessions)
if [ "$session_count" -gt 100 ]; then
  echo "Warning: large session count"
fi
# Warning: large session count
```

**Note:** `.storage.count` is optimized for performance and avoids loading full session content — prefer it over `.project.list` when a script only needs a number.

**Step 3: Iterate over projects in a script**
```bash
clg .project.list detail::projects | grep '^/' | while read -r project_line; do
  echo "Processing: $project_line"
done
# Processing: /home/user/projects/my_app (14)
# Processing: /home/user/projects/web_service (8)
# Processing: /home/user/projects/data_pipeline (3)
```

### Error Handling

**Non-zero exit on error:**
```bash
if ! clg .storage.show path::/custom; then
  echo "Storage read failed (exit $?)"
  exit 1
fi
```

### Workflow Variations

**Use environment variable instead of path:: flag:**
```bash
export CLAUDE_STORAGE_ROOT=/custom/.claude
clg .storage.show
clg .storage.count target::sessions
```

**Export sessions as JSON for pipeline:**
```bash
clg .session.export session_id::abc123 format::json output::/tmp/session.json
jq '.messages | length' /tmp/session.json
```
