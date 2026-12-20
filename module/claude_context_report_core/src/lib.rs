#![ cfg_attr( doc, doc = include_str!( concat!( env!( "CARGO_MANIFEST_DIR" ), "/", "readme.md" ) ) ) ]

//! Ordered, weighted, redacted inventory of what a Claude Code session holds in context.
//!
//! [`fold_transcript`] is the crate's only entry point: given a transcript path and
//! [`FoldOptions`], it produces a [`ContextReport`] whose rows are already in wire
//! order, already weighted, already attributed to a source, and already redacted. A
//! consumer renders the model; it decides nothing.

#![ deny( missing_docs ) ]
#![ warn( rust_2018_idioms ) ]

mod model;
mod error;
mod redact;
mod fold;

pub use error::{ Error, Result };
pub use fold::{ fold_transcript, FoldOptions };
pub use model::
{
  Bands, BlockRow, ContextReport, Correction, Force, Layer, LayerRow, Legend, PathKind, PathRow,
  PathState, RedactionLevel, Src, Weight,
};
