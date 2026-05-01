//! Phase 0 smoke tests.
//!
//! `parse` returns `Err` for every input until the lexer/parser land in
//! Phase 1. These tests pin down the API contract and the failure mode
//! so a regression that, say, panics or returns a misleading `Ok` is
//! caught immediately.

use rbs_parse::compat::*;

fn err_of(src: &str) -> String {
    match parse(src) {
        Ok(_) => panic!("Phase 0 should not return Ok"),
        Err(e) => e,
    }
}

#[test]
fn parse_returns_err_for_empty_input() {
    assert!(!err_of("").is_empty());
}

#[test]
fn parse_returns_err_for_well_formed_input() {
    let err = err_of("module M\n  def f: () -> void\nend\n");
    assert!(
        err.contains("Phase 0") || err.contains("not yet implemented"),
        "error should explain the cause clearly: got {err:?}"
    );
}

#[test]
fn parse_returns_err_for_obviously_invalid_input() {
    assert!(!err_of("class { end").is_empty());
}

/// Compile-only: every `Node` variant the consumer matches on must be
/// nameable. If a variant is removed or renamed, this stops compiling
/// and we know the API contract has drifted.
#[test]
fn node_variants_are_nameable() {
    fn _all_variants(n: Node<'_>) {
        match n {
            Node::Class(_)
            | Node::Module(_)
            | Node::Interface(_)
            | Node::MethodDefinition(_)
            | Node::MethodDefinitionOverload(_)
            | Node::MethodType(_)
            | Node::FunctionType(_)
            | Node::FunctionParam(_)
            | Node::Include(_)
            | Node::Annotation(_)
            | Node::ClassInstanceType(_)
            | Node::ClassSingletonType(_)
            | Node::InterfaceType(_)
            | Node::AliasType(_)
            | Node::LiteralType(_)
            | Node::BoolType(_)
            | Node::NilType(_)
            | Node::VoidType(_)
            | Node::AnyType(_)
            | Node::TopType(_)
            | Node::BottomType(_)
            | Node::OptionalType(_)
            | Node::UnionType(_)
            | Node::IntersectionType(_)
            | Node::TupleType(_)
            | Node::RecordType(_)
            | Node::ProcType(_)
            | Node::VariableType(_)
            | Node::Symbol(_) => {}
        }
    }
}
