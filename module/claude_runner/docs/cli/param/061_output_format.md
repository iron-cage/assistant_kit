# CLI Parameter: --output-format

Select the output format for Claude Code subprocess response.

- **Type:** enum
- **Default:** — (Claude Code default; `text` when not specified)
- **Valid Values:** `text`, `json`, `stream-json`, `summary`
- **Command:** [`run`](../command/01_run.md)
- **Group:** [Claude-Native Flags](../param_group/01_claude_native_flags.md)
- **Validation:** requires a value; `--output-format` at end of argv → error
- **JSON Key:** `"output-format"`

```sh
clr "Explain" --output-format json
clr --output-format stream-json "Fix bug"
clr --output-format summary "Explain factorial"
```

### Variant Table

| Value | Origin | Forwarded | Behavior |
|-------|--------|-----------|----------|
| `text` | Claude-Native | `--output-format text` | Plain text output (default) |
| `json` | Claude-Native | `--output-format json` | Single JSON object on completion |
| `stream-json` | Claude-Native | `--output-format stream-json` | Newline-delimited JSON chunks |
| `summary` | Runner-synthetic | `--output-format json` | Key:val header + text body (see below) |

### `summary` Variant

Runner-level transformation. `clr` sends `--output-format json` to claude, parses the CLR result envelope response emitted by `claude --output-format json`, and renders:

1. **Key:val header** (ANSI-colored) — CLR result envelope fields as `key: value` lines
2. **Separator** (`---`)
3. **Text body** — the `result` field value rendered uncolored

Color scheme: keys cyan, string values green, numeric values yellow, boolean values yellow, separator dim.

### CLR Result Envelope Fields

Complete field table for the JSON object emitted by `claude --output-format json`. All fields are rendered in the key:val header by default (`--summary-fields full`). Use [`--summary-fields`](071_summary_fields.md) to select a subset.

| # | Field | JSON Path | Type | Header Line |
|---|-------|-----------|------|-------------|
| 1 | `type` | top-level | string | `type: result` |
| 2 | `subtype` | top-level | string | `subtype: success` |
| 3 | `session_id` | top-level | string | `session_id: …` |
| 4 | `uuid` | top-level | string | `uuid: …` |
| 5 | `is_error` | top-level | bool | `is_error: false` |
| 6 | `stop_reason` | top-level | string | `stop_reason: end_turn` |
| 7 | `num_turns` | top-level | u64 | `num_turns: N` |
| 8 | `fast_mode_state` | top-level | string | `fast_mode_state: off` |
| 9 | `duration_ms` | top-level | u64 | `duration_ms: N` |
| 10 | `duration_api_ms` | top-level | u64 | `duration_api_ms: N` |
| 11 | `input_tokens` | `usage` | u64 | `input_tokens: N` |
| 12 | `output_tokens` | `usage` | u64 | `output_tokens: N` |
| 13 | `cache_creation_input_tokens` | `usage` | u64 | `cache_creation_input_tokens: N` |
| 14 | `cache_read_input_tokens` | `usage` | u64 | `cache_read_input_tokens: N` |
| 15 | `total_cost_usd` | top-level | float | `total_cost_usd: X.XXXX` |
| 16 | `service_tier` | `usage` | string | `service_tier: standard` |
| 17 | `speed` | `usage` | string | `speed: standard` |
| 18 | `inference_geo` | `usage` | string | `inference_geo: …` (dim if empty) |
| 19 | `web_search_requests` | `usage.server_tool_use` | u64 | `web_search_requests: N` |
| 20 | `web_fetch_requests` | `usage.server_tool_use` | u64 | `web_fetch_requests: N` |
| 21 | `cache_ephemeral_1h_input_tokens` | `usage.cache_creation` | u64 | `cache_ephemeral_1h_input_tokens: N` |
| 22 | `cache_ephemeral_5m_input_tokens` | `usage.cache_creation` | u64 | `cache_ephemeral_5m_input_tokens: N` |
| 23 | `model` | `modelUsage` key | string | `model: claude-opus-4-8` |
| 24 | `model_input_tokens` | `modelUsage.<m>` | u64 | `model_input_tokens: N` |
| 25 | `model_output_tokens` | `modelUsage.<m>` | u64 | `model_output_tokens: N` |
| 26 | `model_cache_read_input_tokens` | `modelUsage.<m>` | u64 | `model_cache_read_input_tokens: N` |
| 27 | `model_cache_creation_input_tokens` | `modelUsage.<m>` | u64 | `model_cache_creation_input_tokens: N` |
| 28 | `model_web_search_requests` | `modelUsage.<m>` | u64 | `model_web_search_requests: N` |
| 29 | `model_cost_usd` | `modelUsage.<m>` | float | `model_cost_usd: X.XXXX` |
| 30 | `model_context_window` | `modelUsage.<m>` | u64 | `model_context_window: N` |
| 31 | `model_max_output_tokens` | `modelUsage.<m>` | u64 | `model_max_output_tokens: N` |
| 32 | `permission_denials` | top-level | count | `permission_denials: N` |
| — | `result` | top-level | string | text body after `---` separator (always rendered, not filterable) |

**`modelUsage` note:** The `modelUsage` object is keyed by model name (e.g., `"claude-opus-4-8"`). Fields 23–31 flatten the nested per-model object into `model_*` prefixed header lines: field 23 (`model`, the name) and fields 30–31 (`model_context_window`, `model_max_output_tokens`) are taken from the first entry only — per-model capabilities, not additive across a fallback; fields 24–29 are summed across every entry in the object (BUG-477).

**Accumulation window, fields 1–22 and 32 (TSK-567):** each is a single-shot extraction against the one envelope the current `clr` invocation received — `render_summary()` never reads a second envelope or carries a value over from a prior invocation. Confirmed against `src/cli/summary.rs`: fields 1–10 and 15 read the envelope's own top level once each (`extract_str_shallow`/`extract_u64_shallow`/`extract_f64_shallow`, no loop); fields 11–14 and 16–22 read the envelope's own `usage`/`usage.server_tool_use`/`usage.cache_creation` objects once each, the same way; field 32 (`permission_denials`) is `count_permission_denials()` against the same envelope's own body. None accumulates across invocations — **per-invocation** by construction. The unnumbered `result` field is the same: one `extract_str_shallow` read of the current envelope.

**Accumulation window, fields 23 and 30–31:** assigned once, on the first `modelUsage` entry encountered, and never overwritten by a later entry (`summary.rs` lines ~758–764) — **first-entry-only**, not a temporal window at all for 30–31 specifically, since a model's context window and max output tokens are fixed capabilities rather than usage that could accumulate.

**Accumulation window, fields 24–29 — partially open (TSK-567, inherits BUG-550's own open question):** `clr`'s own code sums these across every `modelUsage` entry *within the one envelope it received* (`summary.rs` lines ~766–771, `+=` in the same loop as the first-entry capture above) — that much is per-invocation by construction, same as every other field on this page. What remains genuinely unsettled, exactly as BUG-550 left it: whether claude's own upstream `modelUsage` numbers, as delivered inside that one envelope, are themselves already a running *session* total rather than turn-local — i.e. whether fields 24–29 answer "this turn" or "this session so far" one layer up, before `clr`'s own per-entry summation ever runs. Settling that needs either a live two-invocation same-session comparison (BUG-550's own MRE in its Minimum Reproducible Example section) or upstream Claude Code documentation of `modelUsage`'s own semantics — this task did not pursue either: the former spends real API usage, the latter has no local source to read. Left open rather than guessed at, matching BUG-550's own closure precedent; a live capture remains available as future work if explicitly wanted.

### Referenced Parameter Groups

| # | Group | Membership | Co-members |
|---|-------|------------|------------|
| 1 | [Claude-Native Flags](../param_group/01_claude_native_flags.md) | Full | `--print`, `--model`, `--verbose`, `--effort`, `--json-schema`, `--mcp-config`, `--input-format`, `--max-turns`, `--allowed-tools`, `--disallowed-tools`, `--max-budget-usd`, `--add-dir`, `--fallback-model` |

### Referenced Commands

| # | Command | Default | Notes |
|---|---------|---------|-------|
| 1 | [`run`](../command/01_run.md) | — | — |
| 5 | [`ask`](../command/05_ask.md) | — | — |
| 11 | [`topic`](../command/11_topic.md) | — | Identical to `ask`; delegates to `run`'s handler |
