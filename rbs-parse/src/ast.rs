//! Owned AST produced by the parser and borrowed by the [`compat`]
//! wrappers.
//!
//! The shape is deliberately flat. Variants the MVP does not parse
//! (interface declarations, proc/record/etc. types) are still declared
//! so the compat layer can name them in match arms — they will simply
//! never be constructed by the current parser.
//!
//! [`compat`]: crate::compat

#[derive(Debug, Default)]
pub(crate) struct Document {
    pub decls: Vec<Decl>,
}

#[derive(Debug)]
pub(crate) enum Decl {
    Class(ClassDecl),
    Module(ModuleDecl),
    /// Reserved; not produced by the Phase 1 parser.
    #[allow(dead_code)]
    Interface(InterfaceDecl),
}

#[derive(Debug)]
pub(crate) struct ClassDecl {
    pub name: String,
    pub members: Vec<Member>,
}

#[derive(Debug)]
pub(crate) struct ModuleDecl {
    pub name: String,
    pub members: Vec<Member>,
}

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct InterfaceDecl {
    pub name: String,
    pub members: Vec<Member>,
}

#[derive(Debug)]
pub(crate) enum Member {
    /// Nested class declaration.
    Class(ClassDecl),
    /// Nested module declaration.
    Module(ModuleDecl),
    /// Nested interface declaration. Reserved.
    #[allow(dead_code)]
    Interface(InterfaceDecl),
    MethodDef(MethodDef),
    /// Reserved; not produced by the Phase 1 parser.
    #[allow(dead_code)]
    Include(Include),
}

#[derive(Debug)]
pub(crate) struct MethodDef {
    /// Stored verbatim — `"foo"` for instance methods, `"self.foo"` for
    /// singleton methods.
    pub name: String,
    pub annotations: Vec<Annotation>,
    pub overloads: Vec<MethodOverload>,
}

#[derive(Debug)]
pub(crate) struct MethodOverload {
    pub method_type: MethodType,
}

#[derive(Debug)]
pub(crate) struct MethodType {
    pub function_type: FunctionType,
    /// Phase 2 will store a real block signature; Phase 1 only records
    /// presence.
    #[allow(dead_code)]
    pub block: Option<()>,
}

#[derive(Debug, Default)]
pub(crate) struct FunctionType {
    pub required_positionals: Vec<FunctionParam>,
    pub optional_positionals: Vec<FunctionParam>,
    pub rest_positionals: Option<FunctionParam>,
    pub trailing_positionals: Vec<FunctionParam>,
    pub required_keywords: Vec<KeywordParam>,
    pub optional_keywords: Vec<KeywordParam>,
    pub rest_keywords: Option<FunctionParam>,
    pub return_type: Type,
}

#[derive(Debug)]
pub(crate) struct FunctionParam {
    pub name: Option<String>,
    pub r#type: Type,
}

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct KeywordParam {
    pub key: String,
    pub param: FunctionParam,
}

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct Include {
    pub name: String,
}

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct Annotation {
    pub string: String,
}

#[derive(Debug, Default)]
pub(crate) enum Type {
    ClassInstance { name: String, args: Vec<Type> },
    Bool,
    Nil,
    #[default]
    Void,
    Any,
    #[allow(dead_code)]
    Optional(Box<Type>),
    #[allow(dead_code)]
    Union(Vec<Type>),
    #[allow(dead_code)]
    Tuple(Vec<Type>),
}
