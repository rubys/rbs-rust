//! Phase 2 parser tests — full corpus support.
//!
//! Each of the six denser corpus files is parsed and walked end to end.
//! Targeted unit cases cover each new grammar production individually
//! so a regression points to the right rule.

use rbs_parse::compat::{Node, parse};

const ACTIVE_RECORD_BASE: &str = include_str!("fixtures/base.rbs");
const ACTIVE_RECORD_ERRORS: &str = include_str!("fixtures/errors.rbs");
const ACTIVE_RECORD_VALIDATIONS: &str = include_str!("fixtures/validations.rbs");
const ACTION_CONTROLLER_PARAMETERS: &str = include_str!("fixtures/parameters.rbs");
const ACTION_CONTROLLER_BASE: &str = include_str!("fixtures/controller_base.rbs");
const ACTION_VIEW_HELPERS: &str = include_str!("fixtures/view_helpers.rbs");

// ── helpers ────────────────────────────────────────────────────────

fn ok(src: &str) -> rbs_parse::compat::SignatureNode<'_> {
    match parse(src) {
        Ok(s) => s,
        Err(e) => panic!("expected parse to succeed, got: {e}\nsource:\n{src}"),
    }
}

fn err(src: &str) -> String {
    match parse(src) {
        Ok(_) => panic!("expected parse to fail for:\n{src}"),
        Err(e) => e,
    }
}

fn walk_all(src: &str) {
    let sig = ok(src);
    for decl in sig.declarations().iter() {
        walk_node(&decl);
    }
}

fn walk_node(n: &Node<'_>) {
    match n {
        Node::Class(c) => {
            let _ = c.name().name().as_str();
            for m in c.members().iter() {
                walk_node(&m);
            }
        }
        Node::Module(m) => {
            let _ = m.name().name().as_str();
            for inner in m.members().iter() {
                walk_node(&inner);
            }
        }
        Node::Interface(i) => {
            let _ = i.name().name().as_str();
            for inner in i.members().iter() {
                walk_node(&inner);
            }
        }
        Node::MethodDefinition(md) => {
            let _ = md.name().as_str();
            for o in md.overloads().iter() {
                walk_node(&o);
            }
            for a in md.annotations().iter() {
                walk_node(&a);
            }
        }
        Node::MethodDefinitionOverload(o) => walk_node(&o.method_type()),
        Node::MethodType(mt) => {
            walk_node(&mt.type_());
            if let Some(b) = mt.block() {
                walk_node(&b);
            }
        }
        Node::FunctionType(ft) => {
            for p in ft.required_positionals().iter() {
                walk_node(&p);
            }
            for p in ft.optional_positionals().iter() {
                walk_node(&p);
            }
            for p in ft.trailing_positionals().iter() {
                walk_node(&p);
            }
            if let Some(p) = ft.rest_positionals() {
                walk_node(&p);
            }
            for (k, v) in ft.required_keywords().iter() {
                walk_node(&k);
                walk_node(&v);
            }
            for (k, v) in ft.optional_keywords().iter() {
                walk_node(&k);
                walk_node(&v);
            }
            if let Some(p) = ft.rest_keywords() {
                walk_node(&p);
            }
            walk_node(&ft.return_type());
        }
        Node::FunctionParam(fp) => {
            let _ = fp.name().map(|s| s.as_str().to_string());
            walk_node(&fp.type_());
        }
        Node::Include(inc) => {
            let _ = inc.name().name().as_str();
        }
        Node::Annotation(a) => {
            let _ = a.string().as_str();
        }
        Node::ClassInstanceType(c) => {
            let _ = c.name().name().as_str();
            for a in c.args().iter() {
                walk_node(&a);
            }
        }
        Node::OptionalType(o) => walk_node(&o.type_()),
        Node::UnionType(u) => {
            for t in u.types().iter() {
                walk_node(&t);
            }
        }
        Node::TupleType(t) => {
            for ty in t.types().iter() {
                walk_node(&ty);
            }
        }
        _ => {}
    }
}

// ── corpus (the heavy six) ─────────────────────────────────────────

#[test]
fn active_record_base_corpus() {
    walk_all(ACTIVE_RECORD_BASE);
}

#[test]
fn active_record_errors_corpus() {
    walk_all(ACTIVE_RECORD_ERRORS);
}

#[test]
fn active_record_validations_corpus() {
    walk_all(ACTIVE_RECORD_VALIDATIONS);
}

#[test]
fn action_controller_parameters_corpus() {
    walk_all(ACTION_CONTROLLER_PARAMETERS);
}

#[test]
fn action_controller_base_corpus() {
    walk_all(ACTION_CONTROLLER_BASE);
}

#[test]
fn action_view_helpers_corpus() {
    walk_all(ACTION_VIEW_HELPERS);
}

#[test]
fn comment_only_top_level_files() {
    // The four `*.rbs` shim files at the top level of each Rails
    // namespace contain only comments (the `.rb` is a require shim,
    // the `.rbs` carries no signatures). Parser must handle them
    // cleanly as empty documents.
    for src in [
        include_str!("fixtures/top_active_record.rbs"),
        include_str!("fixtures/top_action_controller.rbs"),
        include_str!("fixtures/top_action_dispatch.rbs"),
        include_str!("fixtures/top_action_view.rbs"),
    ] {
        let sig = ok(src);
        assert_eq!(sig.declarations().iter().count(), 0);
    }
}

// ── targeted unit cases ────────────────────────────────────────────

#[test]
fn special_method_names() {
    for src in [
        "class C\n  def []: (Symbol n) -> untyped\nend\n",
        "class C\n  def []=: (Symbol n, untyped v) -> untyped\nend\n",
        "class C\n  def name=: (String) -> String\nend\n",
        "class C\n  def valid?: () -> bool\nend\n",
        "class C\n  def save!: () -> bool\nend\n",
        "class C\n  def ==: (untyped o) -> bool\nend\n",
    ] {
        walk_all(src);
    }
}

#[test]
fn singleton_assignment_method_name() {
    walk_all("module M\n  def self.adapter=: (untyped) -> untyped\nend\n");
}

#[test]
fn include_member() {
    let src = "class C\n  include Validations\n  def f: () -> void\nend\n";
    let sig = ok(src);
    let mut found = false;
    for d in sig.declarations().iter() {
        if let Node::Class(c) = d {
            for m in c.members().iter() {
                if let Node::Include(inc) = m {
                    assert_eq!(inc.name().name().as_str(), "Validations");
                    found = true;
                }
            }
        }
    }
    assert!(found, "include member not surfaced through compat");
}

#[test]
fn annotation_attaches_to_method() {
    let src = "class C\n  %a{abstract}\n  def []: (Symbol k) -> untyped\nend\n";
    let sig = ok(src);
    let mut annotation_strings = Vec::new();
    for d in sig.declarations().iter() {
        if let Node::Class(c) = d {
            for m in c.members().iter() {
                if let Node::MethodDefinition(md) = m {
                    for a in md.annotations().iter() {
                        if let Node::Annotation(an) = a {
                            annotation_strings.push(an.string().as_str().to_string());
                        }
                    }
                }
            }
        }
    }
    assert_eq!(annotation_strings, vec!["abstract"]);
}

#[test]
fn required_keyword_param() {
    let src = "module M\n  def f: (creating: bool) -> void\nend\n";
    walk_all(src);
}

#[test]
fn optional_keyword_params() {
    let src = "module M\n  def f: (?length: Integer, ?omission: String) -> void\nend\n";
    walk_all(src);
}

#[test]
fn optional_positional_with_optional_type() {
    let src = "module M\n  def f: (?String? label) -> void\nend\n";
    walk_all(src);
}

#[test]
fn rest_positional_and_rest_keyword() {
    walk_all("module M\n  def f: (*Symbol allowed) -> void\nend\n");
    walk_all("module M\n  def f: (**String opts) -> void\nend\n");
}

#[test]
fn block_signature_is_accepted_and_flagged() {
    let src = "module M\n  def f: () { (Integer) -> String } -> String\nend\n";
    let sig = ok(src);
    let mut block_seen = false;
    for d in sig.declarations().iter() {
        if let Node::Module(m) = d {
            for member in m.members().iter() {
                if let Node::MethodDefinition(md) = member {
                    if let Node::MethodDefinitionOverload(o) =
                        md.overloads().iter().next().unwrap()
                    {
                        if let Node::MethodType(mt) = o.method_type() {
                            if mt.block().is_some() {
                                block_seen = true;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(block_seen, "block presence not flagged through compat");
}

#[test]
fn union_inside_param_type() {
    let src = "module M\n  def f: (Integer | String) -> void\nend\n";
    let sig = ok(src);
    let mut found_union = false;
    for d in sig.declarations().iter() {
        if let Node::Module(m) = d {
            for member in m.members().iter() {
                if let Node::MethodDefinition(md) = member {
                    if let Node::MethodDefinitionOverload(o) =
                        md.overloads().iter().next().unwrap()
                    {
                        if let Node::MethodType(mt) = o.method_type() {
                            if let Node::FunctionType(ft) = mt.type_() {
                                let p = ft.required_positionals().iter().next().unwrap();
                                if let Node::FunctionParam(fp) = p {
                                    if matches!(fp.type_(), Node::UnionType(_)) {
                                        found_union = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(found_union, "union not produced");
}

#[test]
fn tuple_param_type() {
    let src = "module M\n  def f: ([Integer, String]) -> void\nend\n";
    let sig = ok(src);
    let mut found_tuple = false;
    for d in sig.declarations().iter() {
        if let Node::Module(m) = d {
            for member in m.members().iter() {
                if let Node::MethodDefinition(md) = member {
                    if let Node::MethodDefinitionOverload(o) =
                        md.overloads().iter().next().unwrap()
                    {
                        if let Node::MethodType(mt) = o.method_type() {
                            if let Node::FunctionType(ft) = mt.type_() {
                                let p = ft.required_positionals().iter().next().unwrap();
                                if let Node::FunctionParam(fp) = p {
                                    if matches!(fp.type_(), Node::TupleType(_)) {
                                        found_tuple = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(found_tuple, "tuple not produced");
}

#[test]
fn multiple_overloads_separated_by_pipe_paren() {
    let src = "module M\n  def f: (Integer) -> Integer | (String) -> String\nend\n";
    let sig = ok(src);
    let mut overload_count = 0;
    for d in sig.declarations().iter() {
        if let Node::Module(m) = d {
            for member in m.members().iter() {
                if let Node::MethodDefinition(md) = member {
                    overload_count = md.overloads().iter().count();
                }
            }
        }
    }
    assert_eq!(overload_count, 2);
}

#[test]
fn pipe_in_return_position_without_paren_is_a_union() {
    // `() -> A | B` — single overload, return is a union.
    let src = "module M\n  def f: () -> Integer | String\nend\n";
    let sig = ok(src);
    let mut overload_count = 0;
    let mut return_is_union = false;
    for d in sig.declarations().iter() {
        if let Node::Module(m) = d {
            for member in m.members().iter() {
                if let Node::MethodDefinition(md) = member {
                    overload_count = md.overloads().iter().count();
                    if let Node::MethodDefinitionOverload(o) =
                        md.overloads().iter().next().unwrap()
                    {
                        if let Node::MethodType(mt) = o.method_type() {
                            if let Node::FunctionType(ft) = mt.type_() {
                                if matches!(ft.return_type(), Node::UnionType(_)) {
                                    return_is_union = true;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(overload_count, 1);
    assert!(return_is_union, "return type should be a union");
}

#[test]
fn class_with_inheritance_and_empty_body() {
    walk_all("module M\n  class RecordNotFound < StandardError\n  end\nend\n");
}

// ── error paths ────────────────────────────────────────────────────

#[test]
fn annotation_without_following_def_errors() {
    let e = err("class C\n  %a{abstract}\nend\n");
    assert!(e.contains("def") || e.contains("annotation"));
}

#[test]
fn unmatched_brace_in_block_errors() {
    let e = err("module M\n  def f: () { (Integer) -> String -> String\nend\n");
    assert!(!e.is_empty());
}
