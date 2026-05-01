//! Confirms the shim re-exports the surface roundhouse uses.

use ruby_rbs::node::{Node, parse};

#[test]
fn parse_is_reachable_under_ruby_rbs_node() {
    let sig = match parse("class Foo\nend\n") {
        Ok(s) => s,
        Err(e) => panic!("expected parse to succeed: {e}"),
    };
    let count = sig.declarations().iter().count();
    assert_eq!(count, 1);
}

/// Compile-only: the `Node` enum must be reachable via the shim path.
#[test]
fn node_is_reachable_under_ruby_rbs_node() {
    fn _accept(_n: Node<'_>) {}
}
