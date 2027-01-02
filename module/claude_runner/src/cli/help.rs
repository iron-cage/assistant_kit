use claude_runner_core::DEFAULT_MODEL;

/// Print help for the main `clr` command to stdout.
pub( crate ) fn print_help()
{
  use cli_fmt::help::*;

  let mut data         = CliHelpData::default();
  data.binary          = "clr".to_string();
  data.tagline         = "Execute Claude Code with configurable parameters".to_string();
  data.usage_lines     = vec!
  [
    "clr <command>".to_string(),
    "clr run [OPTIONS] [<MSG>]".to_string(),
    "clr ask [OPTIONS] [<MSG>]".to_string(),
    "clr topic [OPTIONS] [<MSG>]".to_string(),
    "clr ps [OPTIONS]".to_string(),
    "clr kill <PID>".to_string(),
    "clr tools".to_string(),
    "clr scope [--dir <PATH>]".to_string(),
    "clr topics [--path <NAME> | --file <NAME>] [--global]".to_string(),
    "clr pool [OPTIONS] <N>".to_string(),
    "clr delegate [OPTIONS] <MSG>".to_string(),
    "clr broadcast [OPTIONS] <MSG>".to_string(),
    "clr isolated [OPTIONS]".to_string(),
    "clr refresh [OPTIONS]".to_string(),
    "clr query \"<MSG>\" [--dir <PATH>]".to_string(),
    "clr query <PID> <METHOD> [ARGS...]".to_string(),
    "clr daemon [start | status | stop | log]".to_string(),
    "clr chat \"<MSG>\" [--dir <PATH>] [--session <ID>]".to_string(),
    "clr sessions [--json]".to_string(),
    "clr context [--session <ID>] [--dir <PATH>] [--table NAME] [--format md|text|json] [--redact LEVEL] [--bands <SPEC>]".to_string(),
  ];
  data.groups          = vec!
  [
    CommandGroup
    {
      name    : String::new(),
      entries : vec!
      [
        CommandEntry { name : "run".to_string(),      desc : "Execute Claude Code (default mode)".to_string() },
        CommandEntry { name : "ask".to_string(),      desc : "Semantic alias for run (identical behavior)".to_string() },
        CommandEntry { name : "topic".to_string(),    desc : "Auto-named topic session (run/ask + generated --topic)".to_string() },
        CommandEntry { name : "topics".to_string(),   desc : "List topic sessions, or resolve one topic name to its path".to_string() },
        CommandEntry { name : "pool".to_string(),     desc : "Make sure N anonymous topics (t1, t2, …) exist under a base".to_string() },
        CommandEntry { name : "delegate".to_string(), desc : "Send one prompt to one topic, chosen by policy instead of by name".to_string() },
        CommandEntry { name : "broadcast".to_string(), desc : "Send one prompt to every live topic, bounded by --concurrency".to_string() },
        CommandEntry { name : "isolated".to_string(), desc : "Run with credential-isolated temp HOME".to_string() },
        CommandEntry { name : "refresh".to_string(),  desc : "Refresh OAuth credentials without a task".to_string() },
        CommandEntry { name : "ps".to_string(),       desc : "List running Claude Code sessions".to_string() },
        CommandEntry { name : "kill".to_string(),     desc : "Terminate a Claude Code session by PID".to_string() },
        CommandEntry { name : "scope".to_string(),    desc : "Print all 6 CLAUDE_* path variables for a directory".to_string() },
        CommandEntry { name : "query".to_string(),    desc : "Start or control a PID-addressed control session".to_string() },
        CommandEntry { name : "daemon".to_string(),   desc : "Manage the session daemon that hosts interactive sessions".to_string() },
        CommandEntry { name : "chat".to_string(),     desc : "Send a prompt to a hosted session and print the answer".to_string() },
        CommandEntry { name : "sessions".to_string(), desc : "List the sessions the daemon is hosting".to_string() },
        CommandEntry { name : "context".to_string(),  desc : "Ordered, weighted, redacted inventory of a session's context".to_string() },
        CommandEntry { name : "tools".to_string(),    desc : "List all Claude Code built-in tools".to_string() },
        CommandEntry { name : "help".to_string(),     desc : "Print this help and exit".to_string() },
      ],
    },
  ];
  data.option_groups   = vec![ runner_option_group(), claude_code_option_group() ];
  print!( "{}", CliHelpTemplate::new( CliHelpStyle::default(), data ).render() );
}

fn runner_option_group() -> cli_fmt::help::OptionGroup
{
  use cli_fmt::help::{ OptionEntry, OptionGroup };
  OptionGroup
  {
    name    : "RUNNER OPTIONS".to_string(),
    entries : vec!
    [
      OptionEntry { name : "-p, --print".into(),                    desc : "Non-interactive mode (capture and print output)".into() },
      OptionEntry { name : "--interactive".into(),                   desc : "Force interactive mode even when a message is given".into() },
      OptionEntry { name : "--new-session".into(),                   desc : "Start a new session (default: continues previous)".into() },
      OptionEntry { name : "--no-skip-permissions".into(),           desc : "Disable automatic permission bypass (on by default)".into() },
      OptionEntry { name : "--no-ultrathink".into(),                 desc : "Disable automatic \"\\n\\nultrathink\" message suffix".into() },
      OptionEntry { name : "--no-effort-max".into(),                 desc : "Suppress default --effort max injection".into() },
      OptionEntry { name : "--no-chrome".into(),                     desc : "Suppress default --chrome injection".into() },
      OptionEntry { name : "--no-persist".into(),                    desc : "Disable session persistence (--no-session-persistence)".into() },
      OptionEntry { name : "--no-stdin".into(),                      desc : "Never read piped stdin (stdin JSON config and stdin forwarding disabled) [env: CLR_NO_STDIN]".into() },
      OptionEntry { name : "--no-project-config".into(),             desc : "Ignore the cwd's .clr.toml project config (user config still applies) [env: CLR_NO_PROJECT_CONFIG]".into() },
      OptionEntry { name : "--profile <NAME>".into(),                desc : "Select a named profile (model/effort) from .clr.yaml/config.yaml; default: print/interactive pointer [env: CLR_PROFILE]".into() },
      OptionEntry { name : "--keep-claudecode".into(),               desc : "Preserve CLAUDECODE env var in subprocess (default: removed)".into() },
      OptionEntry { name : "--verbose".into(),                       desc : "Enable verbose output".into() },
      OptionEntry { name : "--quiet".into(),                         desc : "Suppress non-fatal CLR diagnostics (gate-wait, retry progress, keep-claudecode warning) [env: CLR_QUIET]".into() },
      OptionEntry { name : "--dir <PATH>, --to <PATH>".into(),       desc : "Working directory (alias: --to)".into() },
      OptionEntry { name : "--topic <NAME>".into(),                 desc : "Named topic session under the base dir (new topics: same-dir session fork; legacy -NAME dirs keep dir mode); . = identity".into() },
      OptionEntry { name : "--topic-mode <MODE>".into(),            desc : "Force topic mechanism: fork (same-dir session fork) or dir (legacy -NAME directory) [env: CLR_TOPIC_MODE]".into() },
      OptionEntry { name : "-g, --global".into(),                    desc : "Resolve --topic under $CLR_TOPIC_HOME instead of cwd (implies dir mode) [env: CLR_GLOBAL]".into() },
      OptionEntry { name : "--message <MSG>".into(),                  desc : "Message to send (alternative to positional argument)".into() },
      OptionEntry { name : "--session-dir <PATH>".into(),            desc : "Session storage directory — DEPRECATED, inert (BUG-493); use --from".into() },
      OptionEntry { name : "--from <DIR>".into(),                     desc : "Cross-load most-recent session from source directory (default: current directory) [env: CLR_FROM]".into() },
      OptionEntry { name : "--keep-clone".into(),                    desc : "Keep the target's existing (possibly diverged) session copy on a --from re-clone (default: overwrite with a fresh copy) [env: CLR_KEEP_CLONE]".into() },
      OptionEntry { name : "--allow-workspace-mismatch".into(),      desc : "Override the pre-resume workspace-membership guard (BUG-320 follow-up): proceed with -c even when the matched session's own recorded directory diverges from the target".into() },
      OptionEntry { name : "--dry-run".into(),                       desc : "Print command without executing".into() },
      OptionEntry { name : "--trace".into(),                         desc : "Print command to stderr then execute (like set -x)".into() },
      OptionEntry { name : "--file <PATH>".into(),                   desc : "Pipe file content to subprocess stdin".into() },
      OptionEntry { name : "--strip-fences".into(),                  desc : "Strip outermost markdown code fences from stdout".into() },
      OptionEntry { name : "--output-file <PATH>".into(),            desc : "Write captured output to file (tee: stdout + file)".into() },
      OptionEntry { name : "--output-style <MODE>".into(),           desc : "Rendering mode: summary (default) or raw [env: CLR_OUTPUT_STYLE]".into() },
      OptionEntry { name : "--summary-fields <FIELDS>".into(),       desc : "Summary field selection: minimal, standard, full (default), or comma-separated [env: CLR_SUMMARY_FIELDS]".into() },
      OptionEntry { name : "--journal <LEVEL>".into(),               desc : "Journal level: full (default), meta (no output), or off [env: CLR_JOURNAL]".into() },
      OptionEntry { name : "--journal-dir <PATH>".into(),            desc : "Journal directory (default: ~/.clr/journal/) [env: CLR_JOURNAL_DIR]".into() },
      OptionEntry { name : "--args-file <PATH>".into(),             desc : "Load clr params from JSON file (or stdin JSON); env: CLR_ARGS_FILE".into() },
      OptionEntry { name : "--expect <VALS>".into(),                 desc : "Pipe-separated expected values; mismatch → exit 3".into() },
      OptionEntry { name : "--expect-strategy <STRAT>".into(),       desc : "Mismatch handling: fail (default), retry, default:<VAL>".into() },
      OptionEntry { name : "--max-sessions <N>".into(),              desc : "Max concurrent sessions before blocking (0=unlimited, default: 8)".into() },
      OptionEntry { name : "--gate-poll-secs <SECS>".into(),         desc : "Session gate poll interval (default: 30) [env: CLR_GATE_POLL_SECS]".into() },
      OptionEntry { name : "--gate-max-attempts <N>".into(),         desc : "Session gate max poll attempts (default: 1000) [env: CLR_GATE_MAX_ATTEMPTS]".into() },
      OptionEntry { name : "--gate-stale-secs <SECS>".into(),        desc : "Reclaim gate slots held by dead/stale PIDs after N seconds (unset = disabled) [env: CLR_GATE_STALE_SECS]".into() },
      OptionEntry { name : "--timeout <SECS>".into(),                desc : "Kill subprocess after N seconds (default: 0 = unlimited)".into() },
      // Retry tier 1: override
      OptionEntry { name : "--retry-override <N>".into(),            desc : "Force retry count for all error classes (unset = per-class)".into() },
      OptionEntry { name : "--retry-override-delay <SECS>".into(),   desc : "Force delay for all error classes (unset = per-class)".into() },
      // Retry tier 2: class-specific
      OptionEntry { name : "--retry-on-transient <N>".into(),        desc : "Transient (rate limit) retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--transient-delay <SECS>".into(),        desc : "Transient class delay (default: auto → fallback)".into() },
      OptionEntry { name : "--retry-on-account <N>".into(),          desc : "Account (quota exhausted) retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--account-delay <SECS>".into(),          desc : "Account class delay (default: auto → fallback)".into() },
      OptionEntry { name : "--retry-on-auth <N>".into(),             desc : "Auth (credential) retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--auth-delay <SECS>".into(),             desc : "Auth class delay (default: auto → fallback)".into() },
      OptionEntry { name : "--retry-on-service <N>".into(),          desc : "Service (API error) retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--service-delay <SECS>".into(),          desc : "Service class delay (default: auto → fallback)".into() },
      OptionEntry { name : "--retry-on-process <N>".into(),          desc : "Process (signal/timeout) retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--process-delay <SECS>".into(),          desc : "Process class delay (default: auto → fallback)".into() },
      OptionEntry { name : "--retry-on-validation <N>".into(),       desc : "Validation (--expect mismatch) retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--validation-delay <SECS>".into(),       desc : "Validation class delay (default: auto → fallback)".into() },
      OptionEntry { name : "--retry-on-runner <N>".into(),           desc : "Runner (infrastructure) retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--runner-delay <SECS>".into(),           desc : "Runner class delay (default: auto → fallback)".into() },
      OptionEntry { name : "--retry-on-unknown <N>".into(),          desc : "Unknown error retry count (default: auto → fallback)".into() },
      OptionEntry { name : "--unknown-delay <SECS>".into(),          desc : "Unknown class delay (default: auto → fallback)".into() },
      // Retry tier 3: fallback
      OptionEntry { name : "--retry-default <N>".into(),             desc : "Fallback retry count for unset classes (default: 2)".into() },
      OptionEntry { name : "--retry-default-delay <SECS>".into(),    desc : "Fallback delay for unset classes (default: 30; 0 = immediate)".into() },
      OptionEntry { name : "-h, --help".into(),                      desc : "Show this help".into() },
    ],
  }
}

fn claude_code_option_group() -> cli_fmt::help::OptionGroup
{
  use cli_fmt::help::{ OptionEntry, OptionGroup };
  OptionGroup
  {
    name    : "CLAUDE CODE OPTIONS (forwarded)".to_string(),
    entries : vec!
    [
      OptionEntry { name : "--model <MODEL>".into(),                 desc : format!( "Model to use (default: {DEFAULT_MODEL})" ) },
      OptionEntry { name : "--max-tokens <N>".into(),                desc : "Max output tokens (default: 128000)".into() },
      OptionEntry { name : "--effort <LEVEL>".into(),                desc : "Reasoning effort: low, medium, high, max (default: max)".into() },
      OptionEntry { name : "--output-format <FMT>".into(),           desc : "Output format: text, json, stream-json".into() },
      OptionEntry { name : "--input-format <FMT>".into(),            desc : "Input format: text, stream-json".into() },
      OptionEntry { name : "--max-turns <N>".into(),                 desc : "Max agentic turns (0 = unlimited)".into() },
      OptionEntry { name : "--allowed-tools <TOOLS>".into(),         desc : "Comma-separated tool whitelist (e.g. \"Read,Edit\")".into() },
      OptionEntry { name : "--disallowed-tools <TOOLS>".into(),      desc : "Comma-separated tool blacklist".into() },
      OptionEntry { name : "--max-budget-usd <AMOUNT>".into(),       desc : "Max API spend in USD for this session".into() },
      OptionEntry { name : "--add-dir <PATH>".into(),                desc : "Additional directory Claude may access".into() },
      OptionEntry { name : "--setting-sources <SRC>".into(),         desc : "Restrict which settings sources claude loads (e.g. \"user\" to skip cwd .claude/ hooks/skills/.mcp.json) [env: CLR_SETTING_SOURCES]".into() },
      OptionEntry { name : "--fallback-model <MODEL>".into(),        desc : "Fallback model when primary is unavailable".into() },
      OptionEntry { name : "--json-schema <SCHEMA>".into(),          desc : "JSON schema for structured output".into() },
      OptionEntry { name : "--mcp-config <PATH>".into(),             desc : "MCP server config file (repeatable)".into() },
      OptionEntry { name : "--system-prompt <TEXT>".into(),          desc : "Set system prompt (replaces the default)".into() },
      OptionEntry { name : "--append-system-prompt <TEXT>".into(),   desc : "Append text to the default system prompt".into() },
    ],
  }
}

/// Print help for the `isolated` subcommand and exit 0.
///
/// Called when `parse_isolated_args` encounters `-h` or `--help`.
/// Terminates the process via `std::process::exit(0)` so the caller
/// never needs to handle a return value.
pub( crate ) fn print_isolated_help() -> !
{
  println!( "clr isolated — Run Claude Code with credential-isolated temp HOME" );
  println!();
  println!( "USAGE:" );
  println!( "  clr isolated --creds <FILE> [OPTIONS] [MESSAGE] [-- PASSTHROUGH...]" );
  println!();
  println!( "ARGUMENTS:" );
  println!( "  [MESSAGE]                          Prompt message for Claude" );
  println!();
  println!( "CREDENTIAL OPTIONS:" );
  println!( "  --creds <FILE>                     Credentials JSON file (required) [env: CLR_CREDS]" );
  println!( "  --model <MODEL>                    Model to use (default: {DEFAULT_MODEL}) [env: CLR_MODEL]" );
  println!( "  --timeout <SECS>                   Max seconds to wait for subprocess (default: 30) [env: CLR_TIMEOUT]" );
  println!( "  --trace                            Print underlying call details to stderr [env: CLR_TRACE]" );
  println!( "  --journal <LEVEL>                  Journal level: full (default), meta, or off [env: CLR_JOURNAL]" );
  println!( "  --journal-dir <PATH>               Journal directory (default: ~/.clr/journal/) [env: CLR_JOURNAL_DIR]" );
  println!( "  --args-file <PATH>                 Load isolated params from JSON file; env: CLR_ARGS_FILE" );
  println!( "  -h, --help                         Show this help" );
  println!();
  println!( "ISOLATION OPTIONS:" );
  println!( "  --dry-run                          Print subprocess command without executing; exit 0" );
  println!( "  --effort <LEVEL>                   Reasoning effort: low, medium, high, max (default: max) [env: CLR_EFFORT]" );
  println!( "  --no-effort-max                    Suppress automatic --effort injection entirely [env: CLR_NO_EFFORT_MAX]" );
  println!( "  --no-chrome                        Suppress --chrome injection (no browser context) [env: CLR_NO_CHROME]" );
  println!( "  --dir <PATH>                       Working directory for the subprocess [env: CLR_DIR]" );
  println!( "  --add-dir <PATH>                   Additional directory Claude may access (repeatable) [env: CLR_ADD_DIR]" );
  println!( "  --file <PATH>                      Pipe file content to subprocess stdin" );
  println!( "  --expect <VALS>                    Pipe-separated expected values; mismatch triggers strategy (case-insensitive, trimmed)" );
  println!( "  --expect-strategy <STRAT>          Mismatch handling: fail (default) → exit 3; default:<VAL> → print VAL, exit 0" );
  println!( "                                     Note: retry is NOT supported for isolated (one-shot semantics)" );
  println!( "  --output-file <PATH>               Write output to file (also prints to stdout) [env: CLR_OUTPUT_FILE]" );
  println!( "  --strip-fences                     Strip outermost markdown code fences from output [env: CLR_STRIP_FENCES]" );
  println!( "  --output-style <MODE>              Output rendering: raw (default), summary [env: CLR_OUTPUT_STYLE]" );
  println!( "  --summary-fields <PROFILE>         Summary field selection: full, standard, minimal, or comma-separated [env: CLR_SUMMARY_FIELDS]" );
  println!( "  --max-sessions <N>                 Max concurrent sessions before blocking (0=unlimited, default: 8) [env: CLR_MAX_SESSIONS]" );
  println!();
  println!( "CLAUDE CODE OPTIONS (forwarded):" );
  println!( "  --system-prompt <TEXT>             Set system prompt (replaces the default) [env: CLR_SYSTEM_PROMPT]" );
  println!( "  --append-system-prompt <TEXT>      Append text to the default system prompt [env: CLR_APPEND_SYSTEM_PROMPT]" );
  println!( "  --json-schema <SCHEMA>             JSON schema for structured output [env: CLR_JSON_SCHEMA]" );
  println!( "  --mcp-config <PATH>                MCP server config file (repeatable) [env: CLR_MCP_CONFIG]" );
  println!( "  --allowed-tools <TOOLS>            Comma-separated tool whitelist (e.g. \"Read,Edit\") [env: CLR_ALLOWED_TOOLS]" );
  println!( "  --disallowed-tools <TOOLS>         Comma-separated tool blacklist [env: CLR_DISALLOWED_TOOLS]" );
  println!( "  --max-budget-usd <AMOUNT>          Max API spend in USD for this session [env: CLR_MAX_BUDGET_USD]" );
  println!( "  --max-turns <N>                    Max agentic turns (0 = unlimited) [env: CLR_MAX_TURNS]" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  0    Success" );
  println!( "  1    Error (bad arguments, unsupported --expect-strategy retry, subprocess failure)" );
  println!( "  2    Timeout — subprocess did not finish within --timeout seconds" );
  println!( "  3    Expect mismatch with fail strategy" );
  std::process::exit( 0 );
}

/// Print help for the `refresh` subcommand and exit 0.
pub( crate ) fn print_refresh_help() -> !
{
  println!( "clr refresh — Refresh OAuth credentials without running a task" );
  println!();
  println!( "USAGE:" );
  println!( "  clr refresh --creds <FILE> [--timeout <SECS>] [--trace]" );
  println!();
  println!( "CREDENTIAL OPTIONS:" );
  println!( "  --creds <FILE>                     Credentials JSON file (required)" );
  println!( "  --timeout <SECS>                   Max seconds to wait for refresh (default: 45)" );
  println!( "  --trace                            Print underlying call details to stderr" );
  println!( "  --journal <LEVEL>                  Journal level: full (default), meta, or off [env: CLR_JOURNAL]" );
  println!( "  --journal-dir <PATH>               Journal directory (default: ~/.clr/journal/) [env: CLR_JOURNAL_DIR]" );
  println!( "  --args-file <PATH>                 Load refresh params from JSON file; env: CLR_ARGS_FILE" );
  println!( "  -h, --help                         Show this help" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  0    Credentials were refreshed and written back" );
  println!( "  1    Error (bad arguments, no refresh occurred, subprocess failure)" );
  println!( "  2    Timeout — subprocess did not finish within --timeout seconds" );
  std::process::exit( 0 );
}

/// Print help for the `ps` subcommand and exit 0.
pub( crate ) fn print_ps_help() -> !
{
  println!( "clr ps — List running Claude Code sessions" );
  println!();
  println!( "USAGE:" );
  println!( "  clr ps [OPTIONS]" );
  println!();
  println!( "OPTIONS:" );
  println!( "  -m, --mode <MODE>                   Filter rows: all (default), print, interactive" );
  println!( "      --columns <COLS>                Comma-separated column keys (overrides --wide)" );
  println!( "  -w, --wide                          Show all 11 columns" );
  println!( "      --pid <PIDs>                    Comma-separated PIDs; restrict active table to matching sessions" );
  println!( "  -i, --inspect                       Show all 12 attributes per session in key:value format" );
  println!( "  -h, --help                          Show this help and exit" );
  println!();
  // Fix(BUG-303): key names must match COLUMN_KEYS constant (idx, cmd — not num, command).
  // Root cause: print_ps_help() was authored with num/command names diverging from
  //   COLUMN_KEYS (idx/cmd); user-visible --help showed invalid --columns keys.
  // Pitfall: COLUMN_KEYS and print_ps_help() are separate sources with no compile-time link —
  //   renaming a column key must update both; EC-10 regression test guards this.
  println!( "COLUMN KEYS (for --columns):" );
  println!( "  idx        #              Row index" );
  println!( "  pid        PID            Process ID" );
  println!( "  elapsed    Elapsed        Time since session started" );
  println!( "  cpu        CPU%           CPU usage percentage" );
  println!( "  ram        RAM            Resident memory (K or M suffix)" );
  println!( "  state      State          Kernel process state letter (R/S/D/Z/T…); abnormal values also raise 🧟" );
  println!( "  path       Absolute Path  Working directory (\\$PRO prefix shortened when PRO is set)" );
  println!( "  task       Task           Last human message extracted from session JSONL (≤35 chars)" );
  println!( "  mode       Mode           Execution mode: query, print, or interactive; the first two also raise 🔌/🖨" );
  println!( "  cmd        Command        Arguments passed after the binary (flags and values)" );
  println!( "  binary     Binary         Full executable path of the claude binary" );
  println!();
  println!( "DEFAULT COLUMNS: idx, pid, elapsed, cpu, ram, path, task" );
  println!( "  (state and mode are carried by the Flags column below — add them back with --columns or --wide)" );
  println!();
  println!( "QUEUED CLR PROCESSES TABLE (shown when gate files exist in CLR_GATE_DIR):" );
  println!( "  #                                  Row index" );
  println!( "  PID                                Process ID of the waiting clr process" );
  println!( "  CWD                                Working directory of the waiting process" );
  println!( "  Waiting                            Time spent waiting for a session slot" );
  println!( "  Attempt                            Number of polling attempts so far" );
  println!();
  println!( "SESSION FLAGS (auto-inserted Flags column when ≥1 flag fires):" );
  println!( "  👈  This session    Parent of clr ps is a claude process" );
  println!( "  🏠  Daemon-hosted    pid is present in the session daemon's list_sessions response" );
  println!( "  🆕  New since last check  PID absent from the previous clr ps snapshot" );
  println!( "  🖨   Print mode      Session cmdline contains --print or -p" );
  println!( "  🔌  Query mode      Control-session signature: --input-format/--output-format stream-json + --verbose" );
  println!( "  ⚡  Active          CPU delta >= 3 ticks in 1-second sample window" );
  println!( "  🕰   Ancient         elapsed_secs > CLR_PS_ANCIENT_SECS (default: 28800 = 8 h)" );
  println!( "  🐘  High RAM        RAM > CLR_PS_HIGH_RAM_MB (default: 400 MB)" );
  println!( "  🧟  Odd state       Kernel state is neither R nor S (D uninterruptible, T/t stopped or traced)" );
  println!( "  ⚠   Dead metrics    /proc stat unreadable (all metric fields show -)" );
  println!( "  🐳  Container       Session cwd does not start with \\$HOME" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  0    Success (table printed, inspect blocks printed, or empty-state message shown)" );
  println!( "  1    Error (unexpected argument, invalid --mode value, unknown column key, or non-numeric --pid value)" );
  println!();
  println!( "ENVIRONMENT:" );
  println!( "  CLR_PS_MODE                        Default value for --mode" );
  println!( "  CLR_PS_COLUMNS                     Default value for --columns" );
  println!( "  CLR_PS_PID                         Default value for --pid (comma-separated PIDs)" );
  println!( "  CLR_PS_ANCIENT_SECS                Seconds threshold for 🕰 Ancient flag (default: 28800)" );
  println!( "  CLR_PS_HIGH_RAM_MB                 RAM-MB threshold for 🐘 High RAM flag (default: 400)" );
  println!( "  CLR_PS_STATE_DIR                   Snapshot state dir for 🆕/Ended tracking (default: ~/.clr/ps)" );
  println!( "  CLR_GATE_DIR                       Directory for CLR gate state files (default: /tmp/clr-gate)" );
  std::process::exit( 0 );
}

/// Print help for the `tools` subcommand and exit 0.
pub( crate ) fn print_tools_help() -> !
{
  println!( "clr tools — List all Claude Code built-in tools" );
  println!();
  println!( "USAGE:" );
  println!( "  clr tools [OPTIONS]" );
  println!();
  println!( "Prints a table of all Claude Code built-in tools with name, category," );
  println!( "and description.  Supports filtering, column projection, single-value" );
  println!( "extraction, and a key:value inspect format." );
  println!();
  println!( "OPTIONS:" );
  println!( "      --name <SUBSTRING>              Filter by tool name (case-insensitive substring)" );
  println!( "      --category <SUBSTRING>          Filter by category (case-insensitive substring)" );
  println!( "      --columns <KEYS>                Comma-separated column keys to display" );
  println!( "      --value <KEY>                   Print only the named column's bare value, one per line" );
  println!( "      --inspect                       Show all 4 attributes per tool in key:value format" );
  println!( "  -h, --help                          Show this help and exit" );
  println!();
  println!( "COLUMN KEYS (for --columns/--value):" );
  println!( "  idx        #              Visible row number after filtering (1-based)" );
  println!( "  name       Tool           Tool name" );
  println!( "  category   Category       Tool category" );
  println!( "  desc       Description    Tool description" );
  println!();
  println!( "DEFAULT COLUMNS: idx, name, category, desc" );
  println!();
  println!( "COMBINING RULES:" );
  println!( "  --name and --category combine with AND logic (both must match)" );
  println!( "  --value and --inspect are mutually exclusive (specifying both is an error)" );
  println!( "  --columns is ignored when --value or --inspect is active" );
  println!( "  Zero matching tools after filtering is not an error (exit 0)" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  0    Success (table, bare values, or inspect blocks printed — including zero matches)" );
  println!( "  1    Error (unexpected argument, unknown --columns/--value key, or --value + --inspect combined)" );
  std::process::exit( 0 );
}

/// Print help for the `ask` subcommand and exit 0.
///
/// Called when `--help` or `-h` is detected in `dispatch_ask` before delegating to `dispatch_run`.
pub( crate ) fn print_ask_help() -> !
{
  println!( "clr ask — Semantic alias for `clr run`" );
  println!();
  println!( "USAGE:" );
  println!( "  clr ask [OPTIONS] [QUESTION]" );
  println!();
  println!( "ARGUMENTS:" );
  println!( "  [QUESTION]                         Question to ask Claude" );
  println!();
  println!( "`clr ask` is a pure semantic alias for `clr run` — all options are identical." );
  println!( "See `clr --help` or `clr run --help` for the full option list." );
  println!();
  println!( "OPTIONS:" );
  println!( "  -p, --print                        Non-interactive mode (capture and print output)" );
  println!( "  --effort <LEVEL>                   Reasoning effort: low, medium, high, max (default: max)" );
  println!( "  --max-tokens <N>                   Max output tokens (default: 128000)" );
  println!( "  --model <MODEL>                    Model to use (default: {DEFAULT_MODEL})" );
  println!( "  --dry-run                          Print command without executing" );
  println!( "  --trace                            Print command to stderr then execute" );
  println!( "  --system-prompt <TEXT>             Set system prompt" );
  println!( "  --append-system-prompt <TEXT>      Append to default system prompt" );
  println!( "  --dir <PATH>, --to <PATH>          Working directory (alias: --to)" );
  println!( "  --topic <NAME>                    Named topic session under the base dir (new: same-dir fork; legacy -NAME dirs: dir mode); . = identity" );
  println!( "  --topic-mode <MODE>                Force topic mechanism: fork or dir [env: CLR_TOPIC_MODE]" );
  println!( "  -g, --global                       Resolve --topic under $CLR_TOPIC_HOME instead of cwd (implies dir mode) [env: CLR_GLOBAL]" );
  println!( "  --message <MSG>                    Message to send (alternative to positional argument)" );
  println!( "  --session-dir <PATH>               Session storage directory — DEPRECATED, inert (BUG-493); use --from" );
  println!( "  --from <DIR>                       Cross-load most-recent session from source directory (default: current directory) [env: CLR_FROM]" );
  println!( "  --keep-clone                       Keep the target's existing session copy on a --from re-clone (default: overwrite with a fresh copy) [env: CLR_KEEP_CLONE]" );
  println!( "  --allow-workspace-mismatch         Override the pre-resume workspace-membership guard (BUG-320 follow-up)" );
  println!( "  --quiet                            Suppress non-fatal diagnostics (gate-wait, retry, keep-claudecode) [env: CLR_QUIET]" );
  println!( "  --args-file <PATH>                 Load clr params from JSON file (or stdin JSON); env: CLR_ARGS_FILE" );
  println!( "  --profile <NAME>                   Select a named profile (model/effort) from .clr.yaml/config.yaml; default: print/interactive pointer [env: CLR_PROFILE]" );
  println!( "  --json-schema <SCHEMA>             JSON schema for structured output" );
  println!( "  --mcp-config <PATH>                MCP server config file (repeatable)" );
  println!( "  --file <PATH>                      Pipe file content to subprocess stdin" );
  println!( "  --no-stdin                         Never read piped stdin (JSON config and forwarding disabled) [env: CLR_NO_STDIN]" );
  println!( "  --strip-fences                     Strip outermost markdown code fences" );
  println!( "  --output-file <PATH>               Write captured output to file (tee: stdout + file)" );
  println!( "  --expect <VALS>                    Pipe-separated expected values; mismatch → exit 3 (case-insensitive, trimmed)" );
  println!( "  --expect-strategy <STRAT>          Mismatch handling: fail (default), retry, default:<VAL>" );
  println!( "  --timeout <SECS>                   Kill subprocess after N seconds (default: 0 = unlimited)" );
  println!( "  --retry-override <N>               Force retry count for all error classes" );
  println!( "  --retry-default <N>                Fallback retry count (default: 2)" );
  println!( "  --retry-on-transient <N>           Transient class retry count (default: auto → fallback)" );
  println!( "  --retry-on-service <N>             Service class retry count (default: auto → fallback)" );
  println!( "  --retry-on-unknown <N>             Unknown class retry count (default: auto → fallback)" );
  println!( "  -h, --help                         Show this help" );
  println!();
  println!( "See `clr --help` for the full retry option list (20 params, 3-tier hierarchy)." );
  std::process::exit( 0 );
}

/// Print help for the `topic` subcommand and exit 0.
///
/// Called when `--help`/`-h` or positional `help` is detected in `dispatch_topic`
/// before delegating to `dispatch_run`.
pub( crate ) fn print_topic_help() -> !
{
  println!( "clr topic — Auto-named topic session: `run`/`ask` with a generated --topic" );
  println!();
  println!( "USAGE:" );
  println!( "  clr topic [OPTIONS] [MESSAGE]" );
  println!();
  println!( "ARGUMENTS:" );
  println!( "  [MESSAGE]                          Message to send to Claude" );
  println!();
  println!( "`clr topic` behaves exactly like `clr ask`, with one addition: when --topic" );
  println!( "is not given, an auto-generated directory-name slug is derived from MESSAGE" );
  println!( "(lowercase, hyphenated, disambiguated with a -2, -3, ... counter suffix" );
  println!( "against what already exists on disk) and applied as if --topic <slug> had" );
  println!( "been passed. An explicit --topic always wins — `clr topic --topic NAME" );
  println!( "\"msg\"` is then byte-identical to `clr ask --topic NAME \"msg\"`." );
  println!( "See `clr --help` or `clr run --help` for the full option list." );
  println!();
  println!( "OPTIONS:" );
  println!( "  -p, --print                        Non-interactive mode (capture and print output)" );
  println!( "  --effort <LEVEL>                   Reasoning effort: low, medium, high, max (default: max)" );
  println!( "  --max-tokens <N>                   Max output tokens (default: 128000)" );
  println!( "  --model <MODEL>                    Model to use (default: {DEFAULT_MODEL})" );
  println!( "  --dry-run                          Print command without executing" );
  println!( "  --trace                            Print command to stderr then execute" );
  println!( "  --system-prompt <TEXT>             Set system prompt" );
  println!( "  --append-system-prompt <TEXT>      Append to default system prompt" );
  println!( "  --dir <PATH>, --to <PATH>          Working directory (alias: --to)" );
  println!( "  --topic <NAME>                    Named topic session (default: auto-generated slug)" );
  println!( "  --topic-mode <MODE>                Force topic mechanism: fork or dir [env: CLR_TOPIC_MODE]" );
  println!( "  -g, --global                       Place the topic under $CLR_TOPIC_HOME instead of cwd (implies dir mode) [env: CLR_GLOBAL]" );
  println!( "  --message <MSG>                    Message to send (alternative to positional argument)" );
  println!( "  --session-dir <PATH>               Session storage directory — DEPRECATED, inert (BUG-493); use --from" );
  println!( "  --from <DIR>                       Cross-load most-recent session from source directory (default: current directory) [env: CLR_FROM]" );
  println!( "  --keep-clone                       Keep the target's existing session copy on a --from re-clone (default: overwrite with a fresh copy) [env: CLR_KEEP_CLONE]" );
  println!( "  --allow-workspace-mismatch         Override the pre-resume workspace-membership guard (BUG-320 follow-up)" );
  println!( "  --quiet                            Suppress non-fatal diagnostics (gate-wait, retry, keep-claudecode) [env: CLR_QUIET]" );
  println!( "  --args-file <PATH>                 Load clr params from JSON file (or stdin JSON); env: CLR_ARGS_FILE" );
  println!( "  --json-schema <SCHEMA>             JSON schema for structured output" );
  println!( "  --mcp-config <PATH>                MCP server config file (repeatable)" );
  println!( "  --file <PATH>                      Pipe file content to subprocess stdin" );
  println!( "  --no-stdin                         Never read piped stdin (JSON config and forwarding disabled) [env: CLR_NO_STDIN]" );
  println!( "  --strip-fences                     Strip outermost markdown code fences" );
  println!( "  --output-file <PATH>               Write captured output to file (tee: stdout + file)" );
  println!( "  --expect <VALS>                    Pipe-separated expected values; mismatch → exit 3 (case-insensitive, trimmed)" );
  println!( "  --expect-strategy <STRAT>          Mismatch handling: fail (default), retry, default:<VAL>" );
  println!( "  --timeout <SECS>                   Kill subprocess after N seconds (default: 0 = unlimited)" );
  println!( "  --retry-override <N>               Force retry count for all error classes" );
  println!( "  --retry-default <N>                Fallback retry count (default: 2)" );
  println!( "  --retry-on-transient <N>           Transient class retry count (default: auto → fallback)" );
  println!( "  --retry-on-service <N>             Service class retry count (default: auto → fallback)" );
  println!( "  --retry-on-unknown <N>             Unknown class retry count (default: auto → fallback)" );
  println!( "  -h, --help                         Show this help" );
  println!();
  println!( "See `clr --help` for the full retry option list (20 params, 3-tier hierarchy)." );
  std::process::exit( 0 );
}

/// Print help for the `scope` subcommand and exit 0.
///
/// Called when `--help` or `-h` is detected in `dispatch_scope`.
/// Terminates the process via `std::process::exit(0)`.
/// Print help for the `topics` subcommand and exit 0.
///
/// Called when `--help`/`-h` or positional `help` is detected in `dispatch_topics`.
pub( crate ) fn print_topics_help() -> !
{
  println!( "clr topics — List topic sessions, or resolve one topic name to its path" );
  println!();
  println!( "USAGE:" );
  println!( "  clr topics [--dir <PATH>] [--global]" );
  println!( "  clr topics --path <NAME> [--dir <PATH>] [--global]" );
  println!( "  clr topics --file <NAME> [--dir <PATH>] [--global]" );
  println!();
  println!( "Read-only counterpart to `clr topic`. Without --path/--file, lists every" );
  println!( "topic under the base as NAME / MODE / SESSIONS / PATH columns. MODE is" );
  println!( "`dir` for a legacy -NAME topic directory (PATH = the directory, SESSIONS =" );
  println!( "its storage's session count) or `fork` for a same-directory session-fork" );
  println!( "topic (PATH = its session file, SESSIONS = 1 when that file exists). The" );
  println!( "same name can appear once per mode." );
  println!();
  println!( "With --path, prints the dir-mode topic DIRECTORY and exits: a pure" );
  println!( "computation of <base>/-<NAME> that never reads the disk, so the same name" );
  println!( "always yields the same path whether or not the topic exists yet:" );
  println!();
  println!( "  cd \"$(clr topics --path my-topic --global)\"" );
  println!();
  println!( "With --file, prints the fork-mode topic SESSION FILE and exits — equally" );
  println!( "pure: <storage of base>/<UUIDv5(canonical base, NAME)>.jsonl, byte-identical" );
  println!( "to `claude_storage .session.locate path::<base> topic::NAME`:" );
  println!();
  println!( "  jq '.message.usage' \"$(clr topics --file my-topic)\"" );
  println!();
  println!( "BASE DIRECTORY (highest precedence first):" );
  println!( "  --dir <PATH>         Explicit base — outranks --global" );
  println!( "  --global             $CLR_TOPIC_HOME, else <system temp dir>/clr-topic" );
  println!( "  (neither)            Current working directory" );
  println!();
  println!( "OPTIONS:" );
  println!( "  --dir <PATH>, --to <PATH>  Base directory to list/resolve under" );
  println!( "  -g, --global               Use the global topic home as the base [env: CLR_GLOBAL]" );
  println!( "  --path <NAME>              Print the dir-mode topic directory for NAME and exit" );
  println!( "  --file <NAME>              Print the fork-mode topic session file for NAME and exit" );
  println!( "  -h, --help                 Show this help" );
  println!();
  println!( "ENVIRONMENT:" );
  println!( "  CLR_TOPIC_HOME             Global topic home (default: <system temp dir>/clr-topic)" );
  println!( "  CLR_TOPIC_REGISTRY_DIR     Fork-topic name registry root (default: ~/.clr/topics)" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  0  Success — including an empty base (note printed to stderr)" );
  println!( "  1  Error — unknown option, a flag without its value, --path with --file," );
  println!( "     or unresolvable session storage for --file" );
  std::process::exit( 0 );
}

pub( crate ) fn print_delegate_help() -> !
{
  println!( "clr delegate — Send one prompt to one topic, chosen for you" );
  println!();
  println!( "USAGE:" );
  println!( "  clr delegate [OPTIONS] <MESSAGE>" );
  println!();
  println!( "Picks one live topic under the base and runs the prompt there instead of" );
  println!( "here, then prints that run's output and exits with its exit code — so a" );
  println!( "delegated failure looks exactly like a local one." );
  println!();
  println!( "Only topics that already hold a session are candidates. A topic with no" );
  println!( "session has no conversation to continue; sending to it would start one," );
  println!( "which is not what \"delegate this\" asks for. Run `clr topics` to see the" );
  println!( "full list including the ones skipped here." );
  println!();
  println!( "SELECTION:" );
  println!( "  --pick idle          Draw from topics with no turn in flight (default)." );
  println!( "                       When every topic is busy, falls back to the full set" );
  println!( "                       and says so on stderr — never refuses to pick." );
  println!( "  --pick random        Draw from every topic, busy or not." );
  println!( "  --seed <N>           Fix the draw. The same seed over the same topic list" );
  println!( "                       always picks the same topic — use it to reproduce a run." );
  println!();
  println!( "BASE DIRECTORY (highest precedence first):" );
  println!( "  --dir <PATH>         Explicit base — outranks --global" );
  println!( "  --global             $CLR_TOPIC_HOME, else <system temp dir>/clr-topic" );
  println!( "  (neither)            Current working directory" );
  println!();
  println!( "OPTIONS:" );
  println!( "  --dir <PATH>, --to <PATH>  Base directory to enumerate topics under" );
  println!( "  -g, --global               Use the global topic home as the base [env: CLR_GLOBAL]" );
  println!( "  --pick <idle|random>       Selection policy (default: idle)" );
  println!( "  --seed <N>                 Fix the draw for reproducibility" );
  println!( "  --message <TEXT>           The prompt (also accepted as positional text)" );
  println!( "  -n, --dry-run              Print the chosen topic and the command, run nothing" );
  println!( "  -h, --help                 Show this help" );
  println!();
  println!( "ENVIRONMENT:" );
  println!( "  CLR_TOPIC_HOME             Global topic home (default: <system temp dir>/clr-topic)" );
  println!( "  CLR_TOPIC_REGISTRY_DIR     Fork-topic name registry root (default: ~/.clr/topics)" );
  println!( "  CLR_TOPIC_LOCK             Set to 1 to hold an advisory per-topic lock for the run" );
  println!();
  println!( "EXAMPLES:" );
  println!( "  clr delegate \"summarize what changed today\"" );
  println!( "  clr delegate --pick random --seed 42 \"run the test suite\"" );
  println!( "  clr delegate --dry-run -- --this-is-message-text-not-a-flag" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  *  The delegated run's own exit code" );
  println!( "  1  Error — no live topics, bad option, missing message, or topic held elsewhere" );
  std::process::exit( 0 );
}

pub( crate ) fn print_broadcast_help() -> !
{
  println!( "clr broadcast — Send one prompt to every live topic" );
  println!();
  println!( "USAGE:" );
  println!( "  clr broadcast [OPTIONS] <MESSAGE>" );
  println!();
  println!( "Runs the same prompt in every live topic under the base, at most" );
  println!( "--concurrency at a time, and prints one block per topic. Blocks come back" );
  println!( "in listing order, never completion order, so two runs of the same" );
  println!( "broadcast are directly comparable." );
  println!();
  println!( "The concurrency bound is a token-spend rate, not a scheduling detail:" );
  println!( "every child is a full Claude Code session, so twenty topics started at" );
  println!( "once is twenty times the spend in the same instant and a rate-limit wall" );
  println!( "that fails all twenty. The default of 4 is deliberate." );
  println!();
  println!( "Only topics that already hold a session are targets — see `clr topics`" );
  println!( "for the full list, and `clr delegate --help` for why." );
  println!();
  println!( "BASE DIRECTORY (highest precedence first):" );
  println!( "  --dir <PATH>         Explicit base — outranks --global" );
  println!( "  --global             $CLR_TOPIC_HOME, else <system temp dir>/clr-topic" );
  println!( "  (neither)            Current working directory" );
  println!();
  println!( "OPTIONS:" );
  println!( "  --dir <PATH>, --to <PATH>  Base directory to enumerate topics under" );
  println!( "  -g, --global               Use the global topic home as the base [env: CLR_GLOBAL]" );
  println!( "  -j, --concurrency <N>      Children in flight at once (default: 4)" );
  println!( "  --message <TEXT>           The prompt (also accepted as positional text)" );
  println!( "  -n, --dry-run              Print every command that would run, run nothing" );
  println!( "  -h, --help                 Show this help" );
  println!();
  println!( "ENVIRONMENT:" );
  println!( "  CLR_TOPIC_HOME             Global topic home (default: <system temp dir>/clr-topic)" );
  println!( "  CLR_TOPIC_REGISTRY_DIR     Fork-topic name registry root (default: ~/.clr/topics)" );
  println!( "  CLR_TOPIC_LOCK             Set to 1 to hold an advisory per-topic lock for the run" );
  println!();
  println!( "EXAMPLES:" );
  println!( "  clr broadcast \"what are you working on?\"" );
  println!( "  clr broadcast -j 2 --global \"stop and summarize\"" );
  println!( "  clr broadcast --dry-run \"check the plan first\"" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  0  Every topic's run exited 0" );
  println!( "  1  At least one run failed, or no live topics, or a bad option" );
  std::process::exit( 0 );
}

pub( crate ) fn print_pool_help() -> !
{
  println!( "clr pool — Make sure N anonymous topics exist" );
  println!();
  println!( "USAGE:" );
  println!( "  clr pool [OPTIONS] <N>" );
  println!( "  clr pool [OPTIONS] --count <N>" );
  println!();
  println!( "Creates topics named t1, t2, t3 … — names that carry no meaning, for when" );
  println!( "you need somewhere to put work and do not yet know what the work will be." );
  println!( "Use `clr topic <message>` instead when the topic is about something: that" );
  println!( "one names itself after the message that opened it." );
  println!();
  println!( "--count is a target, not an increment: \"make sure four exist\", never \"add" );
  println!( "four more\". Running it twice creates nothing the second time, so it is safe" );
  println!( "in a script that may run twice. Gaps are filled before the range is" );
  println!( "extended — with t1 and t3 present, a target of 4 creates t2 and t4." );
  println!();
  println!( "Only topics that already hold a session count toward the target, so a pool" );
  println!( "name whose session was deleted is refilled rather than counted. That keeps" );
  println!( "`clr pool --count 4 && clr broadcast ...` reaching exactly four." );
  println!();
  println!( "Creating a topic means running one: each missing name costs one real Claude" );
  println!( "Code turn. Use --dry-run first — it prints the whole plan for free." );
  println!();
  println!( "BASE DIRECTORY (highest precedence first):" );
  println!( "  --dir <PATH>         Explicit base — outranks --global" );
  println!( "  --global             $CLR_TOPIC_HOME, else <system temp dir>/clr-topic" );
  println!( "  (neither)            Current working directory" );
  println!();
  println!( "OPTIONS:" );
  println!( "  --count <N>                How many pool topics must exist (also positional)" );
  println!( "  --prefix <P>               Pool name prefix (default: t; may not end in a digit)" );
  println!( "  --topic-mode <fork|dir>    Mechanism for the topics created (default: fork)" );
  println!( "  --dir <PATH>, --to <PATH>  Base directory to create the topics under" );
  println!( "  -g, --global               Use the global topic home as the base [env: CLR_GLOBAL]" );
  println!( "  -j, --concurrency <N>      Children in flight at once (default: 4)" );
  println!( "  --message <TEXT>           Seed prompt for each new topic (default: ready)" );
  println!( "  -n, --dry-run              Print what would be created, create nothing" );
  println!( "  -h, --help                 Show this help" );
  println!();
  println!( "ENVIRONMENT:" );
  println!( "  CLR_TOPIC_HOME             Global topic home (default: <system temp dir>/clr-topic)" );
  println!( "  CLR_TOPIC_REGISTRY_DIR     Fork-topic name registry root (default: ~/.clr/topics)" );
  println!( "  CLR_TOPIC_LOCK             Set to 1 to hold an advisory per-topic lock for the run" );
  println!();
  println!( "EXAMPLES:" );
  println!( "  clr pool --dry-run 4          See what four topics would cost" );
  println!( "  clr pool 4                    Create them" );
  println!( "  clr pool 4                    Again — creates nothing" );
  println!( "  clr pool --prefix worker 8    worker1 … worker8" );
  println!( "  clr pool --global --count 3   Three topics in the global topic home" );
  println!();
  println!( "EXIT CODES:" );
  println!( "  0  Every missing topic was created, or none were missing" );
  println!( "  1  A topic could not be created, or a bad option, prefix, or count" );
  std::process::exit( 0 );
}

pub( crate ) fn print_scope_help() -> !
{
  println!( "clr scope — Print all 6 CLAUDE_* path variables for a directory" );
  println!();
  println!( "USAGE:" );
  println!( "  clr scope [--dir <PATH>]" );
  println!();
  println!( "Print all 6 CLAUDE_* environment variables for the target directory" );
  println!( "in key=value format, one per line, suitable for eval:" );
  println!();
  println!( "  eval \"$(clr scope)\"" );
  println!();
  println!( "OUTPUT VARIABLES (in order):" );
  println!( "  CLAUDE_HOME          Claude Code home directory" );
  println!( "  CLAUDE_PROJECTS_DIR  Root of all project-scoped storage" );
  println!( "  CLAUDE_SESSION_DIR   Session storage for the target directory" );
  println!( "  CLAUDE_MEMORY_DIR    Memory directory (anchored to git root)" );
  println!( "  CLAUDE_MEMORY_FILE   Path to MEMORY.md" );
  println!( "  CLAUDE_SESSION_FILE  Most recent session file; empty when absent" );
  println!();
  println!( "OPTIONS:" );
  println!( "  --dir <PATH>         Target directory (default: current working directory)" );
  println!( "  -h, --help           Show this help" );
  println!();
  println!( "ENVIRONMENT OVERRIDES:" );
  println!( "  CLAUDE_HOME                     Override Claude Code home (no .claude appended)" );
  println!( "  CLAUDE_COWORK_MEMORY_PATH_OVERRIDE  Override CLAUDE_MEMORY_DIR" );
  std::process::exit( 0 );
}
