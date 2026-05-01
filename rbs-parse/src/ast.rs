//! Owned AST produced by the parser and borrowed by the [`compat`]
//! wrappers.
//!
//! The shape is deliberately flat. Variants the MVP does not parse
//! (proc/record/etc. types) are still declared so the compat layer can
//! name them in match arms — they will simply never be constructed by
//! the current parser.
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
    /// Reserved; not produced by the parser.
    #[allow(dead_code)]
    Interface(InterfaceDecl),
}

#[derive(Debug)]
pub(crate) struct ClassDecl {
    pub name: String,
    /// `class C < Super` — preserved for AST integrity, not yet
    /// surfaced through the compat layer (roundhouse does not call a
    /// super_class accessor).
    #[allow(dead_code)]
    pub super_class: Option<String>,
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
    Class(ClassDecl),
    Module(ModuleDecl),
    /// Reserved; not produced by the parser.
    #[allow(dead_code)]
    Interface(InterfaceDecl),
    MethodDef(MethodDef),
    Include(Include),
}

#[derive(Debug)]
pub(crate) struct MethodDef {
    /// Stored verbatim — `"foo"`, `"self.foo"`, `"[]="`, `"name="`,
    /// `"=="`, `"valid?"`, etc.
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
    /// `Some(_)` when a `{ (...) -> T }` block was present. The block
    /// body's params and return are parsed and stored, though the
    /// only consumer (roundhouse) inspects only presence.
    pub block: Option<FunctionType>,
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
pub(crate) struct KeywordParam {
    pub key: String,
    pub param: FunctionParam,
}

#[derive(Debug)]
pub(crate) struct Include {
    pub name: String,
}

#[derive(Debug)]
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
    Optional(Box<Type>),
    Union(Vec<Type>),
    Tuple(Vec<Type>),
}
