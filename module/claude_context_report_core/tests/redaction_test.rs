//! M3 — credential/secret redaction verified by absence in serialized output, not by
//! a boolean flag. Detection is delegated to `json_redact`
//! (`docs/invariant/001_no_private_data.md` § Delegation) rather than reimplemented
//! here; these tests prove the delegation actually fires on real output.

use std::path::PathBuf;

use claude_context_report_core::{ fold_transcript, FoldOptions, RedactionLevel };
use tempfile::TempDir;

/// Placeholder conversation id for this file's fixtures.
const SESSION : &str = "aaaa0003-0000-4000-8000-000000000003";

/// A fake credential, shaped exactly like a real Anthropic API key, so
/// `json_redact`'s value-pattern matcher — not a hand-rolled check here — is what
/// actually catches it.
const FAKE_SECRET : &str = "sk-ant-FAKETOKENVALUE1234";

fn line( payload : &str ) -> String
{
  format!( r#"{{"sessionId":"{SESSION}","version":"2.1.220",{payload}}}"# )
}

fn attach( payload : &str ) -> String
{
  line( &format!( r#""type":"attachment","attachment":{{{payload}}}"# ) )
}

fn write_fixture( dir : &TempDir, lines : &[ String ] ) -> PathBuf
{
  let path = dir.path().join( "session.jsonl" );
  std::fs::write( &path, lines.join( "\n" ) ).expect( "write fixture" );
  path
}

/// M3 — a credential-shaped path component is redacted even at `RedactionLevel::Off`,
/// the one level that otherwise leaves absolute paths untouched.
///
/// ## Purpose
/// `docs/invariant/001_no_private_data.md`: "`Off` is a statement about paths and
/// nothing more... credentials... stay redacted at every level." Path tokenisation
/// and credential scrubbing must be independent layers, not one flag.
///
/// ## Coverage
/// A `file` attachment whose path contains a directory literally named with a
/// credential-shaped string, folded at `Off`.
///
/// ## Validation Strategy
/// Asserts the raw secret is absent and a redaction marker is present in the
/// serialized (`Debug`) report, while an unrelated, harmless path segment
/// (`notes.txt`) survives — proving the scrub is targeted, not a path-wide wipe.
///
/// ## Related Requirements
/// task 564 Acceptance Criteria M3; `docs/invariant/001_no_private_data.md`
#[ test ]
fn m3_credential_shaped_path_component_is_redacted_even_at_off()
{
  let dir = TempDir::new().expect( "temp dir" );
  let secret_dir = dir.path().join( FAKE_SECRET );
  std::fs::create_dir_all( &secret_dir ).expect( "create secret-named dir" );
  let attached = secret_dir.join( "notes.txt" );
  std::fs::write( &attached, "x" ).expect( "write attached file" );

  let path = write_fixture( &dir, &[ attach( &format!( r#""type":"file","filename":"{}""#, attached.display() ) ) ] );

  let report = fold_transcript( &path, &FoldOptions { redaction : RedactionLevel::Off, ..FoldOptions::default() } )
    .expect( "fold" );
  let serialized = format!( "{report:?}" );

  assert!( !serialized.contains( FAKE_SECRET ), "raw secret leaked into serialized report: {serialized}" );
  assert!( serialized.contains( "REDACTED" ), "credential scrub never fired" );
  assert!( serialized.contains( "notes.txt" ), "unrelated path segment was over-redacted" );
}

/// M3 — a credential-shaped value in a non-path field is also redacted.
///
/// ## Purpose
/// `docs/invariant/001_no_private_data.md` § Delegation applies to every string
/// field, not only the path table — this proves the scrub runs on `Carries` too.
///
/// ## Coverage
/// A `task_status` attachment whose `taskType` field is set to the fake secret —
/// `carries_for` embeds it directly, so the raw value is actually assembled before
/// the credential-scrub pass has a chance to run, making this falsifiable.
///
/// ## Validation Strategy
/// Asserts the raw secret is absent and a redaction marker is present, while the
/// unrelated `status` value survives.
///
/// ## Related Requirements
/// task 564 Acceptance Criteria M3; `docs/invariant/001_no_private_data.md`
#[ test ]
fn m3_credential_shaped_value_in_a_non_path_field_is_redacted()
{
  let dir = TempDir::new().expect( "temp dir" );
  let path = write_fixture( &dir, &[
    attach( &format!( r#""type":"task_status","taskId":"t1","taskType":"{FAKE_SECRET}","status":"running""# ) ),
  ]);

  let report = fold_transcript( &path, &FoldOptions::default() ).expect( "fold" );
  let serialized = format!( "{report:?}" );

  assert!( !serialized.contains( FAKE_SECRET ), "raw secret leaked into serialized report: {serialized}" );
  assert!( serialized.contains( "REDACTED" ), "credential scrub never fired" );
  assert!( serialized.contains( "running" ), "unrelated field was over-redacted" );
}
