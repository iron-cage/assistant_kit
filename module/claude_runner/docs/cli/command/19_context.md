# CLI Command: context

### Description

Print an ordered, weighted, redacted inventory of what a session holds in context —
one row per context block in wire order, plus a path table and a layer rollup, plus a
corrections table when the harness's own claims about context contradict what the
transcript actually shows. Reads the session's transcript file from disk; never talks
to a live process.

Implements `claude_context_report_core`'s own CLI contract
(`../../../../claude_context_report_core/docs/feature/002_cli_contract.md`) exactly —
that document is the authoritative source for the flag surface, defaults, and exit
codes; this page cross-references it rather than duplicating it.

-- **Parameters:** `--session`, `--dir`, `--table`, `--format`, `--redact`, `--bands`
-- **Exit Codes:** 0 (report produced) | 1 (no transcript yet) | 2 (transcript unreadable) | 3 (arguments invalid)
-- **Forms:** query — no side effects, and deliberately no daemon contacted

### Syntax

```sh
clr context
clr context --session <ID> --dir <PATH>
clr context --table blocks --table paths --format json
clr context --redact strict --bands 1000,5000,20000,100000
clr context help
```

### Parameters

| # | Name | Required | Default | Purpose |
|---|------|----------|---------|---------|
| 1 | `--session <ID>` | No | the most recently active session under `--dir` | Session to report on |
| 2 | `--dir <PATH>` | No | process cwd | Working directory whose session is reported |
| 3 | `--table <NAME>` | No | `all` | `blocks \| paths \| layers \| corrections \| all`. Repeatable — selects a union |
| 4 | `--format <FMT>` | No | `text` on a terminal, `md` otherwise | `md \| text \| json` |
| 5 | `--redact <LEVEL>` | No | `off` on a terminal, `strict` otherwise | `strict \| paths \| off` — path disclosure level |
| 6 | `--bands <SPEC>` | No | the renderer's own bands | Four ascending comma-separated byte thresholds, e.g. `1000,5000,20000,100000` |

**`--format` and `--redact` are both terminal-sensitive, for the same reason** (CLI
contract § Command Surface): a terminal is a private sink — raw paths, styled text help
and cost nothing. A pipe or a file is a sharing sink — the output is being captured to
paste somewhere, so it defaults to Markdown and to `strict`. The safe case is automatic.

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Report produced |
| 1 | Session has no transcript yet — a session spawned moments ago legitimately has none |
| 2 | Transcript exists but could not be read or folded |
| 3 | Arguments invalid — unknown table/format/redact/bands value, or an unresolvable `--dir` |

Code 1 is distinct from code 2 on purpose: "not yet written" is a normal state a poller
retries, while "unreadable" is a fault. This mirrors the daemon's own context path,
which already draws this exact line with a dedicated no-transcript error.

**Algorithm (7 steps):**
1. Parse flags. An unknown option, a missing value, or an unrecognised `--table`/
   `--format`/`--redact`/`--bands` value exits 3 before anything is touched.
2. Resolve `--dir`'s storage path. A `--dir` that will not encode to one exits 3.
3. Resolve `--session`: given, use it as-is; omitted, resolve the most recently active
   session under that storage path (`claude_storage_core::most_recent_session_in_dir`).
4. No session anywhere under `--dir` (nothing to auto-resolve to) → exit 1.
5. The resolved session names no real transcript file → exit 1.
6. Fold the transcript (`claude_context_report_core::fold_transcript`) under the
   resolved `--bands`/`--redact`. A read or fold failure → exit 2.
7. Render the tables `--table` selected, in the resolved `--format`, and exit 0.

### Examples

```sh
# Read the current session's context in a terminal — absolute paths, styled
clr context

# Capture for an issue — Markdown, paths tokenised, no flags needed
clr context > report.md

# Just the path table, for a specific session
clr context --session <id> --table paths

# Machine-diff two reports
clr context --format json > before.json
# ... work happens ...
clr context --format json > after.json
```

### Output

Real output (`--redact off`) for a 4-block session — a mode change, a user turn, a
file attachment, and the assistant turn answering it:

```
Context Report · session 65000001-0000-4000-8000-000000000001 · 2.1.220
Legend: bands=[256, 1024, 4096, 16384] redaction=off unit=bytes

─── Blocks · 4 rows · 445 bytes total ──────────────────────────────────────────────────────────
#  SRC  FORCE     WEIGHT  BYTES  LABEL            CARRIES
-  ---  --------  ------  -----  ---------------  ----------------------------------------------
1  rem  data      ●○○○○   102    mode change      mode changed to normal
2  usr  history   ●○○○○   86     M1 · user        user turn
3  fn   evidence  ●○○○○   166    file attachment  file attached: /repo/module/example/src/lib.rs
4  ast  live      ●○○○○   91     M2 · assistant   assistant turn

─── Paths · 1 rows ──────────────────────────────────
ROW  KIND  STATE      PATH
---  ----  ---------  -------------------------------
3    file  ❌ absent  /repo/module/example/src/lib.rs

─── Layers ─────────────────────────────
LAYER         ROWS  BYTES  SHARE  WEIGHT
------------  ----  -----  -----  ------
Conversation  2,4   177    39.8%  ●○○○○
Injected      1,3   268    60.2%  ●●○○○
```

Notes on reading this: `usr`/`ast` both roll up into the single `Conversation`
layer row (rows 2,4), and `rem`/`fn` both roll up into `Injected` (rows 1,3) —
`Harness`/`Config` are omitted entirely because no block in this session used
them (§ R4, `partition_layers` drops an empty layer rather than printing a zero
row). Every `WEIGHT` glyph run is fixed-width (`●`/`○` ×5, filled left-to-right
by band position) — never a single variable-width bar. `PATH` shows `❌ absent`
because this fixture's referenced file was never created on disk; a path that
does exist renders `🟢 loaded`, `🟡 evicted`, or `⚪ named` depending on whether
its content made it into the context (see `Src`/`Force`/`Layer`/`PathState` in
`claude_context_report_core/src/model.rs` for the full token vocabulary).

`--format md` renders the same four sections as GitHub-flavoured Markdown headings
plus pipe tables instead; `--format json` serialises the `ContextReport` model
directly rather than styling it, so a consumer diffing two reports diffs typed
values rather than rendered text.

### Notes

**Not `clr query getContextUsage`, and not the daemon's own `context::summary()`.**
Three ways to ask a related question, three different answers:

| Aspect | `clr context` | `clr query getContextUsage` | daemon `context::summary()` |
|--------|----------------|------------------------------|------------------------------|
| Source | Re-reads the transcript file from disk | Asks the *live* `claude` subprocess over the control-protocol socket | Re-reads the transcript, folds into current state |
| Needs a live process? | No — works on an ended session exactly as well as a live one | Yes — only works while that exact process is still running | No |
| Shape | One row per context block ever written, in wire order (history) | Whatever that process's control protocol returns | One row per session, overwritten by every later line (current state) |
| Answers | "What did loading this cost, and when?" | "What does the live process's own accounting say right now?" | "What does this session have loaded right now?" |

Neither of the other two is a cheaper way to compute this one. `clr context` calls
directly into `claude_context_report_core::fold_transcript` rather than through the
daemon, because folding history and folding current state are structurally different
operations, not two routes to the same number.

**The binary never classifies.** Order, weight, force, path attribution, and redaction
are all decided in `claude_context_report_core`; this command parses arguments, locates
the transcript, calls `fold_transcript` once, and styles the result into `text`/`md`/
`json`. That split is what keeps two consumers rendering the same model unable to
differ in rows — only in colour and border glyphs (CLI contract § Delegation Boundary).

**Verification invariant.** `clr context --format json | <json-tool> '.blocks | length'`
and `clr context --table blocks | grep -c '^|'` must agree once the header and
separator rows are discounted — a disagreement means the renderer dropped or invented
a row. Encoded as a real test: `tests/context_command_test.rs::it15_json_block_count_matches_table_md_row_count`.

**Error messages:**
- `Error: unknown option "<token>" for 'clr context'` — followed by a pointer to help.
- `Error: --table wants blocks|paths|layers|corrections|all, got "<value>"`
- `Error: --format wants md|text|json, got "<value>"`
- `Error: --redact wants strict|paths|off, got "<value>"`
- `Error: --bands wants 4 comma-separated byte thresholds, got "<value>"`
- `Error: no session found under <dir> — run one first, or pass --session` (exit 1)
- `Error: no transcript for session <id> under <dir>` (exit 1)
- `Error: <fold failure>` (exit 2)

### Referenced Command Group

Evaluated against `sessions` under the strict [command_group](../command_group/readme.md)
identity test (same dispatch function, same parameter set) — does not qualify.
`dispatch_context()` (`src/cli/context.rs`) re-reads a transcript file and never
contacts the daemon; `dispatch_sessions()` (`src/cli/sessions.rs`) does the opposite.
They answer adjacent "what does a session hold" questions but share no parameters.

### Related Commands

| # | Command | Relationship |
|---|---------|--------------|
| 1 | [`sessions`](15_sessions.md) | Lists the sessions a daemon hosts; `context` reports on one of them by id |
| 2 | [`ps`](06_ps.md) | Every Claude Code process on the machine, hosted or not — no context content |
| 3 | [`query`](10_query.md) | `query getContextUsage` asks a live process's own accounting; see Notes |

### Referenced Parameter Groups

None. `context` takes six flags of its own and forwards nothing.

### Referenced User Stories

None yet — `context` was built directly from `claude_context_report_core`'s own
feature/CLI-contract docs (task 564/565) rather than from a `clr`-level user story.

---

**Category:** Session management
**Complexity:** 5
**API Requirement:** Read
**Idempotent:** Yes — a pure query with no side effects, including on the daemon's existence
**Risk Level:** Low
