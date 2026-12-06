//! session — multiparty session types for the fleet.
//!
//! A `.mps` file declares a **global type** (a choreography): which role
//! sends which label to which role, in what order, with recursion and
//! choices. `coyote-apple sessions`:
//!
//! 1. parses the global type and validates it (roles defined, labels
//!    unique per choice, `continue` bound, recursion guarded);
//! 2. **projects** it to a local type for every role (Honda–Yoshida–
//!    Carbone projection) and rejects a global type that a role cannot
//!    observe (a choice whose branches project differently for an
//!    uninvolved role);
//! 3. optionally replays a JSONL message trace against each role's local
//!    type, so the fleet's actual communication is checked against the
//!    choreography.
//!
//! A well-formed, projectable global type is deadlock-free by the
//! multiparty session-types theorem: every local type is a deterministic
//! sequence of sends/receives, and the ensemble cannot get stuck. The
//! claim records the projections and, when a trace is given, each role's
//! monitor result.
//!
//! Grammar:
//!
//! ```text
//! session Name {
//!   roles A, B, C;
//!   A -> B : hello(str);
//!   rec Loop {
//!     B -> C : work(f16[64]);
//!     C -> A : { done, more(f16[64]) { continue Loop } };
//!   }
//! }
//! ```
//!
//! A choice is terminal in its block; each branch carries its own body.
//! `end` closes a branch. `continue X` re-enters `rec X`.

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;


#[derive(Debug, Clone, PartialEq, Eq)]
pub enum G {
    End,
    Msg {
        from: String,
        to: String,
        label: String,
        payload: Option<String>,
        cont: Box<G>,
    },
    Choice {
        from: String,
        to: String,
        branches: Vec<(String, Option<String>, G)>,
    },
    Rec {
        name: String,
        body: Box<G>,
    },
    Continue(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Local {
    End,
    Send(String, String, Box<Local>),
    Recv(String, String, Box<Local>),
    Select(String, Vec<(String, Local)>),
    Branch(String, Vec<(String, Local)>),
    Rec(String, Box<Local>),
    Continue(String),
}

#[derive(Debug, Clone)]
pub struct Session {
    pub name: String,
    pub roles: BTreeSet<String>,
    pub global: G,
}

// ---------------------------------------------------------------------------
// parser
// ---------------------------------------------------------------------------

struct P {
    c: Vec<char>,
    i: usize,
}

impl P {
    fn new(s: &str) -> Self {
        P { c: s.chars().collect(), i: 0 }
    }
    fn ws(&mut self) {
        while self.i < self.c.len() && self.c[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<char> {
        self.ws();
        self.c.get(self.i).copied()
    }
    fn eat(&mut self, s: &str) -> bool {
        self.ws();
        let n = s.chars().count();
        if self.i + n > self.c.len() {
            return false;
        }
        if self.c[self.i..self.i + n].iter().copied().eq(s.chars()) {
            self.i += n;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<(), String> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(format!("expected `{s}` at char {}", self.i))
        }
    }
    fn ident(&mut self) -> Result<String, String> {
        self.ws();
        let start = self.i;
        while let Some(c) = self.c.get(self.i).copied() {
            if c.is_alphanumeric() || c == '_' {
                self.i += 1;
            } else {
                break;
            }
        }
        if self.i == start {
            return Err(format!("expected identifier at char {}", self.i));
        }
        Ok(self.c[start..self.i].iter().collect())
    }
    fn payload(&mut self) -> Result<String, String> {
        self.expect("(")?;
        let start = self.i;
        while let Some(c) = self.c.get(self.i).copied() {
            if c == ')' {
                let s: String = self.c[start..self.i].iter().collect();
                self.i += 1;
                return Ok(s.trim().to_string());
            }
            self.i += 1;
        }
        Err("unterminated payload".into())
    }
}

fn strip_comments(src: &str) -> String {
    src.lines()
        .map(|l| {
            let cut = l.find('#').or_else(|| l.find("//")).unwrap_or(l.len());
            &l[..cut]
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn parse_global(p: &mut P) -> Result<G, String> {
    p.ws();
    while p.eat(";") {}
    p.ws();
    match p.peek() {
        None | Some('}') => return Ok(G::End),
        _ => {}
    }
    if p.eat("end") {
        p.eat(";");
        return Ok(G::End);
    }
    if p.eat("rec") {
        let name = p.ident()?;
        p.expect("{")?;
        let body = parse_global(p)?;
        p.expect("}")?;
        p.eat(";");
        return Ok(G::Rec { name, body: Box::new(body) });
    }
    if p.eat("continue") {
        let name = p.ident()?;
        p.eat(";");
        return Ok(G::Continue(name));
    }
    let from = p.ident()?;
    p.expect("->")?;
    let to = p.ident()?;
    p.expect(":")?;
    p.ws();
    if p.peek() == Some('{') {
        p.expect("{")?;
        let mut branches = Vec::new();
        loop {
            p.ws();
            if p.eat("}") {
                break;
            }
            let label = p.ident()?;
            let payload = if p.peek() == Some('(') {
                Some(p.payload()?)
            } else {
                None
            };
            p.expect("{")?;
            let body = parse_global(p)?;
            p.expect("}")?;
            branches.push((label, payload, body));
            p.ws();
            p.eat(",");
            p.eat(";");
        }
        if branches.is_empty() {
            return Err("choice has no branches".into());
        }
        p.eat(";");
        return Ok(G::Choice { from, to, branches });
    }
    let label = p.ident()?;
    let payload = if p.peek() == Some('(') {
        Some(p.payload()?)
    } else {
        None
    };
    let cont = parse_global(p)?;
    Ok(G::Msg {
        from,
        to,
        label,
        payload,
        cont: Box::new(cont),
    })
}

fn parse_session(src: &str) -> Result<Session, String> {
    let clean = strip_comments(src);
    let mut p = P::new(&clean);
    p.expect("session")?;
    let name = p.ident()?;
    p.expect("{")?;
    let mut roles = BTreeSet::new();
    p.ws();
    if p.eat("roles") {
        loop {
            p.ws();
            if p.eat(";") {
                break;
            }
            let r = p.ident()?;
            roles.insert(r);
            p.ws();
            p.eat(",");
        }
    }
    if roles.is_empty() {
        return Err("session needs a `roles` list".into());
    }
    let global = parse_global(&mut p)?;
    p.expect("}")?;
    Ok(Session { name, roles, global })
}

// ---------------------------------------------------------------------------
// validation + projection
// ---------------------------------------------------------------------------

fn walk_roles(g: &G, out: &mut BTreeSet<String>) {
    match g {
        G::Msg { from, to, cont, .. } => {
            out.insert(from.clone());
            out.insert(to.clone());
            walk_roles(cont, out);
        }
        G::Choice { from, to, branches } => {
            out.insert(from.clone());
            out.insert(to.clone());
            for (_, _, b) in branches {
                walk_roles(b, out);
            }
        }
        G::Rec { body, .. } => walk_roles(body, out),
        G::End | G::Continue(_) => {}
    }
}

fn has_message(g: &G) -> bool {
    match g {
        G::Msg { .. } | G::Choice { .. } => true,
        G::Rec { body, .. } => has_message(body),
        G::End | G::Continue(_) => false,
    }
}

fn validate(g: &G, roles: &BTreeSet<String>, scope: &mut Vec<String>) -> Result<(), String> {
    match g {
        G::End => Ok(()),
        G::Msg { from, to, cont, .. } => {
            if !roles.contains(from) || !roles.contains(to) {
                return Err(format!("message {from}->{to} names an undeclared role"));
            }
            validate(cont, roles, scope)
        }
        G::Choice { from, to, branches } => {
            if !roles.contains(from) || !roles.contains(to) {
                return Err(format!("choice {from}->{to} names an undeclared role"));
            }
            let mut labels = BTreeSet::new();
            for (label, _, body) in branches {
                if !labels.insert(label.clone()) {
                    return Err(format!("duplicate choice label `{label}` from {from}->{to}"));
                }
                validate(body, roles, scope)?;
            }
            Ok(())
        }
        G::Rec { name, body } => {
            if !has_message(body) {
                return Err(format!("rec `{name}` is unguarded (no messages in its body)"));
            }
            scope.push(name.clone());
            let r = validate(body, roles, scope);
            scope.pop();
            r
        }
        G::Continue(name) => {
            if !scope.contains(name) {
                return Err(format!("continue `{name}` is not bound by an enclosing rec"));
            }
            Ok(())
        }
    }
}

/// Roles that occur in each `rec` body.
fn rec_zones(g: &G, out: &mut BTreeMap<String, BTreeSet<String>>) {
    if let G::Rec { name, body } = g {
        let mut rs = BTreeSet::new();
        walk_roles(body, &mut rs);
        out.insert(name.clone(), rs);
    }
    match g {
        G::Msg { cont, .. } => rec_zones(cont, out),
        G::Choice { branches, .. } => {
            for (_, _, b) in branches {
                rec_zones(b, out);
            }
        }
        G::Rec { body, .. } => rec_zones(body, out),
        G::End | G::Continue(_) => {}
    }
}

fn project(
    g: &G,
    role: &str,
    zones: &BTreeMap<String, BTreeSet<String>>,
) -> Result<Local, String> {
    match g {
        G::End => Ok(Local::End),
        G::Msg { from, to, label, cont, .. } => {
            let rest = project(cont, role, zones)?;
            if role == from {
                Ok(Local::Send(to.clone(), label.clone(), Box::new(rest)))
            } else if role == to {
                Ok(Local::Recv(from.clone(), label.clone(), Box::new(rest)))
            } else {
                Ok(rest)
            }
        }
        G::Choice { from, to, branches } => {
            if role == from {
                let mut bs = Vec::new();
                for (l, _, b) in branches {
                    bs.push((l.clone(), project(b, role, zones)?));
                }
                Ok(Local::Select(to.clone(), bs))
            } else if role == to {
                let mut bs = Vec::new();
                for (l, _, b) in branches {
                    bs.push((l.clone(), project(b, role, zones)?));
                }
                Ok(Local::Branch(from.clone(), bs))
            } else {
                let mut merged: Option<Local> = None;
                for (_, _, b) in branches {
                    let l = project(b, role, zones)?;
                    match &merged {
                        None => merged = Some(l),
                        Some(m) if *m == l => {}
                        Some(_) => {
                            return Err(format!(
                                "role `{role}` cannot observe choice {from}->{to}: branches project differently"
                            ))
                        }
                    }
                }
                Ok(merged.unwrap_or(Local::End))
            }
        }
        G::Rec { name, body } => {
            let inner = project(body, role, zones)?;
            if inner == Local::End {
                Ok(Local::End)
            } else {
                Ok(Local::Rec(name.clone(), Box::new(inner)))
            }
        }
        G::Continue(name) => {
            let involved = zones.get(name).map(|r| r.contains(role)).unwrap_or(false);
            if involved {
                Ok(Local::Continue(name.clone()))
            } else {
                Ok(Local::End)
            }
        }
    }
}

fn show_local(l: &Local) -> String {
    match l {
        Local::End => "end".into(),
        Local::Send(to, label, c) => format!("{to}!{label}.{}", show_local(c)),
        Local::Recv(from, label, c) => format!("{from}?{label}.{}", show_local(c)),
        Local::Select(to, bs) => {
            let parts: Vec<String> = bs
                .iter()
                .map(|(l, c)| format!("{l}: {}", show_local(c)))
                .collect();
            format!("{to}⊕{{{}}}", parts.join(", "))
        }
        Local::Branch(from, bs) => {
            let parts: Vec<String> = bs
                .iter()
                .map(|(l, c)| format!("{l}: {}", show_local(c)))
                .collect();
            format!("{from}&{{{}}}", parts.join(", "))
        }
        Local::Rec(name, body) => format!("rec {name}.{}", show_local(body)),
        Local::Continue(name) => format!("continue {name}"),
    }
}

fn local_actions(l: &Local) -> u64 {
    match l {
        Local::End | Local::Continue(_) => 0,
        Local::Send(_, _, c) | Local::Recv(_, _, c) => 1 + local_actions(c),
        Local::Select(_, bs) | Local::Branch(_, bs) => {
            1 + bs.iter().map(|(_, c)| local_actions(c)).max().unwrap_or(0)
        }
        Local::Rec(_, body) => local_actions(body),
    }
}

// ---------------------------------------------------------------------------
// trace monitor
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Ev {
    Send { to: String, label: String },
    Recv { from: String, label: String },
}

fn parse_trace(text: &str) -> Result<Vec<(String, String, String)>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .map_err(|e| format!("trace line {}: {e}", i + 1))?;
        let from = v["from"].as_str().ok_or_else(|| format!("trace line {}: missing from", i + 1))?;
        let to = v["to"].as_str().ok_or_else(|| format!("trace line {}: missing to", i + 1))?;
        let label = v["label"].as_str().ok_or_else(|| format!("trace line {}: missing label", i + 1))?;
        out.push((from.to_string(), to.to_string(), label.to_string()));
    }
    Ok(out)
}

fn events_for(role: &str, trace: &[(String, String, String)]) -> Vec<Ev> {
    let mut evs = Vec::new();
    for (from, to, label) in trace {
        if from == role {
            evs.push(Ev::Send { to: to.clone(), label: label.clone() });
        } else if to == role {
            evs.push(Ev::Recv { from: from.clone(), label: label.clone() });
        }
    }
    evs
}

fn match_local(
    l: &Local,
    evs: &[Ev],
    pos: &mut usize,
    env: &BTreeMap<String, Local>,
    prefix: bool,
) -> Result<bool, String> {
    match l {
        Local::End => {
            if *pos == evs.len() {
                Ok(true)
            } else {
                Err(format!("extra event after end: {:?}", evs[*pos]))
            }
        }
        Local::Send(to, label, cont) => {
            if *pos >= evs.len() {
                return if prefix { Ok(false) } else { Err(format!("trace ended before send {to}!{label}")) };
            }
            match &evs[*pos] {
                Ev::Send { to: t, label: l2 } if t == to && l2 == label => {
                    *pos += 1;
                    match_local(cont, evs, pos, env, prefix)
                }
                other => Err(format!("expected send {to}!{label}, got {other:?}")),
            }
        }
        Local::Recv(from, label, cont) => {
            if *pos >= evs.len() {
                return if prefix { Ok(false) } else { Err(format!("trace ended before recv {from}?{label}")) };
            }
            match &evs[*pos] {
                Ev::Recv { from: f, label: l2 } if f == from && l2 == label => {
                    *pos += 1;
                    match_local(cont, evs, pos, env, prefix)
                }
                other => Err(format!("expected recv {from}?{label}, got {other:?}")),
            }
        }
        Local::Select(to, bs) => {
            if *pos >= evs.len() {
                return if prefix { Ok(false) } else { Err(format!("trace ended before select {to}")) };
            }
            match &evs[*pos] {
                Ev::Send { to: t, label } if t == to => {
                    let Some((_, next)) = bs.iter().find(|(l, _)| l == label) else {
                        let labels: Vec<&str> = bs.iter().map(|(l, _)| l.as_str()).collect();
                        return Err(format!("select {to}: label `{label}` not in {labels:?}"));
                    };
                    *pos += 1;
                    match_local(next, evs, pos, env, prefix)
                }
                other => Err(format!("expected select {to}, got {other:?}")),
            }
        }
        Local::Branch(from, bs) => {
            if *pos >= evs.len() {
                return if prefix { Ok(false) } else { Err(format!("trace ended before branch {from}")) };
            }
            match &evs[*pos] {
                Ev::Recv { from: f, label } if f == from => {
                    let Some((_, next)) = bs.iter().find(|(l, _)| l == label) else {
                        let labels: Vec<&str> = bs.iter().map(|(l, _)| l.as_str()).collect();
                        return Err(format!("branch {from}: label `{label}` not in {labels:?}"));
                    };
                    *pos += 1;
                    match_local(next, evs, pos, env, prefix)
                }
                other => Err(format!("expected branch {from}, got {other:?}")),
            }
        }
        Local::Rec(name, body) => {
            let mut env2 = env.clone();
            env2.insert(name.clone(), (**body).clone());
            match_local(body, evs, pos, &env2, prefix)
        }
        Local::Continue(name) => {
            let Some(next) = env.get(name) else {
                return Err(format!("unbound continue `{name}`"));
            };
            match_local(next, evs, pos, env, prefix)
        }
    }
}

// ---------------------------------------------------------------------------
// verb
// ---------------------------------------------------------------------------

pub fn check(text: &str, trace: Option<&str>, prefix: bool) -> Result<(bool, Value), String> {
    let s = parse_session(text)?;
    let mut violations: Vec<Value> = Vec::new();

    if let Err(e) = validate(&s.global, &s.roles, &mut Vec::new()) {
        violations.push(json!({"kind": "well_formed", "detail": e}));
    }
    let mut zones = BTreeMap::new();
    rec_zones(&s.global, &mut zones);

    let mut projections: Vec<Value> = Vec::new();
    let mut locals: BTreeMap<String, Local> = BTreeMap::new();
    for role in &s.roles {
        match project(&s.global, role, &zones) {
            Ok(l) => {
                projections.push(json!({
                    "role": role,
                    "local": show_local(&l),
                    "actions": local_actions(&l),
                }));
                locals.insert(role.clone(), l);
            }
            Err(e) => {
                violations.push(json!({"kind": "projection", "role": role, "detail": e}));
            }
        }
    }

    let mut trace_claim = Value::Null;
    if let Some(tr) = trace {
        let msgs = parse_trace(tr)?;
        let mut roles_out = Vec::new();
        let mut trace_ok = true;
        for role in &s.roles {
            let evs = events_for(role, &msgs);
            let local = match locals.get(role) {
                Some(l) => l,
                None => continue,
            };
            let mut pos = 0usize;
            let res = match_local(local, &evs, &mut pos, &BTreeMap::new(), prefix);
            let (ok, completed) = match &res {
                Ok(done) => (true, *done),
                Err(_) => (false, false),
            };
            trace_ok &= ok;
            roles_out.push(json!({
                "role": role,
                "ok": ok,
                "completed": completed,
                "consumed": pos,
                "events": evs.len(),
                "error": res.err(),
            }));
        }
        // every message must name a role and be observed
        for (i, (from, to, label)) in msgs.iter().enumerate() {
            if !s.roles.contains(from) || !s.roles.contains(to) {
                trace_ok = false;
                violations.push(json!({
                    "kind": "trace_role",
                    "line": i + 1,
                    "detail": format!("message {from}->{to}:{label} names an undeclared role"),
                }));
            }
        }
        if !trace_ok {
            violations.push(json!({
                "kind": "trace",
                "detail": "the fleet trace does not conform to the projected local types",
            }));
        }
        trace_claim = json!({
            "provided": true,
            "messages": msgs.len(),
            "prefix_allowed": prefix,
            "roles": roles_out,
        });
    }

    let held = violations.is_empty();
    Ok((
        held,
        json!({
            "held": held,
            "session": s.name,
            "roles": s.roles,
            "well_formed": !violations.iter().any(|v| v["kind"] == "well_formed"),
            "projections": projections,
            "trace": trace_claim,
            "violations": violations,
            "note": if held {
                "the global type is well-formed and every role projects deterministically; a conforming fleet cannot deadlock"
            } else {
                "the session type is ill-formed, unprojectable, or the fleet trace drifts"
            },
        }),
    ))
}

/// Check the `// @session <path> [trace=<path>] [prefix]` directive that
/// a `.cy` program may carry, resolving paths relative to the program.
/// No directive is a vacuous pass.
pub fn check_directives(src: &str, base: &Path) -> Result<(bool, Value), String> {
    let mut spec: Option<String> = None;
    for line in src.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("//") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(tail) = rest.strip_prefix("@session") else {
            continue;
        };
        if !tail.is_empty() && !tail.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        spec = Some(tail.trim().to_string());
        break;
    }
    let Some(spec) = spec else {
        return Ok((
            true,
            json!({"held": true, "note": "no @session declared"}),
        ));
    };
    let mut global: Option<String> = None;
    let mut trace: Option<String> = None;
    let mut prefix = false;
    for tok in spec.split_whitespace() {
        if tok == "prefix" {
            prefix = true;
        } else if let Some(p) = tok.strip_prefix("trace=") {
            trace = Some(p.to_string());
        } else if global.is_none() {
            global = Some(tok.to_string());
        } else {
            return Err(format!("@session: unexpected token `{tok}`"));
        }
    }
    let global = global.ok_or("@session needs a global type path")?;
    let gpath = base.join(&global);
    let text = std::fs::read_to_string(&gpath)
        .map_err(|e| format!("{}: {e}", gpath.display()))?;
    let trace_text = match &trace {
        Some(t) => {
            let tp = base.join(t);
            Some(
                std::fs::read_to_string(&tp)
                    .map_err(|e| format!("{}: {e}", tp.display()))?,
            )
        }
        None => None,
    };
    let (held, claim) = check(&text, trace_text.as_deref(), prefix)?;
    let mut claim = claim;
    claim["global_path"] = json!(global);
    claim["trace_path"] = json!(trace);
    Ok((held, claim))
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let Some(file) = args.iter().find(|a| !a.starts_with('-')) else {
        eprintln!("usage: coyote-apple sessions <global.mps> [--role R] [--trace t.jsonl] [--prefix] [--json]");
        return Err(2);
    };
    let json_out = args.iter().any(|a| a == "--json");
    let prefix = args.iter().any(|a| a == "--prefix");
    let role = args
        .iter()
        .position(|a| a == "--role")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let trace_path = args
        .iter()
        .position(|a| a == "--trace")
        .and_then(|i| args.get(i + 1))
        .cloned();

    let r = (|| -> Result<(), String> {
        let src = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        let trace = match &trace_path {
            Some(p) => Some(std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?),
            None => None,
        };
        let (held, claim) = check(&src, trace.as_deref(), prefix)?;

        if json_out {
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "file": file,
                    "mode": "sessions",
                    "claim": claim,
                    "verdict": if held { "pass" } else { "fail" },
                }))
                .unwrap()
            );
        } else if let Some(r) = role {
            if let Some(ps) = claim["projections"].as_array() {
                match ps.iter().find(|p| p["role"].as_str() == Some(r.as_str())) {
                    Some(p) => println!("{}", p["local"].as_str().unwrap_or("?")),
                    None => return Err(format!("no role `{r}` in this session")),
                }
            }
        } else {
            println!("sessions — {file}");
            println!(
                "  session {} · roles: {}",
                claim["session"].as_str().unwrap_or("?"),
                claim["roles"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", "))
                    .unwrap_or_default()
            );
            if let Some(ps) = claim["projections"].as_array() {
                for p in ps {
                    println!(
                        "  {:<10} {}",
                        p["role"].as_str().unwrap_or("?"),
                        p["local"].as_str().unwrap_or("?")
                    );
                }
            }
            if let Some(vs) = claim["violations"].as_array() {
                for v in vs {
                    println!(
                        "  ✗ [{}] {} {}",
                        v["kind"].as_str().unwrap_or("?"),
                        v["role"].as_str().unwrap_or(""),
                        v["detail"].as_str().unwrap_or("")
                    );
                }
            }
            if claim["trace"]["provided"].as_bool().unwrap_or(false) {
                println!(
                    "  trace {} messages · {}",
                    claim["trace"]["messages"].as_u64().unwrap_or(0),
                    if prefix { "prefix mode" } else { "must complete" }
                );
                if let Some(rs) = claim["trace"]["roles"].as_array() {
                    for r in rs {
                        println!(
                            "  {} {:<10} consumed {}/{} {}",
                            if r["ok"].as_bool().unwrap_or(false) { "✓" } else { "✗" },
                            r["role"].as_str().unwrap_or("?"),
                            r["consumed"].as_u64().unwrap_or(0),
                            r["events"].as_u64().unwrap_or(0),
                            r["error"].as_str().unwrap_or("")
                        );
                    }
                }
            }
            println!(
                "{}",
                if held {
                    "✓ pass — well-formed, projectable, and (if traced) conforming"
                } else {
                    "✗ fail — the session type or fleet trace is broken"
                }
            );
        }
        if held {
            Ok(())
        } else {
            Err("session check failed".into())
        }
    })();
    r.map_err(|e| {
        eprintln!("✗ {e}");
        1
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AUTH: &str = r#"
session Auth {
  roles Client, Server, Auditor;
  Client -> Server : login(str);
  Server -> Auditor : audit(str);
  Server -> Client : {
    ok(str) { Server -> Auditor : outcome(str); Auditor -> Server : ack; end },
    denied(str) { Server -> Auditor : outcome(str); Auditor -> Server : ack; end }
  }
}
"#;

    const PIPELINE: &str = r#"
session Pipeline {
  roles Coord, Rank0, Rank1;
  Coord -> Rank0 : tokens(f16[64]);
  rec Loop {
    Rank0 -> Rank1 : hidden(f16[64]);
    Rank1 -> Coord : logits(f16[8]);
    Coord -> Rank0 : next(f16[64]);
    continue Loop;
  }
}
"#;

    #[test]
    fn parses_and_projects_auth() {
        let (held, claim) = check(AUTH, None, false).unwrap();
        assert!(held, "{claim}");
        let ps = claim["projections"].as_array().unwrap();
        assert_eq!(ps.len(), 3);
        let server = ps.iter().find(|p| p["role"] == "Server").unwrap();
        assert!(server["local"].as_str().unwrap().contains("Client⊕"));
        let client = ps.iter().find(|p| p["role"] == "Client").unwrap();
        assert!(client["local"].as_str().unwrap().contains("Server&"));
    }

    #[test]
    fn auth_trace_conforms() {
        let trace = r#"
{"from":"Client","to":"Server","label":"login"}
{"from":"Server","to":"Auditor","label":"audit"}
{"from":"Server","to":"Client","label":"ok"}
{"from":"Server","to":"Auditor","label":"outcome"}
{"from":"Auditor","to":"Server","label":"ack"}
"#;
        let (held, claim) = check(AUTH, Some(trace), false).unwrap();
        assert!(held, "{claim}");
        for r in claim["trace"]["roles"].as_array().unwrap() {
            assert_eq!(r["completed"], true, "{r}");
        }
    }

    #[test]
    fn wrong_label_trace_fails() {
        let trace = r#"
{"from":"Client","to":"Server","label":"login"}
{"from":"Server","to":"Auditor","label":"audit"}
{"from":"Server","to":"Client","label":"maybe"}
{"from":"Server","to":"Auditor","label":"outcome"}
{"from":"Auditor","to":"Server","label":"ack"}
"#;
        let (held, claim) = check(AUTH, Some(trace), false).unwrap();
        assert!(!held, "{claim}");
    }

    #[test]
    fn pipeline_projects_and_prefix_trace_conforms() {
        let trace = r#"
{"from":"Coord","to":"Rank0","label":"tokens"}
{"from":"Rank0","to":"Rank1","label":"hidden"}
{"from":"Rank1","to":"Coord","label":"logits"}
{"from":"Coord","to":"Rank0","label":"next"}
{"from":"Rank0","to":"Rank1","label":"hidden"}
"#;
        let (held, claim) = check(PIPELINE, Some(trace), true).unwrap();
        assert!(held, "{claim}");
        let rank0 = claim["trace"]["roles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["role"] == "Rank0")
            .unwrap();
        assert_eq!(rank0["completed"], false);
        assert_eq!(rank0["ok"], true);
    }

    #[test]
    fn pipeline_requires_prefix_mode() {
        let trace = r#"
{"from":"Coord","to":"Rank0","label":"tokens"}
{"from":"Rank0","to":"Rank1","label":"hidden"}
"#;
        let (held, _claim) = check(PIPELINE, Some(trace), false).unwrap();
        assert!(!held);
    }

    #[test]
    fn unprojectable_choice_is_rejected() {
        // Rank1 sees different behaviour in the two branches and is not
        // the sender or receiver of the choice.
        let src = r#"
session Bad {
  roles A, B, C;
  A -> B : {
    left { B -> C : x; end },
    right { end }
  }
}
"#;
        let (held, claim) = check(src, None, false).unwrap();
        assert!(!held, "{claim}");
        assert!(claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["kind"] == "projection"));
    }

    #[test]
    fn unbound_continue_is_rejected() {
        let src = r#"
session Bad {
  roles A, B;
  A -> B : hello;
  continue Nope;
}
"#;
        let (held, claim) = check(src, None, false).unwrap();
        assert!(!held, "{claim}");
        assert!(claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["kind"] == "well_formed"));
    }

    #[test]
    fn unguarded_recursion_is_rejected() {
        let src = r#"
session Bad {
  roles A, B;
  rec X { continue X; }
}
"#;
        let (held, claim) = check(src, None, false).unwrap();
        assert!(!held, "{claim}");
    }

    fn scratch(name: &str, body: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "coyote-session-{}-{name}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), body).unwrap();
        dir
    }

    #[test]
    fn no_session_directive_is_vacuous() {
        let (held, claim) = check_directives("host fn main() -> i64 { 0 }", Path::new(".")).unwrap();
        assert!(held);
        assert_eq!(claim["note"], "no @session declared");
    }

    #[test]
    fn directive_binds_global_type_and_trace() {
        let dir = scratch("g.mps", AUTH);
        std::fs::write(dir.join("t.jsonl"), "{\"from\":\"Client\",\"to\":\"Server\",\"label\":\"login\"}\n").unwrap();
        let src = "// @session g.mps trace=t.jsonl prefix\nhost fn main() -> i64 { return 0; }";
        let (held, claim) = check_directives(src, &dir).unwrap();
        assert!(held, "{claim}");
        assert_eq!(claim["global_path"], "g.mps");
        assert_eq!(claim["trace"]["messages"], 1);
        assert_eq!(claim["projections"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn directive_rejects_an_unprojectable_global_type() {
        let dir = scratch(
            "bad.mps",
            r#"
session Bad {
  roles A, B, C;
  A -> B : { left { B -> C : x; end }, right { end } }
}
"#,
        );
        let src = "// @session bad.mps\nhost fn main() -> i64 { return 0; }";
        let (held, claim) = check_directives(src, &dir).unwrap();
        assert!(!held, "{claim}");
        assert!(claim["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["kind"] == "projection"));
    }
}
