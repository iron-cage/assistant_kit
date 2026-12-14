# Doc Entities

## Master Doc Entities Table

**Instances convention:** this column counts the instance files present in that type's directory, and the Master Doc Instances Table carries one row per file. Retired instances are never omitted — they are kept as rows carrying a REMOVED / DEPRECATED / SUPERSEDED annotation, so the registry stays a description of the directory rather than a filtered view of it. That covers CLI-specific REMOVED instances (`cli/param/` 013/032/053/056/057, `cli/command_verb/` 009/011), CLI-specific DEPRECATED-but-not-REMOVED instances (`cli/command_verb/` 006 rotate, Feature 038 — a callable hidden-redirector stub that always exits 1, distinct from REMOVED's zero runtime presence), and generic retirements (`feature/008`, `feature/023`, `feature/069`, `schema/008`) alike. See each type's own readme.md for active-vs-total breakdowns.

Those generic retirements were previously excluded from both tables, which made the Instances figure mean "live instances" for some types and "files on disk" for others, and left the drift undetectable — `dei1_entity_index_counts_match_files` compares the figure against the directory, and this registry was outside its discovery pattern until that was widened to `docs/entity/readme.md`. Annotating rather than omitting is what conventions (b) and (c) already did; extending it to the generic case gives the column one meaning everywhere and puts the count back under test.

| Type | Purpose | Master File | Instances |
|------|---------|-------------|----------:|
| `algorithm/` | Decision algorithm references (model selection, quota classification, sort, approximation) | [algorithm/readme.md](../algorithm/readme.md) | 12 |
| `cli/` (standalone) | Cross-cutting CLI reference (config params, dictionary, env params, interactions) | [cli/readme.md](../cli/readme.md) | 4 |
| `cli/command/` | CLI command specifications | [cli/command/readme.md](../cli/command/readme.md) | 11 |
| `cli/command_group/` | Strict same-handler/same-parameter-set command identity groups | [cli/command_group/readme.md](../cli/command_group/readme.md) | 0 |
| `cli/command_noun/` | Domain noun documentation (account, token, credentials) | [cli/command_noun/readme.md](../cli/command_noun/readme.md) | 3 |
| `cli/command_verb/` | Domain verb documentation (save, use, delete, limits, relogin, rotate, renewal, inspect, status) — 006 rotate DEPRECATED (Feature 038); 009 assign and 011 unclaim REMOVED | [cli/command_verb/readme.md](../cli/command_verb/readme.md) | 11 |
| `cli/format/` | CLI output format specifications | [cli/format/readme.md](../cli/format/readme.md) | 3 |
| `cli/param/` | CLI parameter specifications | [cli/param/readme.md](../cli/param/readme.md) | 88 |
| `cli/param_group/` | CLI parameter group definitions | [cli/param_group/readme.md](../cli/param_group/readme.md) | 7 |
| `cli/type/` | CLI type definitions | [cli/type/readme.md](../cli/type/readme.md) | 5 |
| `cli/user_story/` | Canonical user stories mapping personas and goals to commands | [cli/user_story/readme.md](../cli/user_story/readme.md) | 5 |
| `cli/workflow_scenario/` | **ELIMINATED** (`cli_doc.rulebook` v1.7) — all instances migrated to `cli/user_story/`; directory retained only as an archived migration map | [cli/workflow_scenario/readme.md](../cli/workflow_scenario/readme.md) | 0 |
| `feature/` | Functional requirements for claude_profile capabilities | [readme.md](../feature/readme.md) | 58 |
| `invariant/` | Measurable constraints and architectural guarantees | [invariant/readme.md](../invariant/readme.md) | 12 |
| `pattern/` | Reusable design solutions applied at more than one call site | [pattern/readme.md](../pattern/readme.md) | 1 |
| `pitfall/` | Systemic pitfall catalog — recurring design traps revealed by bug history | [pitfall/readme.md](../pitfall/readme.md) | 7 |
| `research_interactive/` | Investigation findings on Claude binary behavior | [research_interactive/readme.md](../research_interactive/readme.md) | 1 |
| `schema/` | On-disk file format definitions (credentials, metadata, paths, settings) | [schema/readme.md](../schema/readme.md) | 9 |
| `state_machine/` | Domain lifecycle state machines (account, token, session window, ownership, quota measurement) | [state_machine/readme.md](../state_machine/readme.md) | 5 |
| `subprocess/` | Isolated subprocess contract, credential write-back protocol, and invocation sites | [subprocess/readme.md](../subprocess/readme.md) | 5 |
| `type/` | Domain Type definitions (account aggregate, identity, tag, provider, backend, quota, token, session) with `domain`/`ddd` classification | [type/readme.md](../type/readme.md) | 10 |
| `tests/docs/algorithm/` | Per-algorithm AC-N correctness test documentation | [tests/docs/algorithm/readme.md](../../tests/docs/algorithm/readme.md) | 12 |
| `tests/docs/cli/command/` | Per-command integration test case documentation | [tests/docs/cli/command/readme.md](../../tests/docs/cli/command/readme.md) | 26 |
| `tests/docs/cli/command_group/` | Structural-equivalence test index for command_group entities | [tests/docs/cli/command_group/readme.md](../../tests/docs/cli/command_group/readme.md) | 0 |
| `tests/docs/cli/command_noun/` | Per-noun test case documentation | [tests/docs/cli/command_noun/readme.md](../../tests/docs/cli/command_noun/readme.md) | 3 |
| `tests/docs/cli/command_verb/` | Per-verb test case documentation | [tests/docs/cli/command_verb/readme.md](../../tests/docs/cli/command_verb/readme.md) | 11 |
| `tests/docs/cli/format/` | Per-format output structure test documentation | [tests/docs/cli/format/readme.md](../../tests/docs/cli/format/readme.md) | 3 |
| `tests/docs/cli/param/` | Per-parameter edge case test documentation | [tests/docs/cli/param/readme.md](../../tests/docs/cli/param/readme.md) | 66 |
| `tests/docs/cli/param_group/` | Per-group interaction test documentation | [tests/docs/cli/param_group/readme.md](../../tests/docs/cli/param_group/readme.md) | 6 |
| `tests/docs/cli/type/` | Per-type test case documentation | [tests/docs/cli/type/readme.md](../../tests/docs/cli/type/readme.md) | 4 |
| `tests/docs/cli/user_story/` | Per-story acceptance test documentation | [tests/docs/cli/user_story/readme.md](../../tests/docs/cli/user_story/readme.md) | 5 |
| `tests/docs/feature/` | Per-feature behavioral test documentation | [tests/docs/feature/readme.md](../../tests/docs/feature/readme.md) | 56 |
| `tests/docs/invariant/` | Per-invariant constraint test documentation | [tests/docs/invariant/readme.md](../../tests/docs/invariant/readme.md) | 12 |
| `tests/docs/pitfall/` | Per-pitfall guard verification test documentation | [tests/docs/pitfall/readme.md](../../tests/docs/pitfall/readme.md) | 7 |
| `tests/docs/research_interactive/` | Per-investigation RC-N research constraint test documentation | [tests/docs/research_interactive/readme.md](../../tests/docs/research_interactive/readme.md) | 1 |
| `tests/docs/schema/` | Per-schema SC-N constraint test documentation | [tests/docs/schema/readme.md](../../tests/docs/schema/readme.md) | 8 |
| `tests/docs/state_machine/` | Per-state-machine AC-N lifecycle test documentation | [tests/docs/state_machine/readme.md](../../tests/docs/state_machine/readme.md) | 5 |
| `tests/docs/subprocess/` | Per-subprocess AC-N invocation test documentation | [tests/docs/subprocess/readme.md](../../tests/docs/subprocess/readme.md) | 5 |

## Master Doc Instances Table

| Entity | ID | Name | File |
|--------|----|------|------|
| feature | 001 | Account Store Initialization | [feature/001_account_store_init.md](../feature/001_account_store_init.md) |
| feature | 002 | Save Account | [feature/002_account_save.md](../feature/002_account_save.md) |
| feature | 003 | List Accounts | [feature/003_account_list.md](../feature/003_account_list.md) |
| feature | 004 | Switch Account | [feature/004_account_use.md](../feature/004_account_use.md) |
| feature | 005 | Delete Account | [feature/005_account_delete.md](../feature/005_account_delete.md) |
| feature | 006 | Token Status | [feature/006_token_status.md](../feature/006_token_status.md) |
| feature | 007 | File Topology | [feature/007_file_topology.md](../feature/007_file_topology.md) |
| feature | 008 | Auto Rotate — **DEPRECATED**, superseded by 038 | [feature/008_auto_rotate.md](../feature/008_auto_rotate.md) |
| feature | 009 | Token Usage Reporting | [feature/009_token_usage.md](../feature/009_token_usage.md) |
| feature | 010 | Persistent Storage Path | [feature/010_persistent_storage.md](../feature/010_persistent_storage.md) |
| feature | 011 | Account Status by Name | [feature/011_account_status_by_name.md](../feature/011_account_status_by_name.md) |
| feature | 012 | Live Credentials Status | [feature/012_live_credentials_status.md](../feature/012_live_credentials_status.md) |
| feature | 013 | Account Rate-Limit Utilization | [feature/013_account_limits.md](../feature/013_account_limits.md) |
| feature | 014 | Rich Account Metadata | [feature/014_rich_account_metadata.md](../feature/014_rich_account_metadata.md) |
| feature | 015 | Account Name Shortcut Syntax | [feature/015_name_shortcut_syntax.md](../feature/015_name_shortcut_syntax.md) |
| feature | 016 | Current Account Awareness | [feature/016_current_account_awareness.md](../feature/016_current_account_awareness.md) |
| feature | 017 | Expired Token Refresh via Isolated Subprocess | [feature/017_token_refresh.md](../feature/017_token_refresh.md) |
| feature | 018 | Live Quota Monitor Mode | [feature/018_live_monitor.md](../feature/018_live_monitor.md) |
| feature | 019 | Browser Re-Authentication for Named Account | [feature/019_account_relogin.md](../feature/019_account_relogin.md) |
| feature | 020 | Usage Sort Strategies | [feature/020_usage_sort_strategies.md](../feature/020_usage_sort_strategies.md) |
| feature | 021 | Extended Snapshot Fields | [feature/021_extended_snapshot_fields.md](../feature/021_extended_snapshot_fields.md) |
| feature | 022 | Org Identity Snapshot | [feature/022_org_identity_snapshot.md](../feature/022_org_identity_snapshot.md) |
| feature | 023 | Next Account Recommendation Strategies — **SUPERSEDED** by 020 | [feature/023_next_account_strategies.md](../feature/023_next_account_strategies.md) |
| feature | 024 | Session Touch via Isolated Subprocess | [feature/024_session_touch.md](../feature/024_session_touch.md) |
| feature | 025 | Per-Machine Active Marker | [feature/025_per_machine_active_marker.md](../feature/025_per_machine_active_marker.md) |
| feature | 026 | Subprocess Model and Effort Control | [feature/026_subprocess_model_effort.md](../feature/026_subprocess_model_effort.md) |
| feature | 027 | `.account.use` Post-Switch Touch | [feature/027_account_use_post_switch_touch.md](../feature/027_account_use_post_switch_touch.md) |
| feature | 028 | Usage Row Filtering | [feature/028_usage_row_filtering.md](../feature/028_usage_row_filtering.md) |
| feature | 029 | Account Host Metadata | [feature/029_account_host_metadata.md](../feature/029_account_host_metadata.md) |
| feature | 030 | Account Billing Renewal Override | [feature/030_account_renewal_override.md](../feature/030_account_renewal_override.md) |
| feature | 031 | Account Inspect | [feature/031_account_inspect.md](../feature/031_account_inspect.md) |
| feature | 032 | Account Marker Assignment | [feature/032_account_assign.md](../feature/032_account_assign.md) |
| feature | 033 | Quota Cache Fallback | [feature/033_quota_cache.md](../feature/033_quota_cache.md) |
| feature | 034 | Explicit Session Model Override | [feature/034_explicit_session_model_override.md](../feature/034_explicit_session_model_override.md) |
| feature | 035 | Dedicated Model Get/Set Command | [feature/035_model_command.md](../feature/035_model_command.md) |
| feature | 036 | Account Ownership | [feature/036_account_ownership.md](../feature/036_account_ownership.md) |
| feature | 037 | Accounts/Usage Param Unification | [feature/037_accounts_usage_param_unification.md](../feature/037_accounts_usage_param_unification.md) |
| feature | 038 | Usage Strategy Rotate | [feature/038_usage_strategy_rotate.md](../feature/038_usage_strategy_rotate.md) |
| feature | 039 | Decision Algorithm Reference | [feature/039_decision_algorithms.md](../feature/039_decision_algorithms.md) |
| feature | 040 | Quota Measurement History | [feature/040_quota_measurement_history.md](../feature/040_quota_measurement_history.md) |
| feature | 061 | Solo Token Conservation | [feature/061_solo_token_conservation.md](../feature/061_solo_token_conservation.md) |
| feature | 062 | Unified Session Config Recommendation | [feature/062_unified_session_config.md](../feature/062_unified_session_config.md) |
| feature | 063 | Explicit Ownership Claim | [feature/063_explicit_ownership_claim.md](../feature/063_explicit_ownership_claim.md) |
| feature | 064 | Active Marker and Owner Param Redesign | [feature/064_active_marker_and_owner_redesign.md](../feature/064_active_marker_and_owner_redesign.md) |
| feature | 065 | Assignee Param Redesign | [feature/065_assignee_param_redesign.md](../feature/065_assignee_param_redesign.md) |
| feature | 066 | Dual-Source OAuth Quota Parsing | [feature/066_dual_source_quota_parsing.md](../feature/066_dual_source_quota_parsing.md) |
| feature | 067 | Trace Timestamp Prefix | [feature/067_trace_timestamps.md](../feature/067_trace_timestamps.md) |
| feature | 068 | Models List Command | [feature/068_models_list_command.md](../feature/068_models_list_command.md) |
| feature | 069 | Model Select Command — **SUPERSEDED** by 035; CLI stub prints a migration message | [feature/069_model_select_command.md](../feature/069_model_select_command.md) |
| feature | 070 | Account Claim and Reservation Control | [feature/070_account_claim_and_reservation_control.md](../feature/070_account_claim_and_reservation_control.md) |
| feature | 071 | Redirect Backend Accounts | [feature/071_redirect_backend_accounts.md](../feature/071_redirect_backend_accounts.md) |
| feature | 072 | Inference Provider Selection | [feature/072_inference_provider_selection.md](../feature/072_inference_provider_selection.md) |
| feature | 073 | Kimi Provider Preset | [feature/073_kimi_provider_preset.md](../feature/073_kimi_provider_preset.md) |
| feature | 074 | CLI Invocation Telemetry | [feature/074_cli_invocation_telemetry.md](../feature/074_cli_invocation_telemetry.md) |
| feature | 075 | Account Tags — **REMOVED** (task 534); superseded by `claim_lock` (Feature 070) | [feature/075_account_tags.md](../feature/075_account_tags.md) |
| feature | 076 | Identity Tag Filter — **REMOVED** (task 534); superseded by `claim_lock` (Feature 070) | [feature/076_identity_tag_filter.md](../feature/076_identity_tag_filter.md) |
| feature | 077 | Burn-Rate Alert (Time-to-Exhaustion) | [feature/077_burn_rate_alert.md](../feature/077_burn_rate_alert.md) |
| feature | 078 | DeepSeek Provider Preset | [feature/078_deepseek_provider_preset.md](../feature/078_deepseek_provider_preset.md) |
| cli | 001 | Config Parameters | [cli/001_config_param.md](../cli/001_config_param.md) |
| cli | 002 | Dictionary | [cli/002_dictionary.md](../cli/002_dictionary.md) |
| cli | 003 | Environment Parameters | [cli/003_env_param.md](../cli/003_env_param.md) |
| cli | 004 | Parameter Interactions | [cli/004_parameter_interactions.md](../cli/004_parameter_interactions.md) |
| command | 001 | Account Commands | [cli/command/001_account.md](../cli/command/001_account.md) |
| command | 002 | Credentials Commands | [cli/command/002_credentials.md](../cli/command/002_credentials.md) |
| command | 003 | Meta Commands | [cli/command/003_meta.md](../cli/command/003_meta.md) |
| command | 004 | Paths Commands | [cli/command/004_paths.md](../cli/command/004_paths.md) |
| command | 005 | Token Commands | [cli/command/005_token.md](../cli/command/005_token.md) |
| command | 006 | Usage Commands | [cli/command/006_usage.md](../cli/command/006_usage.md) |
| command | 007 | Model Command | [cli/command/007_model.md](../cli/command/007_model.md) |
| command | 008 | Models Command | [cli/command/008_models.md](../cli/command/008_models.md) |
| command | 009 | Provider Command | [cli/command/009_provider.md](../cli/command/009_provider.md) |
| command | 010 | Tag Commands — **REMOVED** (task 534); superseded by `claim_lock` (Feature 070) | [cli/command/010_tag.md](../cli/command/010_tag.md) |
| command | 011 | Identity Commands — **REMOVED** (task 534); superseded by `claim_lock` (Feature 070) | [cli/command/011_identity.md](../cli/command/011_identity.md) |
| param | 001 | `name::` | [cli/param/001_name.md](../cli/param/001_name.md) |
| param | 002 | `format::` | [cli/param/002_format.md](../cli/param/002_format.md) |
| param | 003 | `threshold::` | [cli/param/003_threshold.md](../cli/param/003_threshold.md) |
| param | 004 | `dry::` | [cli/param/004_dry.md](../cli/param/004_dry.md) |
| param | 005 | `account::` | [cli/param/005_account.md](../cli/param/005_account.md) |
| param | 006 | `sub::` | [cli/param/006_sub.md](../cli/param/006_sub.md) |
| param | 007 | `tier::` | [cli/param/007_tier.md](../cli/param/007_tier.md) |
| param | 008 | `token::` | [cli/param/008_token.md](../cli/param/008_token.md) |
| param | 009 | `expires::` | [cli/param/009_expires.md](../cli/param/009_expires.md) |
| param | 010 | `email::` | [cli/param/010_email.md](../cli/param/010_email.md) |
| param | 011 | `file::` | [cli/param/011_file.md](../cli/param/011_file.md) |
| param | 012 | `saved::` | [cli/param/012_saved.md](../cli/param/012_saved.md) |
| param | 013 | `active::` — **REMOVED** (Feature 065); use `assignee::` | [cli/param/013_active.md](../cli/param/013_active.md) |
| param | 014 | `display_name::` | [cli/param/014_display_name.md](../cli/param/014_display_name.md) |
| param | 015 | `role::` | [cli/param/015_role.md](../cli/param/015_role.md) |
| param | 016 | `billing::` | [cli/param/016_billing.md](../cli/param/016_billing.md) |
| param | 017 | `model::` | [cli/param/017_model.md](../cli/param/017_model.md) |
| param | 018 | `current::` | [cli/param/018_current.md](../cli/param/018_current.md) |
| param | 019 | `refresh::` | [cli/param/019_refresh.md](../cli/param/019_refresh.md) |
| param | 020 | `live::` | [cli/param/020_live.md](../cli/param/020_live.md) |
| param | 021 | `interval::` | [cli/param/021_interval.md](../cli/param/021_interval.md) |
| param | 022 | `jitter::` | [cli/param/022_jitter.md](../cli/param/022_jitter.md) |
| param | 023 | `trace::` | [cli/param/023_trace.md](../cli/param/023_trace.md) |
| param | 024 | `field::` | [cli/param/024_field.md](../cli/param/024_field.md) |
| param | 025 | `sort::` | [cli/param/025_sort.md](../cli/param/025_sort.md) |
| param | 026 | `desc::` | [cli/param/026_desc.md](../cli/param/026_desc.md) |
| param | 027 | `prefer::` | [cli/param/027_prefer.md](../cli/param/027_prefer.md) |
| param | 028 | `uuid::` | [cli/param/028_uuid.md](../cli/param/028_uuid.md) |
| param | 029 | `capabilities::` | [cli/param/029_capabilities.md](../cli/param/029_capabilities.md) |
| param | 030 | `org_uuid::` | [cli/param/030_org_uuid.md](../cli/param/030_org_uuid.md) |
| param | 031 | `org_name::` | [cli/param/031_org_name.md](../cli/param/031_org_name.md) |
| param | 032 | `next::` — REMOVED | [cli/param/032_next.md](../cli/param/032_next.md) |
| param | 033 | `cols::` | [cli/param/033_cols.md](../cli/param/033_cols.md) |
| param | 034 | `touch::` | [cli/param/034_touch.md](../cli/param/034_touch.md) |
| param | 035 | `imodel::` | [cli/param/035_imodel.md](../cli/param/035_imodel.md) |
| param | 036 | `effort::` | [cli/param/036_effort.md](../cli/param/036_effort.md) |
| param | 037 | `count::` | [cli/param/037_count.md](../cli/param/037_count.md) |
| param | 038 | `offset::` | [cli/param/038_offset.md](../cli/param/038_offset.md) |
| param | 039 | `only_active::` | [cli/param/039_only_active.md](../cli/param/039_only_active.md) |
| param | 040 | `only_next::` | [cli/param/040_only_next.md](../cli/param/040_only_next.md) |
| param | 041 | `min_5h::` | [cli/param/041_min_5h.md](../cli/param/041_min_5h.md) |
| param | 042 | `min_7d::` | [cli/param/042_min_7d.md](../cli/param/042_min_7d.md) |
| param | 043 | `only_valid::` | [cli/param/043_only_valid.md](../cli/param/043_only_valid.md) |
| param | 044 | `exclude_exhausted::` | [cli/param/044_exclude_exhausted.md](../cli/param/044_exclude_exhausted.md) |
| param | 045 | `get::` | [cli/param/045_get.md](../cli/param/045_get.md) |
| param | 046 | `abs::` | [cli/param/046_abs.md](../cli/param/046_abs.md) |
| param | 047 | `no_color::` | [cli/param/047_no_color.md](../cli/param/047_no_color.md) |
| param | 048 | `host::` | [cli/param/048_host.md](../cli/param/048_host.md) |
| param | 049 | `at::` | [cli/param/049_at.md](../cli/param/049_at.md) |
| param | 050 | `from_now::` | [cli/param/050_from_now.md](../cli/param/050_from_now.md) |
| param | 051 | `clear::` | [cli/param/051_clear.md](../cli/param/051_clear.md) |
| param | 052 | `role::` (metadata label) — **REMOVED** (Feature 075); its `tags::` successor REMOVED in turn (task 534) — plain unknown-parameter rejection, no replacement | [cli/param/052_role.md](../cli/param/052_role.md) |
| param | 053 | `for::` | [cli/param/053_for.md](../cli/param/053_for.md) |
| param | 054 | `set_model::` | [cli/param/054_set_model.md](../cli/param/054_set_model.md) |
| param | 055 | `set::` | [cli/param/055_set.md](../cli/param/055_set.md) |
| param | 056 | `unclaim::` — REMOVED (Feature 064); replaced by `owner::0` | [cli/param/056_unclaim.md](../cli/param/056_unclaim.md) |
| param | 057 | `assign::` — REMOVED (Feature 064); replaced by `assignee::USER@MACHINE name::X` | [cli/param/057_assign.md](../cli/param/057_assign.md) |
| param | 058 | `force::` (bypass G5–G8 ownership enforcement) | [cli/param/058_force.md](../cli/param/058_force.md) |
| param | 059 | `rotate::` (strategy-based rotation after quota table render) | [cli/param/059_rotate.md](../cli/param/059_rotate.md) |
| param | 060 | `solo::` (token conservation — current+owned only) | [cli/param/060_solo.md](../cli/param/060_solo.md) |
| param | 061 | `who::` (sessions table visibility) | [cli/param/061_who.md](../cli/param/061_who.md) |
| param | 062 | `owner::` (explicit ownership assignment) | [cli/param/062_owner.md](../cli/param/062_owner.md) |
| param | 063 | `assignee::` (marker assignment/unassign; `assignee::0` = current machine) | [cli/param/063_assignee.md](../cli/param/063_assignee.md) |
| param | 064 | `id::` (full model ID to pin for subprocess) | [cli/param/064_id.md](../cli/param/064_id.md) |
| param | 065 | `offline::` (static model catalog vs live API) | [cli/param/065_offline.md](../cli/param/065_offline.md) |
| param | 066 | `reset::` (remove subprocess_model preference) | [cli/param/066_reset.md](../cli/param/066_reset.md) |
| param | 067 | `lock::` (set/clear claim_lock; ungated write) | [cli/param/067_lock.md](../cli/param/067_lock.md) |
| param | 068 | `reserve::` (set/clear reserve; ungated write) | [cli/param/068_reserve.md](../cli/param/068_reserve.md) |
| param | 069 | `backend::` (discriminates `anthropic`/`redirect` at save time) | [cli/param/069_backend.md](../cli/param/069_backend.md) |
| param | 070 | `base_url::` (redirect target's API base URL) | [cli/param/070_base_url.md](../cli/param/070_base_url.md) |
| param | 071 | `api_key::` (redirect target's static API key) | [cli/param/071_api_key.md](../cli/param/071_api_key.md) |
| param | 072 | `redirect_model::` (redirect target's own model identifier) | [cli/param/072_redirect_model.md](../cli/param/072_redirect_model.md) |
| param | 073 | `inference_provider::` (metadata label) | [cli/param/073_inference_provider.md](../cli/param/073_inference_provider.md) |
| param | 074 | `preset::` (named provider preset; only `kimi` recognized) | [cli/param/074_preset.md](../cli/param/074_preset.md) |
| param | 075 | `scope::` (backing-store router on `.model`) | [cli/param/075_scope.md](../cli/param/075_scope.md) |
| param | 076 | `model::` (per-scope value on `.model`) | [cli/param/076_model_value.md](../cli/param/076_model_value.md) |
| param | 077 | `effort_level::` (per-scope value on `.model`) | [cli/param/077_effort_level.md](../cli/param/077_effort_level.md) |
| param | 078 | `reset_model::` (per-scope reset on `.model`) | [cli/param/078_reset_model.md](../cli/param/078_reset_model.md) |
| param | 079 | `reset_effort_level::` (per-scope reset on `.model`) | [cli/param/079_reset_effort_level.md](../cli/param/079_reset_effort_level.md) |
| param | 080 | `stalest::` (K oldest-cache fetch restriction) | [cli/param/080_stalest.md](../cli/param/080_stalest.md) |
| param | 081 | `max_age::` (staleness threshold for `stalest::`) | [cli/param/081_max_age.md](../cli/param/081_max_age.md) |
| param | 082 | `tags::` — **REMOVED** (task 534); account-tag system removed | [cli/param/082_tags.md](../cli/param/082_tags.md) |
| param | 083 | `add::` — **REMOVED** (task 534); `.account.tag` removed | [cli/param/083_add.md](../cli/param/083_add.md) |
| param | 084 | `remove::` — **REMOVED** (task 534); `.account.tag` removed | [cli/param/084_remove.md](../cli/param/084_remove.md) |
| param | 085 | `include::` — **REMOVED** (task 534); `.identity.filter` removed | [cli/param/085_include.md](../cli/param/085_include.md) |
| param | 086 | `exclude::` — **REMOVED** (task 534); `.identity.filter` removed | [cli/param/086_exclude.md](../cli/param/086_exclude.md) |
| param | 087 | `identity::` — **REMOVED** (task 534); `.identity.filter` removed | [cli/param/087_identity.md](../cli/param/087_identity.md) |
| param | 088 | `alert::` (burn-rate alert horizon) | [cli/param/088_alert.md](../cli/param/088_alert.md) |
| param_group | 001 | Output Control | [cli/param_group/001_output_control.md](../cli/param_group/001_output_control.md) |
| param_group | 002 | Field Presence | [cli/param_group/002_field_presence.md](../cli/param_group/002_field_presence.md) |
| param_group | 003 | Fetch Behavior | [cli/param_group/003_fetch_behavior.md](../cli/param_group/003_fetch_behavior.md) |
| param_group | 004 | Sort Control | [cli/param_group/004_sort_control.md](../cli/param_group/004_sort_control.md) |
| param_group | 005 | Display Control | [cli/param_group/005_display_control.md](../cli/param_group/005_display_control.md) |
| param_group | 006 | Account Targeting | [cli/param_group/006_account_targeting.md](../cli/param_group/006_account_targeting.md) |
| param_group | 007 | Redirect Backend Config | [cli/param_group/007_redirect_backend_config.md](../cli/param_group/007_redirect_backend_config.md) |
| type | 001 | AccountName | [cli/type/001_account_name.md](../cli/type/001_account_name.md) |
| type | 002 | OutputFormat | [cli/type/002_output_format.md](../cli/type/002_output_format.md) |
| type | 003 | WarningThreshold | [cli/type/003_warning_threshold.md](../cli/type/003_warning_threshold.md) |
| type | 004 | AccountSelector | [cli/type/004_account_selector.md](../cli/type/004_account_selector.md) |
| type | 005 | AccountBackend | [cli/type/005_account_backend.md](../cli/type/005_account_backend.md) |
| format | 001 | text | [cli/format/001_text.md](../cli/format/001_text.md) |
| format | 002 | json | [cli/format/002_json.md](../cli/format/002_json.md) |
| format | 003 | table | [cli/format/003_table.md](../cli/format/003_table.md) |
| user_story | 001 | Account Rotation | [cli/user_story/001_account_rotation.md](../cli/user_story/001_account_rotation.md) |
| user_story | 002 | Account Onboarding | [cli/user_story/002_onboarding.md](../cli/user_story/002_onboarding.md) |
| user_story | 003 | Quota Monitoring | [cli/user_story/003_quota_monitoring.md](../cli/user_story/003_quota_monitoring.md) |
| user_story | 004 | Scripted Automation | [cli/user_story/004_scripted_automation.md](../cli/user_story/004_scripted_automation.md) |
| user_story | 005 | Credential Diagnostics | [cli/user_story/005_credential_diagnostics.md](../cli/user_story/005_credential_diagnostics.md) |
| command_noun | 001 | Account Noun | [cli/command_noun/001_account.md](../cli/command_noun/001_account.md) |
| command_noun | 002 | Token Noun | [cli/command_noun/002_token.md](../cli/command_noun/002_token.md) |
| command_noun | 003 | Credentials Noun | [cli/command_noun/003_credentials.md](../cli/command_noun/003_credentials.md) |
| command_verb | 001 | save | [cli/command_verb/001_save.md](../cli/command_verb/001_save.md) |
| command_verb | 002 | use | [cli/command_verb/002_use.md](../cli/command_verb/002_use.md) |
| command_verb | 003 | delete | [cli/command_verb/003_delete.md](../cli/command_verb/003_delete.md) |
| command_verb | 004 | limits | [cli/command_verb/004_limits.md](../cli/command_verb/004_limits.md) |
| command_verb | 005 | relogin | [cli/command_verb/005_relogin.md](../cli/command_verb/005_relogin.md) |
| command_verb | 006 | rotate — DEPRECATED (Feature 038); use `.usage rotate::1` | [cli/command_verb/006_rotate.md](../cli/command_verb/006_rotate.md) |
| command_verb | 007 | renewal | [cli/command_verb/007_renewal.md](../cli/command_verb/007_renewal.md) |
| command_verb | 008 | inspect | [cli/command_verb/008_inspect.md](../cli/command_verb/008_inspect.md) |
| command_verb | 009 | assign — REMOVED (Feature 037); use `assignee::` | [cli/command_verb/009_assign.md](../cli/command_verb/009_assign.md) |
| command_verb | 010 | status | [cli/command_verb/010_status.md](../cli/command_verb/010_status.md) |
| command_verb | 011 | unclaim — REMOVED (Feature 064); use `owner::0` | [cli/command_verb/011_unclaim.md](../cli/command_verb/011_unclaim.md) |
| invariant | 001 | Zero Third-Party Dependencies | [invariant/001_zero_third_party_deps.md](../invariant/001_zero_third_party_deps.md) |
| invariant | 002 | Cross-Platform Compatibility | [invariant/002_cross_platform.md](../invariant/002_cross_platform.md) |
| invariant | 003 | Clear Error Messages | [invariant/003_clear_errors.md](../invariant/003_clear_errors.md) |
| invariant | 004 | No Process Execution | [invariant/004_no_process_execution.md](../invariant/004_no_process_execution.md) |
| invariant | 005 | Atomic Account Switching | [invariant/005_atomic_switching.md](../invariant/005_atomic_switching.md) |
| invariant | 006 | Parameters Default to Active Context | [invariant/006_param_defaults.md](../invariant/006_param_defaults.md) |
| invariant | 007 | JSON Storage Format | [invariant/007_json_storage_format.md](../invariant/007_json_storage_format.md) |
| invariant | 008 | Single Token Refresh Entry Point | [invariant/008_single_token_refresh_entry.md](../invariant/008_single_token_refresh_entry.md) |
| invariant | 009 | Container-Only Test Execution | [invariant/009_container_only_test_execution.md](../invariant/009_container_only_test_execution.md) |
| invariant | 010 | Floating-Point Comparison vs. Display Consistency | [invariant/010_floating_point_comparison_vs_display_consistency.md](../invariant/010_floating_point_comparison_vs_display_consistency.md) |
| invariant | 011 | Shared Predicate Consistency | [invariant/011_shared_predicate_consistency.md](../invariant/011_shared_predicate_consistency.md) |
| invariant | 012 | Label-Selection Requires Co-Occurrence Coverage | [invariant/012_label_selection_requires_cooccurrence_coverage.md](../invariant/012_label_selection_requires_cooccurrence_coverage.md) |
| research_interactive | 001 | Claude Interactive Session Control | [research_interactive/001_claude_interactive_session_control.md](../research_interactive/001_claude_interactive_session_control.md) |
| schema | 001 | Credential Snapshot (`{name}.credentials.json`) | [schema/001_credentials_json.md](../schema/001_credentials_json.md) |
| schema | 002 | Account Metadata (`{name}.json`) — unified field table | [schema/002_account_json.md](../schema/002_account_json.md) |
| schema | 003 | File Topology (`ClaudePaths`) | [schema/003_file_topology.md](../schema/003_file_topology.md) |
| schema | 004 | Storage Root (`PersistPaths`) | [schema/004_storage_root.md](../schema/004_storage_root.md) |
| schema | 005 | Active Marker (`_active_{host}_{user}`) | [schema/005_active_marker.md](../schema/005_active_marker.md) |
| schema | 006 | Session Settings (`~/.claude/settings.json`) | [schema/006_settings_json.md](../schema/006_settings_json.md) |
| schema | 007 | Claude State (`~/.claude.json`) | [schema/007_claude_json.md](../schema/007_claude_json.md) |
| schema | 008 | CLR Prefs (`~/.clr/prefs.json`) — **DEPRECATED**, retired by task 410 in favour of `~/.clr/config.toml` | [schema/008_clr_prefs_json.md](../schema/008_clr_prefs_json.md) |
| schema | 009 | Identity Filter (`_filter_{machine}_{user}`) — **REMOVED**, retired by task 535 in favour of `claim_lock` (Feature 070) | [schema/009_identity_filter_json.md](../schema/009_identity_filter_json.md) |
| algorithm | 001 | Touch Model Selection | [algorithm/001_touch_model_selection.md](../algorithm/001_touch_model_selection.md) |
| algorithm | 002 | Session Model Override | [algorithm/002_session_model_override.md](../algorithm/002_session_model_override.md) |
| algorithm | 003 | Quota Status Groups | [algorithm/003_quota_status_groups.md](../algorithm/003_quota_status_groups.md) |
| algorithm | 004 | Next-Account Eligibility Gates | [algorithm/004_eligibility_gates.md](../algorithm/004_eligibility_gates.md) |
| algorithm | 005 | Next-Account Positive Selection | [algorithm/005_next_account_selection.md](../algorithm/005_next_account_selection.md) |
| algorithm | 006 | Quota Polynomial Approximation | [algorithm/006_quota_approximation.md](../algorithm/006_quota_approximation.md) |
| algorithm | 007 | Sort Strategies | [algorithm/007_sort_strategies.md](../algorithm/007_sort_strategies.md) |
| algorithm | 008 | Subprocess Effort Resolution | [algorithm/008_subprocess_effort_resolution.md](../algorithm/008_subprocess_effort_resolution.md) |
| algorithm | 009 | OAuth Usage Response Dual-Source Parsing | [algorithm/009_oauth_usage_response_migration.md](../algorithm/009_oauth_usage_response_migration.md) |
| algorithm | 010 | Renewal Date Computation | [algorithm/010_renewal_date_computation.md](../algorithm/010_renewal_date_computation.md) |
| algorithm | 011 | Rounding-Boundary Classification Hazards | [algorithm/011_rounding_boundary_classification_hazards.md](../algorithm/011_rounding_boundary_classification_hazards.md) |
| algorithm | 012 | Refresh Trace Reason Classification | [algorithm/012_refresh_trace_reason_classification.md](../algorithm/012_refresh_trace_reason_classification.md) |
| subprocess | 001 | `run_isolated()` Contract | [subprocess/001_run_isolated_contract.md](../subprocess/001_run_isolated_contract.md) |
| subprocess | 002 | Credential Write-Back Protocol | [subprocess/002_credential_writeback.md](../subprocess/002_credential_writeback.md) |
| subprocess | 003 | Token Refresh Invocation | [subprocess/003_token_refresh_invocation.md](../subprocess/003_token_refresh_invocation.md) |
| subprocess | 004 | Session Touch Invocation | [subprocess/004_session_touch_invocation.md](../subprocess/004_session_touch_invocation.md) |
| subprocess | 005 | Browser Relogin Invocation | [subprocess/005_relogin_invocation.md](../subprocess/005_relogin_invocation.md) |
| state_machine | 001 | Account Lifecycle | [state_machine/001_account_lifecycle.md](../state_machine/001_account_lifecycle.md) |
| state_machine | 002 | OAuth Token Lifecycle | [state_machine/002_oauth_token_lifecycle.md](../state_machine/002_oauth_token_lifecycle.md) |
| state_machine | 003 | Session Window Lifecycle | [state_machine/003_session_window_lifecycle.md](../state_machine/003_session_window_lifecycle.md) |
| state_machine | 004 | Ownership Lifecycle | [state_machine/004_ownership_lifecycle.md](../state_machine/004_ownership_lifecycle.md) |
| state_machine | 005 | Quota Measurement Lifecycle | [state_machine/005_quota_measurement_lifecycle.md](../state_machine/005_quota_measurement_lifecycle.md) |
| pitfall | 001 | Quota Gate Pitfalls | [pitfall/001_quota_gate_pitfalls.md](../pitfall/001_quota_gate_pitfalls.md) |
| pitfall | 002 | Subprocess Integration Pitfalls | [pitfall/002_subprocess_integration_pitfalls.md](../pitfall/002_subprocess_integration_pitfalls.md) |
| pitfall | 003 | Credential Sync Pitfalls | [pitfall/003_credential_sync_pitfalls.md](../pitfall/003_credential_sync_pitfalls.md) |
| pitfall | 004 | Account Identity Pitfalls | [pitfall/004_account_identity_pitfalls.md](../pitfall/004_account_identity_pitfalls.md) |
| pitfall | 005 | Ownership Gate Pitfalls | [pitfall/005_ownership_gate_pitfalls.md](../pitfall/005_ownership_gate_pitfalls.md) |
| pitfall | 006 | Model Override Pitfalls | [pitfall/006_model_override_pitfalls.md](../pitfall/006_model_override_pitfalls.md) |
| pitfall | 007 | Label Selection Branch-Priority Pitfalls | [pitfall/007_label_selection_branch_priority_pitfalls.md](../pitfall/007_label_selection_branch_priority_pitfalls.md) |
| pattern | 001 | Grouped Column-Aligned Help Rendering | [pattern/001_grouped_help_rendering.md](../pattern/001_grouped_help_rendering.md) |
| type | 001 | Account | [type/001_account.md](../type/001_account.md) |
| type | 002 | Identity | [type/002_identity.md](../type/002_identity.md) |
| type | 003 | Tag — **REMOVED**, retired by task 535 in favour of `claim_lock` (Feature 070) | [type/003_tag.md](../type/003_tag.md) |
| type | 004 | Tag Filter — **REMOVED**, retired by task 535 in favour of `claim_lock` (Feature 070) | [type/004_tag_filter.md](../type/004_tag_filter.md) |
| type | 005 | Provider | [type/005_provider.md](../type/005_provider.md) |
| type | 006 | Backend | [type/006_backend.md](../type/006_backend.md) |
| type | 007 | Preset | [type/007_preset.md](../type/007_preset.md) |
| type | 008 | Quota Snapshot | [type/008_quota_snapshot.md](../type/008_quota_snapshot.md) |
| type | 009 | Token | [type/009_token.md](../type/009_token.md) |
| type | 010 | Session | [type/010_session.md](../type/010_session.md) |
