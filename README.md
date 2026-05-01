# rbs-rust

A pure-Rust MVP parser for the [RBS](https://github.com/ruby/rbs) Ruby
type-signature grammar, scoped to the subset used by the
[roundhouse](https://github.com/rubys/roundhouse) project.

The official C parser is the source of truth for the full RBS language.
This crate exists so that downstream Rust applications which only need a
small slice of RBS can build for `wasm32` targets — something the C
parser does not currently support.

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

**Phase 1 (current).** Lexer, recursive-descent parser, and the borrowed
compat layer are wired up. The parser handles the smallest corpus
target (`inflector.rbs`, `action_dispatch/router.rbs`,
`action_view/route_helpers.rbs`):

- `module M ... end`, `class C ... end`, nested decls
- `class C < Super` (clause consumed; not yet preserved on the AST)
- `def name:` and `def self.name:` headers
- A single overload, required-positional params (named or unnamed)
- Multi-line parameter lists
- Bare class types (`Integer`), generics (`Array[T]`, `Hash[K, V]`),
  keyword types (`bool` / `nil` / `void` / `untyped`)
- Postfix `T?` (optional)
- `#` line comments

Anything outside that subset still produces an `Err`.

Remaining phases:

- **Phase 2** — full corpus support: optional/rest/keyword/rest-keyword
  params, `T | U` unions, `[A, B]` tuples, `include`, `%a{abstract}`
  annotations, method overloads, block signatures, special method
  names (`[]`, `[]=`, `name=`), preserving the `< Super` clause.
- **Phase 3** — `wasm32-unknown-unknown` validation in the consumer.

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
- Literal types beyond `nil` (e.g. `1`, `"hello"`, `:sym`, `true`)
- `top` / `bot`
- Source location tracking, sub-location ranges, the visitor framework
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
