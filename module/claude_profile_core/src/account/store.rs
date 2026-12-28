//! Credential-store CRUD — listing, the store-wide mutation lock, `save()`, and `delete()`.

use std::path::{ Path, PathBuf };
use claude_core::ClaudePaths;
use claude_core::file_io::{ atomic_write, atomic_write_secret };
use super::types::{ Account, AccountBackend };
use super::validate::{ credential_stem, validate_name, validate_name_for_save };
use super::ownership::{ active_marker_filename, all_marker_files, current_identity, read_active_marker };
use super::json_field::{ parse_bool_field, parse_string_array_field, parse_string_field, parse_u64_field };

/// Credential store location under a storage root: `{root}/.persistent/claude/credential/`.
///
/// Single owner of the store-suffix convention — `claude_profile`'s
/// `PersistPaths::credential_store()` and external consumers (e.g. `clr`'s
/// journal attribution) all derive the path here.
#[ inline ]
#[ must_use ]
pub fn credential_store_for_root( root : &Path ) -> PathBuf
{
  root.join( ".persistent" ).join( "claude" ).join( "credential" )
}

/// Default credential store for this machine: `$PRO` (when set and an existing
/// directory) else `$HOME`/`$USERPROFILE`, suffixed per [`credential_store_for_root`].
///
/// Mirrors `claude_profile`'s `PersistPaths` root resolution. Returns `None`
/// when no root environment variable resolves. Pure env + path computation —
/// no I/O beyond the `$PRO` directory check, no network.
#[ inline ]
#[ must_use ]
pub fn default_credential_store() -> Option< PathBuf >
{
  let root = std::env::var_os( "PRO" )
    .map( PathBuf::from )
    .filter( | p | p.is_dir() )
    .or_else( || std::env::var_os( "HOME" ).or_else( || std::env::var_os( "USERPROFILE" ) ).map( PathBuf::from ) )?;
  Some( credential_store_for_root( &root ) )
}

/// List all accounts in `credential_store`.
///
/// Returns an empty `Vec` if the credential store does not exist yet — not an error.
///
/// An individual account whose credential or metadata file cannot be read is still
/// listed, with the affected fields defaulted (empty strings / zero expiry) — a
/// single corrupt file must not hide the rest of the store from rendering.
///
/// # Errors
///
/// Returns an error only if the credential store directory itself cannot be
/// enumerated (`read_dir` failure); per-file read errors never propagate.
#[ inline ]
#[ must_use = "check the returned accounts list" ]
pub fn list( credential_store : &Path ) -> Result< Vec< Account >, std::io::Error >
{
  if !credential_store.exists() { return Ok( Vec::new() ); }

  // Fix(BUG-608): take the same exclusive lock every writer takes, for the duration of the
  //   read loop below, so a concurrent save()/switch_account()/delete() can never be observed
  //   mid-sequence (active marker read before a switch, per-account files read after it).
  // Root cause: list() was the only consumer of this store with zero synchronization — every
  //   mutator already serialized against every other mutator via lock_store(), but no one had
  //   given the reader an equivalent wait-your-turn guarantee.
  // Pitfall: a dedicated shared/read-lock variant would avoid blocking behind an in-progress
  //   writer, but this store has no such variant today and nothing here needs one yet — the
  //   existing exclusive lock already gives list() the one guarantee it actually needs (never
  //   see a torn write), at the cost of brief contention on a path that is not hot enough to
  //   justify building new locking primitives speculatively.
  let _lock = lock_store( credential_store )?;

  let active   = read_active_marker( credential_store );
  // Pre-compute once — current_identity() reads env vars + resolves hostname.
  let identity = current_identity();
  let mut accounts = Vec::new();

  for entry in std::fs::read_dir( credential_store )?.flatten()
  {
    let path = entry.path();
    let Some( name ) = credential_stem( &path ) else { continue };
    let content = std::fs::read_to_string( &path ).unwrap_or_default();
    let subscription_type = parse_string_field( &content, "subscriptionType" )
      .unwrap_or_default();
    let rate_limit_tier = parse_string_field( &content, "rateLimitTier" )
      .unwrap_or_default();
    let expires_at_ms = parse_u64_field( &content, "expiresAt" )
      .unwrap_or( 0 );
    let is_active = active.as_deref() == Some( name.as_str() );

    // Read unified per-account metadata from {name}.json — best-effort, empty when absent.
    let meta_json = std::fs::read_to_string(
      credential_store.join( format!( "{name}.json" ) )
    ).unwrap_or_default();
    let email        = parse_string_field( &meta_json, "emailAddress"      ).unwrap_or_default();
    let display_name = parse_string_field( &meta_json, "displayName"      ).unwrap_or_default();
    let billing      = parse_string_field( &meta_json, "billingType"      ).unwrap_or_default();
    let model        = parse_string_field( &meta_json, "model"            ).unwrap_or_default();
    let tagged_id    = parse_string_field( &meta_json, "taggedId"         ).unwrap_or_default();
    let uuid         = parse_string_field( &meta_json, "uuid"             ).unwrap_or_default();
    let capabilities = parse_string_array_field( &meta_json, "capabilities" );
    let organization_uuid = parse_string_field( &meta_json, "organization_uuid" ).unwrap_or_default();
    let organization_name = parse_string_field( &meta_json, "organization_name" ).unwrap_or_default();
    let org_role          = parse_string_field( &meta_json, "organization_role" ).unwrap_or_default();
    let workspace_uuid    = parse_string_field( &meta_json, "workspace_uuid"    ).unwrap_or_default();
    let workspace_name    = parse_string_field( &meta_json, "workspace_name"    ).unwrap_or_default();
    let host         = parse_string_field( &meta_json, "host"       ).unwrap_or_default();
    let role         = parse_string_field( &meta_json, "role"       ).unwrap_or_default();
    let owner        = parse_string_field( &meta_json, "owner"      ).unwrap_or_default();
    let is_owned     = owner.is_empty() || owner == identity;
    let claim_lock   = parse_bool_field( &meta_json, "claim_lock" ).unwrap_or( false );
    let reserve      = parse_bool_field( &meta_json, "reserve" ).unwrap_or( false );
    let renewal_at   = parse_string_field( &meta_json, "_renewal_at" );
    let backend        = AccountBackend::parse( &parse_string_field( &meta_json, "backend" ).unwrap_or_default() );
    let base_url       = parse_string_field( &meta_json, "base_url" );
    let redirect_model = parse_string_field( &meta_json, "redirect_model" );
    let inference_provider = parse_string_field( &meta_json, "inference_provider" ).unwrap_or_default();

    accounts.push( Account
    {
      name,
      subscription_type,
      rate_limit_tier,
      expires_at_ms,
      is_active,
      email,
      display_name,
      billing,
      model,
      tagged_id,
      uuid,
      capabilities,
      organization_uuid,
      organization_name,
      org_role,
      workspace_uuid,
      workspace_name,
      host,
      role,
      owner,
      is_owned,
      claim_lock,
      reserve,
      renewal_at,
      backend,
      base_url,
      redirect_model,
      inference_provider,
    } );
  }

  accounts.sort_by( | a, b | a.name.cmp( &b.name ) );
  Ok( accounts )
}

/// Guard for the exclusive store-wide mutation lock; the lock releases on drop.
///
/// Returned by [`lock_store()`]. Holds the open lock-file descriptor — the kernel
/// releases the `flock` automatically when the descriptor closes (drop, panic
/// unwind, or process death), so a crashed holder can never wedge the store.
#[ derive( Debug ) ]
pub struct StoreLock
{
  _file : std::fs::File,
}

/// Take the exclusive cross-process mutation lock for `credential_store`.
///
/// Serializes the multi-file store mutations — `save()`, `switch_account()`,
/// `delete()` — via a blocking exclusive `flock(2)` on `{store}/-store.lock`
/// (hyphen prefix keeps the lock file out of the store's tracked git tree).
/// Two concurrent switches, or a switch racing a save/delete, could otherwise
/// interleave their credentials/marker/metadata writes and leave the `_active`
/// marker naming one account while another account's credentials are live (each
/// individual write is atomic, but the SEQUENCE was not); under the lock each
/// mutation's whole file sequence lands before the next begins.
///
/// Blocks until the current holder (if any) releases. Advisory only: nothing
/// stops a writer that bypasses this function, and `flock` semantics over NFS
/// mounts are historically unreliable — the store is expected on local disk.
/// The token refresh path deliberately does NOT hold this lock across its
/// multi-second OAuth subprocess window; only its final store writes serialize,
/// via the `save()` call inside — so its marker re-read guard (Fix(BUG-485))
/// stays load-bearing rather than being subsumed by this lock.
///
/// On non-unix targets the lock file is created but no lock is taken.
///
/// # Errors
///
/// Returns an error if the store directory or lock file cannot be created, or
/// the `flock` call itself fails.
// `extern "C"` decl + unsafe call are scoped to this one fn — same idiom as the
// signal-FFI in clp's usage/live.rs execute_live_mode() (workspace denies unsafe
// globally; std's own File::lock would need MSRV 1.89 vs the declared 1.74).
#[ inline ]
#[ allow( unsafe_code ) ]
pub fn lock_store( credential_store : &Path ) -> Result< StoreLock, std::io::Error >
{
  std::fs::create_dir_all( credential_store )?;
  let file = std::fs::OpenOptions::new()
    .create( true )
    .write( true )
    .truncate( false ) // a lock file's content is irrelevant — never disturb a held lock's file
    .open( credential_store.join( "-store.lock" ) )?;
  #[ cfg( unix ) ]
  {
    use std::os::raw::c_int;
    use std::os::unix::io::AsRawFd as _;
    extern "C"
    {
      fn flock( fd : c_int, operation : c_int ) -> c_int;
    }
    const LOCK_EX : c_int = 2;
    // SAFETY: flock takes only an owned open fd and an integer op flag; no pointers cross.
    let rc = unsafe { flock( file.as_raw_fd(), LOCK_EX ) };
    if rc != 0
    {
      return Err( std::io::Error::last_os_error() );
    }
  }
  Ok( StoreLock { _file : file } )
}

/// Saved accounts whose stored credential carries the token identifying `live`, in name order.
///
/// `live` is a credentials file's text, read by [`session_token`]. An OAuth session is identified by its
/// `refreshToken`: refresh tokens are single-use, so every login and every refresh issues a
/// new one. A redirect key carries none, so it's identified by its `accessToken`. A match
/// means the slot holds that very credential. Once the live session is refreshed outside clp,
/// no slot matches until it's saved again. Empty when `live` has neither token or the store
/// can't be read. More than one name means two slots hold one credential, which `save()`
/// refuses to create when it copies the live session.
#[ inline ]
#[ must_use ]
pub fn slots_holding_session( credential_store : &Path, live : &str ) -> Vec< String >
{
  let has_refresh = session_token( live, "refreshToken" ).is_some();
  let field       = if has_refresh { "refreshToken" } else { "accessToken" };
  let Some( live_token ) = session_token( live, field ) else
  {
    return Vec::new();
  };
  let Ok( entries ) = std::fs::read_dir( credential_store ) else { return Vec::new() };
  let mut holders : Vec< String > = entries
    .flatten()
    .filter_map( | entry |
    {
      let path  = entry.path();
      let name  = credential_stem( &path )?;
      let text  = std::fs::read_to_string( &path ).ok()?;
      let token = session_token( &text, field )?;
      ( token == live_token ).then_some( name )
    } )
    .collect();
  holders.sort_unstable();
  holders
}

/// Refuse to file the session in `live` under `name` when another slot already holds it.
///
/// This is the check [`save`] runs before copying the live session. A caller that changes
/// the store before calling [`save`] runs it first, so a refused save leaves every account
/// file as it was. When it doesn't refuse, it returns whether `name` itself already holds
/// the session.
///
/// # Errors
///
/// Returns an error naming the holder when [`slots_holding_session`] lists a slot other
/// than `name`.
#[ inline ]
pub fn refuse_session_held_elsewhere(
  credential_store : &Path,
  live             : &str,
  name             : &str,
) -> Result< bool, std::io::Error >
{
  let holders = slots_holding_session( credential_store, live );
  match holders.iter().find( | s | *s != name )
  {
    Some( holder ) => Err( std::io::Error::other( format!(
      "live session is already saved as '{holder}' — refusing to also save it as '{name}'"
    ) ) ),
    None => Ok( !holders.is_empty() ),
  }
}

/// Save credentials as a named account in `credential_store`.
///
/// Writes two files per account:
/// - `{name}.credentials.json` — OAuth tokens and expiry
/// - `{name}.json` — unified metadata (identity, model, roles, profile)
///
/// When `creds` is `Some(bytes)`, writes `bytes` directly to the credential file.
/// When `creds` is `None`, copies from `paths.credentials_file()` (the live session file),
/// unless another slot already holds that session (see [`slots_holding_session`]); then
/// it refuses before writing any account file, so copying the live session never files it
/// under a second slot. Bytes passed as `creds` aren't checked. A slot re-saving the session
/// it already holds keeps its stored `oauthAccount` unless `~/.claude.json` names that
/// account or `name`, since that file can lag the session.
///
/// `host` / `role` are profile display metadata; pass `None` from background callers
/// to preserve existing values via merge.
///
/// `owner` sets the `owner` field in `{name}.json`:
/// - `Some(s)` — writes `s` as the owner (use `current_identity()` for CLI saves, `""` for unclaim).
/// - `None` — preserves existing `owner` field unchanged (background callers: refresh, touch paths).
///
/// `backend` selects the write path (Feature 071): `Anthropic` (default) captures the live
/// OAuth session exactly as before; `Redirect` skips that capture entirely and instead writes
/// only `accessToken` (from `creds`, the caller-supplied static API key) to `{name}.credentials.json`,
/// plus `backend`/`base_url`/`redirect_model` to `{name}.json`. `base_url`/`redirect_model` are
/// only meaningful when `backend` is `Redirect`.
///
/// `inference_provider` sets the `inference_provider` field in `{name}.json` — the manually
/// selected provider used by Gate 10 rotation eligibility (Feature 072):
/// - `Some(s)` — writes `s` as the selected provider (`.provider.select` only).
/// - `None` — preserves existing `inference_provider` field unchanged (all other callers).
///
/// # Errors
///
/// Returns an error if the name is invalid, a given tag is invalid (rejected
/// before any file write), the credentials file cannot be read, another slot
/// already holds the live session (`creds: None` only, before any account file
/// is written), or the credential store cannot be written.
#[ inline ]
#[ allow( clippy::too_many_arguments ) ] // 9th-12th params `backend`/`base_url`/`redirect_model`/`inference_provider` added by Features 071/072 — all args are independent concerns.
#[ allow( clippy::too_many_lines ) ] // Feature 071's backend-gated branches extend a single coherent capture→merge→write sequence — splitting would fragment closely-threaded local state.
pub fn save(
  name               : &str,
  credential_store   : &Path,
  paths              : &ClaudePaths,
  update_marker      : bool,
  creds              : Option< &[u8] >,
  host               : Option< &str >,
  role               : Option< &str >,
  owner              : Option< &str >,
  backend            : AccountBackend,
  base_url           : Option< &str >,
  redirect_model     : Option< &str >,
  inference_provider : Option< &str >,
) -> Result< (), std::io::Error >
{
  // `_lock` must be a named binding — `let _ =` would drop (and release) immediately.
  let _lock = lock_store( credential_store )?;
  // Fix(BUG-604): use the name validate_name_for_save() returns — ASCII-lowercased for a
  //   brand-new anthropic account, unchanged otherwise — for every path built below, not the
  //   raw caller-supplied `name`. Re-shadowed to `&str` immediately so every existing use of
  //   `name` further down (by-value `&str` passes, format! calls) keeps compiling unchanged.
  let name = validate_name_for_save( name, backend, credential_store )?;
  let name = name.as_str();
  std::fs::create_dir_all( credential_store )?;
  let dest = credential_store.join( format!( "{name}.credentials.json" ) );
  let mut resaves_held_session = false;
  // Fix(audit-credential-file-perms): every store credential write goes through
  // atomic_write_secret — 0o600 from the first byte, unique temp name, rename commit.
  // Root cause: bare fs::write/fs::copy landed OAuth tokens with umask-default 0644,
  // readable by any local user, and a shared tmp name let concurrent writers collide.
  // Pitfall: fs::copy also PRESERVES the source file's mode — copying a world-readable
  // live file propagates the exposure into the store; write content, not the file.
  if backend == AccountBackend::Redirect
  {
    // Feature 071: a redirect account has no Anthropic OAuth session to capture —
    // write only the caller-supplied static API key as `accessToken`.
    let key = creds.map( String::from_utf8_lossy ).unwrap_or_default();
    let redirect_creds = serde_json::json!( { "accessToken" : key } );
    atomic_write_secret( &dest, &serde_json::to_string_pretty( &redirect_creds ).map( | s | s + "\n" ).unwrap_or_default() )?;
  }
  else
  {
    // Fix(BUG-221): accept direct credential bytes to bypass the copy-from-live-file path.
    if let Some( bytes ) = creds
    {
      let text = core::str::from_utf8( bytes )
      .map_err( | e | std::io::Error::other( format!( "credential bytes are not UTF-8: {e}" ) ) )?;
      atomic_write_secret( &dest, text )?;
    }
    else
    {
      let live = std::fs::read_to_string( paths.credentials_file() )?;
      // Fix(BUG-582): refuse a live session that another slot already holds.
      // Root cause: the session was filed under the caller's name unchecked, and a bare save
      //   takes that name from ~/.claude.json, which a running Claude process can rewrite
      //   after a switch.
      // Pitfall: a name read from one file says nothing about what another file holds; check
      //   the credential itself before filing it under a name. A redirect key has no refresh
      //   token, so it's matched by its accessToken.
      resaves_held_session = refuse_session_held_elsewhere( credential_store, &live, name )?;
      atomic_write_secret( &dest, &live )?;
    }
  }

  // Build unified {name}.json — read-merge to preserve pre-existing keys (e.g. _renewal_at).
  let meta_path = credential_store.join( format!( "{name}.json" ) );
  let mut snapshot = std::fs::read_to_string( &meta_path )
    .ok()
    .and_then( |s| serde_json::from_str::< serde_json::Value >( &s ).ok() )
    .unwrap_or_else( || serde_json::json!( {} ) );
  if let Some( obj ) = snapshot.as_object_mut()
  {
    // Feature 071/AC-04: every save writes `backend`, even the default anthropic path —
    // makes every account file self-describing instead of relying solely on key-absence.
    obj.insert( "backend".to_string(), serde_json::Value::String( backend.as_str().to_string() ) );
    if backend == AccountBackend::Redirect
    {
      if let Some( u ) = base_url
      {
        obj.insert( "base_url".to_string(), serde_json::Value::String( u.to_string() ) );
      }
      if let Some( m ) = redirect_model
      {
        obj.insert( "redirect_model".to_string(), serde_json::Value::String( m.to_string() ) );
      }
    }
    else
    {
      // Fix(BUG-343): only merge live-session identity when the caller is an explicit,
      // user-driven save (`update_marker == true`) OR the live session's own identity
      // actually IS `name` (`live_is_name == true`).
      // Root cause: the merge branch read this machine's own live ~/.claude.json and
      // merged its oauthAccount into ANY target's file unconditionally, with no check
      // that `name` was the live identity. Background refresh/touch loops over the full
      // account list (see refresh_token_with_live_path()) routinely call save() for
      // accounts that are NOT the active one, so the unconditional merge overwrote a
      // non-active target's own identity with whichever account happens to be locally
      // active on this machine. `update_marker == true` (`.account.save`/
      // `.account.relogin`) is preserved because those calls, by design, snapshot
      // "whatever is currently live" under the caller's chosen name, which needn't be the
      // email in the live `oauthAccount`; what guards the session itself is the refusal
      // above when another slot already holds it, and a slot re-saving its own session
      // keeps its stored identity when ~/.claude.json disagrees (both BUG-582). The
      // live-identity comparison reads the live
      // session's own oauthAccount.emailAddress directly, not the separate `_active` marker
      // file — the marker can go stale relative to the live session after an external login
      // (BUG-212), which would wrongly suppress the merge for the common
      // name-inferred-from-live-session save path.
      // Pitfall: a function that reads "the machine's live session" to enrich a named
      // account's file is only safe when the caller can guarantee `name` IS the live
      // session's own account — once shared with a caller that saves non-active accounts
      // (background refresh, by design), every unguarded live-session read becomes a
      // cross-account identity leak.
      let live_text    = std::fs::read_to_string( paths.claude_json_file() ).unwrap_or_default();
      let live_val     = serde_json::from_str::< serde_json::Value >( &live_text ).ok();
      let live_email   = live_val.as_ref()
        .and_then( | v | v.get( "oauthAccount" ) )
        .and_then( | o | o.get( "emailAddress" ) )
        .and_then( | e | e.as_str() );
      let live_is_name = live_email.is_some_and( | email | email == name );
      // Fix(BUG-582): a slot re-saving the session it already holds keeps its stored identity
      //   unless ~/.claude.json names that account or `name`.
      // Root cause: a bare save names the slot holding the session, but this merge still
      //   copied ~/.claude.json's oauthAccount, which can lag the session, into its file.
      // Pitfall: prefer the slot's stored identity to a disagreeing ~/.claude.json, which can lag;
      //   it's only as sound as what filed the session there (refresh's pre-sync doesn't check).
      let stored_email   = obj.get( "oauthAccount" )
        .and_then( | o | o.get( "emailAddress" ) )
        .and_then( | e | e.as_str() );
      let stale_identity = resaves_held_session && !live_is_name
        && stored_email.is_some_and( | stored | Some( stored ) != live_email );

      if update_marker || live_is_name
      {
        // Merge oauthAccount from live ~/.claude.json (surgical — only per-account data).
        if let Some( live_val ) = live_val.as_ref().filter( | _ | !stale_identity )
        {
          if let Some( oauth ) = live_val.get( "oauthAccount" )
          {
            obj.insert( "oauthAccount".to_string(), oauth.clone() );
          }
        }
        // Merge org identity from endpoint 005 (best-effort, network) — Anthropic-only;
        // meaningless (and would spend a live network call) for a redirect account.
        #[ cfg( feature = "enabled" ) ]
        {
          let creds_text = std::fs::read_to_string( paths.credentials_file() ).unwrap_or_default();
          if let Some( token ) = parse_string_field( &creds_text, "accessToken" )
          {
            if let Ok( roles ) = claude_quota::fetch_claude_cli_roles( &token )
            {
              let val_or_null = | s : &str | -> serde_json::Value
              {
                if s.is_empty() { serde_json::Value::Null }
                else { serde_json::Value::String( s.to_string() ) }
              };
              obj.insert( "organization_uuid".to_string(), serde_json::Value::String( roles.organization_uuid.clone() ) );
              obj.insert( "organization_name".to_string(), serde_json::Value::String( roles.organization_name.clone() ) );
              obj.insert( "organization_role".to_string(), serde_json::Value::String( roles.organization_role.clone() ) );
              obj.insert( "workspace_uuid".to_string(), val_or_null( &roles.workspace_uuid ) );
              obj.insert( "workspace_name".to_string(), val_or_null( &roles.workspace_name ) );
            }
          }
        }
      }
    }
    // Merge model preference from live ~/.claude/settings.json (best-effort, anthropic
    // only). The live `model` key is whatever this machine's current session pinned — for
    // a redirect save that is some other account's preference, and replaying it on the
    // next switch would pin a foreign model. Removing (not merely skipping) also
    // self-heals files saved before this gate existed.
    if backend == AccountBackend::Redirect
    {
      obj.remove( "model" );
    }
    else if let Ok( live_settings ) = std::fs::read_to_string( paths.settings_file() )
    {
      if let Some( model ) = parse_string_field( &live_settings, "model" )
      {
        obj.insert( "model".to_string(), serde_json::Value::String( model ) );
      }
    }
    // Merge profile metadata when provided (CLI callers); None preserves existing values.
    if let Some( h ) = host
    {
      obj.insert( "host".to_string(), serde_json::Value::String( h.to_string() ) );
    }
    if let Some( r ) = role
    {
      obj.insert( "role".to_string(), serde_json::Value::String( r.to_string() ) );
    }
    // `owner` — write when Some (CLI saves); None preserves existing field (background callers).
    if let Some( o ) = owner
    {
      obj.insert( "owner".to_string(), serde_json::Value::String( o.to_string() ) );
    }
    // `inference_provider` — write when Some (`.provider.select` only); None preserves
    // existing field unchanged (every other caller) — Feature 072, no auto-detection.
    if let Some( p ) = inference_provider
    {
      obj.insert( "inference_provider".to_string(), serde_json::Value::String( p.to_string() ) );
    }
  }
  // {name}.json is now always non-empty (backend is always inserted above, Feature 071/AC-04) —
  // this guard now only protects the edge case where a pre-existing file was valid JSON but not
  // an object (as_object_mut() above would have left `snapshot` un-mutated in that case).
  if snapshot.as_object().is_some_and( |obj| !obj.is_empty() )
  {
    // Fix(audit-save-metadata-swallow): metadata write failures now propagate.
    // Root cause: `let _ =` discarded the {name}.json write result, so a full disk or
    // permission error silently dropped backend/owner/renewal metadata while save()
    // reported success — the account then misrendered as anthropic/unowned.
    // Pitfall: the credential write above already succeeded by this point; swallowing
    // the metadata half leaves the two files silently inconsistent with no error trail.
    atomic_write( &meta_path, &serde_json::to_string_pretty( &snapshot ).map( | s | s + "\n" ).unwrap_or_default() )?;
  }

  // Clean up old satellite files (migration to unified {name}.json).
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.claude.json" ) ) );
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.settings.json" ) ) );
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.roles.json" ) ) );
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.profile.json" ) ) );

  if update_marker
  {
    atomic_write( &credential_store.join( active_marker_filename() ), name )?;
  }
  Ok( () )
}

/// Validate that a named account can be deleted (name valid + file exists).
///
/// Called by both `delete` and the CLI dry-run path so that dry-run
/// reports the same errors as a live delete.
///
/// # Errors
///
/// Returns `NotFound` if the account does not exist.
#[ inline ]
// core::io::ErrorKind requires the unstable `core_io` feature (rust-lang/rust#154046) — not usable on stable.
#[ allow( clippy::std_instead_of_core ) ]
pub fn check_delete_preconditions( name : &str, credential_store : &Path ) -> Result< (), std::io::Error >
{
  validate_name( name )?;

  let target = credential_store.join( format!( "{name}.credentials.json" ) );
  if !target.exists()
  {
    return Err( std::io::Error::new(
      std::io::ErrorKind::NotFound,
      format!( "account '{name}' not found in {}", credential_store.display() ),
    ) );
  }

  Ok( () )
}

/// Delete a named account from `credential_store`.
///
/// Removes `{name}.credentials.json` and `{name}.json` (unified metadata),
/// plus any legacy satellite files from the pre-consolidation layout.
/// Clears the `_active` marker if it points at the deleted account.
///
/// # Errors
///
/// Returns `NotFound` if the account does not exist.
#[ inline ]
pub fn delete( name : &str, credential_store : &Path ) -> Result< (), std::io::Error >
{
  // `_lock` must be a named binding — `let _ =` would drop (and release) immediately.
  let _lock = lock_store( credential_store )?;
  check_delete_preconditions( name, credential_store )?;
  std::fs::remove_file( credential_store.join( format!( "{name}.credentials.json" ) ) )?;
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.json" ) ) );
  // Clean up legacy satellite files from pre-consolidation layout.
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.claude.json" ) ) );
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.settings.json" ) ) );
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.roles.json" ) ) );
  let _ = std::fs::remove_file( credential_store.join( format!( "{name}.profile.json" ) ) );
  // Fix(BUG-347): clear every `_active_*` marker naming this account, not only
  // the calling machine's own marker.
  // Root cause: the guard resolved a single path via `active_marker_filename()`
  // (bound to the CALLING machine's own hostname+user) and compared only that
  // one file's content, so a foreign machine's marker naming the same account
  // was never inspected and survived the delete untouched.
  // Pitfall: do not special-case the own marker again here — `all_marker_files()`
  // already enumerates it alongside every foreign marker, so a single scan
  // covers both without reintroducing the same one-marker blind spot.
  for ( path, content ) in all_marker_files( credential_store )
  {
    if content == name
    {
      let _ = std::fs::remove_file( path );
    }
  }
  Ok( () )
}

/// The token identifying the session a credentials file holds: `claudeAiOauth`'s `key` for an
/// OAuth session, the top-level `key` when the file has no `claudeAiOauth` object (a redirect key,
/// `{"accessToken": …}`). Tokens other entries carry, such as `mcpOAuth`'s, never count. `None`
/// when `creds` isn't JSON or the token is missing or empty.
#[ inline ]
#[ must_use ]
pub fn session_token( creds : &str, key : &str ) -> Option< String >
{
  // Fix(BUG-582): read the session's own token by its JSON path, not the text's first match.
  // Root cause: matching took the first `refreshToken`/`accessToken` in the file, and Claude
  //   Code writes `mcpOAuth` ahead of `claudeAiOauth` after a login, so an MCP server's token
  //   stood in for the session's and two accounts' slots looked like one.
  // Pitfall: a credentials file holds more than one OAuth entry; name the entry, not the field.
  let value  = serde_json::from_str::< serde_json::Value >( creds ).ok()?;
  let holder = value.get( "claudeAiOauth" ).filter( | v | v.is_object() ).unwrap_or( &value );
  holder.get( key )?.as_str().filter( | t | !t.is_empty() ).map( String::from )
}

/// Read the live `~/.claude.json` session's `oauthAccount.emailAddress`, if present.
/// `None` when the file is missing, isn't JSON, or carries no `oauthAccount.emailAddress`.
#[ inline ]
#[ must_use ]
pub fn live_oauth_email( paths : &ClaudePaths ) -> Option< String >
{
  // Fix(BUG-606): shared entry point for reading the live session's own identity, used by
  //   account_relogin to refuse persisting a login completed under the wrong account.
  // Root cause: `claude_profile` declares zero third-party dependencies and cannot call
  //   `serde_json` directly; this logic must live in `claude_profile_core`, which already
  //   depends on it, rather than duplicating the parse inline at each caller.
  // Pitfall: this mirrors the `oauthAccount.emailAddress` read already inlined in `save()`
  //   above — do not add a third inline copy; route any future caller through this function.
  let live_text = std::fs::read_to_string( paths.claude_json_file() ).unwrap_or_default();
  serde_json::from_str::< serde_json::Value >( &live_text )
    .ok()
    .and_then( | v | v.get( "oauthAccount" )?.get( "emailAddress" )?.as_str().map( str::to_string ) )
}
