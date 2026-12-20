# Test Suite Organization

## Overview

The claude_context_report_core test suite covers `fold_transcript`: each of R1–R8
(`docs/feature/001_context_report.md`) has its own independently identifiable test,
plus a fixture-backed integration test proving weight bands are derived from real
byte size, and two redaction tests proving credential/secret scrubbing fires on both
path and non-path fields regardless of `RedactionLevel`. Every test builds its own
`TempDir` fixture — hand-written JSONL, no line copied from a real session — matching
`claude_storage_core`'s own fixture convention.

## Responsibility Table

| File | Responsibility |
|------|----------------|
| `fold_requirements_test.rs` | R1–R8 requirement tests, plus a `PathState::Absent` check |
| `fixture_integration_test.rs` | M2/AF1: fixture byte size determines and changes the weight band |
| `redaction_test.rs` | M3: credential-shaped values are redacted in path and non-path fields |
