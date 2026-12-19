//! `coyote-apple debug <file.cy> [--fn NAME] [--steps N] [--script "cmd1;cmd2"] [--json]`
//!
//! Reversible time-travel debugger. Runs a `rev host fn` forward N times,
//! records a SHA-256 checkpoint of the state at every tick and a
//! hash-chained witness log over those checkpoints, then supports
//! scriptable backward stepping:
//!
//!   step          move forward to the next recorded tick
//!   step-back     invoke the compiler-derived inverse and verify the
//!                 recovered state hash matches the previous checkpoint
//!   rewind-to N   repeat verified backward/forward steps to tick N
//!   where         show current tick and hash
//!   verify        recheck the full hash chain and the current state
//!   help, quit
//!
//! Any inverse step that does not reproduce the recorded checkpoint
//! fails closed. The context tape is one context tuple per step, never a
//! copy of the state history beyond the checkpoints.

use coyote::hostck::{HFnT, HProgram, RTy, StructDef};
use coyote::lower::sha256_hex;
use coyote::typeck::Checked;
use coyote::vm::{Val, Vm};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::path::Path;
use std::rc::Rc;

const GENESIS: &str = "cydebug-genesis-v1";

fn usage() -> ! {
    eprintln!("usage: coyote-apple debug <file.cy> [--fn NAME] [--steps N] [--script \"step-back;rewind-to 0;verify\"] [--json]");
    std::process::exit(2);
}

fn synth_val(
    ty: &RTy,
    salt: usize,
    structs: &[StructDef],
    vm: &mut Vm,
) -> Result<Val, String> {
    let n = (salt * 37 + 11) as i64;
    Ok(match ty {
        RTy::I64 => Val::I(n % 1000 - 500),
        RTy::F64 => Val::F((n % 200 - 100) as f64 / 4.0),
        RTy::Bool => Val::B(salt % 2 == 0),
        RTy::Str => Val::S(Rc::from(format!("s{salt}"))),
        RTy::Tensor(cty) => {
            let count = cty.numel().max(1) as usize;
            let lanes: Vec<f32> = (0..count)
                .map(|i| (((i * 7 + salt * 13 + 3) % 17) as i64 - 8) as f32)
                .collect();
            vm.alloc_tensor_dt(cty.clone(), lanes)
        }
        RTy::Struct(si) => {
            let Some((_, fields)) = structs.get(*si as usize) else {
                return Err(format!("debug: unknown struct index {si}"));
            };
            let mut vals = Vec::with_capacity(fields.len());
            for (i, (_, fty)) in fields.iter().enumerate() {
                vals.push(synth_val(fty, salt + i + 1, structs, vm)?);
            }
            Val::St(*si, Rc::new(RefCell::new(vals)))
        }
        other => {
            return Err(format!(
                "debug: unsupported host type for synthesis ({other:?})"
            ))
        }
    })
}

fn deep_val(v: &Val, vm: &mut Vm) -> Val {
    match v {
        Val::St(si, fields) => {
            let copied: Vec<Val> = fields.borrow().iter().map(|f| deep_val(f, vm)).collect();
            Val::St(*si, Rc::new(RefCell::new(copied)))
        }
        Val::V(xs) => Val::V(Rc::new(RefCell::new(
            xs.borrow().iter().map(|x| deep_val(x, vm)).collect(),
        ))),
        Val::M(kvs) => Val::M(Rc::new(RefCell::new(
            kvs.borrow()
                .iter()
                .map(|(k, v)| (deep_val(k, vm), deep_val(v, vm)))
                .collect(),
        ))),
        Val::En(ei, vi, vals) => Val::En(
            *ei,
            *vi,
            Rc::new(vals.iter().map(|x| deep_val(x, vm)).collect()),
        ),
        Val::T(h) => {
            let ty = vm
                .tensor_ty(*h)
                .expect("debug: bad tensor handle")
                .clone();
            let data = vm.tensor_slice(*h).map(|d| d.to_vec()).unwrap_or_default();
            vm.alloc_tensor_dt(ty, data)
        }
        other => other.clone(),
    }
}

/// Canonical, bit-exact state serialization. Floats use raw IEEE bits;
/// tensors include dtype/dims and every lane's raw bits.
fn canonical(v: &Val, vm: &Vm) -> Result<String, String> {
    match v {
        Val::Unit => Ok("unit".into()),
        Val::I(x) => Ok(format!("i64:{x}")),
        Val::F(x) => Ok(format!("f64:{:016x}", x.to_bits())),
        Val::B(x) => Ok(format!("bool:{}", if *x { 1 } else { 0 })),
        Val::S(x) => Ok(format!("str:{}:{x}", x.len())),
        Val::V(xs) => {
            let mut s = String::from("vec[");
            for x in xs.borrow().iter() {
                s.push_str(&canonical(x, vm)?);
                s.push(';');
            }
            s.push(']');
            Ok(s)
        }
        Val::M(kvs) => {
            let mut s = String::from("map[");
            for (k, val) in kvs.borrow().iter() {
                s.push_str(&canonical(k, vm)?);
                s.push('=');
                s.push_str(&canonical(val, vm)?);
                s.push(';');
            }
            s.push(']');
            Ok(s)
        }
        Val::St(si, fields) => {
            let mut s = format!("struct{si}[");
            for x in fields.borrow().iter() {
                s.push_str(&canonical(x, vm)?);
                s.push(';');
            }
            s.push(']');
            Ok(s)
        }
        Val::En(ei, vi, vals) => {
            let mut s = format!("enum{ei}:{vi}[");
            for x in vals.iter() {
                s.push_str(&canonical(x, vm)?);
                s.push(';');
            }
            s.push(']');
            Ok(s)
        }
        Val::T(h) => {
            let ty = vm
                .tensor_ty(*h)
                .ok_or_else(|| "debug: bad tensor handle in state".to_string())?;
            let data = vm
                .tensor_slice(*h)
                .ok_or_else(|| "debug: tensor data missing in state".to_string())?;
            let mut s = format!("tensor:{:?}:{:?}[", ty.dt, ty.dims);
            for x in data {
                s.push_str(&format!("{:08x},", x.to_bits()));
            }
            s.push(']');
            Ok(s)
        }
        Val::Tok { id, epoch } => Ok(format!("token:{id}:{epoch}")),
        Val::Peer(p) => Ok(format!("peer:{p}")),
        _ => Err("debug: state value cannot be serialized canonically".into()),
    }
}

fn state_digest(v: &Val, vm: &Vm) -> Result<(String, String), String> {
    let repr = canonical(v, vm)?;
    let hash = sha256_hex(repr.as_bytes());
    Ok((repr, hash))
}

#[derive(Clone)]
struct Checkpoint {
    tick: usize,
    state_repr: String,
    state_hash: String,
    chain_hash: String,
}

struct Session {
    vm: Vm,
    fwd: String,
    inv: String,
    fwd_args: Vec<(String, RTy)>,
    inv_args: Vec<(String, RTy)>,
    steps: usize,
    tick: usize,
    quiet: bool,
    cur: Val,
    ctxs: Vec<Vec<Val>>,
    checkpoints: Vec<Checkpoint>,
}

impl Session {
    fn new(
        ast: &coyote::ast::Program,
        ck: &Checked,
        only: Option<&str>,
        steps: usize,
    ) -> Result<Self, String> {
        if steps == 0 {
            return Err("debug: --steps must be >= 1".into());
        }
        let host = ck
            .host
            .as_ref()
            .ok_or_else(|| "debug: no host program in checked input".to_string())?;
        let pairs = crate::revcheck::host_rev_pairs(ast);
        let (fwd, inv) = match only {
            Some(name) => pairs
                .iter()
                .find(|(f, _)| f == name)
                .cloned()
                .ok_or_else(|| format!("debug: no rev host fn `{name}`"))?,
            None => pairs
                .first()
                .cloned()
                .ok_or_else(|| "debug: no rev host fn in program".to_string())?,
        };
        let fwd_t = find_fn(host, &fwd)
            .ok_or_else(|| format!("debug: forward `{fwd}` missing from compiled host program"))?
            .clone();
        let inv_t = find_fn(host, &inv)
            .ok_or_else(|| format!("debug: inverse `{inv}` missing (run typecheck_all)"))?
            .clone();
        if fwd_t.args.len() != inv_t.args.len() {
            return Err(format!(
                "debug: inverse arity {} != forward {}",
                inv_t.args.len(),
                fwd_t.args.len()
            ));
        }
        let mut vm = Vm::new(host, Vec::new(), "debug").map_err(|e| e)?;
        let structs = host.structs.clone();
        let mut cur = synth_val(&fwd_t.args[0].1, 0, &structs, &mut vm)?;
        let (repr0, hash0) = state_digest(&cur, &vm)?;
        let chain0 = sha256_hex(format!("{GENESIS}|0|{hash0}").as_bytes());
        let mut checkpoints = vec![Checkpoint {
            tick: 0,
            state_repr: repr0,
            state_hash: hash0,
            chain_hash: chain0,
        }];
        let mut ctxs: Vec<Vec<Val>> = Vec::with_capacity(steps);

        for step in 0..steps {
            let mut ctx = Vec::with_capacity(fwd_t.args.len().saturating_sub(1));
            for (i, (_, ty)) in fwd_t.args.iter().enumerate().skip(1) {
                ctx.push(synth_val(ty, step * 97 + i, &structs, &mut vm)?);
            }
            let mut args = Vec::with_capacity(fwd_t.args.len());
            args.push(deep_val(&cur, &mut vm));
            for c in &ctx {
                args.push(deep_val(c, &mut vm));
            }
            let out = vm
                .call_fn(&fwd, args)
                .map_err(|e| format!("debug: forward `{fwd}` step {step}: {e}"))?;
            cur = out;
            let (repr, hash) = state_digest(&cur, &vm)?;
            let tick = step + 1;
            let prev = checkpoints
                .last()
                .map(|c| c.chain_hash.clone())
                .unwrap_or_else(|| GENESIS.to_string());
            let chain = sha256_hex(format!("{prev}|{tick}|{hash}").as_bytes());
            checkpoints.push(Checkpoint {
                tick,
                state_repr: repr,
                state_hash: hash,
                chain_hash: chain,
            });
            ctxs.push(ctx);
        }

        Ok(Self {
            vm,
            fwd,
            inv,
            fwd_args: fwd_t
                .args
                .iter()
                .map(|(n, t)| (n.clone(), t.clone()))
                .collect(),
            inv_args: inv_t
                .args
                .iter()
                .map(|(n, t)| (n.clone(), t.clone()))
                .collect(),
            steps,
            tick: steps,
            cur,
            ctxs,
            checkpoints,
            quiet: false,
        })
    }

    fn say(&self, msg: impl AsRef<str>) {
        if !self.quiet {
            println!("{}", msg.as_ref());
        }
    }

    fn verify_chain(&self) -> Result<(), String> {
        if self.checkpoints.is_empty() {
            return Err("debug: empty checkpoint chain".into());
        }
        let mut prev = GENESIS.to_string();
        for (i, cp) in self.checkpoints.iter().enumerate() {
            if cp.tick != i {
                return Err(format!(
                    "debug: checkpoint order broken at index {i} (tick {})",
                    cp.tick
                ));
            }
            let fresh_state = sha256_hex(cp.state_repr.as_bytes());
            if fresh_state != cp.state_hash {
                return Err(format!(
                    "debug: checkpoint {} state hash tampered",
                    cp.tick
                ));
            }
            let fresh_chain = sha256_hex(format!("{prev}|{}|{}", cp.tick, cp.state_hash).as_bytes());
            if fresh_chain != cp.chain_hash {
                return Err(format!(
                    "debug: witness chain broken at tick {}",
                    cp.tick
                ));
            }
            prev = fresh_chain;
        }
        if self.tick >= self.checkpoints.len() {
            return Err(format!("debug: current tick {} out of range", self.tick));
        }
        let (_, cur_hash) = state_digest(&self.cur, &self.vm)?;
        if cur_hash != self.checkpoints[self.tick].state_hash {
            return Err(format!(
                "debug: current state does not match checkpoint at tick {}",
                self.tick
            ));
        }
        Ok(())
    }

    fn step_back(&mut self) -> Result<(), String> {
        if self.tick == 0 {
            return Err("debug: already at tick 0".into());
        }
        let target = self.tick - 1;
        let ctx = self
            .ctxs
            .get(target)
            .cloned()
            .ok_or_else(|| format!("debug: context tape missing for step {target}"))?;
        let mut args = Vec::with_capacity(self.inv_args.len());
        args.push(deep_val(&self.cur, &mut self.vm));
        for c in &ctx {
            args.push(deep_val(c, &mut self.vm));
        }
        let back = self
            .vm
            .call_fn(&self.inv, args)
            .map_err(|e| format!("debug: inverse `{}` step {target}: {e}", self.inv))?;
        let (_, hash) = state_digest(&back, &self.vm)?;
        if hash != self.checkpoints[target].state_hash {
            return Err(format!(
                "debug: inverse mismatch at tick {target}: got {} want {}",
                &hash[..12.min(hash.len())],
                &self.checkpoints[target].state_hash[..12.min(self.checkpoints[target].state_hash.len())]
            ));
        }
        self.cur = back;
        self.tick = target;
        Ok(())
    }

    fn step_forward(&mut self) -> Result<(), String> {
        if self.tick >= self.steps {
            return Err(format!("debug: already at final tick {}", self.steps));
        }
        let from = self.tick;
        let ctx = self
            .ctxs
            .get(from)
            .cloned()
            .ok_or_else(|| format!("debug: context tape missing for step {from}"))?;
        let mut args = Vec::with_capacity(self.fwd_args.len());
        args.push(deep_val(&self.cur, &mut self.vm));
        for c in &ctx {
            args.push(deep_val(c, &mut self.vm));
        }
        let out = self
            .vm
            .call_fn(&self.fwd, args)
            .map_err(|e| format!("debug: forward `{}` step {from}: {e}", self.fwd))?;
        let (_, hash) = state_digest(&out, &self.vm)?;
        let target = from + 1;
        if hash != self.checkpoints[target].state_hash {
            return Err(format!(
                "debug: forward mismatch at tick {target}: got {} want {}",
                &hash[..12.min(hash.len())],
                &self.checkpoints[target].state_hash[..12.min(self.checkpoints[target].state_hash.len())]
            ));
        }
        self.cur = out;
        self.tick = target;
        Ok(())
    }

    fn rewind_to(&mut self, target: usize) -> Result<(), String> {
        if target > self.steps {
            return Err(format!(
                "debug: rewind-to {target} exceeds recorded ticks 0..={}",
                self.steps
            ));
        }
        while self.tick > target {
            self.step_back()?;
        }
        while self.tick < target {
            self.step_forward()?;
        }
        Ok(())
    }

    fn command(&mut self, line: &str) -> Result<bool, String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            return Ok(true);
        }
        match parts[0] {
            "step" => {
                if parts.len() != 1 {
                    return Err("debug: usage: step".into());
                }
                self.step_forward()?;
                let msg = format!(
                    "tick {} · {}",
                    self.tick, self.checkpoints[self.tick].state_hash
                );
                self.say(msg);
            }
            "step-back" => {
                if parts.len() != 1 {
                    return Err("debug: usage: step-back".into());
                }
                self.step_back()?;
                let msg = format!(
                    "tick {} · {}",
                    self.tick, self.checkpoints[self.tick].state_hash
                );
                self.say(msg);
            }
            "rewind-to" => {
                if parts.len() != 2 {
                    return Err("debug: usage: rewind-to <tick>".into());
                }
                let target: usize = parts[1]
                    .parse()
                    .map_err(|_| format!("debug: bad tick `{}`", parts[1]))?;
                self.rewind_to(target)?;
                let msg = format!(
                    "tick {} · {}",
                    self.tick, self.checkpoints[self.tick].state_hash
                );
                self.say(msg);
            }
            "where" => {
                let msg = format!(
                    "tick {}/{} · {}",
                    self.tick, self.steps, self.checkpoints[self.tick].state_hash
                );
                self.say(msg);
            }
            "verify" => {
                self.verify_chain()?;
                let msg = format!(
                    "chain ok · {} checkpoints · tick {} · {}",
                    self.checkpoints.len(),
                    self.tick,
                    self.checkpoints[self.tick].chain_hash
                );
                self.say(msg);
            }
            "help" => {
                self.say("commands: step, step-back, rewind-to <tick>, where, verify, help, quit");
            }
            "quit" | "exit" => return Ok(false),
            other => return Err(format!("debug: unknown command `{other}`")),
        }
        Ok(true)
    }

    fn execute(&mut self, script: &str) -> Result<(), String> {
        for line in split_commands(script) {
            if !self.command(&line)? {
                break;
            }
        }
        Ok(())
    }
}

fn find_fn<'a>(host: &'a HProgram, name: &str) -> Option<&'a HFnT> {
    host.fns.iter().find(|f| f.name == name)
}

fn split_commands(text: &str) -> Vec<String> {
    text.split(|c| c == ';' || c == '\n')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn debug_file(
    file: &Path,
    only: Option<&str>,
    steps: usize,
    script: Option<&str>,
    quiet: bool,
) -> Result<Session, String> {
    let (_src, ast) = coyote::parser::parse_file(file).map_err(|d| d.to_string())?;
    let ck = coyote::typeck::check_all(&ast).map_err(|d| d.to_string())?;
    let mut s = Session::new(&ast, &ck, only, steps)?;
    s.quiet = quiet;

    if let Some(script) = script {
        s.execute(script)?;
    } else if io::stdin().is_terminal() {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        let mut line = String::new();
        loop {
            print!("debug> ");
            io::stdout().flush().map_err(|e| e.to_string())?;
            line.clear();
            let n = input.read_line(&mut line).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            if !s.command(line.trim())? {
                break;
            }
        }
    } else {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())?;
        s.execute(&text)?;
    }
    s.verify_chain()?;
    Ok(s)
}

pub fn run(args: &[String]) -> Result<(), i32> {
    let mut file: Option<String> = None;
    let mut only: Option<String> = None;
    let mut steps: usize = 8;
    let mut script: Option<String> = None;
    let mut json_out = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--fn" => {
                let Some(v) = args.get(i + 1) else { usage() };
                only = Some(v.clone());
                i += 2;
            }
            "--steps" => {
                let Some(v) = args.get(i + 1) else { usage() };
                steps = v.parse().unwrap_or_else(|_| usage());
                i += 2;
            }
            "--script" => {
                let Some(v) = args.get(i + 1) else { usage() };
                script = Some(v.clone());
                i += 2;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            s if s.starts_with('-') => {
                eprintln!("debug: unknown flag `{s}`");
                return Err(2);
            }
            s => {
                if file.is_some() {
                    eprintln!("debug: unexpected argument `{s}`");
                    return Err(2);
                }
                file = Some(s.to_string());
                i += 1;
            }
        }
    }
    let Some(file) = file else { usage() };
    let r = debug_file(Path::new(&file), only.as_deref(), steps, script.as_deref(), json_out);
    match r {
        Ok(s) => {
            let last = s.checkpoints.last().unwrap();
            if json_out {
                let cps: Vec<Value> = s
                    .checkpoints
                    .iter()
                    .map(|c| {
                        json!({
                            "tick": c.tick,
                            "state_sha256": c.state_hash,
                            "chain_sha256": c.chain_hash,
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    json!({
                        "spec": "cydebug/0.1",
                        "file": file,
                        "forward": s.fwd,
                        "inverse": s.inv,
                        "steps": s.steps,
                        "tick": s.tick,
                        "held": true,
                        "checkpoints": cps,
                        "chain_head": last.chain_hash,
                    })
                );
            } else {
                println!(
                    "PASS debug: {} ↔ {} · tick {}/{} · chain {} · {} checkpoints verified",
                    s.fwd,
                    s.inv,
                    s.tick,
                    s.steps,
                    last.chain_hash,
                    s.checkpoints.len()
                );
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("✗ {e}");
            Err(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debugger_steps_back_and_rewinds_bit_exact() {
        let src = r#"
            rev host fn bump(st: i64, g: i64) -> i64 {
                var w = st;
                w -= g;
                return w;
            }
            host fn main() -> i64 { return 0; }
        "#;
        let ast = coyote::parser::parse(src).expect("parse");
        let ck = coyote::typeck::check_all(&ast).expect("check");
        let mut s = Session::new(&ast, &ck, Some("bump"), 4).expect("session");
        assert_eq!(s.tick, 4);
        s.execute("step-back;rewind-to 0;verify")
            .expect("script must pass");
        assert_eq!(s.tick, 0);
        assert_eq!(s.checkpoints.len(), 5);
        s.verify_chain().expect("chain verified");
        s.rewind_to(4).expect("forward rewind must verify");
        assert_eq!(s.tick, 4);
    }

    #[test]
    fn debugger_rejects_bad_command() {
        let src = r#"
            rev host fn bump(st: i64, g: i64) -> i64 {
                var w = st;
                w -= g;
                return w;
            }
            host fn main() -> i64 { return 0; }
        "#;
        let ast = coyote::parser::parse(src).expect("parse");
        let ck = coyote::typeck::check_all(&ast).expect("check");
        let mut s = Session::new(&ast, &ck, None, 2).expect("session");
        assert!(s.execute("rewind-to 99").is_err());
        assert!(s.execute("nope").is_err());
        assert!(s.rewind_to(0).is_ok());
        assert_eq!(s.tick, 0);
    }
}
