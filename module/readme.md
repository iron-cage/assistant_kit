# module

| Crate | Responsibility |
|-------|---------------|
| claude_assets_core | Layer 1 domain logic: symlink-based Claude Code artifact installer |
| claude_assets | CLI for installing Claude Code artifacts via symlinks (cla binary) |
| claude_core | Layer 0 shared primitives: ClaudePaths and process utilities |
| claude_profile_core | Layer 1 domain logic: token status and account management |
| claude_runner | CLI binary for executing Claude Code |
| claude_runner_core | Core library for spawning Claude Code processes, one at a time or as a bounded fan-out |
| claude_profile | Account credential management, token status, path topology |
| claude_storage | CLI tool for Claude Code storage exploration |
| claude_storage_core | Zero-dep core library for Claude storage access |
| claude_version | Claude Code version manager CLI |
| claude_version_core | Layer 1 domain logic: version, session, settings, account |
| claude_patch_core | Docs-only (not a workspace member): planned patch component registry spec |
| claude_patch | Docs-only (not a workspace member): planned patch management CLI spec |
| claude_auth | Layer * standalone primitive: Anthropic OAuth token refresh transport |
| claude_quota | Layer * standalone primitive: Anthropic API rate-limit HTTP transport |
| claude_journal | Layer * standalone primitive: append-only event journal library |
| json_redact | Layer * standalone primitive: sensitive-value redaction for strings and JSON |
| svg_chart | Layer * standalone primitive: minimal SVG line/bar chart rendering |
| claude_pty_core | Layer * standalone primitive: pseudo-terminal session mechanics via hand-rolled POSIX FFI (zero deps) |
| claude_terminal_core | Layer * standalone primitive: interprets a terminal output stream as readable plain text (zero deps) |
| claude_session_core | Layer 0 primitive: observes live Claude Code sessions via registry scan and turn detection |
| claude_context_report_core | Layer 0 primitive: folds a session transcript into an ordered, weighted, redacted context report |
| daemon_kit | Layer * standalone primitive: generic single-instance Unix-socket daemon skeleton (lock, listener, IPC framing, client, dispatch loop) |
| child_supervisor | Layer * standalone primitive: generic PTY-child bookkeeping (output draining, session table) |
| claude_daemon_core | Layer 1 domain logic: single-instance session daemon, wire protocol, and IPC framing |
| claude_topic_core | Layer 1 domain logic: topic identity, enumeration, selection, pool naming, and locking |
| claude_journal_charts | Layer 1 domain logic: journal Command events aggregated into daily-usage SVG chart |
| claude_journal_viewer | CLI and web viewer for CLR journal events (clj binary) |
| claude_memory | Skeleton placeholder (not a workspace member): no crate manifest yet |
| dream | Layer 2 library facade re-exporting all core crates (Layer 0, *, 1) |
| assistant_kit | Layer 3 library facade re-exporting all Layer 2 full-featured crates |
| assistant | Layer 3 super-app aggregating all Layer 2 CLI tools into ast |
