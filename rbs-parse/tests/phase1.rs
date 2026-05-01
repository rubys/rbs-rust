//! Phase 1 parser tests.
//!
//! Focuses on the corpus the plan calls out (`inflector.rbs`,
//! `router.rbs`, `route_helpers.rbs`) plus a small set of unit cases
//! covering grammar productions individually so a regression points to
//! the right rule.

use rbs_parse::compat::{Node, parse};

const INFLECTOR: &str = include_str!("fixtures/inflector.rbs");
const ROUTER: &str = include_str!("fixtures/router.rbs");
const ROUTE_HELPERS: &str = include_str!("fixtures/route_helpers.rbs");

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

/// Walk every node so the compat-layer projections actually fire.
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
        Node::MethodDefinitionOverload(o) => {
            walk_node(&o.method_type());
        }
        Node::MethodType(mt) => {
            walk_node(&mt.type_());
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
            walk_node(&ft.return_type());
        }
        Node::FunctionParam(fp) => {
            let _ = fp.name().map(|s| s.as_str().to_string());
            walk_node(&fp.type_());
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
        // Leaf or not-produced-in-Phase-1 variants.
        _ => {}
    }
}

fn collect_method_names(src: &str) -> Vec<String> {
    let sig = ok(src);
    let mut names = Vec::new();
    fn walk(n: &Node<'_>, names: &mut Vec<String>) {
        match n {
            Node::Class(c) => {
                for m in c.members().iter() {
                    walk(&m, names);
                }
            }
            Node::Module(m) => {
                for m in m.members().iter() {
                    walk(&m, names);
                }
            }
            Node::Interface(i) => {
                for m in i.members().iter() {
                    walk(&m, names);
                }
            }
            Node::MethodDefinition(md) => names.push(md.name().as_str().to_string()),
            _ => {}
        }
    }
    for d in sig.declarations().iter() {
        walk(&d, &mut names);
    }
    names
}

// ── corpus ─────────────────────────────────────────────────────────

#[test]
fn inflector_corpus_parses_and_walks() {
    walk_all(INFLECTOR);
    assert_eq!(collect_method_names(INFLECTOR), vec!["self.pluralize"]);
}

#[test]
fn router_corpus_parses_and_walks() {
    walk_all(ROUTER);
    assert_eq!(
        collect_method_names(ROUTER),
        vec!["self.match", "self.match_pattern"]
    );
}

#[test]
fn route_helpers_corpus_parses_and_walks() {
    walk_all(ROUTE_HELPERS);
    assert_eq!(
        collect_method_names(ROUTE_HELPERS),
        vec![
            "self.articles_path",
            "self.article_path",
            "self.new_article_path",
            "self.edit_article_path",
            "self.article_comments_path",
            "self.article_comment_path",
            "self.new_article_comment_path",
            "self.edit_article_comment_path",
            "self.root_path",
        ]
    );
}

// ── targeted unit cases ────────────────────────────────────────────

#[test]
fn empty_input_parses_to_no_declarations() {
    let sig = ok("");
    assert_eq!(sig.declarations().iter().count(), 0);
}

#[test]
fn module_with_one_method() {
    let names = collect_method_names("module M\n  def f: () -> void\nend\n");
    assert_eq!(names, vec!["f"]);
}

#[test]
fn class_with_inheritance_clause_is_accepted() {
    // The `< StandardError` clause is consumed but not yet preserved
    // in the AST. The point of this test is that it does not error.
    walk_all("class RecordNotFound < StandardError\nend\n");
}

#[test]
fn nested_class_inside_module() {
    let src = "\
module M
  class C
    def f: () -> void
  end
end
";
    let names = collect_method_names(src);
    assert_eq!(names, vec!["f"]);
}

#[test]
fn generics_and_optional_in_return_type() {
    let src = "module M\n  def f: () -> Hash[Symbol, untyped]?\nend\n";
    let sig = ok(src);
    let mut found_optional = false;
    for d in sig.declarations().iter() {
        if let Node::Module(m) = d {
            for member in m.members().iter() {
                if let Node::MethodDefinition(md) = member {
                    let overload = md.overloads().iter().next().unwrap();
                    if let Node::MethodDefinitionOverload(o) = overload {
                        if let Node::MethodType(mt) = o.method_type() {
                            if let Node::FunctionType(ft) = mt.type_() {
                                if matches!(ft.return_type(), Node::OptionalType(_)) {
                                    found_optional = true;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(found_optional, "return type should be Optional");
}

#[test]
fn named_and_unnamed_positional_params() {
    let src = "module M\n  def f: (Integer, String name) -> void\nend\n";
    let sig = ok(src);
    let mut names = Vec::new();
    for d in sig.declarations().iter() {
        if let Node::Module(m) = d {
            for member in m.members().iter() {
                if let Node::MethodDefinition(md) = member {
                    if let Node::MethodDefinitionOverload(o) =
                        md.overloads().iter().next().unwrap()
                    {
                        if let Node::MethodType(mt) = o.method_type() {
                            if let Node::FunctionType(ft) = mt.type_() {
                                for p in ft.required_positionals().iter() {
                                    if let Node::FunctionParam(fp) = p {
                                        names.push(
                                            fp.name().map(|s| s.as_str().to_string()),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(names, vec![None, Some("name".to_string())]);
}

#[test]
fn multi_line_param_list_is_accepted() {
    let src = "\
module M
  def f: (
    Integer a,
    String b
  ) -> void
end
";
    walk_all(src);
}

// ── error paths ────────────────────────────────────────────────────

#[test]
fn missing_end_errors() {
    let e = err("module M\n  def f: () -> void\n");
    assert!(!e.is_empty());
}

#[test]
fn unexpected_token_inside_class_body_errors() {
    let e = err("class { end");
    assert!(!e.is_empty());
}

#[test]
fn missing_arrow_errors() {
    let e = err("module M\n  def f: () void\nend\n");
    assert!(!e.is_empty());
}

#[test]
fn unbalanced_generic_args_errors() {
    let e = err("module M\n  def f: () -> Array[Integer\nend\n");
    assert!(!e.is_empty());
}

#[test]
fn unsupported_keyword_param_errors_or_skips_for_phase1() {
    // Phase 1 does not parse `?k: T`. The parser should error rather
    // than silently accept it.
    let e = err("module M\n  def f: (?key: Integer) -> void\nend\n");
    assert!(!e.is_empty(), "expected a parse error: got Ok");
}
