//! Recursive-descent parser for the Phase 1 RBS subset.
//!
//! Grammar (informal):
//!
//! ```text
//! document     := decl*
//! decl         := module_decl | class_decl
//! module_decl  := MODULE UIdent member* END
//! class_decl   := CLASS UIdent member* END
//! member       := decl | method_def
//! method_def   := DEF method_name COLON method_type
//! method_name  := SELF DOT LIdent | LIdent
//! method_type  := LParen params? RParen Arrow type
//! params       := param (Comma param)*
//! param        := type LIdent?
//! type         := atomic_type Question?
//! atomic_type  := keyword_type | UIdent generic_args?
//! generic_args := LBracket type (Comma type)* RBracket
//! keyword_type := BOOL | NIL | VOID | UNTYPED
//! ```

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

impl Parser {
    fn at_eof(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|s| &s.token)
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
        // `class C < Super` — superclass clause is parsed and discarded
        // for now (Phase 2 will preserve it). Only present so the
        // common pattern in the corpus does not error.
        if matches!(self.peek(), Some(Token::Lt)) {
            self.bump();
            self.expect_uident("superclass name")?;
        }
        let members = self.parse_members_until_end()?;
        Ok(ClassDecl { name, members })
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

    // ── method definition ───────────────────────────────────────────

    fn parse_method_def(&mut self) -> Result<MethodDef, String> {
        self.expect(&Token::Def, "`def`")?;
        let name = self.parse_method_name()?;
        self.expect(&Token::Colon, "`:` after method name")?;
        let method_type = self.parse_method_type()?;
        Ok(MethodDef {
            name,
            annotations: Vec::new(),
            overloads: vec![MethodOverload { method_type }],
        })
    }

    fn parse_method_name(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(Token::Self_) => {
                self.bump();
                self.expect(&Token::Dot, "`.` after `self`")?;
                let n = self.expect_lident("method name")?;
                Ok(format!("self.{n}"))
            }
            Some(Token::LIdent(_)) => self.expect_lident("method name"),
            Some(t) => Err(format!("expected method name, got {}", describe(t))),
            None => Err("expected method name, got end of input".to_string()),
        }
    }

    fn parse_method_type(&mut self) -> Result<MethodType, String> {
        let function_type = self.parse_function_type()?;
        Ok(MethodType {
            function_type,
            block: None,
        })
    }

    fn parse_function_type(&mut self) -> Result<FunctionType, String> {
        self.expect(&Token::LParen, "`(`")?;
        let mut required_positionals = Vec::new();
        if !matches!(self.peek(), Some(Token::RParen)) {
            required_positionals.push(self.parse_function_param()?);
            while matches!(self.peek(), Some(Token::Comma)) {
                self.bump();
                required_positionals.push(self.parse_function_param()?);
            }
        }
        self.expect(&Token::RParen, "`)`")?;
        self.expect(&Token::Arrow, "`->`")?;
        let return_type = self.parse_type()?;
        Ok(FunctionType {
            required_positionals,
            return_type,
            ..FunctionType::default()
        })
    }

    fn parse_function_param(&mut self) -> Result<FunctionParam, String> {
        let r#type = self.parse_type()?;
        let name = if let Some(Token::LIdent(n)) = self.peek() {
            let n = n.clone();
            self.bump();
            Some(n)
        } else {
            None
        };
        Ok(FunctionParam { name, r#type })
    }

    // ── types ───────────────────────────────────────────────────────

    fn parse_type(&mut self) -> Result<Type, String> {
        let mut t = self.parse_atomic_type()?;
        // Postfix `?` — wrap in Optional. Not chained: `T??` is invalid.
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
                    let mut args = vec![self.parse_type()?];
                    while matches!(self.peek(), Some(Token::Comma)) {
                        self.bump();
                        args.push(self.parse_type()?);
                    }
                    self.expect(&Token::RBracket, "`]`")?;
                    args
                } else {
                    Vec::new()
                };
                Ok(Type::ClassInstance { name, args })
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
        Token::Lt => "`<`".to_string(),
        Token::Question => "`?`".to_string(),
        Token::Dot => "`.`".to_string(),
        Token::LIdent(s) => format!("`{s}`"),
        Token::UIdent(s) => format!("`{s}`"),
    }
}
