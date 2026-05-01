//! Drop-in shim crate matching the public surface of the FFI-backed
//! `ruby-rbs` 0.3 release.
//!
//! Consumers of `ruby-rbs::node` (e.g. the `roundhouse` project) can
//! point their `Cargo.toml` at this crate via a `path` or `git`
//! dependency and pick up the pure-Rust MVP parser without source
//! changes. When upstream `rbs` ships a wasm-friendly build, swap back
//! by reverting the `Cargo.toml` line.
//!
//! The MVP only implements the subset of RBS exercised by the
//! `roundhouse/runtime/ruby/**/*.rbs` corpus. See `rbs-parse`'s
//! `README.md` for the supported syntax.

pub mod node {
    pub use rbs_parse::compat::*;
}
