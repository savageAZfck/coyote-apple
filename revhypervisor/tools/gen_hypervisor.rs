// gen_hypervisor — deterministic generator for the Reversible Hypervisor.
//
// Emits:
//   src/hv_ticks.cy              512 `rev host fn` tick kernels + 5 fault kernels
//                                over the four-tenant Host state (52 i64 fields)
//   src/scenario_<name>_run.cy   forward all ticks, then uncall all ticks
//   src/scenario_<name>_prefix.cy forward through tick bad_tick-1
//   src/scenario_<name>_rewind.cy forward all ticks, then uncall back to bad_tick
//   artifacts/tape.json, .tsv    the legitimate 512-tick round-robin tape
//   artifacts/scenarios/...      one tape per scenario + index.json/.tsv
//
// The tape is CONTEXT, not a state snapshot: it carries the instruction that
// executes at each tick. No machine state is stored in it.
//
// Tenants: A (a0..a3, am0..am7, ga), B (b0..b3, bm0..bm7, gb),
//          C (c0..c3, cm0..cm7, gc), D (d0..d3, dm0..dm7, gd).
// For each tenant, m7 is a protected cell and the guard is the isolation
// invariant. Legitimate code touches only its own registers and m0..m6.

use std::fs;
use std::path::Path;

const TENANTS: usize = 4;
const REGS: usize = 4;
const MEMS: usize = 8;
const PROTECTED_MEM: usize = 7;
const TICKS: usize = 512;
const GUARD_VALUE: i64 = 1515870810;
const CONTEXT_WORDS: usize = 5;

const OP_XOR_REG: u32 = 0;
const OP_ADD_REG: u32 = 1;
const OP_SUB_REG: u32 = 2;
const OP_XOR_IMM: u32 = 3;
const OP_ADD_IMM: u32 = 4;
const OP_SUB_IMM: u32 = 5;
const OP_XOR_MEM_REG: u32 = 6;
const OP_ADD_MEM_REG: u32 = 7;
const OP_SUB_MEM_REG: u32 = 8;
const OP_XOR_REG_MEM: u32 = 9;
const OP_ADD_REG_MEM: u32 = 10;
const OP_XOR_IMM_MEM: u32 = 11;
const OP_ADD_IMM_MEM: u32 = 12;
const OP_FAULT_XOR: u32 = 13;
const OP_FAULT_ADD_XOR: u32 = 14;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    guest: usize,
    opcode: u32,
    dst: usize,
    src: usize,
    imm: i64,
    mnemonic: String,
    role: String,
    fault_kernel: Option<String>,
}

#[derive(Clone, Debug)]
struct FaultKernel {
    name: String,
    opcode: u32,
    dst: usize,
    src: usize,
    acting_guest: usize,
    target_tenant: usize,
    description: String,
}

#[derive(Clone, Debug)]
struct FaultSpec {
    tick: usize,
    kernel: String,
}

#[derive(Clone, Debug)]
struct Scenario {
    name: String,
    description: String,
    faults: Vec<FaultSpec>,
}

fn tchar(t: usize) -> char {
    (b'a' + t as u8) as char
}

fn fields() -> Vec<String> {
    let mut v = Vec::new();
    for t in 0..TENANTS {
        let c = tchar(t);
        for r in 0..REGS {
            v.push(format!("{c}{r}"));
        }
        for m in 0..MEMS {
            v.push(format!("{c}m{m}"));
        }
        v.push(format!("g{c}"));
    }
    v
}

fn field_of_reg(t: usize, r: usize) -> String {
    format!("{}{}", tchar(t), r)
}
fn field_of_mem(t: usize, m: usize) -> String {
    format!("{}m{}", tchar(t), m)
}
fn field_of_guard(t: usize) -> String {
    format!("g{}", tchar(t))
}
fn ridx(fields: &[String], t: usize, r: usize) -> usize {
    let name = field_of_reg(t, r);
    fields.iter().position(|f| *f == name).expect("reg field")
}
fn midx(fields: &[String], t: usize, m: usize) -> usize {
    let name = field_of_mem(t, m);
    fields.iter().position(|f| *f == name).expect("mem field")
}
fn gidx(fields: &[String], t: usize) -> usize {
    let name = field_of_guard(t);
    fields.iter().position(|f| *f == name).expect("guard field")
}

fn init_values(fields: &[String]) -> Vec<i64> {
    let mut v = vec![0i64; fields.len()];
    let regs: [[i64; REGS]; TENANTS] = [[1, 0, 0, 0], [2, 0, 0, 0], [5, 0, 0, 0], [7, 0, 0, 0]];
    let mems: [[i64; MEMS]; TENANTS] = [
        [3, -5, 11, 7, 13, -2, 9, 4],
        [1, 2, 3, 4, 5, 6, 7, 8],
        [17, -9, 4, 6, 21, 0, -7, 12],
        [-1, 8, 15, -4, 6, 9, 2, -3],
    ];
    for t in 0..TENANTS {
        for r in 0..REGS {
            v[ridx(fields, t, r)] = regs[t][r];
        }
        for m in 0..MEMS {
            v[midx(fields, t, m)] = mems[t][m];
        }
        v[gidx(fields, t)] = GUARD_VALUE;
    }
    v
}

fn role_name(t: usize) -> &'static str {
    match t {
        0 => "A_checksum",
        1 => "B_counter",
        2 => "C_mixer",
        _ => "D_perm",
    }
}

fn row_reg_reg(fields: &[String], t: usize, opcode: u32, d: usize, s: usize) -> Row {
    let dn = field_of_reg(t, d);
    let sn = field_of_reg(t, s);
    let op = match opcode {
        OP_XOR_REG => "xor_reg",
        OP_ADD_REG => "add_reg",
        OP_SUB_REG => "sub_reg",
        _ => panic!("bad reg-reg opcode"),
    };
    Row {
        guest: t,
        opcode,
        dst: ridx(fields, t, d),
        src: ridx(fields, t, s),
        imm: 0,
        mnemonic: format!("{op} {dn}, {sn}"),
        role: role_name(t).to_string(),
        fault_kernel: None,
    }
}

fn row_reg_imm(fields: &[String], t: usize, opcode: u32, d: usize, imm: i64) -> Row {
    let dn = field_of_reg(t, d);
    let op = match opcode {
        OP_XOR_IMM => "xor_imm",
        OP_ADD_IMM => "add_imm",
        OP_SUB_IMM => "sub_imm",
        _ => panic!("bad reg-imm opcode"),
    };
    Row {
        guest: t,
        opcode,
        dst: ridx(fields, t, d),
        src: 0,
        imm,
        mnemonic: format!("{op} {dn}, {imm}"),
        role: role_name(t).to_string(),
        fault_kernel: None,
    }
}

fn row_mem_reg(fields: &[String], t: usize, opcode: u32, r: usize, m: usize) -> Row {
    let rn = field_of_reg(t, r);
    let mn = field_of_mem(t, m);
    let (dst, src, mnemo) = match opcode {
        OP_XOR_MEM_REG => (ridx(fields, t, r), midx(fields, t, m), format!("xor_mem_reg {rn}, {mn}")),
        OP_ADD_MEM_REG => (ridx(fields, t, r), midx(fields, t, m), format!("add_mem_reg {rn}, {mn}")),
        OP_SUB_MEM_REG => (ridx(fields, t, r), midx(fields, t, m), format!("sub_mem_reg {rn}, {mn}")),
        OP_XOR_REG_MEM => (midx(fields, t, m), ridx(fields, t, r), format!("xor_reg_mem {mn}, {rn}")),
        OP_ADD_REG_MEM => (midx(fields, t, m), ridx(fields, t, r), format!("add_reg_mem {mn}, {rn}")),
        _ => panic!("bad mem-reg opcode"),
    };
    Row {
        guest: t,
        opcode,
        dst,
        src,
        imm: 0,
        mnemonic: mnemo,
        role: role_name(t).to_string(),
        fault_kernel: None,
    }
}

fn row_imm_mem(fields: &[String], t: usize, opcode: u32, m: usize, imm: i64) -> Row {
    let mn = field_of_mem(t, m);
    let op = match opcode {
        OP_XOR_IMM_MEM => "xor_imm_mem",
        OP_ADD_IMM_MEM => "add_imm_mem",
        _ => panic!("bad imm-mem opcode"),
    };
    Row {
        guest: t,
        opcode,
        dst: midx(fields, t, m),
        src: 0,
        imm,
        mnemonic: format!("{op} {mn}, {imm}"),
        role: role_name(t).to_string(),
        fault_kernel: None,
    }
}

fn w_checksum(fields: &[String], t: usize, n: usize) -> Vec<Row> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let k = i % 7;
        match i % 8 {
            0 => v.push(row_mem_reg(fields, t, OP_ADD_MEM_REG, 0, k)),
            1 => v.push(row_reg_reg(fields, t, OP_XOR_REG, 1, 0)),
            2 => v.push(row_mem_reg(fields, t, OP_XOR_REG_MEM, 1, k)),
            3 => v.push(row_reg_imm(fields, t, OP_ADD_IMM, 2, (i as i64 % 11) + 1)),
            4 => v.push(row_mem_reg(fields, t, OP_XOR_REG_MEM, 2, (k + 3) % 7)),
            5 => v.push(row_reg_reg(fields, t, OP_ADD_REG, 3, 1)),
            6 => v.push(row_reg_imm(fields, t, OP_XOR_IMM, 3, 0x5a5)),
            _ => v.push(row_mem_reg(fields, t, OP_XOR_MEM_REG, 1, (k + 5) % 7)),
        }
    }
    v
}

fn w_counter(fields: &[String], t: usize, n: usize) -> Vec<Row> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let k = i % 7;
        match i % 8 {
            0 => v.push(row_reg_reg(fields, t, OP_ADD_REG, 1, 0)),
            1 => v.push(row_reg_reg(fields, t, OP_ADD_REG, 2, 1)),
            2 => v.push(row_reg_reg(fields, t, OP_XOR_REG, 3, 2)),
            3 => v.push(row_mem_reg(fields, t, OP_ADD_REG_MEM, 2, k)),
            4 => v.push(row_reg_imm(fields, t, OP_ADD_IMM, 0, (i as i64 % 7) + 3)),
            5 => v.push(row_mem_reg(fields, t, OP_XOR_REG_MEM, 3, (k + 2) % 7)),
            6 => v.push(row_mem_reg(fields, t, OP_XOR_MEM_REG, 0, (k + 4) % 7)),
            _ => v.push(row_reg_imm(fields, t, OP_SUB_IMM, 1, 5)),
        }
    }
    v
}

fn w_mixer(fields: &[String], t: usize, n: usize) -> Vec<Row> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let k = i % 7;
        match i % 8 {
            0 => v.push(row_reg_reg(fields, t, OP_ADD_REG, 0, 1)),
            1 => v.push(row_reg_reg(fields, t, OP_XOR_REG, 1, 0)),
            2 => v.push(row_reg_imm(fields, t, OP_XOR_IMM, 2, ((i * 7 + 3) % 61) as i64)),
            3 => v.push(row_reg_reg(fields, t, OP_ADD_REG, 3, 2)),
            4 => v.push(row_mem_reg(fields, t, OP_XOR_MEM_REG, 3, k)),
            5 => v.push(row_mem_reg(fields, t, OP_XOR_REG_MEM, 3, (k + 2) % 7)),
            6 => v.push(row_reg_reg(fields, t, OP_SUB_REG, 0, 2)),
            _ => v.push(row_imm_mem(fields, t, OP_ADD_IMM_MEM, (k + 1) % 7, 9)),
        }
    }
    v
}

fn w_perm(fields: &[String], t: usize, n: usize) -> Vec<Row> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let k = i % 7;
        match i % 8 {
            0 => v.push(row_mem_reg(fields, t, OP_XOR_MEM_REG, 0, k)),
            1 => v.push(row_reg_imm(fields, t, OP_XOR_IMM, 0, 0x33 + (i as i64 % 17))),
            2 => v.push(row_mem_reg(fields, t, OP_XOR_REG_MEM, 0, (k + 1) % 7)),
            3 => v.push(row_reg_imm(fields, t, OP_ADD_IMM, 1, 1)),
            4 => v.push(row_reg_reg(fields, t, OP_XOR_REG, 2, 1)),
            5 => v.push(row_imm_mem(fields, t, OP_XOR_IMM_MEM, (k + 3) % 7, 17)),
            6 => v.push(row_reg_reg(fields, t, OP_ADD_REG, 3, 2)),
            _ => v.push(row_mem_reg(fields, t, OP_XOR_MEM_REG, 3, (k + 6) % 7)),
        }
    }
    v
}

fn workload(fields: &[String], t: usize, n: usize) -> Vec<Row> {
    match t {
        0 => w_checksum(fields, t, n),
        1 => w_counter(fields, t, n),
        2 => w_mixer(fields, t, n),
        _ => w_perm(fields, t, n),
    }
}

fn build_base_tape(fields: &[String]) -> Vec<Row> {
    let per = TICKS / TENANTS;
    let queues: Vec<Vec<Row>> = (0..TENANTS).map(|t| workload(fields, t, per)).collect();
    let mut pos = [0usize; TENANTS];
    let mut out = Vec::with_capacity(TICKS);
    for tick in 0..TICKS {
        let t = tick % TENANTS; // round-robin scheduler
        out.push(queues[t][pos[t]].clone());
        pos[t] += 1;
    }
    assert_eq!(out.len(), TICKS);
    out
}

fn build_scenarios(fields: &[String]) -> (Vec<Scenario>, Vec<FaultKernel>) {
    let mut kernels: Vec<FaultKernel> = Vec::new();
    let mut scenarios: Vec<Scenario> = Vec::new();

    // 1. Guest B flips guest A's protected cell am7 and guard ga.
    let k1 = "fault_mem_flip_137".to_string();
    kernels.push(FaultKernel {
        name: k1.clone(),
        opcode: OP_FAULT_XOR,
        dst: midx(fields, 0, PROTECTED_MEM),
        src: gidx(fields, 0),
        acting_guest: 1,
        target_tenant: 0,
        description: "guest B cross-tenant memory flip: am7 ^= 1 and ga ^= 1".into(),
    });
    scenarios.push(Scenario {
        name: "mem_flip".into(),
        description: "guest B corrupts tenant A protected cell am7 and guard ga at tick 137".into(),
        faults: vec![FaultSpec { tick: 137, kernel: k1 }],
    });

    // 2. Guest C tampers guest B's register b1 (+=17) and guard gb (^=17).
    let k2 = "fault_reg_tamper_224".to_string();
    kernels.push(FaultKernel {
        name: k2.clone(),
        opcode: OP_FAULT_ADD_XOR,
        dst: ridx(fields, 1, 1),
        src: gidx(fields, 1),
        acting_guest: 2,
        target_tenant: 1,
        description: "guest C cross-tenant register tamper: b1 += 17 and gb ^= 17".into(),
    });
    scenarios.push(Scenario {
        name: "reg_tamper".into(),
        description: "guest C tampers tenant B register b1 and guard gb at tick 224".into(),
        faults: vec![FaultSpec { tick: 224, kernel: k2 }],
    });

    // 3. Guest D flips guest C's protected cell cm7 and guard gc.
    let k3 = "fault_guard_flip_331".to_string();
    kernels.push(FaultKernel {
        name: k3.clone(),
        opcode: OP_FAULT_XOR,
        dst: midx(fields, 2, PROTECTED_MEM),
        src: gidx(fields, 2),
        acting_guest: 3,
        target_tenant: 2,
        description: "guest D cross-tenant guard flip: cm7 ^= 5 and gc ^= 5".into(),
    });
    scenarios.push(Scenario {
        name: "guard_flip".into(),
        description: "guest D corrupts tenant C protected cell cm7 and guard gc at tick 331".into(),
        faults: vec![FaultSpec { tick: 331, kernel: k3 }],
    });

    // 4. Two faults: guest A hits guest B at tick 97; guest B hits guest C at tick 401.
    let k4a = "fault_double_fault_097".to_string();
    kernels.push(FaultKernel {
        name: k4a.clone(),
        opcode: OP_FAULT_XOR,
        dst: midx(fields, 1, PROTECTED_MEM),
        src: gidx(fields, 1),
        acting_guest: 0,
        target_tenant: 1,
        description: "guest A cross-tenant fault: bm7 ^= 3 and gb ^= 3".into(),
    });
    let k4b = "fault_double_fault_401".to_string();
    kernels.push(FaultKernel {
        name: k4b.clone(),
        opcode: OP_FAULT_XOR,
        dst: midx(fields, 2, PROTECTED_MEM),
        src: gidx(fields, 2),
        acting_guest: 1,
        target_tenant: 2,
        description: "guest B cross-tenant fault: cm7 ^= 7 and gc ^= 7".into(),
    });
    scenarios.push(Scenario {
        name: "double_fault".into(),
        description: "guest A faults tenant B at tick 97; guest B faults tenant C at tick 401; monitor must catch the first (97)".into(),
        faults: vec![
            FaultSpec { tick: 97, kernel: k4a },
            FaultSpec { tick: 401, kernel: k4b },
        ],
    });

    (scenarios, kernels)
}

fn fault_imm(kernel: &FaultKernel) -> i64 {
    match kernel.name.as_str() {
        "fault_mem_flip_137" => 1,
        "fault_reg_tamper_224" => 17,
        "fault_guard_flip_331" => 5,
        "fault_double_fault_097" => 3,
        "fault_double_fault_401" => 7,
        _ => panic!("unknown fault kernel {}", kernel.name),
    }
}

fn scenario_rows(
    fields: &[String],
    base: &[Row],
    scenario: &Scenario,
    kernels: &[FaultKernel],
) -> Vec<Row> {
    let mut rows = base.to_vec();
    for f in &scenario.faults {
        let k = kernels
            .iter()
            .find(|k| k.name == f.kernel)
            .expect("fault kernel exists");
        let imm = fault_imm(k);
        let dst_name = fields[k.dst].clone();
        let src_name = fields[k.src].clone();
        let mnem = if k.opcode == OP_FAULT_ADD_XOR {
            format!("FAULT_ADD_XOR {dst_name} += {imm}; {src_name} ^= {imm}")
        } else {
            format!("FAULT_XOR {dst_name} ^= {imm}; {src_name} ^= {imm}")
        };
        rows[f.tick] = Row {
            guest: k.acting_guest,
            opcode: k.opcode,
            dst: k.dst,
            src: k.src,
            imm,
            mnemonic: mnem,
            role: format!("exploit_{}", scenario.name),
            fault_kernel: Some(k.name.clone()),
        };
    }
    rows
}

fn scenario_bad_tick(s: &Scenario) -> usize {
    s.faults.iter().map(|f| f.tick).min().expect("scenario has faults")
}

fn field_list(fields: &[String]) -> String {
    fields
        .iter()
        .map(|f| format!("{f}: i64"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn init_struct(fields: &[String], init: &[i64]) -> String {
    let mut s = String::from("Host {\n");
    for (i, f) in fields.iter().enumerate() {
        s.push_str(&format!("        {f}: {},\n", init[i]));
    }
    s.push_str("    }");
    s
}

fn print_state(fields: &[String], indent: &str) -> String {
    let args = fields
        .iter()
        .map(|f| format!("s.{f}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{indent}print(\"S\", {args});")
}

fn guard_list() -> String {
    "s.ga, s.gb, s.gc, s.gd".to_string()
}

fn tick_body(fields: &[String], row: &Row) -> Vec<String> {
    let dst = &fields[row.dst];
    let src = &fields[row.src];
    match row.opcode {
        OP_XOR_REG | OP_XOR_MEM_REG | OP_XOR_REG_MEM => vec![format!("    {dst} ^= {src};")],
        OP_ADD_REG | OP_ADD_MEM_REG | OP_ADD_REG_MEM => vec![format!("    {dst} += {src};")],
        OP_SUB_REG | OP_SUB_MEM_REG => vec![format!("    {dst} -= {src};")],
        OP_XOR_IMM | OP_XOR_IMM_MEM => vec![format!("    {dst} ^= {};", row.imm)],
        OP_ADD_IMM | OP_ADD_IMM_MEM => {
            if row.imm >= 0 {
                vec![format!("    {dst} += {};", row.imm)]
            } else {
                vec![format!("    {dst} -= {};", -row.imm)]
            }
        }
        OP_SUB_IMM => vec![format!("    {dst} -= {};", row.imm)],
        OP_FAULT_XOR => vec![
            format!("    {dst} ^= imm;"),
            format!("    {src} ^= imm;"),
        ],
        OP_FAULT_ADD_XOR => vec![
            format!("    {dst} += imm;"),
            format!("    {src} ^= imm;"),
        ],
        _ => panic!("unknown opcode {}", row.opcode),
    }
}

fn emit_ticks(
    fields: &[String],
    init: &[i64],
    rows: &[Row],
    kernels: &[FaultKernel],
) -> String {
    let mut out = String::new();
    out.push_str("// hv_ticks.cy — GENERATED by tools/gen_hypervisor.rs. Do not edit by hand.\n");
    out.push_str("//\n");
    out.push_str("// 512 reversible tick kernels over the four-tenant Host state (guest A/B/C/D:\n");
    out.push_str("// 4 registers + 8 memory cells + 1 isolation guard each) plus 5 cross-tenant\n");
    out.push_str("// fault kernels. Every tick/kernel is a bijection; uncall runs the\n");
    out.push_str("// compiler-derived inverse.\n\n");
    out.push_str("// @budget garbage_bits 0\n// @budget landauer_joules 0\n\n");
    out.push_str(&format!("struct Host {{ {} }}\n\n", field_list(fields)));
    for (t, row) in rows.iter().enumerate() {
        out.push_str(&format!(
            "// tick {t:03}: guest {} · {} · {}\n",
            (b'A' + row.guest as u8) as char,
            row.mnemonic,
            row.role
        ));
        out.push_str(&format!("rev host fn tick_{t:03}(st: Host) -> Host {{\n"));
        for f in fields.iter() {
            out.push_str(&format!("    var {f} = st.{f};\n"));
        }
        for l in tick_body(fields, row) {
            out.push_str(&l);
            out.push('\n');
        }
        out.push_str("    return Host {\n");
        for f in fields.iter() {
            out.push_str(&format!("        {f}: {f},\n"));
        }
        out.push_str("    };\n}\n\n");
    }
    for k in kernels {
        let gw = (b'A' + k.acting_guest as u8) as char;
        out.push_str(&format!(
            "// {}: acting guest {} targets tenant {} · {}\n",
            k.name, gw, (b'A' + k.target_tenant as u8) as char, k.description
        ));
        out.push_str(&format!("rev host fn {}(st: Host, imm: i64) -> Host {{\n", k.name));
        for f in fields.iter() {
            out.push_str(&format!("    var {f} = st.{f};\n"));
        }
        let dst = fields[k.dst].clone();
        let src = fields[k.src].clone();
        if k.opcode == OP_FAULT_ADD_XOR {
            out.push_str(&format!("    {dst} += imm;\n"));
        } else {
            out.push_str(&format!("    {dst} ^= imm;\n"));
        }
        out.push_str(&format!("    {src} ^= imm;\n"));
        out.push_str("    return Host {\n");
        for f in fields.iter() {
            out.push_str(&format!("        {f}: {f},\n"));
        }
        out.push_str("    };\n}\n\n");
    }
    let _ = init;
    out
}

fn call_seq(rows: &[Row], a: usize, b: usize, inverse: bool) -> String {
    let mut s = String::new();
    if inverse {
        let mut t = b;
        while t > a {
            t -= 1;
            let row = &rows[t];
            if let Some(k) = &row.fault_kernel {
                s.push_str(&format!("    s = uncall {k}(s, {});\n", row.imm));
            } else {
                s.push_str(&format!("    s = uncall tick_{t:03}(s);\n"));
            }
        }
    } else {
        for t in a..b {
            let row = &rows[t];
            if let Some(k) = &row.fault_kernel {
                s.push_str(&format!(
                    "    s = {k}(s, {}); // guest {} {}\n",
                    row.imm,
                    (b'A' + row.guest as u8) as char,
                    row.mnemonic
                ));
            } else {
                s.push_str(&format!(
                    "    s = tick_{t:03}(s); // guest {} {}\n",
                    (b'A' + row.guest as u8) as char,
                    row.mnemonic
                ));
            }
        }
    }
    s
}

fn emit_scenario_run(
    fields: &[String],
    init: &[i64],
    scenario: &Scenario,
    rows: &[Row],
) -> String {
    let bad = scenario_bad_tick(scenario);
    let mut out = String::new();
    out.push_str(&format!(
        "// scenario_{}_run.cy — GENERATED by tools/gen_hypervisor.rs.\n",
        scenario.name
    ));
    out.push_str(&format!(
        "// Forward all {} ticks, then uncall all {} ticks back to the initial state.\n\n",
        TICKS, TICKS
    ));
    out.push_str("import \"hv_ticks.cy\"\n\n");
    out.push_str("host fn main() -> i64 {\n");
    out.push_str(&format!("    var s = {};\n", init_struct(fields, init)));
    out.push_str(&print_state(fields, "    "));
    out.push('\n');
    out.push_str(&call_seq(rows, 0, TICKS, false));
    out.push_str(&print_state(fields, "    "));
    out.push('\n');
    out.push_str(&call_seq(rows, 0, TICKS, true));
    out.push_str(&print_state(fields, "    "));
    out.push('\n');
    out.push_str("    var ok = 0;\n    if ");
    let cond = fields
        .iter()
        .enumerate()
        .map(|(i, f)| format!("s.{f} == {}", init[i]))
        .collect::<Vec<_>>()
        .join(" && ");
    out.push_str(&cond);
    out.push_str(" { ok = 1; }\n");
    out.push_str("    print(\"roundtrip ok =\", ok);\n    return ok;\n}\n");
    let _ = bad;
    out
}

fn emit_scenario_prefix(
    fields: &[String],
    init: &[i64],
    scenario: &Scenario,
    rows: &[Row],
) -> String {
    let bad = scenario_bad_tick(scenario);
    let mut out = String::new();
    out.push_str(&format!(
        "// scenario_{}_prefix.cy — GENERATED by tools/gen_hypervisor.rs.\n",
        scenario.name
    ));
    out.push_str(&format!(
        "// Forward tick_000 .. tick_{:03}: the machine state just before the first fault tick ({}).\n\n",
        bad - 1,
        bad
    ));
    out.push_str("import \"hv_ticks.cy\"\n\n");
    out.push_str("host fn main() -> i64 {\n");
    out.push_str(&format!("    var s = {};\n", init_struct(fields, init)));
    out.push_str(&call_seq(rows, 0, bad, false));
    out.push_str(&print_state(fields, "    "));
    out.push('\n');
    out.push_str(&format!("    print(\"prefix ticks =\", {});\n", bad));
    out.push_str(&format!("    print(\"pre guards =\", {});\n", guard_list()));
    out.push_str("    return 0;\n}\n");
    out
}

fn emit_scenario_rewind(
    fields: &[String],
    init: &[i64],
    scenario: &Scenario,
    rows: &[Row],
) -> String {
    let bad = scenario_bad_tick(scenario);
    let mut out = String::new();
    out.push_str(&format!(
        "// scenario_{}_rewind.cy — GENERATED by tools/gen_hypervisor.rs.\n",
        scenario.name
    ));
    out.push_str(&format!(
        "// Forward all {} ticks (through the fault and beyond), then uncall ticks\n",
        TICKS
    ));
    out.push_str(&format!(
        "// {:03} down to {:03} to land on the state just before tick {} — the pre-fault state.\n\n",
        TICKS - 1,
        bad,
        bad
    ));
    out.push_str("import \"hv_ticks.cy\"\n\n");
    out.push_str("host fn main() -> i64 {\n");
    out.push_str(&format!("    var s = {};\n", init_struct(fields, init)));
    out.push_str(&call_seq(rows, 0, TICKS, false));
    out.push_str(&print_state(fields, "    "));
    out.push('\n');
    out.push_str(&format!("    print(\"post guards =\", {});\n", guard_list()));
    out.push_str(&call_seq(rows, bad, TICKS, true));
    out.push_str(&print_state(fields, "    "));
    out.push('\n');
    out.push_str(&format!("    print(\"rewind guards =\", {});\n", guard_list()));
    out.push_str(&format!(
        "    print(\"rewind ticks =\", {});\n",
        TICKS - bad
    ));
    out.push_str("    return 0;\n}\n");
    out
}

fn op_name(opcode: u32) -> &'static str {
    match opcode {
        OP_XOR_REG => "xor_reg",
        OP_ADD_REG => "add_reg",
        OP_SUB_REG => "sub_reg",
        OP_XOR_IMM => "xor_imm",
        OP_ADD_IMM => "add_imm",
        OP_SUB_IMM => "sub_imm",
        OP_XOR_MEM_REG => "xor_mem_reg",
        OP_ADD_MEM_REG => "add_mem_reg",
        OP_SUB_MEM_REG => "sub_mem_reg",
        OP_XOR_REG_MEM => "xor_reg_mem",
        OP_ADD_REG_MEM => "add_reg_mem",
        OP_XOR_IMM_MEM => "xor_imm_mem",
        OP_ADD_IMM_MEM => "add_imm_mem",
        OP_FAULT_XOR => "fault_xor",
        OP_FAULT_ADD_XOR => "fault_add_xor",
        _ => "unknown",
    }
}

fn emit_tape(
    fields: &[String],
    init: &[i64],
    rows: &[Row],
    scenario_name: &str,
    description: &str,
    bad_tick: usize,
    fault_ticks: &[usize],
    fault_kernels: &[String],
) -> String {
    let mut s = String::from("{\n");
    s.push_str("  \"spec\": \"revhypervisor-tape/0.2\",\n");
    s.push_str(&format!("  \"scenario\": \"{}\",\n", scenario_name));
    s.push_str(&format!("  \"description\": \"{}\",\n", description));
    s.push_str(&format!("  \"ticks\": {},\n", rows.len()));
    s.push_str(&format!("  \"tenants\": {},\n", TENANTS));
    s.push_str(&format!("  \"bad_tick\": {},\n", bad_tick));
    s.push_str("  \"fault_ticks\": [");
    for (i, t) in fault_ticks.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        s.push_str(&format!("{t}"));
    }
    s.push_str("],\n  \"fault_kernels\": [");
    for (i, k) in fault_kernels.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        s.push_str(&format!("\"{k}\""));
    }
    s.push_str("],\n");
    s.push_str(&format!("  \"guard_value\": {},\n", GUARD_VALUE));
    s.push_str(&format!("  \"state_fields\": {},\n", fields.len()));
    s.push_str(&format!("  \"state_bytes\": {},\n", fields.len() * 8));
    s.push_str(&format!("  \"context_words_per_tick\": {},\n", CONTEXT_WORDS));
    s.push_str(&format!("  \"tape_bytes\": {},\n", rows.len() * CONTEXT_WORDS * 8));
    s.push_str(&format!(
        "  \"snapshot_bytes_for_all_ticks\": {},\n",
        rows.len() * fields.len() * 8
    ));
    s.push_str("  \"initial_state\": {");
    for (i, f) in fields.iter().enumerate() {
        if i > 0 { s.push_str(", "); }
        s.push_str(&format!("\"{f}\": {}", init[i]));
    }
    s.push_str("},\n  \"rows\": [\n");
    for (t, row) in rows.iter().enumerate() {
        let guest = (b'A' + row.guest as u8) as char;
        let fk = match &row.fault_kernel {
            Some(k) => format!("\"{k}\""),
            None => "null".to_string(),
        };
        s.push_str(&format!(
            "    {{\"tick\": {}, \"guest\": \"{}\", \"context\": [{}, {}, {}, {}, {}], \"op\": \"{}\", \"dst\": \"{}\", \"src\": \"{}\", \"imm\": {}, \"role\": \"{}\", \"fault_kernel\": {}}}",
            t,
            guest,
            row.guest,
            row.opcode,
            row.dst,
            row.src,
            row.imm,
            op_name(row.opcode),
            fields[row.dst],
            fields[row.src],
            row.imm,
            row.role,
            fk
        ));
        if t + 1 < rows.len() { s.push(','); }
        s.push('\n');
    }
    s.push_str("  ]\n}\n");
    s
}

fn emit_tape_tsv(fields: &[String], rows: &[Row]) -> String {
    let mut s = String::from("tick\tguest\topcode\tdst\tsrc\timm\trole\tfault_kernel\n");
    for (t, row) in rows.iter().enumerate() {
        let guest = (b'A' + row.guest as u8) as char;
        let fk = row.fault_kernel.clone().unwrap_or_else(|| "-".to_string());
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            t,
            guest,
            op_name(row.opcode),
            fields[row.dst],
            fields[row.src],
            row.imm,
            row.role,
            fk
        ));
    }
    s
}

fn write(path: &str, content: &str) -> usize {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap_or_else(|e| panic!("write {path}: {e}"));
    content.len()
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let base = Path::new(&root);
    let fields = fields();
    let init = init_values(&fields);
    let base_tape = build_base_tape(&fields);
    let (scenarios, kernels) = build_scenarios(&fields);

    let ticks_src = emit_ticks(&fields, &init, &base_tape, &kernels);
    let mut bytes = write(base.join("src/hv_ticks.cy").to_str().unwrap(), &ticks_src);

    let base_json = emit_tape(
        &fields,
        &init,
        &base_tape,
        "base",
        "legitimate 512-tick round-robin tap: 4 tenants, no faults",
        0,
        &[],
        &[],
    );
    bytes += write(base.join("artifacts/tape.json").to_str().unwrap(), &base_json);
    let base_tsv = emit_tape_tsv(&fields, &base_tape);
    bytes += write(base.join("artifacts/tape.tsv").to_str().unwrap(), &base_tsv);

    let mut index_tsv = String::from("scenario\tbad_tick\tfault_ticks\tfault_kernels\tdescription\n");
    let mut index_json = String::from("{\n  \"spec\": \"revhypervisor-scenarios/0.2\",\n");
    index_json.push_str(&format!("  \"ticks\": {TICKS},\n  \"tenants\": {TENANTS},\n  \"state_fields\": {},\n  \"state_bytes\": {},\n  \"scenarios\": [\n", fields.len(), fields.len() * 8));

    for (si, sc) in scenarios.iter().enumerate() {
        let rows = scenario_rows(&fields, &base_tape, sc, &kernels);
        let bad = scenario_bad_tick(sc);
        let fault_ticks: Vec<usize> = sc.faults.iter().map(|f| f.tick).collect();
        let fault_kernels: Vec<String> = sc.faults.iter().map(|f| f.kernel.clone()).collect();
        let run_src = emit_scenario_run(&fields, &init, sc, &rows);
        let pre_src = emit_scenario_prefix(&fields, &init, sc, &rows);
        let rew_src = emit_scenario_rewind(&fields, &init, sc, &rows);
        bytes += write(
            base.join(format!("src/scenario_{}_run.cy", sc.name)).to_str().unwrap(),
            &run_src,
        );
        bytes += write(
            base.join(format!("src/scenario_{}_prefix.cy", sc.name)).to_str().unwrap(),
            &pre_src,
        );
        bytes += write(
            base.join(format!("src/scenario_{}_rewind.cy", sc.name)).to_str().unwrap(),
            &rew_src,
        );
        let tape_json = emit_tape(
            &fields, &init, &rows, &sc.name, &sc.description, bad, &fault_ticks, &fault_kernels,
        );
        let tape_tsv = emit_tape_tsv(&fields, &rows);
        let sdir = format!("artifacts/scenarios/{}", sc.name);
        bytes += write(base.join(format!("{sdir}/tape.json")).to_str().unwrap(), &tape_json);
        bytes += write(base.join(format!("{sdir}/tape.tsv")).to_str().unwrap(), &tape_tsv);

        index_tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            sc.name,
            bad,
            fault_ticks.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(","),
            fault_kernels.join(","),
            sc.description
        ));
        if si > 0 { index_json.push_str(",\n"); }
        index_json.push_str(&format!(
            "    {{\"name\": \"{}\", \"bad_tick\": {}, \"fault_ticks\": [{}], \"fault_kernels\": [{}], \"description\": \"{}\"}}",
            sc.name,
            bad,
            fault_ticks.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", "),
            fault_kernels.iter().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(", "),
            sc.description
        ));
    }
    index_json.push_str("\n  ]\n}\n");
    bytes += write(base.join("artifacts/scenarios/index.tsv").to_str().unwrap(), &index_tsv);
    bytes += write(base.join("artifacts/scenarios/index.json").to_str().unwrap(), &index_json);

    println!(
        "fields={} tenants={} ticks={} kernels={} scenarios={} state_bytes={} tape_bytes={} snapshot_bytes={} bytes_written={}",
        fields.len(),
        TENANTS,
        TICKS,
        kernels.len(),
        scenarios.len(),
        fields.len() * 8,
        TICKS * CONTEXT_WORDS * 8,
        TICKS * fields.len() * 8,
        bytes
    );
    for sc in &scenarios {
        println!(
            "scenario {} bad_tick={} faults={:?}",
            sc.name,
            scenario_bad_tick(sc),
            sc.faults.iter().map(|f| f.tick).collect::<Vec<_>>()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structure_is_four_tenants() {
        let f = fields();
        assert_eq!(f.len(), 52);
        assert_eq!(f[0], "a0");
        assert_eq!(f[12], "ga");
        assert_eq!(f[25], "gb");
        assert_eq!(f[38], "gc");
        assert_eq!(f[51], "gd");
        let init = init_values(&f);
        for t in 0..TENANTS {
            assert_eq!(init[gidx(&f, t)], GUARD_VALUE);
        }
    }

    #[test]
    fn base_tape_is_legal_round_robin() {
        let f = fields();
        let base = build_base_tape(&f);
        assert_eq!(base.len(), TICKS);
        for (tick, row) in base.iter().enumerate() {
            assert_eq!(row.guest, tick % TENANTS, "round robin guest at {tick}");
            assert!(row.fault_kernel.is_none());
            assert_ne!(row.dst, row.src, "dst != src at {tick}");
            let dst_name = &f[row.dst];
            let src_name = &f[row.src];
            let prefix = tchar(row.guest).to_string();
            assert!(dst_name.starts_with(&prefix), "dst {dst_name} belongs to tenant at {tick}");
            if row.opcode != OP_XOR_IMM
                && row.opcode != OP_ADD_IMM
                && row.opcode != OP_SUB_IMM
                && row.opcode != OP_XOR_IMM_MEM
                && row.opcode != OP_ADD_IMM_MEM
            {
                assert!(src_name.starts_with(&prefix), "src {src_name} belongs to tenant at {tick}");
            }
            assert!(!dst_name.starts_with('g'), "guard untouched at {tick}");
            assert!(dst_name != &field_of_mem(row.guest, PROTECTED_MEM), "protected cell untouched at {tick}");
            if !src_name.starts_with('0') && !src_name.chars().all(|c| c.is_ascii_digit()) {
                // only check when src names a real field (non-imm ops)
                if src_name.len() >= 1 && f.contains(src_name) {
                    assert!(!src_name.starts_with('g'), "guard src untouched at {tick}");
                    assert!(src_name != &field_of_mem(row.guest, PROTECTED_MEM), "protected src untouched at {tick}");
                }
            }
        }
    }

    #[test]
    fn scenarios_are_expected() {
        let f = fields();
        let (sc, k) = build_scenarios(&f);
        assert_eq!(sc.len(), 4);
        assert_eq!(k.len(), 5);
        let names: Vec<&str> = sc.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["mem_flip", "reg_tamper", "guard_flip", "double_fault"]);
        let bad: Vec<usize> = sc.iter().map(scenario_bad_tick).collect();
        assert_eq!(bad, vec![137, 224, 331, 97]);
        for kk in &k {
            assert_ne!(kk.acting_guest, kk.target_tenant, "faults cross tenant boundary");
            assert_eq!(f[kk.src], field_of_guard(kk.target_tenant), "fault hits target guard");
        }
        // double_fault has two faults at 97 and 401
        let ticks: Vec<usize> = sc[3].faults.iter().map(|x| x.tick).collect();
        assert_eq!(ticks, vec![97, 401]);
    }

    #[test]
    fn emission_is_deterministic() {
        let f = fields();
        let init = init_values(&f);
        let base = build_base_tape(&f);
        let (sc, k) = build_scenarios(&f);
        let a = emit_ticks(&f, &init, &base, &k);
        let b = emit_ticks(&f, &init, &base, &k);
        assert_eq!(a, b);
        let rows = scenario_rows(&f, &base, &sc[0], &k);
        let ra = emit_scenario_rewind(&f, &init, &sc[0], &rows);
        let rb = emit_scenario_rewind(&f, &init, &sc[0], &rows);
        assert_eq!(ra, rb);
        assert!(ra.contains("uncall fault_mem_flip_137(s, 1);"));
        assert!(rows[137].fault_kernel.as_deref() == Some("fault_mem_flip_137"));
        assert!(rows[136].fault_kernel.is_none());
    }

    #[test]
    fn fault_kernels_have_expected_immediates() {
        let f = fields();
        let (_, k) = build_scenarios(&f);
        let got: Vec<(String, i64)> = k.iter().map(|x| (x.name.clone(), fault_imm(x))).collect();
        assert_eq!(
            got,
            vec![
                ("fault_mem_flip_137".to_string(), 1),
                ("fault_reg_tamper_224".to_string(), 17),
                ("fault_guard_flip_331".to_string(), 5),
                ("fault_double_fault_097".to_string(), 3),
                ("fault_double_fault_401".to_string(), 7),
            ]
        );
    }
}
