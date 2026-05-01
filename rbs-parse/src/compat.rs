//! API-compatible surface mirroring `ruby-rbs` 0.3 (`ruby_rbs::node`).
//!
//! Wrapper types hold borrowed references into the [`ast::Document`]
//! owned by [`SignatureNode`]. Iterators yield owned `Node<'a>` values
//! whose payloads borrow into the document.
//!
//! Variants the MVP parser does not produce
//! (`ProcType`/`RecordType`/etc.) are still declared as empty wrappers
//! so exhaustive `match` statements compile against this crate.

use std::fmt;
use std::marker::PhantomData;

use crate::ast::{
    Annotation, ClassDecl, Decl, FunctionParam, FunctionType, InterfaceDecl, KeywordParam,
    Member, MethodDef, MethodOverload, MethodType, ModuleDecl, Type as AstType,
};
use crate::{ast, lexer, parser};

/// Parse RBS source into a [`SignatureNode`].
pub fn parse(rbs_code: &str) -> Result<SignatureNode<'_>, String> {
    let tokens = lexer::tokenize(rbs_code)?;
    let document = parser::parse_document(tokens)?;
    Ok(SignatureNode {
        inner: Box::new(document),
        _marker: PhantomData,
    })
}

// ── Top-level handle ────────────────────────────────────────────────

#[derive(Debug)]
pub struct SignatureNode<'a> {
    inner: Box<ast::Document>,
    _marker: PhantomData<&'a ()>,
}

impl<'a> SignatureNode<'a> {
    pub fn declarations(&self) -> NodeList<'_> {
        NodeList {
            source: NodeListSource::Decls(&self.inner.decls),
        }
    }
}

// ── Iterators ───────────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum NodeListSource<'a> {
    Empty,
    Decls(&'a [Decl]),
    Members(&'a [Member]),
    Types(&'a [AstType]),
    Overloads(&'a [MethodOverload]),
    Annotations(&'a [Annotation]),
    Params(&'a [FunctionParam]),
}

pub struct NodeList<'a> {
    source: NodeListSource<'a>,
}

impl<'a> NodeList<'a> {
    pub fn iter(&self) -> NodeListIter<'a> {
        NodeListIter {
            source: self.source,
            pos: 0,
        }
    }
}

pub struct NodeListIter<'a> {
    source: NodeListSource<'a>,
    pos: usize,
}

impl<'a> Iterator for NodeListIter<'a> {
    type Item = Node<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let i = self.pos;
        match self.source {
            NodeListSource::Empty => None,
            NodeListSource::Decls(s) => {
                let d = s.get(i)?;
                self.pos += 1;
                Some(decl_to_node(d))
            }
            NodeListSource::Members(s) => {
                let m = s.get(i)?;
                self.pos += 1;
                Some(member_to_node(m))
            }
            NodeListSource::Types(s) => {
                let t = s.get(i)?;
                self.pos += 1;
                Some(type_to_node(t))
            }
            NodeListSource::Overloads(s) => {
                let o = s.get(i)?;
                self.pos += 1;
                Some(Node::MethodDefinitionOverload(MethodDefinitionOverloadNode {
                    data: o,
                }))
            }
            NodeListSource::Annotations(s) => {
                let a = s.get(i)?;
                self.pos += 1;
                Some(Node::Annotation(AnnotationNode { data: a }))
            }
            NodeListSource::Params(s) => {
                let p = s.get(i)?;
                self.pos += 1;
                Some(Node::FunctionParam(FunctionParamNode { data: p }))
            }
        }
    }
}

pub struct RBSHash<'a> {
    source: &'a [KeywordParam],
}

impl<'a> RBSHash<'a> {
    pub fn iter(&self) -> RBSHashIter<'a> {
        RBSHashIter {
            source: self.source,
            pos: 0,
        }
    }
}

pub struct RBSHashIter<'a> {
    source: &'a [KeywordParam],
    pos: usize,
}

impl<'a> Iterator for RBSHashIter<'a> {
    type Item = (Node<'a>, Node<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        let kw = self.source.get(self.pos)?;
        self.pos += 1;
        let key = Node::Symbol(SymbolNode { s: &kw.key });
        let value = Node::FunctionParam(FunctionParamNode { data: &kw.param });
        Some((key, value))
    }
}

// ── String / symbol primitives ──────────────────────────────────────

pub struct RBSString<'a> {
    s: &'a str,
}

impl<'a> RBSString<'a> {
    pub fn as_str(&self) -> &str {
        self.s
    }
}

impl fmt::Display for RBSString<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.s)
    }
}

pub struct SymbolNode<'a> {
    s: &'a str,
}

impl<'a> SymbolNode<'a> {
    pub fn as_str(&self) -> &str {
        self.s
    }
}

impl fmt::Display for SymbolNode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.s)
    }
}

pub struct TypeNameNode<'a> {
    name: &'a str,
}

impl<'a> TypeNameNode<'a> {
    pub fn name(&self) -> SymbolNode<'a> {
        SymbolNode { s: self.name }
    }
}

// ── Node enum ───────────────────────────────────────────────────────

pub enum Node<'a> {
    Class(ClassNode<'a>),
    Module(ModuleNode<'a>),
    Interface(InterfaceNode<'a>),
    MethodDefinition(MethodDefinitionNode<'a>),
    MethodDefinitionOverload(MethodDefinitionOverloadNode<'a>),
    MethodType(MethodTypeNode<'a>),
    FunctionType(FunctionTypeNode<'a>),
    FunctionParam(FunctionParamNode<'a>),
    Include(IncludeNode<'a>),
    Annotation(AnnotationNode<'a>),
    ClassInstanceType(ClassInstanceTypeNode<'a>),
    ClassSingletonType(ClassSingletonTypeNode<'a>),
    InterfaceType(InterfaceTypeNode<'a>),
    AliasType(AliasTypeNode<'a>),
    LiteralType(LiteralTypeNode<'a>),
    BoolType(BoolTypeNode<'a>),
    NilType(NilTypeNode<'a>),
    VoidType(VoidTypeNode<'a>),
    AnyType(AnyTypeNode<'a>),
    TopType(TopTypeNode<'a>),
    BottomType(BottomTypeNode<'a>),
    OptionalType(OptionalTypeNode<'a>),
    UnionType(UnionTypeNode<'a>),
    IntersectionType(IntersectionTypeNode<'a>),
    TupleType(TupleTypeNode<'a>),
    RecordType(RecordTypeNode<'a>),
    ProcType(ProcTypeNode<'a>),
    VariableType(VariableTypeNode<'a>),
    Symbol(SymbolNode<'a>),
}

// ── Declaration nodes ───────────────────────────────────────────────

pub struct ClassNode<'a> {
    data: &'a ClassDecl,
}

impl<'a> ClassNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        TypeNameNode {
            name: &self.data.name,
        }
    }
    pub fn members(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Members(&self.data.members),
        }
    }
}

pub struct ModuleNode<'a> {
    data: &'a ModuleDecl,
}

impl<'a> ModuleNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        TypeNameNode {
            name: &self.data.name,
        }
    }
    pub fn members(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Members(&self.data.members),
        }
    }
}

pub struct InterfaceNode<'a> {
    data: &'a InterfaceDecl,
}

impl<'a> InterfaceNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        TypeNameNode {
            name: &self.data.name,
        }
    }
    pub fn members(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Members(&self.data.members),
        }
    }
}

// ── Member: method definition + types ───────────────────────────────

pub struct MethodDefinitionNode<'a> {
    data: &'a MethodDef,
}

impl<'a> MethodDefinitionNode<'a> {
    pub fn name(&self) -> SymbolNode<'a> {
        SymbolNode { s: &self.data.name }
    }
    pub fn overloads(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Overloads(&self.data.overloads),
        }
    }
    pub fn annotations(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Annotations(&self.data.annotations),
        }
    }
}

pub struct MethodDefinitionOverloadNode<'a> {
    data: &'a MethodOverload,
}

impl<'a> MethodDefinitionOverloadNode<'a> {
    pub fn method_type(&self) -> Node<'a> {
        Node::MethodType(MethodTypeNode {
            data: &self.data.method_type,
        })
    }
}

pub struct MethodTypeNode<'a> {
    data: &'a MethodType,
}

impl<'a> MethodTypeNode<'a> {
    pub fn type_(&self) -> Node<'a> {
        Node::FunctionType(FunctionTypeNode {
            data: &self.data.function_type,
        })
    }
    pub fn block(&self) -> Option<Node<'a>> {
        // Block signatures are exposed as `Node::FunctionType`. The
        // FFI crate distinguishes block nodes from function-type
        // nodes, but the only consumer (roundhouse) inspects presence
        // only — see `roundhouse/src/rbs.rs:397`.
        self.data
            .block
            .as_ref()
            .map(|ft| Node::FunctionType(FunctionTypeNode { data: ft }))
    }
}

pub struct FunctionTypeNode<'a> {
    data: &'a FunctionType,
}

impl<'a> FunctionTypeNode<'a> {
    pub fn required_positionals(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Params(&self.data.required_positionals),
        }
    }
    pub fn optional_positionals(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Params(&self.data.optional_positionals),
        }
    }
    pub fn rest_positionals(&self) -> Option<Node<'a>> {
        self.data
            .rest_positionals
            .as_ref()
            .map(|p| Node::FunctionParam(FunctionParamNode { data: p }))
    }
    pub fn trailing_positionals(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Params(&self.data.trailing_positionals),
        }
    }
    pub fn required_keywords(&self) -> RBSHash<'a> {
        RBSHash {
            source: &self.data.required_keywords,
        }
    }
    pub fn optional_keywords(&self) -> RBSHash<'a> {
        RBSHash {
            source: &self.data.optional_keywords,
        }
    }
    pub fn rest_keywords(&self) -> Option<Node<'a>> {
        self.data
            .rest_keywords
            .as_ref()
            .map(|p| Node::FunctionParam(FunctionParamNode { data: p }))
    }
    pub fn return_type(&self) -> Node<'a> {
        type_to_node(&self.data.return_type)
    }
}

pub struct FunctionParamNode<'a> {
    data: &'a FunctionParam,
}

impl<'a> FunctionParamNode<'a> {
    pub fn name(&self) -> Option<SymbolNode<'a>> {
        self.data.name.as_deref().map(|s| SymbolNode { s })
    }
    pub fn type_(&self) -> Node<'a> {
        type_to_node(&self.data.r#type)
    }
}

// ── Member: include + annotation ────────────────────────────────────

pub struct IncludeNode<'a> {
    data: &'a ast::Include,
}

impl<'a> IncludeNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        TypeNameNode {
            name: &self.data.name,
        }
    }
}

pub struct AnnotationNode<'a> {
    data: &'a Annotation,
}

impl<'a> AnnotationNode<'a> {
    pub fn string(&self) -> RBSString<'a> {
        RBSString {
            s: &self.data.string,
        }
    }
}

// ── Type nodes ──────────────────────────────────────────────────────

pub struct ClassInstanceTypeNode<'a> {
    name: &'a str,
    args: &'a [AstType],
}

impl<'a> ClassInstanceTypeNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        TypeNameNode { name: self.name }
    }
    pub fn args(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Types(self.args),
        }
    }
}

pub struct OptionalTypeNode<'a> {
    inner: &'a AstType,
}

impl<'a> OptionalTypeNode<'a> {
    pub fn type_(&self) -> Node<'a> {
        type_to_node(self.inner)
    }
}

pub struct UnionTypeNode<'a> {
    types: &'a [AstType],
}

impl<'a> UnionTypeNode<'a> {
    pub fn types(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Types(self.types),
        }
    }
}

pub struct TupleTypeNode<'a> {
    types: &'a [AstType],
}

impl<'a> TupleTypeNode<'a> {
    pub fn types(&self) -> NodeList<'a> {
        NodeList {
            source: NodeListSource::Types(self.types),
        }
    }
}

// ── Variants the MVP does not parse ─────────────────────────────────

pub struct ClassSingletonTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct InterfaceTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct AliasTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct LiteralTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct BoolTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct NilTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct VoidTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct AnyTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct TopTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct BottomTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct IntersectionTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct RecordTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct ProcTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}
pub struct VariableTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

// ── Internal mappers ────────────────────────────────────────────────

fn decl_to_node(d: &Decl) -> Node<'_> {
    match d {
        Decl::Class(c) => Node::Class(ClassNode { data: c }),
        Decl::Module(m) => Node::Module(ModuleNode { data: m }),
        Decl::Interface(i) => Node::Interface(InterfaceNode { data: i }),
    }
}

fn member_to_node(m: &Member) -> Node<'_> {
    match m {
        Member::Class(c) => Node::Class(ClassNode { data: c }),
        Member::Module(m) => Node::Module(ModuleNode { data: m }),
        Member::Interface(i) => Node::Interface(InterfaceNode { data: i }),
        Member::MethodDef(md) => Node::MethodDefinition(MethodDefinitionNode { data: md }),
        Member::Include(inc) => Node::Include(IncludeNode { data: inc }),
    }
}

fn type_to_node(t: &AstType) -> Node<'_> {
    match t {
        AstType::ClassInstance { name, args } => {
            Node::ClassInstanceType(ClassInstanceTypeNode { name, args })
        }
        AstType::Bool => Node::BoolType(BoolTypeNode {
            _marker: PhantomData,
        }),
        AstType::Nil => Node::NilType(NilTypeNode {
            _marker: PhantomData,
        }),
        AstType::Void => Node::VoidType(VoidTypeNode {
            _marker: PhantomData,
        }),
        AstType::Any => Node::AnyType(AnyTypeNode {
            _marker: PhantomData,
        }),
        AstType::Optional(inner) => Node::OptionalType(OptionalTypeNode { inner }),
        AstType::Union(types) => Node::UnionType(UnionTypeNode { types }),
        AstType::Tuple(types) => Node::TupleType(TupleTypeNode { types }),
    }
}

// Suppress unused warnings on the `Empty` source: it is reserved for
// future use (e.g., methods on unconstructed nodes that should return
// an empty list instead of panicking). Keep it so the source enum
// stays exhaustive for that case.
#[allow(dead_code)]
fn _empty_marker() -> NodeListSource<'static> {
    NodeListSource::Empty
}
