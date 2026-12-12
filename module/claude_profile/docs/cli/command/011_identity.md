# Commands: Identity

> **REMOVED (task 534, 2026-12-12):** Both `.identities` and `.identity.filter`, and Feature 076's per-Identity tag filter system they administered, are removed — account reservation is standardized on `claim_lock` ([Feature 070](../../feature/070_account_claim_and_reservation_control.md)) instead of tag-based pool partitioning. Superseded by nothing (no direct replacement commands). Both now exit nonzero as unregistered commands. Content below describes the removed commands for historical reference only.

---

### Command: 23. `.identities` *(removed — task 534)*

**Fully removed.** Formerly listed every Identity (`user@machine`) observed in the credential store with its active account, owned-account count, and tag filter halves. There is no replacement — the per-Identity tag filter system itself is gone.

```bash
clp .identities   # exit nonzero: unregistered command
```

---

### Command: 24. `.identity.filter` *(removed — task 534)*

**Fully removed.** Formerly got/set/cleared an Identity's include/exclude Tag Filter constraining automatic account selection (Gate 11, now also removed). There is no replacement.

```bash
clp .identity.filter include::kimi_pool   # exit nonzero: unregistered command
```

### Referenced Features

| # | Feature | Role |
|---|---------|------|
| 1 | [Identity Tag Filter](../../feature/076_identity_tag_filter.md) | Owning feature — REMOVED (task 534) |

### Referenced Types

| # | Type | Role |
|---|------|------|
| 1 | [Identity](../../type/002_identity.md) | Row key of the former `.identities`; filter owner |
