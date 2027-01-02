# Feature: Real Terminal

### Scope

- **Purpose**: Give a caller control of its *own* terminal — the one the operator is typing into — so it can stand between that terminal and a child's pty as a full, byte-for-byte relay.
- **In Scope**: `real_terminal_size`, `RawModeGuard` (enter raw mode, restore on drop).
- **Out of Scope**: The child's end of the relay (→ [002_session_spawn.md](002_session_spawn.md)), relaying bytes and deciding what to scan them for (→ the consuming crate), forwarding `SIGWINCH` (→ the consuming crate; this crate only answers "what size is it now").

### Behavior

A relay has two terminals. The child's pty is the one [001_pty_allocation.md](001_pty_allocation.md) allocates and [002_session_spawn.md](002_session_spawn.md) attaches; this feature covers the other one, which the caller already has.

**Size query.** `real_terminal_size( fd )` issues `TIOCGWINSZ` against `fd` and returns the result as a `WinSize` — the read-side counterpart of `Pty::resize`. A relay calls it once before spawning, so the child never renders at 24×80 first, and again whenever the operator resizes, forwarding the answer to `PtySession::resize`. On something that is not a terminal it fails with `Error::Os { op : "ioctl(TIOCGWINSZ)", .. }` rather than reporting a zero-cell window.

**Raw mode.** `RawModeGuard::enter( fd )` saves `fd`'s terminal attributes with `tcgetattr`, applies `cfmakeraw` to a copy, and installs the copy with `tcsetattr( TCSANOW )`. Canonical line editing, local echo, signal-generating keys, and output post-processing all go off. Each matters for a relay:

- with line editing on, nothing reaches the child until Enter, and editing keys are consumed by the caller's terminal driver instead of the child;
- with echo on, every keystroke is printed twice — once by the caller's driver, once by the child's pty;
- with signal keys on, Ctrl-C interrupts the relay instead of reaching the child as the byte it expects;
- with output post-processing on, the newline translation the child's pty already performed would be applied a second time.

**Restore on drop.** Dropping the guard reinstalls the saved attributes with `tcsetattr`, so the operator's shell gets back exactly the terminal it handed over — also when the relay unwinds from a panic. The restore is best-effort: a failing `tcsetattr` in `Drop` has no caller to report to, and panicking there would abort the process at exactly the moment restoring the shell matters most. A guard is only ever constructed from a successful `tcgetattr`, so there is never an unsaved state to "restore".

A caller printing its own diagnostics while the guard is alive must end lines with `\r\n`: raw mode turned off the translation that would otherwise add the `\r`. Dropping the guard first is simpler.

### Cross-References

| Type | File | Responsibility |
|------|------|----------------|
| source | `src/real_terminal.rs` | `real_terminal_size` and `RawModeGuard` |
| source | `src/ffi.rs` | `get_win_size`, `enter_raw_mode`, `restore_termios` |
| doc | [002_session_spawn.md](002_session_spawn.md) | The child's end of the relay |
| doc | [api/001_pty_surface.md](../api/001_pty_surface.md) | Full signature contract |
| test | `tests/real_terminal_test.rs` | Size read-back, raw-mode flags, exact restore, non-terminal errors |
