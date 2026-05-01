//! API-compatible surface mirroring `ruby-rbs` 0.3 (`ruby_rbs::node`).
//!
//! The shape — by-value `Node<'a>` enum, by-value getters, `NodeList<'a>`
//! / `RBSHash<'a>` iterators yielding owned wrappers — matches the
//! FFI-backed crate so consumers can swap parsers via `Cargo.toml`
//! alone.
//!
//! Phase 0: every variant is declared but [`parse`] always returns `Err`.
//! Wrapper getters are unreachable in this phase; later phases replace the
//! storage layer without changing the public signatures.

use std::fmt;
use std::marker::PhantomData;

/// Parse RBS source into a [`SignatureNode`].
///
/// # Errors
///
/// In the current phase, this always returns `Err` with a message that
/// makes the cause clear to callers.
pub fn parse(_rbs_code: &str) -> Result<SignatureNode<'_>, String> {
    Err(String::from(
        "rbs-parse: parser not yet implemented (Phase 0 skeleton)",
    ))
}

// ── Top-level handle ────────────────────────────────────────────────

pub struct SignatureNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> SignatureNode<'a> {
    pub fn declarations(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

// ── List / hash iterators ───────────────────────────────────────────

pub struct NodeList<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> NodeList<'a> {
    pub fn iter(&self) -> NodeListIter<'a> {
        unreachable_phase0()
    }
}

pub struct NodeListIter<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> Iterator for NodeListIter<'a> {
    type Item = Node<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        unreachable_phase0()
    }
}

pub struct RBSHash<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> RBSHash<'a> {
    pub fn iter(&self) -> RBSHashIter<'a> {
        unreachable_phase0()
    }
}

pub struct RBSHashIter<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> Iterator for RBSHashIter<'a> {
    type Item = (Node<'a>, Node<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        unreachable_phase0()
    }
}

// ── String / symbol primitives ──────────────────────────────────────

pub struct RBSString<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> RBSString<'a> {
    pub fn as_str(&self) -> &'a str {
        unreachable_phase0()
    }
}

impl fmt::Display for RBSString<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub struct SymbolNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> SymbolNode<'a> {
    pub fn as_str(&self) -> &'a str {
        unreachable_phase0()
    }
}

impl fmt::Display for SymbolNode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub struct TypeNameNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> TypeNameNode<'a> {
    pub fn name(&self) -> SymbolNode<'a> {
        unreachable_phase0()
    }
}

// ── Node enum ───────────────────────────────────────────────────────
//
// Every variant referenced by the roundhouse consumer must be present so
// exhaustive matches compile. Variants we do not parse (proc/record/
// intersection/literal beyond nil/etc.) are still declared — they will
// simply never be constructed by [`parse`].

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
    _marker: PhantomData<&'a ()>,
}

impl<'a> ClassNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        unreachable_phase0()
    }
    pub fn members(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

pub struct ModuleNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> ModuleNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        unreachable_phase0()
    }
    pub fn members(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

pub struct InterfaceNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> InterfaceNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        unreachable_phase0()
    }
    pub fn members(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

// ── Member: method definition + overload + types ────────────────────

pub struct MethodDefinitionNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> MethodDefinitionNode<'a> {
    pub fn name(&self) -> SymbolNode<'a> {
        unreachable_phase0()
    }
    pub fn overloads(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
    pub fn annotations(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

pub struct MethodDefinitionOverloadNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> MethodDefinitionOverloadNode<'a> {
    pub fn method_type(&self) -> Node<'a> {
        unreachable_phase0()
    }
}

pub struct MethodTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> MethodTypeNode<'a> {
    pub fn type_(&self) -> Node<'a> {
        unreachable_phase0()
    }
    pub fn block(&self) -> Option<Node<'a>> {
        unreachable_phase0()
    }
}

pub struct FunctionTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> FunctionTypeNode<'a> {
    pub fn required_positionals(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
    pub fn optional_positionals(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
    pub fn rest_positionals(&self) -> Option<Node<'a>> {
        unreachable_phase0()
    }
    pub fn trailing_positionals(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
    pub fn required_keywords(&self) -> RBSHash<'a> {
        unreachable_phase0()
    }
    pub fn optional_keywords(&self) -> RBSHash<'a> {
        unreachable_phase0()
    }
    pub fn rest_keywords(&self) -> Option<Node<'a>> {
        unreachable_phase0()
    }
    pub fn return_type(&self) -> Node<'a> {
        unreachable_phase0()
    }
}

pub struct FunctionParamNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> FunctionParamNode<'a> {
    pub fn name(&self) -> Option<SymbolNode<'a>> {
        unreachable_phase0()
    }
    pub fn type_(&self) -> Node<'a> {
        unreachable_phase0()
    }
}

// ── Member: include + annotation ────────────────────────────────────

pub struct IncludeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> IncludeNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        unreachable_phase0()
    }
}

pub struct AnnotationNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> AnnotationNode<'a> {
    pub fn string(&self) -> RBSString<'a> {
        unreachable_phase0()
    }
}

// ── Type nodes ──────────────────────────────────────────────────────

pub struct ClassInstanceTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> ClassInstanceTypeNode<'a> {
    pub fn name(&self) -> TypeNameNode<'a> {
        unreachable_phase0()
    }
    pub fn args(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

pub struct OptionalTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> OptionalTypeNode<'a> {
    pub fn type_(&self) -> Node<'a> {
        unreachable_phase0()
    }
}

pub struct UnionTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> UnionTypeNode<'a> {
    pub fn types(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

pub struct TupleTypeNode<'a> {
    _marker: PhantomData<&'a ()>,
}

impl<'a> TupleTypeNode<'a> {
    pub fn types(&self) -> NodeList<'a> {
        unreachable_phase0()
    }
}

// Variants the consumer matches on but the MVP does not parse. Kept as
// empty wrappers so exhaustive `match` statements still compile.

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

// ── Internal helper ─────────────────────────────────────────────────

#[cold]
#[inline(never)]
fn unreachable_phase0<T>() -> T {
    unreachable!(
        "rbs-parse Phase 0: parse() always errors so wrapper getters are \
         never reached. If this fires, the parser was constructed without \
         going through parse() — that is a bug."
    )
}
