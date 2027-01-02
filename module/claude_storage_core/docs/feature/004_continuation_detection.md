# Feature: Continuation Detection

### Scope

- **Purpose**: Provide callers with a reliable way to detect whether a Claude Code session exists for a given working directory and to identify the most-recently-used session by UUID.
- **Responsibility**: Documents the CWD → encoded storage path → UUID selection algorithm, the public API surface, and the filtering rules that distinguish user conversation files from agent definitions and empty initialization artifacts.
- **In Scope**: `check_continuation()`, `most_recent_session_id()`, `most_recent_session_in_dir()`, `to_storage_path_for()`, `session_entrypoint()`, path encoding lookup, file inclusion/exclusion rules, mtime-based UUID selection.
- **Out of Scope**: Path encoding algorithm (→ `algorithm/001_path_encoding.md`), session entry parsing (→ `data_structure/001_storage_hierarchy.md`), caller-side retry or mismatch detection logic (→ `claude_runner` crate).

### Design

Claude Code v2.0+ stores conversation files in `~/.claude/projects/{encoded}/` where `{encoded}` is the lossy encoding of the CWD (see `algorithm/001_path_encoding.md`). Continuation detection answers the question: "Does a prior session exist for this working directory, and if so, which one?"

**Two-level API:**

The implementation is factored into two levels to support callers with different needs:

- **Lower level** — `most_recent_session_in_dir(storage_path: &Path) -> Option<SessionId>`: operates on an already-resolved storage directory. Callers that know the storage path directly (e.g. from a custom `--session-dir`) call this without path encoding.
- **Upper level** — `most_recent_session_id(session_dir: &Path) -> Option<SessionId>`: encodes `session_dir` via `to_storage_path_for()`, then delegates to `most_recent_session_in_dir()`. Callers that work with the CWD or project directory call this.
- **Boolean convenience** — `check_continuation(session_dir: &Path) -> bool`: independent implementation that also detects legacy `conversation.json` and `.claude*` files that `most_recent_session_in_dir()` intentionally excludes. Preserved for callers that only need existence detection and must handle pre-v2 session formats. NOT a delegate to `most_recent_session_id().is_some()` — doing so would silently drop legacy format detection.

**UUID selection — most-recent mtime, among content-qualifying files:**

When multiple `.jsonl` session files exist in the storage directory, `most_recent_session_in_dir()` returns the UUID of the most-recently-modified file that ALSO has at least one recorded user/assistant turn (BUG-632). Candidates are tried newest-to-oldest; a newer file with zero turns is skipped, not treated as a terminal failure — the scan falls through to the next-most-recent qualifying file. This now matches both dimensions of Claude Code's own `-c`/`--continue` behavior in print mode: which file Claude would pick (mtime), AND whether Claude would accept it at all — Claude's real `--resume`/`-c` logic independently rejects a file whose originating run produced zero model turns (see `contract/claude_code/docs/version/088_v2_1_187.md`). The acceptance check is necessarily a heuristic (a byte-level scan for `"type":"user"`/`"type":"assistant"`, not a reimplementation of Claude's own undocumented internal criterion) — see BUG-632's own Pitfall for what it does not cover. Interactive `-c` filters further, by the entrypoint a session was started under — see the next paragraph.

**Session entrypoint — what interactive `-c` filters on:**

`session_entrypoint(session_file: &Path) -> Option<String>` returns the entrypoint a session was started under: the first `entrypoint` field its transcript records — `"cli"` for an interactive start, `"sdk-cli"` for `claude -p`. Claude Code v2.1.283's interactive `-c` skips every session whose first recorded entrypoint is an SDK one (`sdk-cli`, `sdk-ts`, `sdk-py`) and continues an older session instead, or refuses with "No conversation found to continue" when none is left; print mode and `--resume <id>` apply no such filter. Because claude reads the *first* entrypoint, a session keeps the one it was born with however it is continued later.

`most_recent_session_in_dir()` stays mode-agnostic and still returns an SDK-born session when it is the most recent — the right answer for print mode. A caller about to continue interactively checks `session_entrypoint()` on that file and names the session directly when `-c` cannot reach it (`claude_runner`, BUG-675). Matching is on the raw line, as claude's own is, so text quoting the field inside a message (escaped in the raw line as `\"entrypoint\"`) never matches.

<!-- BUG-428 — identified the file-selection/resumability-acceptance gap this doc previously only documented as a caveat; BUG-632 closed it at the source (most_recent_session_in_dir() itself) — see bug file for the caller-side (`session_exists()`) consequence and which execution paths BUG-428's own reactive fix could not reach -->

**File inclusion/exclusion rules:**

A file counts as a resumable conversation session if it:
- Has a `.jsonl` extension (case-insensitive)
- Is NOT prefixed with `agent-` — these are agent/sub-conversation definitions, not user sessions
- Is NOT 0 bytes — Claude Code creates empty `.jsonl` files during initialization or after a crash; 0-byte files contain no conversation history and must be excluded to prevent false-positive detection
- Is a regular file, not a directory — BUG-632; a directory can satisfy every other structural check on common filesystems, and the content check below opens and line-reads the candidate, which would never terminate on a directory fd (see that check's own Pitfall)
- Contains at least one line recording a real user or assistant turn (`"type":"user"` or `"type":"assistant"`, compact or spaced) — BUG-632; a file with only system/init/summary lines recorded zero model turns and claude's own `--resume` logic refuses it

The first three are structural/metadata checks (extension, filename prefix, byte count); the fourth (regular-file) is a structural safety guard the content check below depends on; the fifth is the one content-level check this function performs, specifically targeting the one documented claude-side rejection reason (zero model turns) — it does not attempt to replicate every content-level criterion claude's own undocumented internal logic might apply.

Non-`.jsonl` formats (`conversation.json`, `.claude*` files) detected by `check_continuation()` for legacy compatibility do NOT yield UUIDs — `most_recent_session_in_dir()` only returns UUIDs from `.jsonl` stems. Callers that need the UUID must use the new API; callers that only need the boolean can continue using `check_continuation()`.

**`SessionId` type:**

The return type of `most_recent_session_id()` and `most_recent_session_in_dir()` is `Option<SessionId>`. `SessionId` is an opaque newtype wrapping the UUID string extracted from the `.jsonl` filename stem. It implements `Display`, `AsRef<str>`, `From<String>`, `From<&str>`, `Clone`, `Eq`, and `Hash`.

### Algorithm

```text
most_recent_session_id(cwd):
  1. storage_path = to_storage_path_for(cwd)?           # encode cwd → ~/.claude/projects/{enc}/
  2. most_recent_session_in_dir(storage_path)

most_recent_session_in_dir(storage_path):
  1. read_dir(storage_path) → entries
  2. for each entry:
     a. skip if filename starts with "agent-"           # agent definitions, not user sessions
     b. skip if file is 0 bytes                         # initialization artifacts / crash remnants
     c. skip if extension is not ".jsonl" (case-insensitive)
     d. skip if entry is not a regular file (e.g. a directory)  # BUG-632 — see has_model_turn()'s own Pitfall
     e. record (mtime, stem, path) for structurally-qualifying entries
  3. sort recorded entries by mtime, descending — a stable sort, so within an exact mtime
     tie the entry read_dir() listed first comes first  # BUG-640 — sort_by_key keeps this order
  4. return SessionId::new(stem) for the first entry whose file has_model_turn()  # BUG-632
     None if no entry passes both the structural checks and has_model_turn()

has_model_turn(path):                                    # BUG-632
  1. for each line in path, in order:
     a. return true if line contains `"type":"user"` or `"type":"assistant"`
        (compact or spaced — `"type": "user"` etc.)
  2. return false                                         # read failure, or no match found

session_entrypoint(path):
  1. open path; return None unless it is a regular file   # same open + recheck as has_model_turn()
  2. for each line in path, in order, until a read fails:
     a. find the earliest `"entrypoint":"` or `"entrypoint": "` in the line
     b. if found, return the text up to the next `"`      # e.g. "sdk-cli"
  3. return None                                          # no entrypoint recorded

check_continuation(cwd):
  1. storage_path = to_storage_path_for(cwd)?          # encode cwd → ~/.claude/projects/{enc}/
  2. read_dir(storage_path) → entries
  3. for each entry:
     a. skip if filename starts with "agent-"          # agent definitions, not user sessions
     b. skip if file is 0 bytes                        # initialization artifacts / crash remnants
     c. return true if extension is ".jsonl"           # v2+ session files (also yields UUIDs)
     d. return true if filename is "conversation.json" # legacy format (no UUID)
     e. return true if filename starts with ".claude"  # legacy format (no UUID)
  4. return false                                      # no qualifying file found
  # NOTE: check_continuation() is NOT most_recent_session_id().is_some() —
  #   the extra legacy format detection (d, e) makes it deliberately independent.
```

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| source | `../../src/continuation.rs` | Full implementation |
| source | `../../src/session_id.rs` | `SessionId` newtype definition |
| doc | `../algorithm/001_path_encoding.md` | CWD → storage directory path encoding |
| doc | `../api/001_public_api.md` | Public API surface including continuation functions |
| doc | `../data_structure/001_storage_hierarchy.md` | Session file structure and JSONL format |

### Sources

| File | Notes |
|------|-------|
| `../../src/continuation.rs` | `check_continuation`, `most_recent_session_id`, `most_recent_session_in_dir`, `to_storage_path_for`, `session_entrypoint` |
| `../../tests/continuation_tests.rs` | Integration tests using temp HOME override and real filesystem |

### Tests

| File | Notes |
|------|-------|
| `../../tests/continuation_tests.rs` | `check_continuation_*` cases + `most_recent_session_in_dir_*` cases (including the exact-mtime tie order) + `bug_reproducer_632_*` content-qualification cases + `bug_reproducer_640_*` source check for a single-key `sort_by` comparator + `session_entrypoint_*` cases (first entrypoint wins, spaced colon, quoted text ignored, none/missing/directory) |
| `../../tests/session_id_tests.rs` | `SessionId` newtype unit tests |
