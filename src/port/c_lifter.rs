//! Deterministic C / fixed-point front end and `.cy` lifter.
//!
//! The accepted language is deliberately small and fully specified:
//!
//! * scalar integer types (`int64_t`, `long`, `int`, their unsigned
//!   forms, `size_t`, …) — all lower to 64-bit two's-complement words;
//! * `#define NAME <integer>` constants and `static const` scalars;
//! * `typedef struct { … } Name;` of scalar fields, pass-by-value;
//! * scalar and struct parameters, scalar and struct returns;
//! * fixed-size local arrays with constant, in-range indexing;
//! * `+ - * / %`, bitwise `& | ^ ~`, `<< >>`, calls to the rotate
//!   intrinsics `rotl64`/`rotr64`;
//! * `if`/`else`, canonical counted `for` loops, `break`, `return`;
//! * compound assignments.
//!
//! Everything else — pointers, heap allocation, floats, varargs,
//! `switch`, `goto`, preprocessor conditionals, unbounded loops — is a
//! diagnostic. The importer never guesses.
//!
//! Semantics are the C semantics that a legacy binary actually exhibits
//! when built with `-fwrapv`: wrapping `+ - *`, C truncating division,
//! arithmetic `>>` on signed values and logical `>>` on unsigned ones.
//! `port` verifies the model against the real binary, so the model is
//! never trusted on its own.

use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------------
// AST
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CType {
    I64,
    U64,
    Void,
    Struct(String),
}

impl CType {
    pub fn is_scalar(&self) -> bool {
        matches!(self, CType::I64 | CType::U64)
    }
    pub fn show(&self) -> String {
        match self {
            CType::I64 => "i64".into(),
            CType::U64 => "u64".into(),
            CType::Void => "void".into(),
            CType::Struct(n) => n.clone(),
        }
    }
    pub fn cy(&self) -> String {
        match self {
            CType::Void => "i64".into(),
            CType::Struct(n) => n.clone(),
            _ => "i64".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct CField {
    pub name: String,
    pub ty: CType,
    pub secret: bool,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct CStruct {
    pub name: String,
    pub fields: Vec<CField>,
    pub secret: bool,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct CParam {
    pub name: String,
    pub ty: CType,
    pub secret: bool,
    pub line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CAssignOp {
    Set,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CUnOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CBinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl CBinOp {
    pub fn is_cmp(self) -> bool {
        matches!(
            self,
            CBinOp::Eq | CBinOp::Ne | CBinOp::Lt | CBinOp::Le | CBinOp::Gt | CBinOp::Ge
        )
    }
    pub fn is_logic(self) -> bool {
        matches!(self, CBinOp::And | CBinOp::Or)
    }
}

#[derive(Clone, Debug)]
pub enum CLValue {
    Var(String),
    Field(Box<CLValue>, String),
    Index(Box<CLValue>, Box<CExpr>),
}

#[derive(Clone, Debug)]
pub struct CExpr {
    pub id: usize,
    pub kind: CExprKind,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum CExprKind {
    Int(i64),
    Ident(String),
    Field(Box<CExpr>, String),
    Index(Box<CExpr>, Box<CExpr>),
    Call(String, Vec<CExpr>),
    Unary(CUnOp, Box<CExpr>),
    Binary(CBinOp, Box<CExpr>, Box<CExpr>),
    Assign(Box<CLValue>, CAssignOp, Box<CExpr>),
    Ternary(Box<CExpr>, Box<CExpr>, Box<CExpr>),
    Cast(CType, Box<CExpr>),
    /// `x++` / `x--`; lowered as a compound assignment statement.
    PostInc(Box<CExpr>, i64),
}

#[derive(Clone, Debug)]
pub enum CInit {
    Expr(CExpr),
    List(Vec<CExpr>),
}

#[derive(Clone, Debug)]
pub struct CDecl {
    pub ty: CType,
    pub name: String,
    pub secret: bool,
    pub array: Option<usize>,
    pub init: Option<CInit>,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum CStmt {
    Decl(CDecl),
    Assign {
        target: CLValue,
        op: CAssignOp,
        expr: CExpr,
        line: usize,
    },
    If {
        cond: CExpr,
        then: Vec<CStmt>,
        els: Vec<CStmt>,
        line: usize,
    },
    For {
        init: Box<CStmt>,
        cond: CExpr,
        step: Box<CStmt>,
        body: Vec<CStmt>,
        line: usize,
    },
    While {
        cond: CExpr,
        body: Vec<CStmt>,
        line: usize,
    },
    Return(Option<CExpr>, usize),
    Break(usize),
    #[allow(dead_code)]
    Continue(usize),
    Expr(CExpr),
    Block(Vec<CStmt>),
}

#[derive(Clone, Debug)]
pub struct CFunc {
    pub name: String,
    pub params: Vec<CParam>,
    pub ret: CType,
    pub body: Vec<CStmt>,
    pub declassify: bool,
    pub line: usize,
}

#[derive(Clone, Debug, Default)]
pub struct CProgram {
    pub structs: BTreeMap<String, CStruct>,
    #[allow(dead_code)]
    pub typedefs: BTreeMap<String, CType>,
    pub consts: BTreeMap<String, i64>,
    pub funcs: Vec<CFunc>,
    /// policy directives copied verbatim from comments (`@secret param:k`,
    /// `@declassify f`, `@sink f`, …)
    pub directives: Vec<String>,
}

impl CProgram {
    pub fn field_type(&self, s: &str, f: &str) -> Option<CType> {
        self.structs
            .get(s)
            .and_then(|st| st.fields.iter().find(|x| x.name == f))
            .map(|x| x.ty.clone())
    }
    pub fn func(&self, name: &str) -> Option<&CFunc> {
        self.funcs.iter().find(|f| f.name == name)
    }
}

// ---------------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Int(i64),
    Ident(String),
    Punct(String),
    /// a comment directive — the text after `@`, e.g. `secret param:key`
    Directive(String),
    Eof,
}

#[derive(Clone, Debug)]
struct Token {
    tok: Tok,
    line: usize,
}

struct Lexer {
    c: Vec<char>,
    i: usize,
    line: usize,
}

impl Lexer {
    fn new(src: &str) -> Self {
        Self {
            c: src.chars().collect(),
            i: 0,
            line: 1,
        }
    }
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.i += 1;
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }
    fn starts_with(&self, s: &str) -> bool {
        let mut j = self.i;
        for ch in s.chars() {
            if self.c.get(j).copied() != Some(ch) {
                return false;
            }
            j += 1;
        }
        true
    }

    fn block_comment(&mut self, out: &mut Vec<Token>) -> Result<(), String> {
        self.bump();
        self.bump();
        let start = self.line;
        let mut text = String::new();
        loop {
            if self.starts_with("*/") {
                self.bump();
                self.bump();
                break;
            }
            match self.bump() {
                Some(ch) => text.push(ch),
                None => return Err(format!("line {start}: unterminated block comment")),
            }
        }
        self.annotation(&text, start, out);
        Ok(())
    }

    fn line_comment(&mut self, out: &mut Vec<Token>) {
        let start = self.line;
        self.bump();
        self.bump();
        let mut text = String::new();
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            text.push(ch);
            self.bump();
        }
        self.annotation(&text, start, out);
    }

    fn annotation(&self, text: &str, line: usize, out: &mut Vec<Token>) {
        let t = text.trim();
        if let Some(rest) = t.strip_prefix('@') {
            out.push(Token {
                tok: Tok::Directive(rest.trim().to_string()),
                line,
            });
        }
    }

    fn number(&mut self) -> Result<i64, String> {
        let start = self.line;
        let mut s = String::new();
        if self.starts_with("0x") || self.starts_with("0X") {
            self.bump();
            self.bump();
            while let Some(ch) = self.peek() {
                if ch.is_ascii_hexdigit() {
                    s.push(ch);
                    self.bump();
                } else {
                    break;
                }
            }
            if s.is_empty() {
                return Err(format!("line {start}: malformed hex literal"));
            }
            let n = u64::from_str_radix(&s, 16)
                .map_err(|_| format!("line {start}: hex literal overflows 64 bits"))?;
            // suffixes
            self.suffix();
            return Ok(n as i64);
        }
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                s.push(ch);
                self.bump();
            } else if ch == '.' {
                return Err(format!(
                    "line {start}: floating-point literals are not in the deterministic subset"
                ));
            } else {
                break;
            }
        }
        if s.is_empty() {
            return Err(format!("line {start}: expected a number"));
        }
        // C octal: a leading 0 followed by digits is base 8. Parsing it
        // as decimal would silently change the value.
        let n: u64 = if s.len() > 1 && s.starts_with('0') {
            if s.chars().any(|c| c == '8' || c == '9') {
                return Err(format!(
                    "line {start}: `{s}` is not a valid octal literal — write decimal or hex"
                ));
            }
            u64::from_str_radix(&s[1..], 8)
                .map_err(|_| format!("line {start}: octal literal overflows 64 bits"))?
        } else {
            s.parse()
                .map_err(|_| format!("line {start}: integer literal overflows 64 bits"))?
        };
        self.suffix();
        Ok(n as i64)
    }

    fn suffix(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == 'u' || ch == 'U' || ch == 'l' || ch == 'L' {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn punct(&mut self) -> String {
        for p in [
            "<<=", ">>=", "->", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<",
            ">>", "<=", ">=", "==", "!=", "&&", "||", "##", "...",
        ] {
            if self.starts_with(p) {
                for _ in 0..p.chars().count() {
                    self.bump();
                }
                return p.to_string();
            }
        }
        let ch = self.bump().unwrap();
        ch.to_string()
    }
}

fn lex(src: &str) -> Result<(Vec<Token>, BTreeMap<String, i64>), String> {
    let mut lx = Lexer::new(src);
    let mut out = Vec::new();
    let mut defines = BTreeMap::new();
    while let Some(ch) = lx.peek() {
        if ch == '\n' || ch.is_whitespace() {
            lx.bump();
            continue;
        }
        // At the start of a line, a `#` is a preprocessor directive.
        if ch == '#' {
            let line = lx.line;
            // Parse `#define NAME <int>` inline so the constant is known
            // before the rest of the file is tokenised.
            lx.bump();
            let mut rest = String::new();
            while let Some(c) = lx.peek() {
                if c == '\n' {
                    break;
                }
                rest.push(c);
                lx.bump();
            }
            let rest = rest.trim();
            let (word, body) = match rest.split_once(char::is_whitespace) {
                Some((a, b)) => (a, b.trim()),
                None => (rest, ""),
            };
            match word {
                "define" => {
                    if body.contains('(') && body.split_whitespace().next().map(|n| n.contains('(')).unwrap_or(false) {
                        return Err(format!(
                            "line {line}: function-like macros are not in the deterministic subset"
                        ));
                    }
                    let mut it = body.split_whitespace();
                    let name = it.next().unwrap_or("");
                    let val = it.next().unwrap_or("");
                    if name.is_empty() || val.is_empty() || it.next().is_some() {
                        return Err(format!(
                            "line {line}: `#define` must be `#define NAME <integer>`"
                        ));
                    }
                    let v = parse_int_literal(val)
                        .ok_or_else(|| format!("line {line}: `#define {name}` needs an integer"))?;
                    defines.insert(name.to_string(), v);
                }
                "include" | "pragma" | "line" | "undef" | "" => {}
                "if" | "ifdef" | "ifndef" | "else" | "elif" | "endif" => {
                    return Err(format!(
                        "line {line}: preprocessor conditionals are not in the deterministic subset — preprocess the file first"
                    ))
                }
                _ => {
                    return Err(format!(
                        "line {line}: unsupported preprocessor directive `#{word}`"
                    ))
                }
            }
            continue;
        }
        if lx.starts_with("//") {
            lx.line_comment(&mut out);
            continue;
        }
        if lx.starts_with("/*") {
            lx.block_comment(&mut out)?;
            continue;
        }
        let line = lx.line;
        if ch.is_ascii_digit() {
            let n = lx.number()?;
            out.push(Token {
                tok: Tok::Int(n),
                line,
            });
            continue;
        }
        if ch == '_' || ch.is_ascii_alphabetic() {
            let mut s = String::new();
            while let Some(c) = lx.peek() {
                if c == '_' || c.is_ascii_alphanumeric() {
                    s.push(c);
                    lx.bump();
                } else {
                    break;
                }
            }
            out.push(Token {
                tok: Tok::Ident(s),
                line,
            });
            continue;
        }
        if ch == '"' || ch == '\'' {
            return Err(format!(
                "line {line}: string and character literals are not in the deterministic subset"
            ));
        }
        let p = lx.punct();
        out.push(Token {
            tok: Tok::Punct(p),
            line,
        });
    }
    out.push(Token {
        tok: Tok::Eof,
        line: lx.line,
    });
    Ok((out, defines))
}

fn parse_int_literal(s: &str) -> Option<i64> {
    let t = s.trim();
    let t = t.trim_end_matches(|c: char| c == 'u' || c == 'U' || c == 'l' || c == 'L');
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok().map(|v| v as i64)
    } else {
        t.parse::<u64>().ok().map(|v| v as i64)
    }
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

/// The deterministic subset is 64-bit integer C (LP64): the word model,
/// the oracle and the host VM all agree on 64 bits. Narrower types are a
/// diagnostic rather than a silent widening — width changes overflow and
/// shift behaviour, and the importer never guesses.
const SCALAR_TYPES: &[&str] = &[
    "int64_t",
    "uint64_t",
    "intptr_t",
    "uintptr_t",
    "size_t",
    "ssize_t",
    "long",
];

const NARROW_TYPES: &[&str] = &[
    "int32_t",
    "uint32_t",
    "int16_t",
    "uint16_t",
    "int8_t",
    "uint8_t",
    "int",
    "short",
    "char",
    "unsigned",
    "signed",
];

struct Parser {
    t: Vec<Token>,
    p: usize,
    structs: BTreeMap<String, CStruct>,
    typedefs: BTreeMap<String, CType>,
    consts: BTreeMap<String, i64>,
    funcs: Vec<CFunc>,
    directives: Vec<String>,
    next_id: usize,
    pending_secret: bool,
    pending_declassify: bool,
}

impl Parser {
    fn new(t: Vec<Token>, defines: BTreeMap<String, i64>) -> Self {
        Self {
            t,
            p: 0,
            structs: BTreeMap::new(),
            typedefs: BTreeMap::new(),
            consts: defines,
            funcs: Vec::new(),
            directives: Vec::new(),
            next_id: 0,
            pending_secret: false,
            pending_declassify: false,
        }
    }
    /// Consume a directive token. Bare `@secret` / `@declassify` mark the
    /// next declaration; anything with a selector is a policy line that
    /// rides through to the generated file verbatim.
    fn directive(&mut self) {
        let Tok::Directive(d) = self.bump() else {
            return;
        };
        let d = d.trim().to_string();
        match d.as_str() {
            "secret" => self.pending_secret = true,
            "declassify" => self.pending_declassify = true,
            _ => self.directives.push(d),
        }
    }
    fn line(&self) -> usize {
        self.t.get(self.p).map(|t| t.line).unwrap_or(0)
    }
    fn peek(&self) -> &Tok {
        &self.t[self.p.min(self.t.len() - 1)].tok
    }
    fn tok(&self, k: usize) -> &Tok {
        &self.t[(self.p + k).min(self.t.len() - 1)].tok
    }
    fn bump(&mut self) -> Tok {
        let t = self.t[self.p.min(self.t.len() - 1)].tok.clone();
        if self.p < self.t.len() {
            self.p += 1;
        }
        t
    }
    fn is_punct(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Punct(p) if p == s)
    }
    fn is_ident(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Ident(x) if x == s)
    }
    fn eat_punct(&mut self, s: &str) -> bool {
        if self.is_punct(s) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn eat_ident(&mut self, s: &str) -> bool {
        if self.is_ident(s) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn expect_punct(&mut self, s: &str) -> Result<(), String> {
        if self.eat_punct(s) {
            Ok(())
        } else {
            Err(format!("line {}: expected `{s}`, found {:?}", self.line(), self.peek()))
        }
    }
    fn expect_ident(&mut self) -> Result<(String, usize), String> {
        let line = self.line();
        match self.bump() {
            Tok::Ident(s) => Ok((s, line)),
            other => Err(format!("line {line}: expected an identifier, found {other:?}")),
        }
    }
    fn new_expr(&mut self, kind: CExprKind, line: usize) -> CExpr {
        let id = self.next_id;
        self.next_id += 1;
        CExpr { id, kind, line }
    }

    fn is_type_start(&self, k: usize) -> bool {
        match self.tok(k) {
            Tok::Ident(s) => {
                s == "const"
                    || s == "static"
                    || s == "inline"
                    || s == "extern"
                    || s == "register"
                    || s == "volatile"
                    || s == "struct"
                    || s == "unsigned"
                    || s == "signed"
                    || SCALAR_TYPES.contains(&s.as_str())
                    || NARROW_TYPES.contains(&s.as_str())
                    || self.typedefs.contains_key(s)
            }
            _ => false,
        }
    }

    fn parse_type(&mut self) -> Result<CType, String> {
        while matches!(
            self.peek(),
            Tok::Ident(s) if matches!(
                s.as_str(),
                "const" | "static" | "inline" | "extern" | "register" | "volatile"
            )
        ) {
            self.bump();
        }
        if self.eat_ident("struct") {
            let (name, line) = self.expect_ident()?;
            if !self.structs.contains_key(&name) {
                return Err(format!("line {line}: unknown struct `{name}`"));
            }
            return Ok(CType::Struct(name));
        }
        if self.eat_ident("unsigned") {
            let mut long = false;
            while matches!(
                self.peek(),
                Tok::Ident(s) if s == "long" || s == "int"
            ) {
                if self.is_ident("long") {
                    long = true;
                }
                self.bump();
            }
            if !long {
                return Err(
                    "line: bare `unsigned` is 32-bit on LP64 — use `uint64_t` or `unsigned long`"
                        .into(),
                );
            }
            return Ok(CType::U64);
        }
        if self.eat_ident("signed") {
            let mut long = false;
            while matches!(
                self.peek(),
                Tok::Ident(s) if s == "long" || s == "int"
            ) {
                if self.is_ident("long") {
                    long = true;
                }
                self.bump();
            }
            if !long {
                return Err(
                    "line: bare `signed` is 32-bit on LP64 — use `int64_t` or `signed long`"
                        .into(),
                );
            }
            return Ok(CType::I64);
        }
        if self.eat_ident("void") {
            return Ok(CType::Void);
        }
        let (name, line) = self.expect_ident()?;
        if let Some(t) = self.typedefs.get(&name) {
            return Ok(t.clone());
        }
        match name.as_str() {
            "uint64_t" | "uintptr_t" | "size_t" => Ok(CType::U64),
            "int64_t" | "intptr_t" | "ssize_t" => Ok(CType::I64),
            "long" => {
                // `long long` is the same 64-bit word on LP64.
                self.eat_ident("long");
                Ok(CType::I64)
            }
            other if NARROW_TYPES.contains(&other) => Err(format!(
                "line {line}: `{other}` is narrower than 64 bits — the deterministic subset is 64-bit integer C (use `int64_t`/`uint64_t`)"
            )),
            _ => Err(format!(
                "line {line}: `{name}` is not a supported deterministic type"
            )),
        }
    }

    fn parse_program(&mut self) -> Result<CProgram, String> {
        while !matches!(self.peek(), Tok::Eof) {
            if matches!(self.peek(), Tok::Directive(_)) {
                self.directive();
                continue;
            }
            if self.eat_ident("typedef") {
                self.parse_typedef()?;
                continue;
            }
            if self.is_ident("struct") && matches!(self.tok(2), Tok::Ident(_)) {
                self.parse_struct_def()?;
                continue;
            }
            self.parse_global_or_fn()?;
        }
        Ok(CProgram {
            structs: std::mem::take(&mut self.structs),
            typedefs: std::mem::take(&mut self.typedefs),
            consts: std::mem::take(&mut self.consts),
            funcs: std::mem::take(&mut self.funcs),
            directives: std::mem::take(&mut self.directives),
        })
    }

    fn parse_typedef(&mut self) -> Result<(), String> {
        let line = self.line();
        if self.eat_ident("struct") {
            let tag = if matches!(self.peek(), Tok::Ident(_)) {
                let (n, _) = self.expect_ident()?;
                Some(n)
            } else {
                None
            };
            if self.eat_punct("{") {
                let fields = self.parse_fields()?;
                let (name, _) = self.expect_ident()?;
                self.expect_punct(";")?;
                let secret = std::mem::take(&mut self.pending_secret);
                self.structs.insert(
                    name.clone(),
                    CStruct {
                        name: name.clone(),
                        fields,
                        secret,
                        line,
                    },
                );
                // the typedef name is the type used at call sites
                self.typedefs.insert(name.clone(), CType::Struct(name.clone()));
                if let Some(tag) = tag {
                    self.typedefs.insert(tag, CType::Struct(name));
                }
                return Ok(());
            }
            // `typedef struct Tag Name;`
            let (name, _) = self.expect_ident()?;
            self.expect_punct(";")?;
            if let Some(tag) = tag {
                if !self.structs.contains_key(&tag) {
                    return Err(format!("line {line}: unknown struct `{tag}`"));
                }
                self.typedefs.insert(name, CType::Struct(tag));
                return Ok(());
            }
            return Err(format!("line {line}: malformed struct typedef"));
        }
        let ty = self.parse_type()?;
        let (name, _) = self.expect_ident()?;
        self.expect_punct(";")?;
        self.typedefs.insert(name, ty);
        Ok(())
    }

    fn parse_struct_def(&mut self) -> Result<(), String> {
        let line = self.line();
        self.bump(); // struct
        let (name, _) = self.expect_ident()?;
        self.expect_punct("{")?;
        let fields = self.parse_fields()?;
        self.expect_punct(";")?;
        let secret = std::mem::take(&mut self.pending_secret);
        self.structs.insert(
            name.clone(),
            CStruct {
                name,
                fields,
                secret,
                line,
            },
        );
        Ok(())
    }

    fn parse_fields(&mut self) -> Result<Vec<CField>, String> {
        let mut out = Vec::new();
        while !self.is_punct("}") {
            if matches!(self.peek(), Tok::Directive(_)) {
                self.directive();
                continue;
            }
            let secret = std::mem::take(&mut self.pending_secret);
            let line = self.line();
            let ty = self.parse_type()?;
            let (name, _) = self.expect_ident()?;
            if self.is_punct("[") {
                return Err(format!(
                    "line {line}: array fields are not in the deterministic subset — use separate scalars"
                ));
            }
            self.expect_punct(";")?;
            out.push(CField {
                name,
                ty,
                secret,
                line,
            });
        }
        self.expect_punct("}")?;
        Ok(out)
    }

    fn parse_global_or_fn(&mut self) -> Result<(), String> {
        let declassify = std::mem::take(&mut self.pending_declassify);
        let line = self.line();
        let ty = self.parse_type()?;
        let (name, _) = self.expect_ident()?;
        if self.eat_punct("(") {
            let params = self.parse_params()?;
            if self.eat_punct(";") {
                return Ok(()); // prototype
            }
            self.expect_punct("{")?;
            let body = self.parse_stmts_until("}")?;
            self.expect_punct("}")?;
            self.funcs.push(CFunc {
                name,
                params,
                ret: ty,
                body,
                declassify,
                line,
            });
            return Ok(());
        }
        if self.eat_punct("=") {
            let e = self.parse_expr()?;
            let v = match e.kind {
                CExprKind::Int(n) => n,
                _ => {
                    return Err(format!(
                        "line {line}: global `{name}` must be initialised with an integer literal"
                    ))
                }
            };
            self.expect_punct(";")?;
            self.consts.insert(name, v);
            return Ok(());
        }
        if self.eat_punct(";") {
            return Err(format!(
                "line {line}: global variable `{name}` is not in the deterministic subset — use `#define` or `static const`"
            ));
        }
        Err(format!("line {line}: expected a function or a constant"))
    }

    fn parse_params(&mut self) -> Result<Vec<CParam>, String> {
        let mut out = Vec::new();
        if self.eat_punct(")") {
            return Ok(out);
        }
        if self.eat_ident("void") && self.eat_punct(")") {
            return Ok(out);
        }
        loop {
            if self.is_punct(")") {
                self.bump();
                break;
            }
            if matches!(self.peek(), Tok::Directive(_)) {
                self.directive();
                continue;
            }
            let secret = std::mem::take(&mut self.pending_secret);
            let line = self.line();
            let ty = self.parse_type()?;
            let (name, _) = self.expect_ident()?;
            if self.is_punct("[") {
                return Err(format!(
                    "line {line}: array parameters are not in the deterministic subset — pass scalars"
                ));
            }
            out.push(CParam {
                name,
                ty,
                secret,
                line,
            });
            if self.eat_punct(",") {
                continue;
            }
            self.expect_punct(")")?;
            break;
        }
        Ok(out)
    }

    fn parse_stmts_until(&mut self, end: &str) -> Result<Vec<CStmt>, String> {
        let mut out = Vec::new();
        while !self.is_punct(end) {
            if matches!(self.peek(), Tok::Eof) {
                return Err(format!("line {}: unexpected end of file", self.line()));
            }
            out.push(self.parse_stmt()?);
        }
        Ok(out)
    }

    fn parse_stmt(&mut self) -> Result<CStmt, String> {
        let line = self.line();
        if matches!(self.peek(), Tok::Directive(_)) {
            self.directive();
            return self.parse_stmt();
        }
        if self.eat_punct("{") {
            let body = self.parse_stmts_until("}")?;
            self.expect_punct("}")?;
            return Ok(CStmt::Block(body));
        }
        if self.eat_punct(";") {
            return Ok(CStmt::Block(Vec::new()));
        }
        if self.eat_ident("if") {
            self.expect_punct("(")?;
            let cond = self.parse_expr()?;
            self.expect_punct(")")?;
            let then = self.parse_stmt_as_block()?;
            let els = if self.eat_ident("else") {
                self.parse_stmt_as_block()?
            } else {
                Vec::new()
            };
            return Ok(CStmt::If {
                cond,
                then,
                els,
                line,
            });
        }
        if self.eat_ident("while") {
            self.expect_punct("(")?;
            let cond = self.parse_expr()?;
            self.expect_punct(")")?;
            let body = self.parse_stmt_as_block()?;
            return Ok(CStmt::While { cond, body, line });
        }
        if self.eat_ident("for") {
            return self.parse_for(line);
        }
        if self.eat_ident("return") {
            if self.eat_punct(";") {
                return Ok(CStmt::Return(None, line));
            }
            let e = self.parse_expr()?;
            self.expect_punct(";")?;
            return Ok(CStmt::Return(Some(e), line));
        }
        if self.eat_ident("break") {
            self.expect_punct(";")?;
            return Ok(CStmt::Break(line));
        }
        if self.eat_ident("continue") {
            return Err(format!(
                "line {line}: `continue` is not in the deterministic subset — restructure the loop"
            ));
        }
        if self.is_ident("switch") || self.is_ident("goto") || self.is_ident("do") {
            return Err(format!(
                "line {line}: `{}` is not in the deterministic subset",
                self.t[self.p].tok.tok_string()
            ));
        }
        if self.is_type_start(0) {
            let d = self.parse_decl(true)?;
            return Ok(CStmt::Decl(d));
        }
        let e = self.parse_expr()?;
        self.expect_punct(";")?;
        match e.kind {
            CExprKind::Assign(target, op, rhs) => Ok(CStmt::Assign {
                target: *target,
                op,
                expr: *rhs,
                line: e.line,
            }),
            CExprKind::PostInc(inner, delta) => match expr_to_lvalue(*inner) {
                Ok(target) => Ok(CStmt::Assign {
                    target,
                    op: if delta > 0 {
                        CAssignOp::Add
                    } else {
                        CAssignOp::Sub
                    },
                    expr: self.new_expr(CExprKind::Int(delta.abs()), line),
                    line,
                }),
                Err(e) => Err(e),
            },
            _ => Ok(CStmt::Expr(e)),
        }
    }

    fn parse_stmt_as_block(&mut self) -> Result<Vec<CStmt>, String> {
        let s = self.parse_stmt()?;
        Ok(match s {
            CStmt::Block(b) => b,
            other => vec![other],
        })
    }

    fn parse_for(&mut self, line: usize) -> Result<CStmt, String> {
        self.expect_punct("(")?;
        if self.eat_punct(";") {
            return Err(format!(
                "line {line}: a `for` loop needs a declaration/initialiser for its bound proof"
            ));
        }
        let init = if self.is_type_start(0) {
            CStmt::Decl(self.parse_decl(true)?)
        } else {
            let e = self.parse_expr()?;
            self.expect_punct(";")?;
            match e.kind {
                CExprKind::Assign(target, op, rhs) => CStmt::Assign {
                    target: *target,
                    op,
                    expr: *rhs,
                    line: e.line,
                },
                _ => {
                    return Err(format!(
                        "line {line}: a `for` initialiser must be a declaration or assignment"
                    ))
                }
            }
        };
        let cond = self.parse_expr()?;
        self.expect_punct(";")?;
        let step_e = self.parse_expr()?;
        let step = match step_e.kind {
            CExprKind::Assign(target, op, rhs) => CStmt::Assign {
                target: *target,
                op,
                expr: *rhs,
                line: step_e.line,
            },
            CExprKind::PostInc(inner, d) => match expr_to_lvalue(*inner) {
                Ok(target) => CStmt::Assign {
                    target,
                    op: if d > 0 { CAssignOp::Add } else { CAssignOp::Sub },
                    expr: self.new_expr(CExprKind::Int(d.abs()), line),
                    line,
                },
                Err(e) => return Err(e),
            },
            _ => {
                return Err(format!(
                    "line {line}: a `for` step must be an assignment or `i++`/`i--`"
                ))
            }
        };
        self.expect_punct(")")?;
        let body = self.parse_stmt_as_block()?;
        Ok(CStmt::For {
            init: Box::new(init),
            cond,
            step: Box::new(step),
            body,
            line,
        })
    }

    fn parse_decl(&mut self, expect_semi: bool) -> Result<CDecl, String> {
        let line = self.line();
        let secret = std::mem::take(&mut self.pending_secret);
        let ty = self.parse_type()?;
        let (name, _) = self.expect_ident()?;
        let mut array = None;
        if self.eat_punct("[") {
            let e = self.parse_expr()?;
            let n = match e.kind {
                CExprKind::Int(n) if n > 0 => n as usize,
                _ => {
                    return Err(format!(
                        "line {line}: array `{name}` needs a positive integer length"
                    ))
                }
            };
            self.expect_punct("]")?;
            array = Some(n);
        }
        let init = if self.eat_punct("=") {
            if self.eat_punct("{") {
                let mut xs = Vec::new();
                while !self.is_punct("}") {
                    xs.push(self.parse_expr()?);
                    if !self.eat_punct(",") {
                        break;
                    }
                }
                self.expect_punct("}")?;
                Some(CInit::List(xs))
            } else {
                Some(CInit::Expr(self.parse_expr()?))
            }
        } else {
            None
        };
        if expect_semi {
            self.expect_punct(";")?;
        }
        Ok(CDecl {
            ty,
            name,
            secret,
            array,
            init,
            line,
        })
    }

    // ---- expressions ----

    fn parse_expr(&mut self) -> Result<CExpr, String> {
        self.parse_assign()
    }

    fn parse_assign(&mut self) -> Result<CExpr, String> {
        let lhs = self.parse_ternary()?;
        let line = self.line();
        let op = match self.peek() {
            Tok::Punct(p) => match p.as_str() {
                "=" => Some(CAssignOp::Set),
                "+=" => Some(CAssignOp::Add),
                "-=" => Some(CAssignOp::Sub),
                "*=" => Some(CAssignOp::Mul),
                "/=" => Some(CAssignOp::Div),
                "%=" => Some(CAssignOp::Mod),
                "&=" => Some(CAssignOp::BitAnd),
                "|=" => Some(CAssignOp::BitOr),
                "^=" => Some(CAssignOp::BitXor),
                "<<=" => Some(CAssignOp::Shl),
                ">>=" => Some(CAssignOp::Shr),
                _ => None,
            },
            _ => None,
        };
        let Some(op) = op else {
            return Ok(lhs);
        };
        self.bump();
        let target = expr_to_lvalue(lhs)?;
        let rhs = self.parse_assign()?;
        Ok(self.new_expr(CExprKind::Assign(Box::new(target), op, Box::new(rhs)), line))
    }

    fn parse_ternary(&mut self) -> Result<CExpr, String> {
        let c = self.parse_logor()?;
        if self.eat_punct("?") {
            let line = self.line();
            let a = self.parse_assign()?;
            self.expect_punct(":")?;
            let b = self.parse_ternary()?;
            return Ok(self.new_expr(
                CExprKind::Ternary(Box::new(c), Box::new(a), Box::new(b)),
                line,
            ));
        }
        Ok(c)
    }

    fn parse_logor(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_logand()?;
        while self.eat_punct("||") {
            let line = self.line();
            let rhs = self.parse_logand()?;
            lhs = self.new_expr(
                CExprKind::Binary(CBinOp::Or, Box::new(lhs), Box::new(rhs)),
                line,
            );
        }
        Ok(lhs)
    }
    fn parse_logand(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_bitor()?;
        while self.eat_punct("&&") {
            let line = self.line();
            let rhs = self.parse_bitor()?;
            lhs = self.new_expr(
                CExprKind::Binary(CBinOp::And, Box::new(lhs), Box::new(rhs)),
                line,
            );
        }
        Ok(lhs)
    }
    fn parse_bitor(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_bitxor()?;
        while self.eat_punct("|") {
            let line = self.line();
            let rhs = self.parse_bitxor()?;
            lhs = self.new_expr(
                CExprKind::Binary(CBinOp::BitOr, Box::new(lhs), Box::new(rhs)),
                line,
            );
        }
        Ok(lhs)
    }
    fn parse_bitxor(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_bitand()?;
        while self.eat_punct("^") {
            let line = self.line();
            let rhs = self.parse_bitand()?;
            lhs = self.new_expr(
                CExprKind::Binary(CBinOp::BitXor, Box::new(lhs), Box::new(rhs)),
                line,
            );
        }
        Ok(lhs)
    }
    fn parse_bitand(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_eq()?;
        while self.eat_punct("&") {
            let line = self.line();
            let rhs = self.parse_eq()?;
            lhs = self.new_expr(
                CExprKind::Binary(CBinOp::BitAnd, Box::new(lhs), Box::new(rhs)),
                line,
            );
        }
        Ok(lhs)
    }
    fn parse_eq(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_cmp()?;
        loop {
            let line = self.line();
            let op = if self.eat_punct("==") {
                CBinOp::Eq
            } else if self.eat_punct("!=") {
                CBinOp::Ne
            } else {
                break;
            };
            let rhs = self.parse_cmp()?;
            lhs = self.new_expr(CExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), line);
        }
        Ok(lhs)
    }
    fn parse_cmp(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_shift()?;
        loop {
            let line = self.line();
            let op = if self.eat_punct("<=") {
                CBinOp::Le
            } else if self.eat_punct(">=") {
                CBinOp::Ge
            } else if self.eat_punct("<") {
                CBinOp::Lt
            } else if self.eat_punct(">") {
                CBinOp::Gt
            } else {
                break;
            };
            let rhs = self.parse_shift()?;
            lhs = self.new_expr(CExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), line);
        }
        Ok(lhs)
    }
    fn parse_shift(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_add()?;
        loop {
            let line = self.line();
            let op = if self.eat_punct("<<") {
                CBinOp::Shl
            } else if self.eat_punct(">>") {
                CBinOp::Shr
            } else {
                break;
            };
            let rhs = self.parse_add()?;
            lhs = self.new_expr(CExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), line);
        }
        Ok(lhs)
    }
    fn parse_add(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            let line = self.line();
            let op = if self.eat_punct("+") {
                CBinOp::Add
            } else if self.eat_punct("-") {
                CBinOp::Sub
            } else {
                break;
            };
            let rhs = self.parse_mul()?;
            lhs = self.new_expr(CExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), line);
        }
        Ok(lhs)
    }
    fn parse_mul(&mut self) -> Result<CExpr, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            let line = self.line();
            let op = if self.eat_punct("*") {
                CBinOp::Mul
            } else if self.eat_punct("/") {
                CBinOp::Div
            } else if self.eat_punct("%") {
                CBinOp::Mod
            } else {
                break;
            };
            let rhs = self.parse_unary()?;
            lhs = self.new_expr(CExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), line);
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<CExpr, String> {
        let line = self.line();
        if self.eat_punct("-") {
            let e = self.parse_unary()?;
            return Ok(self.new_expr(CExprKind::Unary(CUnOp::Neg, Box::new(e)), line));
        }
        if self.eat_punct("+") {
            return self.parse_unary();
        }
        if self.eat_punct("!") {
            let e = self.parse_unary()?;
            return Ok(self.new_expr(CExprKind::Unary(CUnOp::Not, Box::new(e)), line));
        }
        if self.eat_punct("~") {
            let e = self.parse_unary()?;
            return Ok(self.new_expr(CExprKind::Unary(CUnOp::BitNot, Box::new(e)), line));
        }
        if self.is_punct("*") || self.is_punct("&") {
            return Err(format!(
                "line {line}: pointers are not in the deterministic subset"
            ));
        }
        // cast?
        if self.is_punct("(") && self.is_type_start(1) {
            let save = self.p;
            self.bump(); // (
            let ty = self.parse_type()?;
            if self.eat_punct(")") {
                let e = self.parse_unary()?;
                return Ok(self.new_expr(CExprKind::Cast(ty, Box::new(e)), line));
            }
            self.p = save;
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<CExpr, String> {
        let mut e = self.parse_primary()?;
        loop {
            let line = self.line();
            if self.eat_punct("[") {
                let idx = self.parse_expr()?;
                self.expect_punct("]")?;
                e = self.new_expr(CExprKind::Index(Box::new(e), Box::new(idx)), line);
                continue;
            }
            if self.eat_punct(".") {
                let (f, _) = self.expect_ident()?;
                e = self.new_expr(CExprKind::Field(Box::new(e), f), line);
                continue;
            }
            if self.eat_punct("(") {
                let name = match &e.kind {
                    CExprKind::Ident(n) => n.clone(),
                    _ => {
                        return Err(format!(
                            "line {line}: indirect calls are not in the deterministic subset"
                        ))
                    }
                };
                let mut args = Vec::new();
                if !self.is_punct(")") {
                    loop {
                        args.push(self.parse_expr()?);
                        if self.eat_punct(",") {
                            continue;
                        }
                        break;
                    }
                }
                self.expect_punct(")")?;
                e = self.new_expr(CExprKind::Call(name, args), line);
                continue;
            }
            if self.eat_punct("++") {
                e = self.new_expr(CExprKind::PostInc(Box::new(e), 1), line);
                continue;
            }
            if self.eat_punct("--") {
                e = self.new_expr(CExprKind::PostInc(Box::new(e), -1), line);
                continue;
            }
            break;
        }
        Ok(e)
    }

    fn parse_primary(&mut self) -> Result<CExpr, String> {
        let line = self.line();
        match self.bump() {
            Tok::Int(n) => Ok(self.new_expr(CExprKind::Int(n), line)),
            Tok::Ident(s) => {
                if let Some(v) = self.consts.get(&s) {
                    return Ok(self.new_expr(CExprKind::Int(*v), line));
                }
                if s == "sizeof" {
                    return Err(format!(
                        "line {line}: `sizeof` is not in the deterministic subset"
                    ));
                }
                Ok(self.new_expr(CExprKind::Ident(s), line))
            }
            Tok::Punct(p) if p == "(" => {
                let e = self.parse_expr()?;
                self.expect_punct(")")?;
                Ok(e)
            }
            other => Err(format!("line {line}: expected an expression, found {other:?}")),
        }
    }
}

impl Tok {
    fn tok_string(&self) -> String {
        match self {
            Tok::Ident(s) => s.clone(),
            Tok::Punct(s) => s.clone(),
            other => format!("{other:?}"),
        }
    }
}

fn expr_to_lvalue(e: CExpr) -> Result<CLValue, String> {
    match e.kind {
        CExprKind::Ident(n) => Ok(CLValue::Var(n)),
        CExprKind::Field(base, f) => Ok(CLValue::Field(Box::new(expr_to_lvalue(*base)?), f)),
        CExprKind::Index(base, idx) => Ok(CLValue::Index(
            Box::new(expr_to_lvalue(*base)?),
            idx,
        )),
        other => Err(format!(
            "line {}: {:?} is not an assignable target",
            e.line, other
        )),
    }
}

/// Parse a deterministic C translation unit.
pub fn parse_c(src: &str) -> Result<CProgram, String> {
    let (tokens, defines) = lex(src)?;
    let mut p = Parser::new(tokens, defines);
    let prog = p.parse_program()?;
    if prog.funcs.is_empty() {
        return Err("no functions found in the legacy source".into());
    }
    Ok(prog)
}

// ---------------------------------------------------------------------------
// Reversible lowering
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum RevTarget {
    Field(String),
    Scalar,
}

#[derive(Clone, Debug)]
enum RStmt {
    Add(RevTarget, CExpr),
    Sub(RevTarget, CExpr),
    Xor(RevTarget, CExpr),
    If(CExpr, Vec<RStmt>, Vec<RStmt>),
}

#[derive(Clone, Debug)]
struct RevPlan {
    state_arg: String,
    state_ty: CType,
    fields: Vec<String>,
    ops: Vec<RStmt>,
}

fn subst_expr(e: &CExpr, map: &BTreeMap<String, CExpr>) -> CExpr {
    let kind = match &e.kind {
        CExprKind::Ident(n) => {
            if let Some(r) = map.get(n) {
                return r.clone();
            }
            CExprKind::Ident(n.clone())
        }
        CExprKind::Int(n) => CExprKind::Int(*n),
        CExprKind::Field(b, f) => CExprKind::Field(Box::new(subst_expr(b, map)), f.clone()),
        CExprKind::Index(b, i) => CExprKind::Index(
            Box::new(subst_expr(b, map)),
            Box::new(subst_expr(i, map)),
        ),
        CExprKind::Call(n, args) => CExprKind::Call(
            n.clone(),
            args.iter().map(|a| subst_expr(a, map)).collect(),
        ),
        CExprKind::Unary(o, a) => CExprKind::Unary(*o, Box::new(subst_expr(a, map))),
        CExprKind::Binary(o, a, b) => CExprKind::Binary(
            *o,
            Box::new(subst_expr(a, map)),
            Box::new(subst_expr(b, map)),
        ),
        CExprKind::Assign(l, o, r) => CExprKind::Assign(
            l.clone(),
            *o,
            Box::new(subst_expr(r, map)),
        ),
        CExprKind::Ternary(c, a, b) => CExprKind::Ternary(
            Box::new(subst_expr(c, map)),
            Box::new(subst_expr(a, map)),
            Box::new(subst_expr(b, map)),
        ),
        CExprKind::Cast(t, a) => CExprKind::Cast(t.clone(), Box::new(subst_expr(a, map))),
        CExprKind::PostInc(a, d) => CExprKind::PostInc(Box::new(subst_expr(a, map)), *d),
    };
    CExpr {
        id: e.id,
        kind,
        line: e.line,
    }
}

fn mentions_state(e: &CExpr, state: &str) -> bool {
    match &e.kind {
        CExprKind::Ident(n) => n == state,
        CExprKind::Field(b, _) => {
            matches!(&b.kind, CExprKind::Ident(n) if n == state)
        }
        CExprKind::Int(_) => false,
        CExprKind::Index(b, i) => mentions_state(b, state) || mentions_state(i, state),
        CExprKind::Call(_, args) => args.iter().any(|a| mentions_state(a, state)),
        CExprKind::Unary(_, a) => mentions_state(a, state),
        CExprKind::Binary(_, a, b) => mentions_state(a, state) || mentions_state(b, state),
        CExprKind::Assign(_, _, r) => mentions_state(r, state),
        CExprKind::Ternary(c, a, b) => {
            mentions_state(c, state) || mentions_state(a, state) || mentions_state(b, state)
        }
        CExprKind::Cast(_, a) => mentions_state(a, state),
        CExprKind::PostInc(a, _) => mentions_state(a, state),
    }
}

/// Structural gate on reversible RHS expressions: only operations whose
/// synthesis `rev_emit` actually implements.
fn rev_expr_ok(e: &CExpr, prog: &CProgram) -> Result<(), String> {
    match &e.kind {
        CExprKind::Int(_) | CExprKind::Ident(_) => Ok(()),
        CExprKind::Field(b, _) => match &b.kind {
            CExprKind::Ident(_) => Ok(()),
            _ => Err("reversible RHS may only read scalar fields".into()),
        },
        CExprKind::Unary(CUnOp::Neg | CUnOp::BitNot, a) => rev_expr_ok(a, prog),
        CExprKind::Unary(CUnOp::Not, _) => {
            Err("`!` is only allowed in a reversible branch predicate".into())
        }
        CExprKind::Binary(op, a, b)
            if matches!(
                op,
                CBinOp::Add
                    | CBinOp::Sub
                    | CBinOp::BitAnd
                    | CBinOp::BitOr
                    | CBinOp::BitXor
                    | CBinOp::Shl
            ) =>
        {
            rev_expr_ok(a, prog)?;
            rev_expr_ok(b, prog)?;
            if *op == CBinOp::Shl && const_eval(b, prog).is_none() {
                return Err("reversible shift amount must be a constant".into());
            }
            Ok(())
        }
        CExprKind::Call(n, args) if n == "rotl64" || n == "rotr64" => {
            if args.len() != 2 {
                return Err(format!("`{n}` takes two arguments"));
            }
            rev_expr_ok(&args[0], prog)?;
            if const_eval(&args[1], prog).is_none() {
                return Err(format!("`{n}` needs a constant rotation"));
            }
            Ok(())
        }
        CExprKind::Binary(op, _, _) => Err(format!(
            "reversible RHS does not support `{}` — only + - & | ^ << and rotations",
            binop_text(*op)
        )),
        CExprKind::Call(n, _) => Err(format!(
            "reversible RHS may not call `{n}` — only the rotate intrinsics are pure here"
        )),
        _ => Err("unsupported expression in reversible RHS".into()),
    }
}

fn binop_text(op: CBinOp) -> &'static str {
    match op {
        CBinOp::Add => "+",
        CBinOp::Sub => "-",
        CBinOp::Mul => "*",
        CBinOp::Div => "/",
        CBinOp::Mod => "%",
        CBinOp::BitAnd => "&",
        CBinOp::BitOr => "|",
        CBinOp::BitXor => "^",
        CBinOp::Shl => "<<",
        CBinOp::Shr => ">>",
        CBinOp::Eq => "==",
        CBinOp::Ne => "!=",
        CBinOp::Lt => "<",
        CBinOp::Le => "<=",
        CBinOp::Gt => ">",
        CBinOp::Ge => ">=",
        CBinOp::And => "&&",
        CBinOp::Or => "||",
    }
}

fn rev_bool_ok(e: &CExpr, prog: &CProgram) -> Result<(), String> {
    match &e.kind {
        CExprKind::Unary(CUnOp::Not, a) => rev_bool_ok(a, prog),
        CExprKind::Binary(CBinOp::And | CBinOp::Or, a, b) => {
            rev_bool_ok(a, prog)?;
            rev_bool_ok(b, prog)
        }
        CExprKind::Binary(
            CBinOp::Eq | CBinOp::Ne | CBinOp::Lt | CBinOp::Le | CBinOp::Gt | CBinOp::Ge,
            a,
            b,
        ) => {
            rev_expr_ok(a, prog)?;
            rev_expr_ok(b, prog)
        }
        _ => rev_expr_ok(e, prog),
    }
}

/// Walk a function body into a reversible op list, substituting local
/// aliases so the emitted code sees the real data dependencies.
fn rev_walk(
    body: &[CStmt],
    subst: &BTreeMap<String, CExpr>,
    plan: &RevPlan,
    prog: &CProgram,
    top: bool,
) -> Result<Vec<RStmt>, String> {
    let mut ops = Vec::new();
    for (i, s) in body.iter().enumerate() {
        let last = i + 1 == body.len();
        match s {
            CStmt::Decl(d) => {
                if d.array.is_some() {
                    return Err(format!(
                        "line {}: arrays are not reversible state — use scalar fields",
                        d.line
                    ));
                }
                let Some(CInit::Expr(e)) = &d.init else {
                    return Err(format!(
                        "line {}: every reversible local needs an initializer",
                        d.line
                    ));
                };
                let e = subst_expr(e, subst);
                rev_expr_ok(&e, prog).map_err(|why| format!("line {}: {why}", d.line))?;
                let mut sub = subst.clone();
                sub.insert(d.name.clone(), e);
                // a declaration only introduces an alias; it emits no op.
                // Recurse through the remaining statements with the alias
                // in scope by rewriting in place is awkward, so handle the
                // common case by threading the map through a nested walk.
                let rest = rev_walk(&body[i + 1..], &sub, plan, prog, false)?;
                ops.extend(rest);
                return Ok(ops);
            }
            CStmt::Assign {
                target,
                op,
                expr,
                line,
            } => {
                let tgt = match target {
                    CLValue::Field(b, f) => match b.as_ref() {
                        CLValue::Var(n) if n == &plan.state_arg => {
                            if !matches!(plan.state_ty, CType::Struct(_)) {
                                return Err(format!(
                                    "line {line}: `{}` is not a struct state",
                                    plan.state_arg
                                ));
                            }
                            if !plan.fields.iter().any(|x| x == f) {
                                return Err(format!("line {line}: unknown state field `{f}`"));
                            }
                            RevTarget::Field(f.clone())
                        }
                        _ => {
                            return Err(format!(
                                "line {line}: reversible updates may only target the state argument"
                            ))
                        }
                    },
                    CLValue::Var(n) if n == &plan.state_arg && !matches!(plan.state_ty, CType::Struct(_)) => {
                        RevTarget::Scalar
                    }
                    _ => {
                        return Err(format!(
                            "line {line}: reversible updates may only target the state argument — `{op:?}` on a local is not invertible"
                        ))
                    }
                };
                let rhs = subst_expr(expr, subst);
                rev_expr_ok(&rhs, prog).map_err(|why| format!("line {line}: {why}"))?;
                if mentions_state(&rhs, &plan.state_arg) {
                    return Err(format!(
                        "line {line}: the update RHS reads the whole state `{}` — read fields instead",
                        plan.state_arg
                    ));
                }
                match op {
                    CAssignOp::Add => ops.push(RStmt::Add(tgt, rhs)),
                    CAssignOp::Sub => ops.push(RStmt::Sub(tgt, rhs)),
                    CAssignOp::BitXor => ops.push(RStmt::Xor(tgt, rhs)),
                    _ => {
                        return Err(format!(
                            "line {line}: `{op:?}` is not a reversible update — `+=`, `-=`, `^=` only"
                        ))
                    }
                }
            }
            CStmt::If {
                cond,
                then,
                els,
                line,
            } => {
                let cond = subst_expr(cond, subst);
                rev_bool_ok(&cond, prog).map_err(|why| format!("line {line}: {why}"))?;
                if els.is_empty() {
                    return Err(format!(
                        "line {line}: reversible conditionals are dual — add an `else` branch"
                    ));
                }
                if mentions_state(&cond, &plan.state_arg) {
                    return Err(format!(
                        "line {line}: a reversible branch predicate must depend only on context arguments"
                    ));
                }
                let a = rev_walk(then, subst, plan, prog, false)?;
                let b = rev_walk(els, subst, plan, prog, false)?;
                ops.push(RStmt::If(cond, a, b));
            }
            CStmt::For {
                init,
                cond,
                step,
                body,
                line,
            } => {
                let (var, start) = match &**init {
                    CStmt::Decl(d) => {
                        let Some(CInit::Expr(e)) = &d.init else {
                            return Err(format!(
                                "line {line}: reversible loop variable needs a constant start"
                            ));
                        };
                        (
                            d.name.clone(),
                            const_eval(e, prog).ok_or_else(|| {
                                format!("line {line}: reversible loop start must be a constant")
                            })?,
                        )
                    }
                    _ => {
                        return Err(format!(
                            "line {line}: a reversible loop must declare its induction variable"
                        ))
                    }
                };
                let (bv, bound, pos) = classify_bound(cond, prog).ok_or_else(|| {
                    format!("line {line}: reversible loops need a literal bound")
                })?;
                if bv != var {
                    return Err(format!(
                        "line {line}: reversible loop bound and induction variable differ"
                    ));
                }
                let (sv, delta) = match &**step {
                    CStmt::Assign {
                        target: CLValue::Var(n),
                        op,
                        expr,
                        ..
                    } => {
                        let d = const_eval(expr, prog).ok_or_else(|| {
                            format!("line {line}: reversible loop step must be constant")
                        })?;
                        let d = match op {
                            CAssignOp::Add => d,
                            CAssignOp::Sub => -d,
                            _ => {
                                return Err(format!(
                                    "line {line}: reversible loop step must be `+=`/`-=`"
                                ))
                            }
                        };
                        (n.clone(), d)
                    }
                    _ => {
                        return Err(format!(
                            "line {line}: reversible loop step must be an induction update"
                        ))
                    }
                };
                if sv != var || delta == 0 || (delta > 0) != pos {
                    return Err(format!(
                        "line {line}: reversible loop does not move toward its bound"
                    ));
                }
                let mut v = start;
                let mut steps = 0usize;
                loop {
                    let go = if pos {
                        if matches!(cond.kind, CExprKind::Binary(CBinOp::Lt, _, _)) {
                            v < bound
                        } else {
                            v <= bound
                        }
                    } else if matches!(cond.kind, CExprKind::Binary(CBinOp::Gt, _, _)) {
                        v > bound
                    } else {
                        v >= bound
                    };
                    if !go {
                        break;
                    }
                    steps += 1;
                    if steps > 65536 {
                        return Err(format!(
                            "line {line}: reversible loop unrolls past 65536 iterations — raise the bound in the legacy source or split it"
                        ));
                    }
                    let mut sub = subst.clone();
                    sub.insert(
                        var.clone(),
                        CExpr {
                            id: 0,
                            kind: CExprKind::Int(v),
                            line: *line,
                        },
                    );
                    ops.extend(rev_walk(body, &sub, plan, prog, false)?);
                    v = v.wrapping_add(delta);
                }
            }
            CStmt::While { line, .. } => {
                return Err(format!(
                    "line {line}: reversible loops must be counted `for` loops"
                ))
            }
            CStmt::Return(e, line) => {
                if !top && !last {
                    return Err(format!("line {line}: `return` must be the last statement"));
                }
                if !last {
                    return Err(format!("line {line}: `return` must be the last statement"));
                }
                match e {
                    Some(e) => {
                        let ok = matches!(&e.kind, CExprKind::Ident(n) if n == &plan.state_arg);
                        if !ok {
                            return Err(format!(
                                "line {line}: a reversible return must be the state argument `{}`",
                                plan.state_arg
                            ));
                        }
                    }
                    None => {
                        return Err(format!(
                            "line {line}: a reversible function must return its state"
                        ))
                    }
                }
            }
            CStmt::Break(line) => {
                return Err(format!("line {line}: `break` is not reversible"))
            }
            CStmt::Continue(line) => {
                return Err(format!("line {line}: `continue` is not reversible"))
            }
            CStmt::Expr(e) => {
                return Err(format!(
                    "line {}: expression statements are not reversible",
                    e.line
                ))
            }
            CStmt::Block(b) => {
                ops.extend(rev_walk(b, subst, plan, prog, false)?);
            }
        }
    }
    Ok(ops)
}

fn analyze_rev(prog: &CProgram, f: &CFunc) -> Result<RevPlan, String> {
    let Some(state) = f.params.first() else {
        return Err("`--reversible` needs a state argument: the first parameter is the state".into());
    };
    if !matches!(f.ret, CType::Void) && f.ret != state.ty {
        return Err(format!(
            "`{}` returns {} but its state parameter is {} — a reversible function returns its state",
            f.name,
            f.ret.show(),
            state.ty.show()
        ));
    }
    if matches!(f.ret, CType::Void) {
        return Err(format!(
            "`{}` returns void — return the state by value (pointer mutation is outside the deterministic subset)",
            f.name
        ));
    }
    let fields = match &state.ty {
        CType::Struct(s) => {
            let st = prog
                .structs
                .get(s)
                .ok_or_else(|| format!("unknown state struct `{s}`"))?;
            st.fields.iter().map(|x| x.name.clone()).collect()
        }
        CType::I64 | CType::U64 => Vec::new(),
        CType::Void => return Err("void state".into()),
    };
    let plan = RevPlan {
        state_arg: state.name.clone(),
        state_ty: state.ty.clone(),
        fields,
        ops: Vec::new(),
    };
    let mut ops = Vec::new();
    let mut saw_return = false;
    // detect a return anywhere and require it last
    for s in &f.body {
        if matches!(s, CStmt::Return(_, _)) {
            saw_return = true;
        }
    }
    if !saw_return {
        return Err(format!(
            "`{}` has no `return <state>` — a reversible function must return its state",
            f.name
        ));
    }
    ops.extend(rev_walk(
        &f.body,
        &BTreeMap::new(),
        &plan,
        prog,
        true,
    )?);
    Ok(RevPlan { ops, ..plan })
}

struct RevCtx<'a> {
    prog: &'a CProgram,
    plan: &'a RevPlan,
    vars: BTreeMap<String, String>,
    types: BTreeMap<String, CType>,
}

fn rev_expr(e: &CExpr, cx: &RevCtx) -> Result<(String, ETy), String> {
    match &e.kind {
        CExprKind::Int(n) => Ok((n.to_string(), ETy::I64)),
        CExprKind::Ident(n) => {
            if let Some(cy) = cx.vars.get(n) {
                let ty = cx
                    .types
                    .get(n)
                    .map(ety_of)
                    .unwrap_or(ETy::I64);
                Ok((cy.clone(), ty))
            } else if let Some(c) = cx.prog.consts.get(n) {
                Ok((c.to_string(), ETy::I64))
            } else {
                Err(format!("line {}: unknown reversible value `{n}`", e.line))
            }
        }
        CExprKind::Field(b, f) => match &b.kind {
            CExprKind::Ident(n) if n == &cx.plan.state_arg => {
                let cy = cx
                    .vars
                    .get(&format!("{}.{}", cx.plan.state_arg, f))
                    .ok_or_else(|| format!("line {}: unknown state field `{f}`", e.line))?;
                let ty = cx
                    .types
                    .get(&format!("{}.{}", cx.plan.state_arg, f))
                    .map(ety_of)
                    .unwrap_or(ETy::I64);
                Ok((cy.clone(), ty))
            }
            _ => Err(format!(
                "line {}: reversible code may only read scalar state fields",
                e.line
            )),
        },
        CExprKind::Unary(CUnOp::Neg, a) => {
            let (s, t) = rev_expr(a, cx)?;
            Ok((format!("(-({s}))"), t))
        }
        CExprKind::Unary(CUnOp::BitNot, a) => {
            let (s, t) = rev_expr(a, cx)?;
            Ok((format!("bitxor({s}, -1)"), t))
        }
        CExprKind::Binary(op, a, b)
            if matches!(
                op,
                CBinOp::Add
                    | CBinOp::Sub
                    | CBinOp::BitAnd
                    | CBinOp::BitOr
                    | CBinOp::BitXor
                    | CBinOp::Shl
            ) =>
        {
            let (as_, at) = rev_expr(a, cx)?;
            let (bs, bt) = rev_expr(b, cx)?;
            let ty = if at.unsigned() || bt.unsigned() {
                ETy::U64
            } else {
                ETy::I64
            };
            let s = match op {
                CBinOp::Add => format!("({as_} + {bs})"),
                CBinOp::Sub => format!("({as_} - {bs})"),
                CBinOp::BitAnd => format!("bitand({as_}, {bs})"),
                CBinOp::BitOr => format!("bitor({as_}, {bs})"),
                CBinOp::BitXor => format!("bitxor({as_}, {bs})"),
                CBinOp::Shl => {
                    let k = const_eval(b, cx.prog).ok_or_else(|| {
                        format!("line {}: reversible shift amount must be constant", e.line)
                    })?;
                    if !(0..64).contains(&k) {
                        return Err(format!("line {}: shift amount {k} outside 0..63", e.line));
                    }
                    format!("shl({as_}, {k})")
                }
                _ => unreachable!(),
            };
            Ok((s, ty))
        }
        CExprKind::Call(n, args) if n == "rotl64" || n == "rotr64" => {
            let (as_, at) = rev_expr(&args[0], cx)?;
            let k = const_eval(&args[1], cx.prog).ok_or_else(|| {
                format!("line {}: reversible rotation must be constant", e.line)
            })?;
            if !(0..64).contains(&k) {
                return Err(format!("line {}: rotation {k} outside 0..63", e.line));
            }
            let f = if n == "rotl64" { "rotl" } else { "ror" };
            Ok((format!("{f}({as_}, {k})"), at))
        }
        other => Err(format!(
            "line {}: {:?} is not supported in a reversible RHS",
            e.line, other
        )),
    }
}

fn rev_bool(e: &CExpr, cx: &RevCtx) -> Result<String, String> {
    match &e.kind {
        CExprKind::Unary(CUnOp::Not, a) => Ok(format!("!({})", rev_bool(a, cx)?)),
        CExprKind::Binary(CBinOp::And, a, b) => Ok(format!(
            "({}) && ({})",
            rev_bool(a, cx)?,
            rev_bool(b, cx)?
        )),
        CExprKind::Binary(CBinOp::Or, a, b) => Ok(format!(
            "({}) || ({})",
            rev_bool(a, cx)?,
            rev_bool(b, cx)?
        )),
        CExprKind::Binary(op, a, b)
            if matches!(
                op,
                CBinOp::Eq | CBinOp::Ne | CBinOp::Lt | CBinOp::Le | CBinOp::Gt | CBinOp::Ge
            ) =>
        {
            let (as_, at) = rev_expr(a, cx)?;
            let (bs, bt) = rev_expr(b, cx)?;
            let sym = match op {
                CBinOp::Eq => "==",
                CBinOp::Ne => "!=",
                CBinOp::Lt => "<",
                CBinOp::Le => "<=",
                CBinOp::Gt => ">",
                CBinOp::Ge => ">=",
                _ => unreachable!(),
            };
            if (at.unsigned() || bt.unsigned()) && !matches!(op, CBinOp::Eq | CBinOp::Ne) {
                Ok(format!(
                    "(bitxor({as_}, -9223372036854775808) {sym} bitxor({bs}, -9223372036854775808))"
                ))
            } else {
                Ok(format!("({as_} {sym} {bs})"))
            }
        }
        _ => {
            let (s, _) = rev_expr(e, cx)?;
            Ok(format!("({s}) != 0"))
        }
    }
}

fn emit_rev(prog: &CProgram, f: &CFunc, plan: &RevPlan) -> Result<String, String> {
    // choose collision-free names for the state mirrors and the context
    // params (the state arg is always `st`).
    let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
    used.insert("st".into());
    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    let mut types: BTreeMap<String, CType> = BTreeMap::new();
    // context params keep their names unless they collide
    let mut ctx_params: Vec<(String, CType)> = Vec::new();
    for p in f.params.iter().skip(1) {
        let mut name = p.name.clone();
        if !safe_ident(&name) || used.contains(&name) {
            name = format!("ctx_{}", p.name);
        }
        while used.contains(&name) {
            name.push('_');
        }
        used.insert(name.clone());
        vars.insert(p.name.clone(), name.clone());
        types.insert(p.name.clone(), p.ty.clone());
        ctx_params.push((name, p.ty.clone()));
    }
    if matches!(plan.state_ty, CType::Struct(_)) {
        for field in &plan.fields {
            let mut name = field.clone();
            if !safe_ident(&name) || used.contains(&name) {
                name = format!("sf_{field}");
            }
            while used.contains(&name) {
                name.push('_');
            }
            used.insert(name.clone());
            vars.insert(format!("{}.{}", plan.state_arg, field), name.clone());
            types.insert(
                format!("{}.{}", plan.state_arg, field),
                prog.field_type(
                    match &plan.state_ty {
                        CType::Struct(s) => s,
                        _ => unreachable!(),
                    },
                    field,
                )
                .unwrap_or(CType::I64),
            );
        }
    } else {
        vars.insert(plan.state_arg.clone(), "v".into());
        types.insert(plan.state_arg.clone(), plan.state_ty.clone());
    }
    let cx = RevCtx {
        prog,
        plan,
        vars,
        types,
    };
    let state_sig = plan.state_ty.cy();
    let mut sig = vec![format!("st: {state_sig}")];
    for (n, t) in &ctx_params {
        sig.push(format!("{n}: {}", t.cy()));
    }
    let mut out = String::new();
    out.push_str(&format!(
        "rev host fn {}({}) -> {state_sig} {{\n",
        f.name,
        sig.join(", ")
    ));
    if let CType::Struct(_) = plan.state_ty {
        for field in &plan.fields {
            let m = &cx.vars[&format!("{}.{}", plan.state_arg, field)];
            out.push_str(&format!("    var {m} = st.{field};\n"));
        }
    } else {
        out.push_str("    var v = st;\n");
    }
    let noop_target = if let CType::Struct(_) = plan.state_ty {
        cx.vars[&format!("{}.{}", plan.state_arg, plan.fields[0])].clone()
    } else {
        "v".to_string()
    };
    emit_rev_ops(&plan.ops, &cx, 1, &noop_target, &mut out)?;
    if let CType::Struct(s) = &plan.state_ty {
        let fields = &prog.structs[s].fields;
        let lit: Vec<String> = fields
            .iter()
            .map(|fl| {
                let m = &cx.vars[&format!("{}.{}", plan.state_arg, fl.name)];
                format!("{}: {m}", fl.name)
            })
            .collect();
        out.push_str(&format!("    return {s} {{ {} }};\n", lit.join(", ")));
    } else {
        out.push_str("    return v;\n");
    }
    out.push_str("}\n");
    Ok(out)
}

fn emit_rev_ops(
    ops: &[RStmt],
    cx: &RevCtx,
    indent: usize,
    noop: &str,
    out: &mut String,
) -> Result<(), String> {
    let pad = "    ".repeat(indent);
    for op in ops {
        match op {
            RStmt::Add(t, e) => {
                let (s, _) = rev_expr(e, cx)?;
                out.push_str(&format!("{pad}{} += {s};\n", rev_target(t, cx)));
            }
            RStmt::Sub(t, e) => {
                let (s, _) = rev_expr(e, cx)?;
                out.push_str(&format!("{pad}{} -= {s};\n", rev_target(t, cx)));
            }
            RStmt::Xor(t, e) => {
                let (s, _) = rev_expr(e, cx)?;
                out.push_str(&format!("{pad}{} ^= {s};\n", rev_target(t, cx)));
            }
            RStmt::If(c, a, b) => {
                let cond = rev_bool(c, cx)?;
                out.push_str(&format!("{pad}if {cond} {{\n"));
                if a.is_empty() {
                    out.push_str(&format!("{pad}    {noop} ^= 0;\n"));
                } else {
                    emit_rev_ops(a, cx, indent + 1, noop, out)?;
                }
                out.push_str(&format!("{pad}}} else {{\n"));
                if b.is_empty() {
                    out.push_str(&format!("{pad}    {noop} ^= 0;\n"));
                } else {
                    emit_rev_ops(b, cx, indent + 1, noop, out)?;
                }
                out.push_str(&format!("{pad}}} fi ({cond});\n"));
            }
        }
    }
    Ok(())
}

fn rev_target(t: &RevTarget, cx: &RevCtx) -> String {
    match t {
        RevTarget::Field(f) => cx.vars[&format!("{}.{}", cx.plan.state_arg, f)].clone(),
        RevTarget::Scalar => cx.vars[&cx.plan.state_arg].clone(),
    }
}

// ---------------------------------------------------------------------------
// Whole-program lift
// ---------------------------------------------------------------------------

fn render_helpers(
    used: &std::collections::BTreeSet<&'static str>,
    prog: &CProgram,
) -> String {
    let mut s = String::new();
    if used.contains("ashr") {
        s.push_str(
            "// C's signed `>>` is an arithmetic shift; Coyote's `shr` is logical.\n\
             host fn ashr(x: i64, k: i64) -> i64 {\n\
             \x20   if k == 0 { return x; }\n\
             \x20   var s = shr(x, k);\n\
             \x20   if x < 0 { s = bitor(s, shl(-1, 64 - k)); }\n\
             \x20   return s;\n\
             }\n\n",
        );
    }
    if used.contains("b2i") {
        s.push_str(
            "host fn b2i(c: bool) -> i64 {\n\
             \x20   if c { return 1; }\n\
             \x20   return 0;\n\
             }\n\n",
        );
    }
    if used.contains("select") {
        s.push_str(
            "host fn select(c: bool, a: i64, b: i64) -> i64 {\n\
             \x20   if c { return a; }\n\
             \x20   return b;\n\
             }\n\n",
        );
    }
    // silence an unused-variable lint path if a helper name collides
    let _ = prog;
    s
}

fn collect_calls(e: &CExpr, out: &mut Vec<String>) {
    match &e.kind {
        CExprKind::Call(n, args) => {
            out.push(n.clone());
            for a in args {
                collect_calls(a, out);
            }
        }
        CExprKind::Field(b, _) => collect_calls(b, out),
        CExprKind::Index(b, i) => {
            collect_calls(b, out);
            collect_calls(i, out);
        }
        CExprKind::Unary(_, a) => collect_calls(a, out),
        CExprKind::Binary(_, a, b) => {
            collect_calls(a, out);
            collect_calls(b, out);
        }
        CExprKind::Assign(_, _, r) => collect_calls(r, out),
        CExprKind::Ternary(c, a, b) => {
            collect_calls(c, out);
            collect_calls(a, out);
            collect_calls(b, out);
        }
        CExprKind::Cast(_, a) => collect_calls(a, out),
        CExprKind::PostInc(a, _) => collect_calls(a, out),
        _ => {}
    }
}

fn collect_calls_stmts(body: &[CStmt], out: &mut Vec<String>) {
    for s in body {
        match s {
            CStmt::Decl(d) => {
                if let Some(CInit::Expr(e)) = &d.init {
                    collect_calls(e, out);
                }
                if let Some(CInit::List(xs)) = &d.init {
                    for e in xs {
                        collect_calls(e, out);
                    }
                }
            }
            CStmt::Assign { expr, .. } => collect_calls(expr, out),
            CStmt::If { cond, then, els, .. } => {
                collect_calls(cond, out);
                collect_calls_stmts(then, out);
                collect_calls_stmts(els, out);
            }
            CStmt::For {
                init,
                cond,
                step,
                body,
                ..
            } => {
                collect_calls_stmts(std::slice::from_ref(init), out);
                collect_calls(cond, out);
                collect_calls_stmts(std::slice::from_ref(step), out);
                collect_calls_stmts(body, out);
            }
            CStmt::While { cond, body, .. } => {
                collect_calls(cond, out);
                collect_calls_stmts(body, out);
            }
            CStmt::Return(Some(e), _) => collect_calls(e, out),
            CStmt::Expr(e) => collect_calls(e, out),
            CStmt::Block(b) => collect_calls_stmts(b, out),
            _ => {}
        }
    }
}

fn check_no_recursion(funcs: &[&CFunc]) -> Result<(), String> {
    let names: BTreeMap<&str, usize> = funcs
        .iter()
        .enumerate()
        .map(|(i, f)| (f.name.as_str(), i))
        .collect();
    let mut edges: Vec<Vec<usize>> = vec![Vec::new(); funcs.len()];
    for (i, f) in funcs.iter().enumerate() {
        let mut calls = Vec::new();
        collect_calls_stmts(&f.body, &mut calls);
        for c in calls {
            if let Some(&j) = names.get(c.as_str()) {
                edges[i].push(j);
            }
        }
    }
    // 0=white, 1=grey, 2=black
    fn dfs(
        i: usize,
        edges: &[Vec<usize>],
        color: &mut [u8],
        stack: &mut Vec<usize>,
        funcs: &[&CFunc],
    ) -> Result<(), String> {
        color[i] = 1;
        stack.push(i);
        for &j in &edges[i] {
            if color[j] == 1 {
                let start = stack.iter().position(|&x| x == j).unwrap_or(0);
                let cycle: Vec<&str> = stack[start..]
                    .iter()
                    .chain(std::iter::once(&j))
                    .map(|&k| funcs[k].name.as_str())
                    .collect();
                return Err(format!(
                    "recursive call cycle `{}` is not in the deterministic subset — unroll it or make it a counted loop",
                    cycle.join(" → ")
                ));
            }
            if color[j] == 0 {
                dfs(j, edges, color, stack, funcs)?;
            }
        }
        stack.pop();
        color[i] = 2;
        Ok(())
    }
    let mut color = vec![0u8; funcs.len()];
    for i in 0..funcs.len() {
        if color[i] == 0 {
            dfs(i, &edges, &mut color, &mut Vec::new(), funcs)?;
        }
    }
    Ok(())
}

fn check_local_secrets(body: &[CStmt]) -> Result<(), String> {
    for s in body {
        match s {
            CStmt::Decl(d) if d.secret => {
                return Err(format!(
                    "line {}: `@secret` on local `{}` cannot be expressed as a flow policy — mark the parameter it comes from (`@secret param:<name>`)",
                    d.line, d.name
                ))
            }
            CStmt::If { then, els, .. } => {
                check_local_secrets(then)?;
                check_local_secrets(els)?;
            }
            CStmt::For { init, body, .. } => {
                check_local_secrets(std::slice::from_ref(init))?;
                check_local_secrets(body)?;
            }
            CStmt::While { body, .. } | CStmt::Block(body) => check_local_secrets(body)?,
            _ => {}
        }
    }
    Ok(())
}

/// Lift a parsed translation unit. The returned `Lifted` is deterministic:
/// the same input always renders the same `.cy` text.
pub fn lift(
    prog: &CProgram,
    _legacy_src: &str,
    _path: &str,
    opts: &LiftOptions,
) -> Result<Lifted, String> {
    if prog.funcs.is_empty() {
        return Err("no functions in the translation unit".into());
    }
    // 64-bit scalar fields only; nested structs complicate the value
    // model without adding expressive power to the subset.
    for st in prog.structs.values() {
        if st.fields.is_empty() {
            return Err(format!("line {}: struct `{}` has no fields", st.line, st.name));
        }
        for f in &st.fields {
            if !f.ty.is_scalar() {
                return Err(format!(
                    "line {}: struct field `{}` must be a 64-bit integer",
                    f.line, f.name
                ));
            }
        }
    }
    let mut funcs: Vec<&CFunc> = prog.funcs.iter().filter(|f| f.name != "main").collect();
    if funcs.is_empty() {
        return Err("the translation unit has only `main` — nothing to port".into());
    }
    // Names that survive into the generated `.cy` must not collide with a
    // Coyote keyword. Locals are renamed automatically; public names get a
    // diagnostic so the legacy source stays the source of truth.
    for f in &funcs {
        if !safe_ident(&f.name) {
            return Err(format!(
                "line {}: function `{}` collides with a Coyote keyword — rename it in the legacy source",
                f.line, f.name
            ));
        }
    }
    for st in prog.structs.values() {
        if !safe_ident(&st.name) {
            return Err(format!(
                "line {}: struct `{}` collides with a Coyote keyword — rename it",
                st.line, st.name
            ));
        }
        for fld in &st.fields {
            if !safe_ident(&fld.name) {
                return Err(format!(
                    "line {}: field `{}.{}` collides with a Coyote keyword — rename it",
                    fld.line, st.name, fld.name
                ));
            }
        }
    }
    // stable source order (parse order is already stable)
    funcs.sort_by_key(|f| f.line);
    check_no_recursion(&funcs)?;
    for f in &funcs {
        check_local_secrets(&f.body)?;
    }

    let mut lifted = Lifted {
        structs: prog.structs.values().cloned().collect(),
        ..Default::default()
    };
    // struct order must be stable and put dependencies first (nested
    // structs are rejected, so declaration order is enough).
    lifted.structs.sort_by_key(|s| s.line);

    let mut helpers = std::collections::BTreeSet::new();
    let mut body = String::new();
    let mut rev_count = 0usize;

    for f in &funcs {
        let mut plan: Option<RevPlan> = None;
        if opts.reversible {
            match analyze_rev(prog, f) {
                Ok(p) => plan = Some(p),
                Err(why) => lifted
                    .notes
                    .push(format!("not_reversible: {} — {why}", f.name)),
            }
        }
        let mode = if plan.is_some() { FnMode::Rev } else { FnMode::Host };
        if mode == FnMode::Rev {
            rev_count += 1;
            let p = plan.as_ref().unwrap();
            body.push_str(&emit_rev(prog, f, p)?);
            body.push('\n');
            lifted.directives.push(format!("xlate {}", f.name));
        } else {
            let mut em = Emitter::new(prog, &f.name);
            let chunk = em.emit_fn(f)?;
            helpers.extend(em.helpers.iter().copied());
            body.push_str(&chunk);
            body.push('\n');
        }
        lifted.funcs.push(LiftedFn {
            name: f.name.clone(),
            mode,
            params: f.params.clone(),
            ret: f.ret.clone(),
        });
    }
    if opts.reversible && rev_count == 0 {
        return Err(format!(
            "--reversible found no bijective function\n  {}",
            lifted.notes.join("\n  ")
        ));
    }
    if rev_count > 0 {
        lifted.directives.push("budget garbage_bits 0".into());
    }
    // Secret propagation. The legacy source may say `@secret param:k`
    // (a bare `@secret` on the parameter also sets it). Coyote's flow
    // policy distinguishes model params (`param:`) from host-function
    // arguments (`arg:`), so a legacy parameter secret becomes
    // `@secret arg:<fn>.<param>` for every function that takes it.
    let mut secret_params: BTreeSet<String> = BTreeSet::new();
    for d in &prog.directives {
        if let Some(rest) = d.strip_prefix("secret ") {
            let mut keep = Vec::new();
            for tok in rest.split_whitespace() {
                if let Some(name) = tok.strip_prefix("param:") {
                    if !name.is_empty() {
                        secret_params.insert(name.to_string());
                    }
                } else {
                    keep.push(tok);
                }
            }
            if !keep.is_empty() {
                lifted.directives.push(format!("secret {}", keep.join(" ")));
            }
        } else {
            lifted.directives.push(d.clone());
        }
    }
    for f in &funcs {
        for p in &f.params {
            let secret = p.secret
                || secret_params.contains(&p.name)
                || match &p.ty {
                    CType::Struct(s) => prog
                        .structs
                        .get(s)
                        .map(|st| st.secret || st.fields.iter().any(|x| x.secret))
                        .unwrap_or(false),
                    _ => false,
                };
            if secret {
                let param = cy_param_name(&p.name);
                lifted
                    .directives
                    .push(format!("secret arg:{}.{}", f.name, param));
            }
        }
        if f.declassify {
            lifted.directives.push(format!("declassify {}", f.name));
        }
    }
    lifted.directives.sort();
    lifted.directives.dedup();
    lifted.helpers = render_helpers(&helpers, prog);
    // always give the organism an entry point; the real gate is the
    // oracle, not a self-test embedded in the generated file.
    body.push_str("host fn main() -> i64 {\n    return 0;\n}\n");
    lifted.body = body;
    Ok(lifted)
}

#[derive(Clone, Debug, Default)]
pub struct LiftOptions {
    /// Try to lower each function to a `rev host fn`. Functions that are
    /// not provably bijective fall back to ordinary `host fn`s and are
    /// listed in the report; if none is reversible the port fails.
    pub reversible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FnMode {
    Host,
    Rev,
}

#[derive(Clone, Debug)]
pub struct LiftedFn {
    pub name: String,
    pub mode: FnMode,
    pub params: Vec<CParam>,
    pub ret: CType,
}

#[derive(Clone, Debug, Default)]
pub struct Lifted {
    pub funcs: Vec<LiftedFn>,
    pub structs: Vec<CStruct>,
    pub directives: Vec<String>,
    pub helpers: String,
    pub body: String,
    /// non-fatal facts worth showing the operator (`not_reversible: …`)
    pub notes: Vec<String>,
}

/// Field types of a struct in declaration order. The oracle wire format
/// flattens a struct value into exactly these words.
pub fn lifted_field_types(lifted: &Lifted, name: &str) -> Option<Vec<CType>> {
    lifted
        .structs
        .iter()
        .find(|s| s.name == name)
        .map(|s| s.fields.iter().map(|f| f.ty.clone()).collect())
}

impl Lifted {
    pub fn render(&self, meta: &super::PortMeta) -> String {
        let mut s = String::new();
        s.push_str("// generated by `coyote-apple port` — do not edit by hand.\n");
        s.push_str("//\n");
        s.push_str("// The legacy source is the specification and the oracle binary is\n");
        s.push_str("// the judge. Re-running `port` is the only supported edit.\n");
        s.push_str(&format!("// {}\n\n", meta.directive().trim_start_matches("// ")));
        let mut dirs = self.directives.clone();
        dirs.sort();
        dirs.dedup();
        for d in &dirs {
            s.push_str(&format!("// @{d}\n"));
        }
        if !dirs.is_empty() {
            s.push('\n');
        }
        if !self.helpers.is_empty() {
            s.push_str(&self.helpers);
            if !self.helpers.ends_with('\n') {
                s.push('\n');
            }
            s.push('\n');
        }
        for st in &self.structs {
            s.push_str(&format!("struct {} {{\n", st.name));
            for f in &st.fields {
                s.push_str(&format!("    {}: i64,\n", f.name));
            }
            s.push_str("}\n\n");
        }
        s.push_str(&self.body);
        if !self.body.ends_with('\n') {
            s.push('\n');
        }
        s
    }
}

/// Inferred expression type in the deterministic subset. `U64` matters
/// only for shifts and unsigned comparisons; both are lowered to explicit
/// word operations.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ETy {
    I64,
    U64,
    Bool,
    Void,
    Struct(String),
    Array(CType, usize),
}

impl ETy {
    fn unsigned(&self) -> bool {
        matches!(self, ETy::U64)
    }
}

fn ety_of(t: &CType) -> ETy {
    match t {
        CType::I64 => ETy::I64,
        CType::U64 => ETy::U64,
        CType::Void => ETy::Void,
        CType::Struct(s) => ETy::Struct(s.clone()),
    }
}

const CY_KEYWORDS: &[&str] = &[
    "import", "extern", "fn", "host", "gpu", "enc", "mesh", "pcc", "treaty", "reflex",
    "struct", "enum", "match", "let", "var", "if", "else", "while", "for", "in", "break",
    "continue", "true", "false", "param", "table", "state", "io", "cap", "invariant",
    "provenance", "frozen", "trainable", "sealed", "det", "stoch", "out", "dirin", "return",
    "rev", "uncall", "fi", "inv", "ane", "swap", "pub", "mut", "test",
];

fn safe_ident(name: &str) -> bool {
    !CY_KEYWORDS.contains(&name)
}

/// The name a C identifier takes in the generated `.cy` when it appears
/// in a signature (keywords are prefixed, not renamed by collision).
fn cy_param_name(name: &str) -> String {
    if safe_ident(name) {
        name.to_string()
    } else {
        format!("v_{name}")
    }
}

/// Evaluate a C integer constant expression. Used for shift amounts,
/// array lengths and loop bounds — never to replace runtime arithmetic.
pub fn const_eval(e: &CExpr, prog: &CProgram) -> Option<i64> {
    match &e.kind {
        CExprKind::Int(n) => Some(*n),
        CExprKind::Ident(n) => prog.consts.get(n).copied(),
        CExprKind::Unary(op, a) => {
            let v = const_eval(a, prog)?;
            Some(match op {
                CUnOp::Neg => v.wrapping_neg(),
                CUnOp::Not => (v == 0) as i64,
                CUnOp::BitNot => !v,
            })
        }
        CExprKind::Binary(op, a, b) => {
            let x = const_eval(a, prog)?;
            let y = const_eval(b, prog)?;
            Some(match op {
                CBinOp::Add => x.wrapping_add(y),
                CBinOp::Sub => x.wrapping_sub(y),
                CBinOp::Mul => x.wrapping_mul(y),
                CBinOp::Div => {
                    if y == 0 {
                        return None;
                    }
                    x.wrapping_div(y)
                }
                CBinOp::Mod => {
                    if y == 0 {
                        return None;
                    }
                    x.wrapping_rem(y)
                }
                CBinOp::BitAnd => x & y,
                CBinOp::BitOr => x | y,
                CBinOp::BitXor => x ^ y,
                CBinOp::Shl => {
                    if !(0..64).contains(&y) {
                        return None;
                    }
                    x.wrapping_shl(y as u32)
                }
                CBinOp::Shr => {
                    if !(0..64).contains(&y) {
                        return None;
                    }
                    x.wrapping_shr(y as u32)
                }
                CBinOp::Eq => (x == y) as i64,
                CBinOp::Ne => (x != y) as i64,
                CBinOp::Lt => (x < y) as i64,
                CBinOp::Le => (x <= y) as i64,
                CBinOp::Gt => (x > y) as i64,
                CBinOp::Ge => (x >= y) as i64,
                CBinOp::And => ((x != 0) && (y != 0)) as i64,
                CBinOp::Or => ((x != 0) || (y != 0)) as i64,
            })
        }
        CExprKind::Cast(_, a) => const_eval(a, prog),
        CExprKind::Ternary(c, a, b) => {
            if const_eval(c, prog)? != 0 {
                const_eval(a, prog)
            } else {
                const_eval(b, prog)
            }
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Ordinary `host fn` emitter
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct VarInfo {
    cy: String,
    ty: ETy,
}

struct Emitter<'a> {
    prog: &'a CProgram,
    out: String,
    indent: usize,
    used: std::collections::HashSet<String>,
    scopes: Vec<BTreeMap<String, VarInfo>>,
    helpers: std::collections::BTreeSet<&'static str>,
    loop_depth: usize,
    cur_fn: String,
}

impl<'a> Emitter<'a> {
    fn new(prog: &'a CProgram, fname: &str) -> Self {
        Self {
            prog,
            out: String::new(),
            indent: 0,
            used: std::collections::HashSet::new(),
            scopes: vec![BTreeMap::new()],
            helpers: std::collections::BTreeSet::new(),
            loop_depth: 0,
            cur_fn: fname.to_string(),
        }
    }

    fn push(&mut self, line: &str) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(line);
        self.out.push('\n');
    }

    fn enter(&mut self) {
        self.scopes.push(BTreeMap::new());
    }
    fn leave(&mut self) {
        self.scopes.pop();
    }
    fn lookup(&self, name: &str) -> Option<&VarInfo> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }
    fn fresh(&mut self, name: &str) -> String {
        let base = if safe_ident(name) {
            name.to_string()
        } else {
            format!("v_{name}")
        };
        if self.used.insert(base.clone()) {
            return base;
        }
        let mut i = 1;
        loop {
            let cand = format!("{base}_{i}");
            if self.used.insert(cand.clone()) {
                return cand;
            }
            i += 1;
        }
    }
    fn bind(&mut self, name: &str, ty: ETy) -> String {
        let cy = self.fresh(name);
        self.scopes
            .last_mut()
            .unwrap()
            .insert(name.to_string(), VarInfo { cy: cy.clone(), ty });
        cy
    }

    fn coerce(&mut self, s: String, from: ETy, want: &ETy) -> Result<String, String> {
        match (&from, want) {
            (ETy::Bool, ETy::I64 | ETy::U64) => {
                self.helpers.insert("b2i");
                Ok(format!("b2i({s})"))
            }
            (ETy::I64 | ETy::U64, ETy::I64 | ETy::U64) => Ok(s),
            (ETy::Struct(a), ETy::Struct(b)) if a == b => Ok(s),
            _ => Err(format!(
                "type mismatch: cannot use {} where {} is expected",
                show_ety(&from),
                show_ety(want)
            )),
        }
    }

    fn to_int(&mut self, e: &CExpr) -> Result<(String, ETy), String> {
        let (s, t) = self.lower(e)?;
        match t {
            ETy::I64 | ETy::U64 => Ok((s, t)),
            ETy::Bool => {
                self.helpers.insert("b2i");
                Ok((format!("b2i({s})"), ETy::I64))
            }
            other => Err(format!(
                "line {}: {} is not an integer",
                e.line,
                show_ety(&other)
            )),
        }
    }

    fn to_bool(&mut self, e: &CExpr) -> Result<String, String> {
        let (s, t) = self.lower(e)?;
        match t {
            ETy::Bool => Ok(s),
            ETy::I64 | ETy::U64 => Ok(format!("({s}) != 0")),
            other => Err(format!(
                "line {}: {} is not a condition",
                e.line,
                show_ety(&other)
            )),
        }
    }

    fn lower(&mut self, e: &CExpr) -> Result<(String, ETy), String> {
        match &e.kind {
            CExprKind::Int(n) => Ok((n.to_string(), ETy::I64)),
            CExprKind::Ident(n) => {
                if let Some(v) = self.lookup(n) {
                    Ok((v.cy.clone(), v.ty.clone()))
                } else if let Some(c) = self.prog.consts.get(n) {
                    Ok((c.to_string(), ETy::I64))
                } else {
                    Err(format!("line {}: unknown variable `{n}`", e.line))
                }
            }
            CExprKind::Field(base, f) => {
                let (bs, bt) = self.lower(base)?;
                match bt {
                    ETy::Struct(s) => {
                        let ft = self.prog.field_type(&s, f).ok_or_else(|| {
                            format!("line {}: `{s}` has no field `{f}`", e.line)
                        })?;
                        Ok((format!("{bs}.{f}"), ety_of(&ft)))
                    }
                    other => Err(format!(
                        "line {}: field access on {}",
                        e.line,
                        show_ety(&other)
                    )),
                }
            }
            CExprKind::Index(base, idx) => {
                let (bs, bt) = self.lower(base)?;
                match bt {
                    ETy::Array(el, _) => {
                        let (is, _) = self.to_int(idx)?;
                        Ok((format!("{bs}[{is}]"), ety_of(&el)))
                    }
                    other => Err(format!(
                        "line {}: indexing {}",
                        e.line,
                        show_ety(&other)
                    )),
                }
            }
            CExprKind::Call(name, args) => self.lower_call(name, args, e.line),
            CExprKind::Unary(op, a) => match op {
                CUnOp::Not => {
                    let b = self.to_bool(a)?;
                    Ok((format!("!({b})"), ETy::Bool))
                }
                CUnOp::Neg => {
                    let (s, t) = self.to_int(a)?;
                    Ok((format!("(-({s}))"), t))
                }
                CUnOp::BitNot => {
                    let (s, t) = self.to_int(a)?;
                    Ok((format!("bitxor({s}, -1)"), t))
                }
            },
            CExprKind::Binary(op, a, b) => {
                if op.is_logic() {
                    let ab = self.to_bool(a)?;
                    let bb = self.to_bool(b)?;
                    let s = if *op == CBinOp::And {
                        format!("({ab}) && ({bb})")
                    } else {
                        format!("({ab}) || ({bb})")
                    };
                    return Ok((s, ETy::Bool));
                }
                if op.is_cmp() {
                    let (as_, at) = self.to_int(a)?;
                    let (bs, bt) = self.to_int(b)?;
                    return self.combine(*op, &(as_, at), &(bs, bt), e.line);
                }
                if matches!(op, CBinOp::Shl | CBinOp::Shr) {
                    let (as_, at) = self.to_int(a)?;
                    let k = const_eval(b, self.prog).ok_or_else(|| {
                        format!(
                            "line {}: shift amount must be a constant in 0..63",
                            e.line
                        )
                    })?;
                    if !(0..64).contains(&k) {
                        return Err(format!(
                            "line {}: shift amount {k} is outside 0..63 (C is undefined there)",
                            e.line
                        ));
                    }
                    let s = match op {
                        CBinOp::Shl => format!("shl({as_}, {k})"),
                        CBinOp::Shr if at.unsigned() => format!("shr({as_}, {k})"),
                        CBinOp::Shr => {
                            self.helpers.insert("ashr");
                            format!("ashr({as_}, {k})")
                        }
                        _ => unreachable!(),
                    };
                    return Ok((s, at));
                }
                let (as_, at) = self.to_int(a)?;
                let (bs, bt) = self.to_int(b)?;
                self.combine(*op, &(as_, at), &(bs, bt), e.line)
            }
            CExprKind::Assign(_, _, _) => Err(format!(
                "line {}: assignment inside an expression is not in the deterministic subset — hoist it to a statement",
                e.line
            )),
            CExprKind::Ternary(c, a, b) => {
                let cs = self.to_bool(c)?;
                let (as_, at) = self.to_int(a)?;
                let (bs, bt) = self.to_int(b)?;
                self.helpers.insert("select");
                let ty = if at.unsigned() || bt.unsigned() {
                    ETy::U64
                } else {
                    ETy::I64
                };
                Ok((format!("select({cs}, {as_}, {bs})"), ty))
            }
            CExprKind::Cast(ty, a) => {
                let (s, _) = self.to_int(a)?;
                match ty {
                    CType::Void => Err(format!("line {}: cast to void", e.line)),
                    _ => Ok((s, ety_of(ty))),
                }
            }
            CExprKind::PostInc(_, _) => Err(format!(
                "line {}: `++`/`--` inside an expression is not supported — use a statement",
                e.line
            )),
        }
    }

    fn combine(
        &mut self,
        op: CBinOp,
        l: &(String, ETy),
        r: &(String, ETy),
        line: usize,
    ) -> Result<(String, ETy), String> {
        let (as_, at) = (l.0.clone(), l.1.clone());
        let (bs, bt) = (r.0.clone(), r.1.clone());
        if op.is_logic() {
            // both sides are already integers at this point; re-convert
            // through a slice of the source would be wrong, so use truth
            let ab = format!("({as_}) != 0");
            let bb = format!("({bs}) != 0");
            let s = if op == CBinOp::And {
                format!("({ab}) && ({bb})")
            } else {
                format!("({ab}) || ({bb})")
            };
            return Ok((s, ETy::Bool));
        }
        if op.is_cmp() {
            let sym = match op {
                CBinOp::Eq => "==",
                CBinOp::Ne => "!=",
                CBinOp::Lt => "<",
                CBinOp::Le => "<=",
                CBinOp::Gt => ">",
                CBinOp::Ge => ">=",
                _ => unreachable!(),
            };
            let unsigned = at.unsigned() || bt.unsigned();
            if unsigned && !matches!(op, CBinOp::Eq | CBinOp::Ne) {
                // two's-complement order == unsigned order after flipping
                // the sign bit.
                let s = format!(
                    "(bitxor({as_}, -9223372036854775808) {sym} bitxor({bs}, -9223372036854775808))"
                );
                return Ok((s, ETy::Bool));
            }
            return Ok((format!("({as_} {sym} {bs})"), ETy::Bool));
        }
        let ty = if at.unsigned() || bt.unsigned() {
            ETy::U64
        } else {
            ETy::I64
        };
        let s = match op {
            CBinOp::Add => format!("({as_} + {bs})"),
            CBinOp::Sub => format!("({as_} - {bs})"),
            CBinOp::Mul => format!("({as_} * {bs})"),
            CBinOp::Div | CBinOp::Mod => {
                if at.unsigned() || bt.unsigned() {
                    return Err(format!(
                        "line {line}: unsigned division/remainder is not in the deterministic subset — use `int64_t`"
                    ));
                }
                if op == CBinOp::Div {
                    format!("({as_} / {bs})")
                } else {
                    format!("({as_} % {bs})")
                }
            }
            CBinOp::BitAnd => format!("bitand({as_}, {bs})"),
            CBinOp::BitOr => format!("bitor({as_}, {bs})"),
            CBinOp::BitXor => format!("bitxor({as_}, {bs})"),
            CBinOp::Shl => {
                let k = self.shift_amount(r, line)?;
                format!("shl({as_}, {k})")
            }
            CBinOp::Shr => {
                let k = self.shift_amount(r, line)?;
                if at.unsigned() {
                    format!("shr({as_}, {k})")
                } else {
                    self.helpers.insert("ashr");
                    format!("ashr({as_}, {k})")
                }
            }
            _ => unreachable!(),
        };
        Ok((s, ty))
    }

    fn shift_amount(&self, r: &(String, ETy), line: usize) -> Result<i64, String> {
        // The right side has already been lowered; re-evaluating a
        // constant expression from its rendered form is fragile, so the
        // caller passes the literal through `const_eval` before calling
        // combine. This path is used only for compound assignments where
        // the amount is a literal.
        r.0.parse::<i64>().map_err(|_| {
            format!("line {line}: shift amount must be an integer literal in 0..63")
        }).and_then(|k| {
            if (0..64).contains(&k) {
                Ok(k)
            } else {
                Err(format!("line {line}: shift amount {k} is outside 0..63 (C is undefined there)"))
            }
        })
    }

    fn lower_call(
        &mut self,
        name: &str,
        args: &[CExpr],
        line: usize,
    ) -> Result<(String, ETy), String> {
        if name == "rotl64" || name == "rotr64" {
            if args.len() != 2 {
                return Err(format!("line {line}: `{name}` takes two arguments"));
            }
            let (a, at) = self.to_int(&args[0])?;
            let k = const_eval(&args[1], self.prog)
                .ok_or_else(|| format!("line {line}: `{name}` needs a constant rotation"))?;
            if !(0..64).contains(&k) {
                return Err(format!("line {line}: rotation {k} is outside 0..63"));
            }
            let f = if name == "rotl64" { "rotl" } else { "ror" };
            return Ok((format!("{f}({a}, {k})"), at));
        }
        if name == "bswap64" || name == "__builtin_bswap64" {
            return Err(format!(
                "line {line}: `{name}` is not in the deterministic subset — write the byte swap explicitly"
            ));
        }
        let f = self
            .prog
            .func(name)
            .ok_or_else(|| format!("line {line}: unknown function `{name}`"))?;
        if f.params.len() != args.len() {
            return Err(format!(
                "line {line}: `{name}` takes {} arguments, got {}",
                f.params.len(),
                args.len()
            ));
        }
        let mut parts = Vec::new();
        for (a, p) in args.iter().zip(f.params.iter()) {
            let (s, t) = self.lower(a)?;
            let want = ety_of(&p.ty);
            parts.push(self.coerce(s, t, &want).map_err(|e| {
                format!("line {line}: argument `{}` of `{name}`: {e}", p.name)
            })?);
        }
        Ok((format!("{name}({})", parts.join(", ")), ety_of(&f.ret)))
    }

    // ---- statements ----

    fn emit_fn(&mut self, f: &CFunc) -> Result<String, String> {
        // The signature keeps the legacy parameter names so that policy
        // selectors like `@secret param:key` still name the right thing.
        // Each parameter is copied into a suffixed mutable local so C's
        // pass-by-value semantics survive Coyote's reference-like structs.
        let mut sig = Vec::new();
        let mut pnames = Vec::new();
        for p in &f.params {
            let pn = self.fresh(&p.name);
            pnames.push(pn.clone());
            sig.push(format!("{pn}: {}", p.ty.cy()));
        }
        let ret = match &f.ret {
            CType::Void => "i64".to_string(),
            t => t.cy(),
        };
        self.push(&format!(
            "host fn {}({}) -> {ret} {{",
            f.name,
            sig.join(", ")
        ));
        self.indent += 1;
        for (p, pn) in f.params.iter().zip(pnames.iter()) {
            let cy = self.bind(&p.name, ety_of(&p.ty));
            match &p.ty {
                CType::Struct(s) => {
                    let fields = &self.prog.structs[s].fields;
                    let lit: Vec<String> = fields
                        .iter()
                        .map(|fl| format!("{}: {pn}.{}", fl.name, fl.name))
                        .collect();
                    self.push(&format!("var {cy} = {s} {{ {} }};", lit.join(", ")));
                }
                _ => self.push(&format!("var {cy} = {pn};")),
            }
        }
        self.emit_block(&f.body)?;
        // a function that falls off the end is C UB; keep the generated
        // body well-typed and let the oracle be the judge.
        let fallback = match &f.ret {
            CType::Void => "return 0;".to_string(),
            CType::Struct(s) => {
                let fields = &self.prog.structs[s].fields;
                let lit: Vec<String> =
                    fields.iter().map(|fl| format!("{}: 0", fl.name)).collect();
                format!("return {s} {{ {} }};", lit.join(", "))
            }
            _ => "return 0;".to_string(),
        };
        self.push(&fallback);
        self.indent -= 1;
        self.push("}");
        Ok(std::mem::take(&mut self.out))
    }

    fn emit_block(&mut self, body: &[CStmt]) -> Result<(), String> {
        self.enter();
        for s in body {
            if let Err(e) = self.emit_stmt(s) {
                self.leave();
                return Err(e);
            }
        }
        self.leave();
        Ok(())
    }

    fn emit_stmt(&mut self, s: &CStmt) -> Result<(), String> {
        match s {
            CStmt::Decl(d) => self.emit_decl(d),
            CStmt::Assign {
                target,
                op,
                expr,
                line,
            } => self.emit_assign(target, *op, expr, *line),
            CStmt::If {
                cond,
                then,
                els,
                line: _,
            } => {
                let c = self.to_bool(cond)?;
                self.push(&format!("if {c} {{"));
                self.indent += 1;
                self.emit_block(then)?;
                self.indent -= 1;
                if !els.is_empty() {
                    self.push("} else {");
                    self.indent += 1;
                    self.emit_block(els)?;
                    self.indent -= 1;
                }
                self.push("}");
                Ok(())
            }
            CStmt::For {
                init,
                cond,
                step,
                body,
                line,
            } => {
                check_bounded_loop(cond, step, body, *line, self.prog)?;
                self.enter();
                self.emit_stmt(init)?;
                let c = self.to_bool(cond)?;
                self.push(&format!("while {c} {{"));
                self.indent += 1;
                self.loop_depth += 1;
                self.emit_block(body)?;
                self.emit_stmt(step)?;
                self.loop_depth -= 1;
                self.indent -= 1;
                self.push("}");
                self.leave();
                Ok(())
            }
            CStmt::While { cond, body, line } => {
                // a while loop needs the same termination argument as a
                // canonical counted for; the checker below accepts the
                // common `i < N { …; i += k; }` shape.
                let (step_idx, fake_step) = body
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(_, s)| matches!(s, CStmt::Assign { .. }))
                    .map(|(i, s)| (i, s.clone()))
                    .ok_or_else(|| {
                        format!(
                            "line {line}: `while` loop has no counted step — rewrite as a bounded `for`"
                        )
                    })?;
                let without_step: Vec<CStmt> = body
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != step_idx)
                    .map(|(_, s)| s.clone())
                    .collect();
                check_bounded_loop(cond, &fake_step, &without_step, *line, self.prog)?;
                let c = self.to_bool(cond)?;
                self.push(&format!("while {c} {{"));
                self.indent += 1;
                self.loop_depth += 1;
                self.emit_block(body)?;
                self.loop_depth -= 1;
                self.indent -= 1;
                self.push("}");
                Ok(())
            }
            CStmt::Return(e, line) => {
                match e {
                    None => {
                        self.push("return 0;");
                    }
                    Some(e) => {
                        let (s, t) = self.lower(e)?;
                        let rs = match self.cur_ret() {
                            Some(want) => self.coerce(s, t, &want)?,
                            None => s,
                        };
                        self.push(&format!("return {rs};"));
                        let _ = line;
                    }
                }
                Ok(())
            }
            CStmt::Break(line) => {
                if self.loop_depth == 0 {
                    return Err(format!("line {line}: `break` outside a loop"));
                }
                self.push("break;");
                Ok(())
            }
            CStmt::Continue(line) => Err(format!(
                "line {line}: `continue` is not in the deterministic subset"
            )),
            CStmt::Expr(e) => {
                let (s, t) = self.lower(e)?;
                if t == ETy::Void {
                    self.push(&format!("{s};"));
                } else {
                    self.push(&format!("{s};"));
                }
                Ok(())
            }
            CStmt::Block(b) => self.emit_block(b),
        }
    }

    fn cur_ret(&self) -> Option<ETy> {
        // the return type is stored as a field on the emitter via the
        // current function; look it up from the program.
        self.prog
            .func(&self.cur_fn)
            .map(|f| ety_of(&f.ret))
            .filter(|t| *t != ETy::Void)
    }

    fn emit_decl(&mut self, d: &CDecl) -> Result<(), String> {
        if let Some(n) = d.array {
            if !d.ty.is_scalar() {
                return Err(format!(
                    "line {}: arrays of non-integers are not in the deterministic subset",
                    d.line
                ));
            }
            let items: Vec<String> = match &d.init {
                Some(CInit::List(xs)) => {
                    if xs.len() > n {
                        return Err(format!(
                            "line {}: too many initializers for `{}` (length {n})",
                            d.line, d.name
                        ));
                    }
                    let mut out = Vec::new();
                    for x in xs {
                        out.push(self.to_int(x)?.0);
                    }
                    while out.len() < n {
                        out.push("0".into());
                    }
                    out
                }
                Some(CInit::Expr(_)) => {
                    return Err(format!(
                        "line {}: array `{}` needs a brace initializer",
                        d.line, d.name
                    ))
                }
                None => vec!["0".to_string(); n],
            };
            let cy = self.bind(&d.name, ETy::Array(d.ty.clone(), n));
            self.push(&format!("var {cy} = [{}];", items.join(", ")));
            return Ok(());
        }
        let ty = ety_of(&d.ty);
        match &d.init {
            Some(CInit::Expr(e)) => {
                if let ETy::Struct(s) = &ty {
                    // a struct value in Coyote is reference-like; C assigns
                    // by value, so materialize a fresh literal copy.
                    let (rs, rt) = self.lower(e)?;
                    let rs = self.coerce(rs, rt, &ty)?;
                    let tmp = self.fresh("__decl");
                    self.push(&format!("var {tmp} = {rs};"));
                    let fields = &self.prog.structs[s].fields;
                    let lit: Vec<String> = fields
                        .iter()
                        .map(|f| format!("{}: {tmp}.{}", f.name, f.name))
                        .collect();
                    let cy = self.bind(&d.name, ty.clone());
                    self.push(&format!("var {cy} = {s} {{ {} }};", lit.join(", ")));
                } else {
                    let (rs, rt) = self.lower(e)?;
                    let rs = self.coerce(rs, rt, &ty)?;
                    let cy = self.bind(&d.name, ty.clone());
                    self.push(&format!("var {cy} = {rs};"));
                }
            }
            Some(CInit::List(_)) => {
                return Err(format!(
                    "line {}: brace initializer on scalar `{}`",
                    d.line, d.name
                ))
            }
            None => {
                let init = match &ty {
                    ETy::Struct(s) => {
                        let fields = &self.prog.structs[s].fields;
                        let lit: Vec<String> =
                            fields.iter().map(|f| format!("{}: 0", f.name)).collect();
                        format!("{s} {{ {} }}", lit.join(", "))
                    }
                    _ => "0".into(),
                };
                let cy = self.bind(&d.name, ty.clone());
                self.push(&format!("var {cy} = {init};"));
            }
        }
        Ok(())
    }

    fn lower_lvalue(&mut self, t: &CLValue) -> Result<(String, ETy, bool), String> {
        match t {
            CLValue::Var(n) => {
                let v = self
                    .lookup(n)
                    .ok_or_else(|| format!("unknown variable `{n}`"))?
                    .clone();
                Ok((v.cy, v.ty, true))
            }
            CLValue::Field(base, f) => {
                let (bs, bt, _) = self.lower_lvalue(base)?;
                match bt {
                    ETy::Struct(s) => {
                        let ft = self.prog.field_type(&s, f).ok_or_else(|| {
                            format!("`{s}` has no field `{f}`")
                        })?;
                        Ok((format!("{bs}.{f}"), ety_of(&ft), true))
                    }
                    other => Err(format!("field access on {}", show_ety(&other))),
                }
            }
            CLValue::Index(base, idx) => {
                let (bs, bt, _) = self.lower_lvalue(base)?;
                match bt {
                    ETy::Array(el, _) => {
                        let (is, _) = self.to_int(idx)?;
                        Ok((format!("{bs}[{is}]"), ety_of(&el), true))
                    }
                    other => Err(format!("indexing {}", show_ety(&other))),
                }
            }
        }
    }

    fn emit_assign(
        &mut self,
        target: &CLValue,
        op: CAssignOp,
        expr: &CExpr,
        line: usize,
    ) -> Result<(), String> {
        let (tgt, tt, _) = self.lower_lvalue(target)?;
        if op == CAssignOp::Set {
            // struct assignment is a deep copy, not an alias
            if let ETy::Struct(s) = &tt {
                let (rs, rt) = self.lower(expr)?;
                let rs = self.coerce(rs, rt, &tt)?;
                let tmp = self.fresh(&format!("__copy{}", self.used.len()));
                self.push(&format!("var {tmp} = {rs};"));
                let fields = &self.prog.structs[s].fields;
                let lit: Vec<String> = fields
                    .iter()
                    .map(|f| format!("{}: {tmp}.{}", f.name, f.name))
                    .collect();
                self.push(&format!("{tgt} = {s} {{ {} }};", lit.join(", ")));
                return Ok(());
            }
            let (rs, rt) = self.lower(expr)?;
            let rs = self.coerce(rs, rt, &tt)?;
            self.push(&format!("{tgt} = {rs};"));
            return Ok(());
        }
        let bop = match op {
            CAssignOp::Add => CBinOp::Add,
            CAssignOp::Sub => CBinOp::Sub,
            CAssignOp::Mul => CBinOp::Mul,
            CAssignOp::Div => CBinOp::Div,
            CAssignOp::Mod => CBinOp::Mod,
            CAssignOp::BitAnd => CBinOp::BitAnd,
            CAssignOp::BitOr => CBinOp::BitOr,
            CAssignOp::BitXor => CBinOp::BitXor,
            CAssignOp::Shl => CBinOp::Shl,
            CAssignOp::Shr => CBinOp::Shr,
            CAssignOp::Set => unreachable!(),
        };
        let (rs, rt) = self.to_int(expr)?;
        // shift amounts in compound assignments must be literal
        let rs = if matches!(bop, CBinOp::Shl | CBinOp::Shr) {
            let k = const_eval(expr, self.prog).ok_or_else(|| {
                format!("line {line}: shift amount must be a constant in 0..63")
            })?;
            if !(0..64).contains(&k) {
                return Err(format!("line {line}: shift amount {k} is outside 0..63"));
            }
            k.to_string()
        } else {
            rs
        };
        let rt = if matches!(bop, CBinOp::Shl | CBinOp::Shr) {
            ETy::I64
        } else {
            rt
        };
        let (combined, _) = self.combine(bop, &(tgt.clone(), tt.clone()), &(rs, rt), line)?;
        self.push(&format!("{tgt} = {combined};"));
        Ok(())
    }
}

fn show_ety(t: &ETy) -> String {
    match t {
        ETy::I64 => "i64".into(),
        ETy::U64 => "u64".into(),
        ETy::Bool => "bool".into(),
        ETy::Void => "void".into(),
        ETy::Struct(s) => s.clone(),
        ETy::Array(el, n) => format!("[{}; {n}]", el.show()),
    }
}

/// Conservative termination check: every loop must have a literal bound
/// and a constant monotone step on one induction variable. The importer
/// refuses unbounded loops rather than risk a verification hang.
fn check_bounded_loop(
    cond: &CExpr,
    step: &CStmt,
    body: &[CStmt],
    line: usize,
    prog: &CProgram,
) -> Result<(), String> {
    let Some((var, _bound, want_pos)) = classify_bound(cond, prog) else {
        return Err(format!(
            "line {line}: loop condition is not a literal bound (`i < N`, `i <= N`, …) — unbounded loops are not in the deterministic subset"
        ));
    };
    let (step_var, delta) = match step {
        CStmt::Assign {
            target: CLValue::Var(n),
            op,
            expr,
            ..
        } => {
            let d = const_eval(expr, prog).ok_or_else(|| {
                format!("line {line}: loop step on `{n}` must be a constant")
            })?;
            let d = match op {
                CAssignOp::Add => d,
                CAssignOp::Sub => -d,
                CAssignOp::Set => {
                    return Err(format!(
                        "line {line}: loop step must be `{n} += k` / `{n} -= k`"
                    ))
                }
                _ => {
                    return Err(format!(
                        "line {line}: loop step on `{n}` must be addition/subtraction"
                    ))
                }
            };
            (n.clone(), d)
        }
        _ => {
            return Err(format!(
                "line {line}: loop step must be `i += k` / `i -= k` on the bound variable"
            ))
        }
    };
    if step_var != var {
        return Err(format!(
            "line {line}: loop bound is on `{var}` but the step updates `{step_var}`"
        ));
    }
    if delta == 0 || (delta > 0) != want_pos {
        return Err(format!(
            "line {line}: loop step on `{var}` does not move toward its literal bound"
        ));
    }
    // the body may not write the induction variable (the step is the
    // only writer); nested loops that shadow the name are rejected.
    let mut writes = Vec::new();
    collect_writes_stmts(body, &mut writes);
    if writes.iter().any(|n| n == &var) {
        return Err(format!(
            "line {line}: loop body writes `{var}` — the counted step must be the only update"
        ));
    }
    // recurse
    for s in body {
        match s {
            CStmt::For {
                init: _,
                cond,
                step,
                body,
                line,
            } => check_bounded_loop(cond, step, body, *line, prog)?,
            CStmt::While { cond, body, line } => {
                let (step_idx, st) = body
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(_, s)| matches!(s, CStmt::Assign { .. }))
                    .map(|(i, s)| (i, s.clone()))
                    .ok_or_else(|| {
                        format!("line {line}: `while` loop needs a counted step")
                    })?;
                let without_step: Vec<CStmt> = body
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != step_idx)
                    .map(|(_, s)| s.clone())
                    .collect();
                check_bounded_loop(cond, &st, &without_step, *line, prog)?;
            }
            CStmt::Block(b) => {
                for s in b {
                    match s {
                        CStmt::For { cond, step, body, line, .. } => {
                            check_bounded_loop(cond, step, body, *line, prog)?
                        }
                        CStmt::While { cond, body, line } => {
                            let (step_idx, st) = body
                                .iter()
                                .enumerate()
                                .rev()
                                .find(|(_, s)| matches!(s, CStmt::Assign { .. }))
                                .map(|(i, s)| (i, s.clone()))
                                .ok_or_else(|| {
                                    format!("line {line}: `while` loop needs a counted step")
                                })?;
                            let without_step: Vec<CStmt> = body
                                .iter()
                                .enumerate()
                                .filter(|(i, _)| *i != step_idx)
                                .map(|(_, s)| s.clone())
                                .collect();
                            check_bounded_loop(cond, &st, &without_step, *line, prog)?;
                        }
                        CStmt::Block(inner) => {
                            for s in inner {
                                if let CStmt::For { cond, step, body, line, .. } = s {
                                    check_bounded_loop(cond, step, body, *line, prog)?;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// `i < N` (positive) or `N > i` (positive), with the literal bound and
/// the direction the induction variable must move.
fn classify_bound(e: &CExpr, prog: &CProgram) -> Option<(String, i64, bool)> {
    let CExprKind::Binary(op, a, b) = &e.kind else {
        return None;
    };
    if !matches!(
        op,
        CBinOp::Lt | CBinOp::Le | CBinOp::Gt | CBinOp::Ge
    ) {
        return None;
    }
    if let (CExprKind::Ident(n), Some(bound)) = (&a.kind, const_eval(b, prog)) {
        let pos = matches!(op, CBinOp::Lt | CBinOp::Le);
        return Some((n.clone(), bound, pos));
    }
    if let (Some(bound), CExprKind::Ident(n)) = (const_eval(a, prog), &b.kind) {
        let pos = matches!(op, CBinOp::Gt | CBinOp::Ge);
        return Some((n.clone(), bound, pos));
    }
    None
}

fn collect_writes_stmts(body: &[CStmt], out: &mut Vec<String>) {
    for s in body {
        match s {
            CStmt::Assign {
                target: CLValue::Var(n),
                ..
            } => out.push(n.clone()),
            CStmt::Assign { .. }
            | CStmt::Decl(_)
            | CStmt::Return(_, _)
            | CStmt::Break(_)
            | CStmt::Continue(_)
            | CStmt::Expr(_) => {}
            CStmt::If { then, els, .. } => {
                collect_writes_stmts(then, out);
                collect_writes_stmts(els, out);
            }
            CStmt::For { init, body, .. } => {
                collect_writes_stmts(std::slice::from_ref(init), out);
                collect_writes_stmts(body, out);
            }
            CStmt::While { body, .. } | CStmt::Block(body) => {
                collect_writes_stmts(body, out);
            }
        }
    }
}
