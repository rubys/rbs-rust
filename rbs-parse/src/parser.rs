//! Recursive-descent parser for the Phase 2 RBS subset.
//!
//! Grammar (informal):
//!
//! ```text
//! document      := decl*
//! decl          := module_decl | class_decl
//! module_decl   := MODULE UIdent member* END
//! class_decl    := CLASS UIdent (LT UIdent)? member* END
//! member        := decl | include_member | annotated_method | method_def
//! include_member := INCLUDE UIdent
//! annotated_method := annotation+ method_def
//! annotation    := PercentA LBrace LIdent RBrace
//! method_def    := DEF method_name COLON method_types
//! method_name   := (SELF DOT)? raw_name
//! raw_name      := LBRACKET RBRACKET (EQ)?
//!                | EQ EQ
//!                | LIdent (QUESTION | BANG | EQ)?
//! method_types  := method_type (PIPE method_type)*
//! method_type   := (LPAREN params? RPAREN)? block? ARROW type
//! block         := LBRACE LPAREN params? RPAREN ARROW type RBRACE
//! params        := param (COMMA param)*
//! param         := opt_kw | rest_kw | req_kw | opt_pos | rest_pos | req_pos
//! opt_kw        := QUESTION LIdent COLON type_or_union [LIdent]
//! req_kw        := LIdent COLON type_or_union [LIdent]
//! rest_kw       := STARSTAR type_or_union [LIdent]
//! opt_pos       := QUESTION type_or_union [LIdent]
//! rest_pos      := STAR type_or_union [LIdent]
//! req_pos       := type_or_union [LIdent]
//! type_or_union := type ((PIPE !LPAREN) type)*
//! type          := atomic (QUESTION)?
//! atomic        := keyword_type | UIdent generic_args? | tuple
//! generic_args  := LBRACKET type_or_union (COMMA type_or_union)* RBRACKET
//! tuple         := LBRACKET (type_or_union (COMMA type_or_union)*)? RBRACKET
//! keyword_type  := BOOL | NIL | VOID | UNTYPED
//! ```
//!
//! Disambiguations:
//!
//! * `?` LIdent `:` → optional keyword; otherwise `?` … is an optional
//!   positional.
//! * LIdent `:` (at param start) → required keyword; otherwise the
//!   required-positional path expects a UIdent type.
//! * In `type_or_union`, a `|` followed by `(` is a method-overload
//!   boundary, not a union extension. This lets `() -> A | (B) -> C`
//!   parse as two overloads while `(A | B) -> C` and `() -> A | B`
//!   parse with unions.

use crate::ast::*;
use crate::lexer::{Spanned, Token};

pub(crate) fn parse_document(tokens: Vec<Spanned>) -> Result<Document, String> {
    let mut p = Parser { tokens, pos: 0 };
    let mut decls = Vec::new();
    while !p.at_eof() {
        decls.push(p.parse_decl()?);
    }
    Ok(Document { decls })
}

struct Parser {
    tokens: Vec<Spanned>,
    pos: usize,
}

enum ParamSlot {
    Required(FunctionParam),
    Optional(FunctionParam),
    RestPos(FunctionParam),
    RequiredKw(KeywordParam),
    OptionalKw(KeywordParam),
    RestKw(FunctionParam),
}

impl Parser {
    fn at_eof(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|s| &s.token)
    }

    fn peek_n(&self, n: usize) -> Option<&Token> {
        self.tokens.get(self.pos + n).map(|s| &s.token)
    }

    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t.map(|s| s.token)
    }

    fn expect(&mut self, want: &Token, what: &str) -> Result<(), String> {
        match self.peek() {
            Some(t) if t == want => {
                self.bump();
                Ok(())
            }
            Some(t) => Err(format!("expected {what}, got {}", describe(t))),
            None => Err(format!("expected {what}, got end of input")),
        }
    }

    // ── declarations ────────────────────────────────────────────────

    fn parse_decl(&mut self) -> Result<Decl, String> {
        match self.peek() {
            Some(Token::Module) => self.parse_module().map(Decl::Module),
            Some(Token::Class) => self.parse_class().map(Decl::Class),
            Some(t) => Err(format!(
                "expected `module` or `class`, got {}",
                describe(t)
            )),
            None => Err("expected `module` or `class`, got end of input".to_string()),
        }
    }

    fn parse_module(&mut self) -> Result<ModuleDecl, String> {
        self.expect(&Token::Module, "`module`")?;
        let name = self.expect_uident("module name")?;
        let members = self.parse_members_until_end()?;
        Ok(ModuleDecl { name, members })
    }

    fn parse_class(&mut self) -> Result<ClassDecl, String> {
        self.expect(&Token::Class, "`class`")?;
        let name = self.expect_uident("class name")?;
        let super_class = if matches!(self.peek(), Some(Token::Lt)) {
            self.bump();
            Some(self.expect_uident("superclass name")?)
        } else {
            None
        };
        let members = self.parse_members_until_end()?;
        Ok(ClassDecl {
            name,
            super_class,
            members,
        })
    }

    fn parse_members_until_end(&mut self) -> Result<Vec<Member>, String> {
        let mut out = Vec::new();
        loop {
            match self.peek() {
                Some(Token::End) => {
                    self.bump();
                    return Ok(out);
                }
                Some(Token::Module) => out.push(Member::Module(self.parse_module()?)),
                Some(Token::Class) => out.push(Member::Class(self.parse_class()?)),
                Some(Token::Include) => out.push(Member::Include(self.parse_include()?)),
                Some(Token::PercentA) => {
                    let mut annotations = Vec::new();
                    while matches!(self.peek(), Some(Token::PercentA)) {
                        annotations.push(self.parse_annotation()?);
                    }
                    if !matches!(self.peek(), Some(Token::Def)) {
                        return Err(format!(
                            "expected `def` after annotations, got {}",
                            self.peek()
                                .map(describe)
                                .unwrap_or_else(|| "end of input".to_string())
                        ));
                    }
                    let mut md = self.parse_method_def()?;
                    md.annotations = annotations;
                    out.push(Member::MethodDef(md));
                }
                Some(Token::Def) => out.push(Member::MethodDef(self.parse_method_def()?)),
                Some(t) => {
                    return Err(format!(
                        "expected member or `end`, got {}",
                        describe(t)
                    ));
                }
                None => return Err("expected `end`, got end of input".to_string()),
            }
        }
    }

    fn parse_include(&mut self) -> Result<Include, String> {
        self.expect(&Token::Include, "`include`")?;
        let name = self.expect_uident("included name")?;
        Ok(Include { name })
    }

    fn parse_annotation(&mut self) -> Result<Annotation, String> {
        self.expect(&Token::PercentA, "`%a`")?;
        self.expect(&Token::LBrace, "`{` after `%a`")?;
        let body = self.expect_lident("annotation text")?;
        self.expect(&Token::RBrace, "`}` after annotation text")?;
        Ok(Annotation { string: body })
    }

    // ── method definition ───────────────────────────────────────────

    fn parse_method_def(&mut self) -> Result<MethodDef, String> {
        self.expect(&Token::Def, "`def`")?;
        let name = self.parse_method_name()?;
        // The FFI ruby-rbs crate exposes the bare method name (e.g.
        // `pluralize`) and distinguishes singleton-vs-instance via a
        // separate `kind()` API. We follow the same convention so
        // downstream lookup by Ruby method name matches. The `self.`
        // distinction is dropped (not yet surfaced); tracking it can
        // be added later if a consumer needs it.
        let name = name
            .strip_prefix("self.")
            .map(|s| s.to_string())
            .unwrap_or(name);
        self.expect(&Token::Colon, "`:` after method name")?;
        let mut overloads = vec![MethodOverload {
            method_type: self.parse_method_type()?,
        }];
        while matches!(self.peek(), Some(Token::Pipe)) {
            self.bump();
            overloads.push(MethodOverload {
                method_type: self.parse_method_type()?,
            });
        }
        Ok(MethodDef {
            name,
            annotations: Vec::new(),
            overloads,
        })
    }

    fn parse_method_name(&mut self) -> Result<String, String> {
        let prefix = if matches!(self.peek(), Some(Token::Self_)) {
            self.bump();
            self.expect(&Token::Dot, "`.` after `self`")?;
            "self."
        } else {
            ""
        };

        let raw = match self.peek() {
            Some(Token::LBracket) => {
                self.bump();
                self.expect(&Token::RBracket, "`]`")?;
                if matches!(self.peek(), Some(Token::Eq)) {
                    self.bump();
                    "[]=".to_string()
                } else {
                    "[]".to_string()
                }
            }
            Some(Token::Eq) => {
                self.bump();
                self.expect(&Token::Eq, "`=` to complete `==`")?;
                "==".to_string()
            }
            Some(Token::LIdent(_)) => {
                let base = self.expect_lident("method name")?;
                match self.peek() {
                    Some(Token::Question) => {
                        self.bump();
                        format!("{base}?")
                    }
                    Some(Token::Bang) => {
                        self.bump();
                        format!("{base}!")
                    }
                    Some(Token::Eq) => {
                        self.bump();
                        format!("{base}=")
                    }
                    _ => base,
                }
            }
            Some(t) => return Err(format!("expected method name, got {}", describe(t))),
            None => return Err("expected method name, got end of input".to_string()),
        };

        Ok(format!("{prefix}{raw}"))
    }

    fn parse_method_type(&mut self) -> Result<MethodType, String> {
        let mut function_type = FunctionType::default();

        if matches!(self.peek(), Some(Token::LParen)) {
            self.bump();
            self.parse_params_into(&mut function_type)?;
            self.expect(&Token::RParen, "`)`")?;
        }

        let block = if matches!(self.peek(), Some(Token::LBrace)) {
            self.bump();
            self.expect(&Token::LParen, "`(` to start block params")?;
            let mut block_ft = FunctionType::default();
            self.parse_params_into(&mut block_ft)?;
            self.expect(&Token::RParen, "`)` to close block params")?;
            self.expect(&Token::Arrow, "`->` in block signature")?;
            block_ft.return_type = self.parse_type_or_union()?;
            self.expect(&Token::RBrace, "`}` to close block")?;
            Some(block_ft)
        } else {
            None
        };

        self.expect(&Token::Arrow, "`->`")?;
        function_type.return_type = self.parse_type_or_union()?;
        Ok(MethodType {
            function_type,
            block,
        })
    }

    fn parse_params_into(&mut self, ft: &mut FunctionType) -> Result<(), String> {
        if matches!(self.peek(), Some(Token::RParen)) {
            return Ok(());
        }
        loop {
            let slot = self.parse_param()?;
            match slot {
                ParamSlot::Required(p) => {
                    if ft.rest_positionals.is_some() {
                        ft.trailing_positionals.push(p);
                    } else {
                        ft.required_positionals.push(p);
                    }
                }
                ParamSlot::Optional(p) => ft.optional_positionals.push(p),
                ParamSlot::RestPos(p) => {
                    if ft.rest_positionals.is_some() {
                        return Err("multiple `*` rest positional parameters".to_string());
                    }
                    ft.rest_positionals = Some(p);
                }
                ParamSlot::RequiredKw(kw) => ft.required_keywords.push(kw),
                ParamSlot::OptionalKw(kw) => ft.optional_keywords.push(kw),
                ParamSlot::RestKw(p) => {
                    if ft.rest_keywords.is_some() {
                        return Err("multiple `**` rest keyword parameters".to_string());
                    }
                    ft.rest_keywords = Some(p);
                }
            }
            if matches!(self.peek(), Some(Token::Comma)) {
                self.bump();
            } else {
                break;
            }
        }
        Ok(())
    }

    fn parse_param(&mut self) -> Result<ParamSlot, String> {
        match self.peek() {
            Some(Token::Question) => {
                // `?` LIdent `:` → optional keyword
                if matches!(self.peek_n(1), Some(Token::LIdent(_)))
                    && matches!(self.peek_n(2), Some(Token::Colon))
                {
                    self.bump();
                    let key = self.expect_lident("keyword name")?;
                    self.expect(&Token::Colon, "`:` after keyword name")?;
                    let r#type = self.parse_type_or_union()?;
                    let name = self.maybe_lident();
                    Ok(ParamSlot::OptionalKw(KeywordParam {
                        key,
                        param: FunctionParam { name, r#type },
                    }))
                } else {
                    self.bump();
                    let r#type = self.parse_type_or_union()?;
                    let name = self.maybe_lident();
                    Ok(ParamSlot::Optional(FunctionParam { name, r#type }))
                }
            }
            Some(Token::Star) => {
                self.bump();
                let r#type = self.parse_type_or_union()?;
                let name = self.maybe_lident();
                Ok(ParamSlot::RestPos(FunctionParam { name, r#type }))
            }
            Some(Token::StarStar) => {
                self.bump();
                let r#type = self.parse_type_or_union()?;
                let name = self.maybe_lident();
                Ok(ParamSlot::RestKw(FunctionParam { name, r#type }))
            }
            Some(Token::LIdent(_)) if matches!(self.peek_n(1), Some(Token::Colon)) => {
                let key = self.expect_lident("keyword name")?;
                self.expect(&Token::Colon, "`:`")?;
                let r#type = self.parse_type_or_union()?;
                let name = self.maybe_lident();
                Ok(ParamSlot::RequiredKw(KeywordParam {
                    key,
                    param: FunctionParam { name, r#type },
                }))
            }
            _ => {
                let r#type = self.parse_type_or_union()?;
                let name = self.maybe_lident();
                Ok(ParamSlot::Required(FunctionParam { name, r#type }))
            }
        }
    }

    fn maybe_lident(&mut self) -> Option<String> {
        if let Some(Token::LIdent(s)) = self.peek() {
            let s = s.clone();
            self.bump();
            Some(s)
        } else {
            None
        }
    }

    // ── types ───────────────────────────────────────────────────────

    fn parse_type_or_union(&mut self) -> Result<Type, String> {
        let mut t = self.parse_type()?;
        loop {
            if !matches!(self.peek(), Some(Token::Pipe)) {
                break;
            }
            // A `|` followed by `(` is a method-overload boundary
            // (handled at the outer `method_types` level), not a union
            // extension.
            if matches!(self.peek_n(1), Some(Token::LParen)) {
                break;
            }
            self.bump();
            let next = self.parse_type()?;
            t = match t {
                Type::Union(mut variants) => {
                    variants.push(next);
                    Type::Union(variants)
                }
                other => Type::Union(vec![other, next]),
            };
        }
        Ok(t)
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        let mut t = self.parse_atomic_type()?;
        if matches!(self.peek(), Some(Token::Question)) {
            self.bump();
            t = Type::Optional(Box::new(t));
        }
        Ok(t)
    }

    fn parse_atomic_type(&mut self) -> Result<Type, String> {
        match self.peek() {
            Some(Token::Bool) => {
                self.bump();
                Ok(Type::Bool)
            }
            Some(Token::Nil) => {
                self.bump();
                Ok(Type::Nil)
            }
            Some(Token::Void) => {
                self.bump();
                Ok(Type::Void)
            }
            Some(Token::Untyped) => {
                self.bump();
                Ok(Type::Any)
            }
            Some(Token::UIdent(_)) => {
                let name = self.expect_uident("type name")?;
                let args = if matches!(self.peek(), Some(Token::LBracket)) {
                    self.bump();
                    let mut args = vec![self.parse_type_or_union()?];
                    while matches!(self.peek(), Some(Token::Comma)) {
                        self.bump();
                        args.push(self.parse_type_or_union()?);
                    }
                    self.expect(&Token::RBracket, "`]`")?;
                    args
                } else {
                    Vec::new()
                };
                Ok(Type::ClassInstance { name, args })
            }
            Some(Token::LBracket) => {
                self.bump();
                let mut elems = Vec::new();
                if !matches!(self.peek(), Some(Token::RBracket)) {
                    elems.push(self.parse_type_or_union()?);
                    while matches!(self.peek(), Some(Token::Comma)) {
                        self.bump();
                        elems.push(self.parse_type_or_union()?);
                    }
                }
                self.expect(&Token::RBracket, "`]`")?;
                Ok(Type::Tuple(elems))
            }
            Some(t) => Err(format!("expected type, got {}", describe(t))),
            None => Err("expected type, got end of input".to_string()),
        }
    }

    // ── identifier helpers ──────────────────────────────────────────

    fn expect_uident(&mut self, what: &str) -> Result<String, String> {
        match self.bump() {
            Some(Token::UIdent(s)) => Ok(s),
            Some(t) => Err(format!("expected {what}, got {}", describe(&t))),
            None => Err(format!("expected {what}, got end of input")),
        }
    }

    fn expect_lident(&mut self, what: &str) -> Result<String, String> {
        match self.bump() {
            Some(Token::LIdent(s)) => Ok(s),
            Some(t) => Err(format!("expected {what}, got {}", describe(&t))),
            None => Err(format!("expected {what}, got end of input")),
        }
    }
}

fn describe(t: &Token) -> String {
    match t {
        Token::Class => "`class`".to_string(),
        Token::Module => "`module`".to_string(),
        Token::Interface => "`interface`".to_string(),
        Token::End => "`end`".to_string(),
        Token::Def => "`def`".to_string(),
        Token::Self_ => "`self`".to_string(),
        Token::Bool => "`bool`".to_string(),
        Token::Nil => "`nil`".to_string(),
        Token::Void => "`void`".to_string(),
        Token::Untyped => "`untyped`".to_string(),
        Token::Include => "`include`".to_string(),
        Token::Colon => "`:`".to_string(),
        Token::Comma => "`,`".to_string(),
        Token::Arrow => "`->`".to_string(),
        Token::LParen => "`(`".to_string(),
        Token::RParen => "`)`".to_string(),
        Token::LBracket => "`[`".to_string(),
        Token::RBracket => "`]`".to_string(),
        Token::LBrace => "`{`".to_string(),
        Token::RBrace => "`}`".to_string(),
        Token::Lt => "`<`".to_string(),
        Token::Question => "`?`".to_string(),
        Token::Dot => "`.`".to_string(),
        Token::Eq => "`=`".to_string(),
        Token::Bang => "`!`".to_string(),
        Token::Pipe => "`|`".to_string(),
        Token::Star => "`*`".to_string(),
        Token::StarStar => "`**`".to_string(),
        Token::PercentA => "`%a`".to_string(),
        Token::LIdent(s) => format!("`{s}`"),
        Token::UIdent(s) => format!("`{s}`"),
    }
}
