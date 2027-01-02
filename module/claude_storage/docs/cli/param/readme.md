# Parameters

<!-- BUG-649 — `session_id::`'s row: a unique prefix, in three commands -->
<!-- BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case -->

### Scope

- **Purpose**: Document individual parameter specifications for the `claude_storage` CLI.
- **Responsibility**: Per-parameter detail pages with type, defaults, and command cross-refs.
- **In Scope**: All 44 CLI parameters with type constraints, defaults, valid values, and command usage.
- **Out of Scope**: Type definitions (→ `type/`), parameter group semantics (→ `param_group/`), command-level behavior (→ `command/`).

All parameters for the `claude_storage` CLI. Parameters use `param::value` syntax.

See [type/readme.md](../type/readme.md) for type definitions and [param_group/readme.md](../param_group/readme.md) for related parameter sets.

### Responsibility Table

| File | Responsibility |
|------|----------------|
| `procedure.md` | Add, update, and remove parameter doc instances |
| `01_agent.md` | agent:: — session type filter (main vs agent) |
| `02_case_sensitive.md` | case_sensitive:: — case-sensitive search toggle |
| `03_entries.md` | show_entries:: — show all session entries flag |
| `04_entry_type.md` | entry_type:: — filter search by entry type |
| `05_format.md` | format:: — export output format selector |
| `06_metadata.md` | show_metadata:: — show metadata only flag |
| `07_min_entries.md` | min_entries:: — minimum entry count threshold |
| `08_output.md` | output:: — export output file path |
| `09_path.md` | path:: — path argument (semantics vary by command) |
| `10_project.md` | project:: — project scope identifier |
| `11_query.md` | query:: — search query string (required by .session.search) |
| `12_scope.md` | scope:: — session/project discovery scope |
| `13_session.md` | session:: — session filter or scope pin |
| `14_session_id.md` | session_id:: — direct session identifier |
| `16_target.md` | target:: — count operation target |
| `17_topic.md` | topic:: — session topic suffix |
| `18_type.md` | type:: — project naming scheme filter |
| `19_show_stat.md` | show_stat:: — session statistics footer toggle |
| `20_strategy.md` | strategy:: — resume strategy override |
| `21_count.md` | count:: — output count only flag for .project.list |
| `22_limit.md` | limit:: — per-project session display cap |
| `23_show_tokens.md` | show_tokens:: — token usage section toggle |
| `24_show_tree.md` | show_tree:: — agent tree-indented display toggle |
| `25_last.md` | last:: — trailing entry count for .session.tail and .project.show |
| `26_depth.md` | depth:: — path-component depth cap for .usage.list scope walks |
| `27_since_days.md` | since_days:: — recency window in days for .project.list |
| `28_show_topic.md` | show_topic:: — first user message on session lines toggle |
| `29_filter.md` | filter:: — path-substring filter on resolved projects for .project.list |
| `30_detail.md` | detail:: — output detail level (projects vs sessions) for .project.list and .project.show |
| `31_ids.md` | ids:: — raw conversation-ID scripting output toggle for .project.list |
| `32_fields.md` | fields:: — attribute-projection field selector for the show commands and .session.tail |
| `33_index.md` | index:: — single-message or single-turn position selector |
| `34_group.md` | group:: — aggregation dimension for .usage.aggregate |
| `35_sort.md` | sort:: — sort column for .usage.aggregate's grouped rows |
| `36_order.md` | order:: — sort direction for .usage.aggregate |
| `37_model.md` | model:: — model-name substring filter for .usage.aggregate |
| `38_columns.md` | columns:: — column projection for .usage.aggregate |
| `39_session_ids.md` | session_ids:: — cross-project conversation selector for .usage.price |
| `40_agents.md` | agents:: — agent fold-in toggle for .usage.price |
| `41_latest.md` | latest:: — most-recent session selector for .session.locate |
| `42_full.md` | full:: — unfold long turns for .session.tail |
| `43_compact.md` | compact:: — one line per turn for .session.tail |
| `44_live.md` | live:: — attached-process filter for .project.list |
| `45_show_results.md` | show_results:: — tool result bodies for .session.tail |

### Parameters Table

| # | Parameter | Type | Default | Valid Values | Purpose | Used In |
|---|-----------|------|---------|-------------|---------|---------|
| 1 | [`agent::`](01_agent.md) | Boolean | — | `1`, `true`, `yes` on; `0`, `false`, `no` off | Session type filter (main vs agent) | 1 |
| 2 | [`case_sensitive::`](02_case_sensitive.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Case-sensitive search matching | 1 |
| 3 | [`show_entries::`](03_entries.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Show all session entries | 2 |
| 4 | [`entry_type::`](04_entry_type.md) | [`EntryType`](../type/02_entry_type.md) | `all` | `user`, `assistant`, `all` | Filter search by entry type | 1 |
| 5 | [`format::`](05_format.md) | [`ExportFormat`](../type/03_export_format.md) | `markdown` | `markdown`, `json`, `text` | Export output format | 1 |
| 6 | [`show_metadata::`](06_metadata.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Show metadata only mode | 1 |
| 7 | [`min_entries::`](07_min_entries.md) | [`EntryCount`](../type/01_entry_count.md) | — | Integer ≥ 0 | Minimum entry count threshold | 1 |
| 8 | [`output::`](08_output.md) | [`StoragePath`](../type/10_storage_path.md) | — | filesystem path | Export output file path | 1 |
| 9 | [`path::`](09_path.md) | varies | varies | varies | Path argument (semantics vary by command) | 15 |
| 10 | [`project::`](10_project.md) | [`ProjectId`](../type/05_project_id.md) | current dir | path, uuid, substring | Project scope identifier | 6 |
| 11 | [`query::`](11_query.md) | String | — | any string | Search query string | 1 |
| 12 | [`scope::`](12_scope.md) | [`ScopeValue`](../type/07_scope_value.md) | varies | `local`, `relevant`, `under`, `global`, `around` | Session/project discovery scope | 7 |
| 13 | [`session::`](13_session.md) | [`SessionFilter`](../type/08_session_filter.md) / [`SessionId`](../type/09_session_id.md) | — | ID substring or exact | Session filter or scope pin | 4 |
| 14 | [`session_id::`](14_session_id.md) | [`SessionId`](../type/09_session_id.md) | — | full session ID or a unique prefix | Direct session identifier | 3 |
| 16 | [`target::`](16_target.md) | [`TargetType`](../type/11_target_type.md) | `projects` | `projects`, `sessions`, `entries`, `conversations` | Count operation target | 1 |
| 17 | [`topic::`](17_topic.md) | [`TopicName`](../type/12_topic_name.md) | — | identifier string | Session topic suffix | 6 |
| 18 | [`type::`](18_type.md) | [`ProjectType`](../type/06_project_type.md) | `all` | `uuid`, `path`, `all` | Project naming scheme filter | 1 |
| 19 | [`show_stat::`](19_show_stat.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Session statistics footer in content mode | 1 |
| 20 | [`strategy::`](20_strategy.md) | [`StrategyType`](../type/13_strategy_type.md) | auto-detect | `resume`, `fresh` | Resume strategy override | 1 |
| 21 | [`count::`](21_count.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Output count only flag (with `ids::1`) | 1 |
| 22 | [`limit::`](22_limit.md) | Integer | `0` | Integer ≥ 0 | Row display cap (per-project, flat, or grouped, command-dependent) | 3 |
| 23 | [`show_tokens::`](23_show_tokens.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Token usage section in output | 2 |
| 24 | [`show_tree::`](24_show_tree.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Agent tree-indented display | 1 |
| 25 | [`last::`](25_last.md) | Integer | varies | Integer ≥ 0 | Number of trailing turns (`.session.tail`) or messages (`.project.show`) to print | 2 |
| 26 | [`depth::`](26_depth.md) | Integer | `3` | Integer ≥ 0 | Path-component depth cap for scope walks | 2 |
| 27 | [`since_days::`](27_since_days.md) | Integer | — | Integer ≥ 0 | Recency window in days (`0` = last 24 hours) | 1 |
| 28 | [`show_topic::`](28_show_topic.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | First user message text on session lines | 1 |
| 29 | [`filter::`](29_filter.md) | [`PathSubstring`](../type/04_path_substring.md) | — | any string | Path-substring filter on resolved projects | 1 |
| 30 | [`detail::`](30_detail.md) | `DetailLevel` | varies | `projects`, `sessions` | Output detail level | 2 |
| 31 | [`ids::`](31_ids.md) | Boolean | `0` | `1`, `true`, `yes` on; `0`, `false`, `no` off | Raw conversation-ID scripting output | 1 |
| 32 | [`fields::`](32_fields.md) | [`FieldSelector`](../type/15_field_selector.md) | — | 18 field names, or `all` | Attribute-projection field selector | 3 |
| 33 | [`index::`](33_index.md) | Integer | — | Integer ≥ 1 | Single-message position selector | 3 |
| 34 | [`group::`](34_group.md) | String enum | `session` | `session`, `project`, `model`, `day` | Aggregation dimension for `.usage.aggregate` | 1 |
| 35 | [`sort::`](35_sort.md) | String enum | `total` | `total`, `input`, `output`, `cache`, `max_context`, `calls`, `sessions`, `group` | Sort column for `.usage.aggregate`'s grouped rows | 1 |
| 36 | [`order::`](36_order.md) | String enum | `desc` | `asc`, `desc` | Sort direction for `.usage.aggregate` | 1 |
| 37 | [`model::`](37_model.md) | String | — | any string | Model-name substring filter for `.usage.aggregate` | 1 |
| 38 | [`columns::`](38_columns.md) | String (comma list) | 9-column default | 11 valid keys | Column projection for `.usage.aggregate` | 1 |
| 39 | [`session_ids::`](39_session_ids.md) | String (comma list) | — | session IDs or unique prefixes | Cross-project conversation selector for `.usage.price` | 1 |
| 40 | [`agents::`](40_agents.md) | Integer | `1` | `0`, `1` | Agent fold-in toggle for `.usage.price` | 1 |
| 41 | [`latest::`](41_latest.md) | Boolean | `0` (effective default) | `1`, `true`, `yes` on; `0`, `false`, `no` off | Most-recent session selector for `.session.locate` | 1 |
| 42 | [`full::`](42_full.md) | Boolean | unset (folding active) | `1`, `true`, `yes` on; `0`, `false`, `no` off | Unfold long turns for `.session.tail` | 1 |
| 43 | [`compact::`](43_compact.md) | Boolean | unset (full bodies) | `1`, `true`, `yes` on; `0`, `false`, `no` off | One line per turn for `.session.tail` | 1 |
| 44 | [`live::`](44_live.md) | Boolean | unset (no filter) | `1`, `true`, `yes` on; `0`, `false`, `no` off | Attached-process filter for `.project.list` | 1 |
| 45 | [`show_results::`](45_show_results.md) | Boolean | unset (size label only) | `1`, `true`, `yes` on; `0`, `false`, `no` off | Tool result bodies beneath their calls in `.session.tail` | 1 |

**Total:** 44 parameters, all implemented across their specified commands. #15 is reserved: it belonged to `show_sessions::`,
removed with `.list` (see `../command_group/readme.md § Command Removal: .list -> .project.list`).
The table includes `show_results::` (row 45), introduced so `.session.tail` can print what a tool call returned (see `../command/12_session_tail.md`);
`live::` (row 44), introduced for `.project.list`'s attachment-state view (see `../command/07_project_list.md` and `../../algorithm/002_session_liveness.md`); `full::`/`compact::` (rows 42-43), introduced for `.session.tail`'s turn-grouped rendering (see `../command/12_session_tail.md` — mutually interacting, `compact::` wins when both are set); `latest::` (row 41), introduced for `.session.locate` (see `../command/16_session_locate.md`); `depth::` (row 26) for `.usage.list` and `.usage.aggregate` (see `../command/13_usage_list.md`, `../command/14_usage_aggregate.md`); `filter::`, `detail::`, `ids::` (rows 29-31) for `.project.list`'s absorption of `.list` (see `../command/07_project_list.md` and `../command_group/readme.md § Command Removal: .list -> .project.list`); `last::`/`detail::` (rows 25, 30) for `.project.show`'s overview (see `../command/03_project_show.md`); `fields::`/`index::` (rows 32-33) for attribute projection and single-message selection on `.project.show` and `.session.show` (see `../command/03_project_show.md`, `../command/17_session_show.md`), since extended to `.session.tail`; `group::`/`sort::`/`order::`/`model::`/`columns::` (rows 34-38), introduced entirely for `.usage.aggregate` (see `../command/14_usage_aggregate.md`); and `session_ids::`/`agents::` (rows 39-40), introduced entirely for `.usage.price` (see `../command/15_usage_price.md` — `agents::` is deliberately distinct from row 1's `agent::` session-type filter, see `40_agents.md`).
