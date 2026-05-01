//! Pure-Rust MVP parser for the RBS Ruby type-signature grammar.
//!
//! This crate parses a deliberately small subset of RBS — enough for the
//! roundhouse project's bundled `runtime/ruby/**/*.rbs` corpus and similar
//! hand-written sidecars. The official C parser at <https://github.com/ruby/rbs>
//! remains the source of truth for the full language.
//!
//! Most consumers should depend on the sibling [`ruby-rbs`] crate, which
//! re-exports this crate's [`compat`] module under the `ruby_rbs::node`
//! path used by the FFI-backed `ruby-rbs` 0.3 release.
//!
//! See `README.md` for the supported subset and current limitations.

pub(crate) mod ast;
pub mod compat;
pub(crate) mod lexer;
pub(crate) mod parser;

pub use compat::parse;
