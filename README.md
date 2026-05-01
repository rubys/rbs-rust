# rbs-rust

A pure-Rust MVP parser for the [RBS](https://github.com/ruby/rbs) Ruby
type-signature grammar, scoped to the subset used by the
[roundhouse](https://github.com/rubys/roundhouse) project.

The official C parser is the source of truth for the full RBS language.
This crate exists so that downstream Rust applications which only need a
small slice of RBS can build for `wasm32` targets — something the C
parser does not currently support.

## Motivation

The FFI-backed `ruby-rbs` 0.3 crate links against the official C
implementation and cannot be built for `wasm32`. An attempt to teach
`ruby-rbs-sys` to cross-compile to `wasm32-wasip1` is documented at
[ruby/rbs#2943](https://github.com/ruby/rbs/issues/2943): the C
compile of vendored librbs to wasi works, but the bindgen step fails
in three different ways across three libclang implementations
(Apple's, Homebrew's, Ubuntu's), in a pattern that suggests a deeper
bindgen-on-wasm interaction with forward-declared-then-typedefed
structs. Resolving it likely needs maintainer guidance on RBS's side
and possibly a minimal repro filed against `rust-bindgen`.

Rather than wait, this crate sidesteps the FFI entirely by
reimplementing the subset of RBS that the consumer actually needs in
pure Rust. When upstream ships wasm support, the shim crate can be
removed by reverting one `Cargo.toml` line.

## Crates

This workspace ships two crates:

| Crate | What it is |
| --- | --- |
| `rbs-parse` | The pure-Rust parser. Native API lives under `rbs_parse::compat::*` and intentionally mirrors the FFI-backed `ruby-rbs` crate. |
| `ruby-rbs` | A drop-in shim that re-exports `rbs-parse`'s surface under `ruby_rbs::node`, so consumers of the FFI-backed `ruby-rbs` 0.3 release can swap parsers via `Cargo.toml` alone. |

### Swapping in (from a roundhouse-style consumer)

```toml
# Cargo.toml
[dependencies]
# was: ruby-rbs = "0.3"
ruby-rbs = { git = "https://github.com/rubys/rbs-rust", package = "ruby-rbs" }
```

No source changes are required in the consumer — the public surface
(`ruby_rbs::node::{parse, Node, ...}`) is identical.

When upstream RBS gains wasm support, revert that one line.

## Status

**MVP complete (phases 0–3).** All 13 RBS files in roundhouse's
`runtime/ruby` corpus parse cleanly, the consumer's full test suite
(511 tests across 30 binaries) passes against this crate, and both
crates build for `wasm32-unknown-unknown` and `wasm32-wasip1`.

Supported syntax:

- Module / class / nested-class declarations, `class C < Super`
- `def name:` / `def self.name:` headers, including:
  - operator names (`==`, `[]`, `[]=`)
  - `?` / `!` / `=` suffixes (`valid?`, `save!`, `name=`)
- All seven RBS parameter shapes:
  - required / optional / rest positional (named or unnamed)
  - required / optional / rest keyword
- Multiple overloads (`(...) -> T | (...) -> U`)
- Block signatures (`{ (...) -> R }`) — full body is parsed; presence
  is exposed through the compat layer
- Type expressions: bare classes, generics (`Array[T]`, `Hash[K, V]`),
  optionals (`T?`), unions (`T | U`), tuples (`[A, B]`), and the
  `bool` / `nil` / `void` / `untyped` keyword types
- `include CONST` members
- `%a{...}` annotations attached to method definitions
- `#` line comments and arbitrary newlines / multi-line param lists

### wasm verification

```sh
cargo build --target wasm32-unknown-unknown
cargo build --target wasm32-wasip1
```

Both succeed for `rbs-parse` and `ruby-rbs`. There are no C
dependencies, no `unsafe`, and no platform-specific features —
`#![forbid(unsafe_code)]` is enforced on every member crate.

If your toolchain is split between Homebrew and rustup, make sure the
cargo invocation uses rustup's toolchain (`rustup run stable cargo
…` or `RUSTC=$(rustup which rustc) cargo …`); Homebrew's rustc does
not ship the wasm `std`.

## Limitations

This parser is **not** a general RBS implementation. The following are
explicitly out of scope for the MVP. Encountering any of them in the
input is expected to produce an `Err`, not a silent skip:

- Type aliases (`type x = ...`)
- Standalone interface declarations (`interface _X ... end`)
- `attr_reader` / `attr_writer` / `attr_accessor`
- Constants (`X: T`) and instance variables (`@x: T`)
- Aliases (`alias foo bar`)
- Visibility modifiers (`public`, `private`)
- Type parameter variance (`[out T]`, `[in U]`)
- Proc types (`^(...) -> T`)
- Record types (`{ k: T }`)
- Intersection types (`A & B`)
- Literal types (e.g. `1`, `"hello"`, `:sym`, `true`)
- `top` / `bot` / `self` / `instance` / `class` base types
- Qualified names (`A::B::C`)
- Source location tracking, sub-location ranges, the visitor framework
- Block signatures expose only presence (`block().is_some()`); the
  inner block params and return type are parsed but not surfaced
- The `AttrIvarName`, `AttributeKind`, `AttributeVisibility`,
  `MethodDefinitionKind`, `AliasKind`, `TypeParamVariance` enums

The wrapper types for these features are still declared (so exhaustive
`match` on `Node` compiles) but `parse()` will never produce them.

For full RBS support, use the
[upstream parser](https://github.com/ruby/rbs) via the FFI-backed
`ruby-rbs` crate (which this crate emulates) on platforms that allow
linking C.

## License

Dual-licensed under MIT or Apache-2.0, at your option.
