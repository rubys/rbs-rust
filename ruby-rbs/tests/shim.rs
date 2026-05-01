//! Confirms the shim re-exports the surface roundhouse uses.

use ruby_rbs::node::{Node, parse};

#[test]
fn parse_is_reachable_under_ruby_rbs_node() {
    let err = match parse("class Foo end") {
        Ok(_) => panic!("Phase 0 stub should error"),
        Err(e) => e,
    };
    assert!(!err.is_empty());
}

/// Compile-only: the `Node` enum must be reachable via the shim path.
#[test]
fn node_is_reachable_under_ruby_rbs_node() {
    fn _accept(_n: Node<'_>) {}
}
