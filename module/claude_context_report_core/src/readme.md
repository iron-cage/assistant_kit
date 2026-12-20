# src/

Folds a session transcript into the ordered, weighted, redacted `ContextReport` model.

## Responsibility Table

| File | Responsibility |
|------|----------------|
| `lib.rs` | Define crate root and re-export public API |
| `model.rs` | Typed report rows and closed-set vocabularies |
| `fold.rs` | Fold a transcript into a `ContextReport` (R1–R8) |
| `redact.rs` | Path-tokenisation layer for `RedactionLevel` |
| `error.rs` | Define crate error types |
