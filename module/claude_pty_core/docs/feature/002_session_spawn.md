# Feature: Session Spawn

### Scope

- **Purpose**: Start a child process on the slave side of a PTY, as the leader of its own session, with the terminal as its controlling terminal — the state an interactive program checks for before it will run.
- **In Scope**: `SessionConfig` (program, args, env, cwd, window size, queue capacity), `PtySession::spawn`, `PtySession::spawn_command`, `PtySession::pid`, `PtySession::take_reader`, `PtySession::try_wait`, `PtySession::child_is_canonical`, `PtySession::stop_child`, `PtySession::continue_child_group`, `PtySession::shutdown`, environment scrubbing.
- **Out of Scope**: Allocating the PTY itself (→ [001_pty_allocation.md](001_pty_allocation.md)), write queueing (→ [003_writer_thread.md](003_writer_thread.md)), deciding when the child has finished a turn (→ `claude_session_core`).

### Behavior

`PtySession::spawn` allocates a PTY, sizes it, opens three slave descriptors, scrubs the environment, and starts the child with the terminal already attached.

**Three slave descriptors, not one.** `stdin`, `stdout`, and `stderr` each receive their own `open_slave()` result. A single descriptor shared across all three would mean closing any one closes all three, since they would be the same open file description.

**The parent keeps none of them.** Each slave descriptor is moved into a `Stdio` and closed in the parent by `spawn`. This is load-bearing rather than tidy: while the parent still holds any slave open, the terminal has a writer, so reads from the master never reach EOF. An exited child would then be indistinguishable from a live one that simply has nothing to say — the reader would block forever waiting for output that can never come.

**Controlling terminal.** `attach_controlling_terminal` registers a `pre_exec` closure that calls `setsid()` and then `ioctl( 0, TIOCSCTTY, 0 )`. It targets file descriptor 0 rather than a captured slave descriptor because `std` performs the stdio `dup2` calls *before* running any `pre_exec` closure — by the time the closure runs, fd 0 already is the slave. Capturing the original descriptor would additionally have meant keeping it alive past the point where `Stdio::from` consumed it.

`setsid()` must come first: a process that is already a session leader cannot acquire a new controlling terminal, and a process still in the parent's session cannot either.

### Environment Scrubbing

The child inherits the parent's environment minus:

- every variable whose name begins with `CLAUDE_` — markers the parent set for itself must not be read by the child as its own
- terminal identity variables that describe the *parent's* terminal emulator, not the PTY: `COLORTERM`, `ITERM_SESSION_ID`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `TMUX`, `TMUX_PANE`, `WEZTERM_PANE`, `WEZTERM_UNIX_SOCKET`

`TERM` is then set to `xterm-256color` — a description of the PTY the child actually has. Scrubbing must be broader than the `CLAUDE_` prefix alone: a program that finds `TMUX` set will address escape sequences to a multiplexer that is not there.

Caller-supplied `SessionConfig::env` entries are applied *after* scrubbing, so a caller can deliberately reinstate a scrubbed variable.

### Caller-Built Command

`PtySession::spawn_command( cmd, win_size )` attaches an already-built `std::process::Command` instead of assembling one from a `SessionConfig`. Allocation, the three slave descriptors, the controlling terminal, and the writer are identical — both entry points share one attach path — but the command's environment is used **verbatim**: no scrub, no `TERM` replacement.

That is deliberate, not an omission. The scrub exists to contain a child that must not act on the operator's own terminal. A relay fronting the operator's terminal (→ [004_real_terminal.md](004_real_terminal.md)) inverts the situation: the child *is* the operator's foreground program, every byte it prints is forwarded to the operator's real terminal, and the `TERM`/`COLORTERM`/`TERM_PROGRAM` the scrub would remove describe exactly that terminal. A caller that already owns a complete environment policy — what to inherit, what to strip, what to set — passes its command through untouched, and this crate does not second-guess it.

Stdio is the exception: whatever `cmd` had for stdin, stdout, and stderr is replaced by the slave, because a child not on the slave is not on the pty at all. The writer queue gets `DEFAULT_QUEUE_CAPACITY`.

### Lifecycle

- `pid()` — the child's process id, for correlating against an external registry
- `take_reader()` — hands the master read half to the caller exactly once; a second call returns `None`
- `try_wait()` — non-blocking exit check
- `child_is_canonical()` — whether the child's side of the pty is line-buffered, read through the master
- `stop_child()` / `continue_child_group()` — stop the child, and resume it with the rest of its process group
- `shutdown()` — closes every master descriptor the session owns, then blocks for the child's exit status

Shutdown is a descriptor problem, not a signal problem. The session hands out three clones of the master — one to the writer thread, one to its own reader slot, one held by the `Pty` itself — and the child's stdin reads only reach `EOF` once the *last* of them closes. Stopping the writer thread alone leaves two open, so a child blocked reading stdin never returns and the wait never completes. `shutdown` therefore drops all three in order, and a reader the caller took with `take_reader` is theirs to drop: while it lives, so does the session.

`resize` after shutdown returns `Error::SessionClosed` rather than a stale success — there is no master left to issue `TIOCSWINSZ` against. `slave_path()` keeps working, because a shutdown is precisely the event a log line needs to name.

### Suspend on the Child's Behalf

A session leader's process group is orphaned, so the kernel discards the `SIGTSTP` an interactive program sends itself on `Ctrl-Z`: the program hands its terminal back and waits for a `SIGCONT` that never comes. A relay spots the suspend and acts for it (→ [004_real_terminal.md](004_real_terminal.md)); these three calls are the child's end of that.

- **`child_is_canonical()`** asks through the master: on Linux, `TCGETS` on a master is answered for its slave. An interactive program leaves its terminal canonical whenever it is not driving it itself — before it starts, after it exits, and while it waits to be resumed — so a suspend notice followed by a canonical pty is a suspend, while the same words printed by a program still in raw mode are just text. Fails `SessionClosed` after `shutdown`.
- **`stop_child()`** sends `SIGSTOP` — the one stop the kernel never discards — to the child alone, not its group. If the caller dies while the child is stopped, the hangup on the pty continues the child, as its session's leader; nothing would continue the rest of a stopped group, which would stay stopped for good.
- **`continue_child_group()`** sends `SIGCONT` to the whole group, because the program waiting to be resumed need not be the child itself — behind a wrapper script it is the child's own child. Members that are not stopped carry on as before, unless they handle the signal, as the waiting program does.

Both signalling calls are no-ops once `try_wait` has reaped the child: its pid may name an unrelated process by then.

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| source | `src/session.rs` | `SessionConfig` and `PtySession` |
| source | `src/env_scrub.rs` | The scrub list and `TERM` replacement |
| source | `src/ffi.rs` | `attach_controlling_terminal`, `is_canonical`, `stop_process`, `continue_group` |
| doc | [001_pty_allocation.md](001_pty_allocation.md) | The pair this spawns onto |
| doc | [api/001_pty_surface.md](../api/001_pty_surface.md) | Full signature contract |
| doc | [004_real_terminal.md](004_real_terminal.md) | The caller's end of a relay built on `spawn_command` |
| test | `tests/session_test.rs` | Spawns a real child and reads its output back; child mode, stop and continue |
| test | `tests/env_scrub_test.rs` | Scrub-list membership and `TERM` replacement |
