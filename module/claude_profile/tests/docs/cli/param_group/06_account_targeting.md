# Test: Account Targeting Parameter Group

Interaction tests for Group 6 (Account Targeting: `host::`, `inference_provider::` on `.account.save` — `role::` REMOVED by Feature 075; its `tags::` successor REMOVED in turn by task 534).
See [param_group/006_account_targeting.md](../../../../docs/cli/param_group/006_account_targeting.md) for specification.

### Test Case Index

| ID | Test Name | Category |
|----|-----------|----------|
| CC-1 | ~~Both `host::` and `tags::` written to same `{name}.json`~~ — **N/A** (task 534) | Behavioral Divergence |
| CC-2 | ~~Combined safe default — no `host::` or `tags::` → auto-captured host, no `tags` key~~ — **N/A** (task 534) | Behavioral Divergence |
| CC-3 | Re-save with new `host::` overwrites `{name}.json` (idempotent) | Update Semantics |
| CC-4 | `cols::+host,+role` shows both columns populated from `{name}.json` (legacy `role` field) | Cross-Command Display |
| CC-5 | `host::`, `inference_provider::` written together; `inference_provider` visible by default (no `cols::` needed) | Cross-Command Display |

---

### CC-1: Both `host::` and `tags::` written to same `{name}.json`

> **N/A (task 534, 2026-12-12):** `tags::` is removed from `.account.save`. The surviving test (`as_save_writes_profile_json`) now asserts `host::` alone — there is no longer a second metadata param to pair it with for a behavioral-divergence case. Becomes testable again only if a future feature adds another independent `.account.save` metadata field.

- **Source fn:** `as_save_writes_profile_json` (in `account_renewal_test_b.rs`) — now `host::`-only
- **Source:** [feature/029_account_host_metadata.md](../../../../docs/feature/029_account_host_metadata.md), [feature/075_account_tags.md](../../../../docs/feature/075_account_tags.md) (superseded)

---

### CC-2: Combined safe default — omitting both `host::` and `tags::` auto-captures host

> **N/A (task 534, 2026-12-12):** `tags::` is removed from `.account.save`, and its dedicated "tags-key absence" assertion (`account_tag_t02_save_without_tags_omits_field`) lived in `tests/cli/account_tag_test.rs`, which is deleted. The surviving test (`as24_host_auto_capture_user_hostname`) now asserts host auto-capture alone. Becomes testable again only if a future feature adds another independent `.account.save` metadata field.

- **Source fn:** `as24_host_auto_capture_user_hostname` (in `account_renewal_test_b.rs`) — now `host::`-only
- **Source:** [feature/029_account_host_metadata.md](../../../../docs/feature/029_account_host_metadata.md), [feature/075_account_tags.md](../../../../docs/feature/075_account_tags.md) (superseded)

---

### CC-3: Re-save with new `host::` overwrites `{name}.json`

- **Given:** Account `test@example.com` previously saved with `host::oldbox`.
- **When:** `clp .account.save name::test@example.com host::newbox`
- **Then:** Exits 0. `{name}.json` now contains `"host": "newbox"`; the previous `oldbox` value is overwritten and no longer present — file is not accumulated. (This test exercises `host::` overwrite only; it does not pass `role::` in either save call.)
- **Exit:** 0
- **Source fn:** `as26_host_resave_overwrites` (in `account_renewal_test_b.rs`)
- **Source:** [feature/029_account_host_metadata.md](../../../../docs/feature/029_account_host_metadata.md)

---

### CC-4: `cols::+host,+role` shows both columns populated from `{name}.json`

- **Given:** Account `test@example.com` whose `{name}.json` carries `"host": "mybox"` and a legacy `"role": "work"` field (written directly — `role::` is REMOVED from `.account.save` by Feature 075; the field survives on accounts never tag-written, and `cols::+role` remains a legacy display column until the lazy migration erases it). `.usage` run against credential store.
- **When:** `clp .usage cols::+host,+role`
- **Then:** Exits 0. Table row for `test@example.com` shows `"mybox"` in the `Host` column and `"work"` in the `Role` column. Both columns appear in the header row.
- **Exit:** 0
- **Live:** yes
- **Source fn:** `it240_lim_it_cols_host_role_shows_profile_data` (in `usage_lim_it_test_b.rs`)
- **Source:** [feature/029_account_host_metadata.md](../../../../docs/feature/029_account_host_metadata.md)

---

### CC-5: `host::` and `inference_provider::` combine independently; `inference_provider` shown by default

- **Given:** No pre-existing account for `test@example.com`.
- **When:** `clp .account.save name::test@example.com host::workbox inference_provider::kimi`
- **Then:** Exits 0. `{name}.json` contains `"host": "workbox"` and `"inference_provider": "kimi"` — two independent metadata fields, no interaction between them. A subsequent `clp .accounts name::test@example.com` (no `cols::`) shows the `Provider` column with `kimi` — unlike `host`, `inference_provider` is in the default identity set and needs no `cols::+` to appear.
- **Exit:** 0
- **Source fn:** `t19_save_host_inference_provider_combined_default_column` (in `tests/cli/account_provider_test.rs`; `tags::` dropped from this case by task 534)
- **Source:** [feature/072_inference_provider_selection.md AC-01, AC-05](../../../../docs/feature/072_inference_provider_selection.md), [param_group/006_account_targeting.md](../../../../docs/cli/param_group/006_account_targeting.md)
