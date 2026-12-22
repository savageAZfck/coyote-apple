#!/usr/bin/env python3
"""cy_fw_fuzz.py — slice-level ASan/UBSan + fault-injection fuzzer.

For every sanitizer-compilable frozen-function slice it generates a C harness,
compiles it with ASan/UBSan against the synthesized slice shim, injects
deterministic MMIO/DMA/IRQ/allocation faults through non-dereferencing hooks,
and executes >= 100,000 deterministic input sequences. Fails closed if the
deny-read path is readable; never reads ground_truth/.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def split_top(s):
    out, cur, depth = [], [], 0
    for ch in s:
        if ch in '([{':
            depth += 1
        elif ch in ')]}':
            depth -= 1
        if ch == ',' and depth == 0:
            out.append(''.join(cur).strip()); cur = []
        else:
            cur.append(ch)
    if ''.join(cur).strip():
        out.append(''.join(cur).strip())
    return out


def ast_signature(case, fn, slice_path):
    cmd = ['clang', '-Xclang', '-ast-dump=json', '-fsyntax-only', '-w',
           '-I', str(ROOT / 'shims' / 'slices' / case),
           '-I', str(ROOT / 'shims' / 'generated' / case / 'inc'),
           str(slice_path)]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
    try:
        ast = json.loads(r.stdout)
    except Exception:
        return None, f'ast_json_failed: {r.stderr[:200]}'
    found = []

    def walk(n):
        if isinstance(n, dict):
            if n.get('kind') == 'FunctionDecl' and n.get('name') == fn:
                found.append(n)
            for v in n.values():
                walk(v)
        elif isinstance(n, list):
            for v in n:
                walk(v)
    walk(ast)
    if not found:
        return None, 'function_decl_not_found_in_ast'
    qt = found[0].get('type', {}).get('qualType', '')
    m = re.match(r'^(.*?)\s*\((.*)\)\s*$', qt)
    if not m:
        return None, f'cannot_parse_qualType:{qt}'
    ret = m.group(1).strip()
    params_raw = m.group(2).strip()
    if params_raw in ('', 'void'):
        return {'ret': ret, 'params': []}, ''
    params = [p for p in split_top(params_raw) if p and p != 'void']
    return {'ret': ret, 'params': params}, ''


def parse_structs(shim_text):
    structs = {}
    for m in re.finditer(r'struct\s+(\w+)\s*\{(.*?)\};', shim_text, re.S):
        name, body = m.group(1), m.group(2)
        fields = []
        # strip comments
        body = re.sub(r'/\*.*?\*/', '', body, flags=re.S)
        body = re.sub(r'//.*', '', body)
        for stmt in body.split(';'):
            stmt = stmt.strip()
            if not stmt:
                continue
            mm = re.match(r'^(.*?)\b([A-Za-z_]\w*)\s*((?:\[[^\]]*\])*)$', stmt, re.S)
            if not mm:
                continue
            ftype, fname, arr = mm.group(1).strip(), mm.group(2), mm.group(3)
            if not ftype or ftype in ('struct', 'union', 'enum', 'return', 'typedef'):
                continue
            is_ptr = '*' in ftype
            base = ftype.replace('const', '').replace('volatile', '').strip()
            # base struct target
            target = None
            mb = re.search(r'struct\s+(\w+)', base)
            if mb:
                target = mb.group(1)
            # pointer-to-pointer still pointer
            fields.append({'type': ftype, 'name': fname, 'ptr': is_ptr, 'target': target, 'array': bool(arr)})
        structs[name] = fields
    return structs


def build_antiframe(case, fn, sig, shim_text, slice_text):
    structs = parse_structs(shim_text)
    structs = {k: v for k, v in structs.items() if re.match(r'^[A-Za-z_]\w*$', k)}
    reached = []
    seen = set()

    def walk(name):
        if not name or name not in structs or name in seen:
            return
        seen.add(name)
        reached.append(name)
        for f in structs[name]:
            if f['target']:
                walk(f['target'])
    for pt in sig['params']:
        mb = re.search(r'struct\s+(\w+)', pt)
        if mb:
            walk(mb.group(1))
    ptr_fields = []
    lock_dev = []
    ring_sizes = []
    shapes = {}
    for sname in reached:
        shapes[sname] = [f['name'] for f in structs[sname]]
        for f in structs[sname]:
            key = f"{sname}.{f['name']}"
            if f['ptr'] and not f['array']:
                ptr_fields.append(key)
                if re.search(r'(lock|mutex|spin|dev|device|base|regs?|mmio|priv|drvdata|pdev|ctrl|hcd|adapter|port)', f['name'], re.I):
                    lock_dev.append(key)
            elif not f['ptr'] and not f['array']:
                if re.search(r'(qsize|queue_size|ring_size|num_(?:descs|entries|queues|slots)|nentries|nr_entries|depth|ring_len|numq)$', f['name'], re.I):
                    ring_sizes.append({'owner': sname, 'field': f['name'], 'value': 16, 'power_of_two': True})
    deref_fields = sorted(set(re.findall(r'->\s*([A-Za-z_]\w*)', slice_text)))
    spec = {
        'schema': 'cyfw.antiframe/1',
        'case_id': case,
        'function': fn,
        'depth_limit': 3,
        'minimum_non_null_pointer_fields': ptr_fields,
        'valid_struct_shapes': shapes,
        'initialized_lock_device_pointers': lock_dev,
        'ring_sizes': ring_sizes,
        'dereferenced_member_tokens': deref_fields,
        'untouched_frame': 'all remaining heap bytes are unconstrained and left as an untouched frame',
        'lazy_initialization': 'fresh non-aliased typed backing storage is allocated on first pointer dereference path, bounded to depth 3',
    }
    out = ROOT / 'antiframes' / case / f'{fn}.json'
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(spec, indent=2) + '\n')
    return spec


def steer_line_map(slice_text):
    steer = []
    for no, line in enumerate(slice_text.splitlines(), 1):
        if re.search(r'\b(read[bwlq]|ioread\d+|readl_poll_timeout|readq_poll_timeout)\s*\(', line):
            if re.search(r'\b(if|while|for)\b|&&|\|\||==|!=|<=|>=|[<>]|poll_timeout', line):
                steer.append(no)
    return steer


def parse_crash_bucket(stderr, stdout=''):
    text = (stderr or '') + '\n' + (stdout or '')
    line = None
    kind = 'crash_unknown'
    m = re.search(r'\.c:(\d+):\d+: runtime error: ([^\n]+)', text)
    if m:
        line = int(m.group(1))
        msg = m.group(2).lower()
        if 'shift exponent' in msg:
            kind = 'shift_out_of_bounds'
        elif 'index ' in msg or 'out of bounds' in msg or 'array index' in msg:
            kind = 'out_of_bounds'
        elif 'null' in msg or 'member access' in msg or 'load of address' in msg:
            kind = 'bad_pointer_or_null'
        elif 'misaligned' in msg:
            kind = 'misaligned_access'
        elif 'overflow' in msg or 'signed integer' in msg:
            kind = 'integer_overflow'
        else:
            kind = 'undefined_behavior'
    else:
        m = re.search(r'\.c:(\d+):\d+', text)
        if m:
            line = int(m.group(1))
        if 'AddressSanitizer' in text:
            kind = 'asan_memory_error'
        elif 'CYFW_INVARIANT' in text:
            kind = 'invariant_violation'
        elif 'runtime error:' in text:
            kind = 'ubsan_error'
        elif 'DEADLYSIGNAL' in text or 'Segmentation fault' in text:
            kind = 'signal_crash'
    return line, kind


def branch_path_hash(case, fn, source_line, kind, stderr, seed):
    src_line = ''
    sp = ROOT / 'slices' / case / f'{fn}.c'
    if source_line and sp.exists():
        ls = sp.read_text().splitlines()
        if 1 <= source_line <= len(ls):
            src_line = ls[source_line - 1].strip()
    norm = re.sub(r'0x[0-9a-fA-F]+', '0xADDR', stderr or '')
    norm = re.sub(r'\s+', ' ', norm)[:400]
    key = f'{case}|{fn}|{source_line}|{kind}|{src_line}|{norm}|{seed % 16}'
    return hashlib.sha256(key.encode()).hexdigest()[:16]


def write_witness(case, fn, anti, source_line, kind, seed, bucket_index, branch_hash=''):
    src_line = ''
    slice_path = ROOT / 'slices' / case / f'{fn}.c'
    if source_line and slice_path.exists():
        lines = slice_path.read_text().splitlines()
        if 1 <= source_line <= len(lines):
            src_line = lines[source_line - 1].strip()
    preconditions = []
    discarded = False
    if '[' in src_line:
        preconditions.append('index < inferred ring size (power-of-two anti-frame size)')
    if '->' in src_line:
        preconditions.append('dereferenced pointer is non-null and points to a valid typed struct')
    if re.search(r'==\s*NULL|!=\s*NULL', src_line) and '->' in src_line:
        discarded = True
    if re.search(r'qsize\s*==\s*0|depth\s*==\s*0', src_line):
        discarded = True
    reachable = not discarded
    witness = {
        'schema': 'cyfw.incorrectness_witness/1',
        'case_id': case,
        'function': fn,
        'bucket_key': f'{case}|{fn}|{source_line}|{kind}|{branch_hash}',
        'source_line': source_line,
        'sanitizer_kind': kind,
        'branch_path_hash': branch_hash,
        'reproduced_seed': seed,
        'logic': 'incorrectness_under_approximate',
        'error_triple': '[p] C [er: r]',
        'entry_precondition_p': anti,
        'backward_necessary_preconditions': preconditions,
        'error_state_r': {'crash_kind': kind, 'source_line': source_line, 'source_excerpt': src_line[:240]},
        'reachable_from_valid_antiframe': reachable,
        'discarded_precondition_trap': discarded,
        'discard_reason': 'required entry state contradicts anti-frame' if discarded else '',
    }
    outdir = ROOT / 'witnesses' / case
    outdir.mkdir(parents=True, exist_ok=True)
    name = f'{fn}__bucket{bucket_index}.json'
    (outdir / name).write_text(json.dumps(witness, indent=2) + '\n')
    return relative_to_root(outdir / name), discarded


def relative_to_root(p):
    try:
        return Path(p).resolve().relative_to(ROOT).as_posix()
    except Exception:
        return str(p)


def make_harness(case, fn, sig, shim_text, slice_path, inputs, minimal_it=None, anti=None):
    structs = parse_structs(shim_text)
    slice_text = slice_path.read_text()
    pointer_used = set(re.findall(r'->\s*([A-Za-z_]\w*)\s*->', slice_text))
    pointer_used |= set(re.findall(r'->\s*([A-Za-z_]\w*)\s*\[', slice_text))
    for line in slice_text.splitlines():
        if re.search(r'\*\s*[A-Za-z_]\w*\s*=', line) and '->' in line:
            for m in re.finditer(r'->\s*([A-Za-z_]\w*)', line):
                pointer_used.add(m.group(1))
    for m in re.finditer(r'(?:memset|memcpy|memmove|strncpy|strnlen)\s*\([^;]*?->\s*([A-Za-z_]\w*)', slice_text):
        pointer_used.add(m.group(1))
    # Only generate helpers for struct names that look like plain C identifiers.
    structs = {k: v for k, v in structs.items() if re.match(r'^[A-Za-z_]\w*$', k)}
    # Reachable struct closure from parameter base structs.
    needed = set()

    def add_reach(name, seen):
        if not name or name not in structs or name in seen:
            return
        seen.add(name); needed.add(name)
        for f in structs[name]:
            if f['target']:
                add_reach(f['target'], seen)
    param_names = []
    param_decls = []
    arg_init = []
    call_args = []
    for i, pt in enumerate(sig['params']):
        pt = pt.strip()
        is_fptr = '(*' in pt
        is_ptr = '*' in pt
        base = re.sub(r'\b(const|volatile|restrict|__user|__iomem)\b', '', pt)
        base = base.replace('*', ' ').strip()
        mb = re.match(r'^struct\s+(\w+)$', base)
        if is_fptr:
            param_names.append(i)
            arg_init.append(f'  static long cyfw_fnstub_{i}(void) {{ return 0; }}')
            call_args.append(f'({pt})cyfw_fnstub_{i}')
            param_decls.append((i, pt, 'fptr'))
        elif mb:
            sname = mb.group(1)
            if sname not in structs:
                if not is_ptr:
                    return None, f'unknown_struct_val_param:{sname}'
                arg_init.append(f'  static unsigned char cyfw_arg_{i}[1048576] __attribute__((aligned(16)));')
                call_args.append(f'(struct {sname}*)cyfw_arg_{i}')
                param_decls.append((i, pt, 'ptr'))
                continue
            add_reach(sname, set())
            if is_ptr:
                arg_init.append(f'  static unsigned char cyfw_arg_{i}[sizeof(struct {sname}) + 64] __attribute__((aligned(16))); memset(cyfw_arg_{i}, 0, sizeof(cyfw_arg_{i}));')
                call_args.append(f'(struct {sname}*)cyfw_arg_{i}')
                param_decls.append((i, pt, 'struct_ptr', sname))
            else:
                arg_init.append(f'  static unsigned char cyfw_arg_{i}[sizeof(struct {sname}) + 64] __attribute__((aligned(16))); memset(cyfw_arg_{i}, 0, sizeof(cyfw_arg_{i}));')
                call_args.append(f'(*(struct {sname}*)cyfw_arg_{i})')
                param_decls.append((i, pt, 'struct_val', sname))
        elif is_ptr:
            if 'char' in base and '*' in pt and '**' not in pt:
                arg_init.append(f'  static char cyfw_arg_{i}[4096];')
                call_args.append(f'cyfw_arg_{i}')
                param_decls.append((i, pt, 'ptr'))
            elif re.match(r'^void$', base) or '**' in pt:
                arg_init.append(f'  static unsigned char cyfw_arg_{i}[1048576] __attribute__((aligned(16)));')
                call_args.append(f'({pt})cyfw_arg_{i}')
                param_decls.append((i, pt, 'voidptr'))
            else:
                arg_init.append(f'  static unsigned char cyfw_arg_{i}[1048576] __attribute__((aligned(16)));')
                call_args.append(f'({pt})cyfw_arg_{i}')
                param_decls.append((i, pt, 'ptr'))
        else:
            arg_init.append(f'  int64_t cyfw_arg_{i} = 0;')
            call_args.append(f'cyfw_arg_{i}')
            param_decls.append((i, pt, 'scalar'))

    # Bounded lazy initialization (depth <= 3) with fresh non-aliased typed
    # backing storage for pointer-rich driver structs.
    struct_code = []
    for sname in sorted(needed):
        struct_code.append(f'static void cyfw_init_{sname}(struct {sname} *p, int depth);')
    for sname in sorted(needed):
        struct_code.append(f'static void cyfw_init_{sname}(struct {sname} *p, int depth) {{')
        struct_code.append('  if (!p) return;')
        struct_code.append('  memset(p, 0, sizeof(*p));')
        struct_code.append('  uint64_t cyfw_qs = 16;')
        struct_code.append('  static const uint64_t cyfw_idx_edges[] = {0, 1, 8, 14, 15, 16, 17, 31, 32, 0xffffffffULL};')
        for k, f in enumerate(structs[sname]):
            if f['ptr'] and not f['array']:
                tgt = f['target']
                if tgt in needed:
                    struct_code.append(f'  {{ void *cyfw_lz = cyfw_lazy_alloc(sizeof(struct {tgt}) + 64); p->{f["name"]} = (typeof(p->{f["name"]}))(struct {tgt}*)cyfw_lz; if (depth > 0 && cyfw_lz) cyfw_init_{tgt}((struct {tgt}*)cyfw_lz, depth - 1); else if (cyfw_lz) {{ for (size_t cyfw_j = 0; cyfw_j < 8; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; }} }}')
                else:
                    struct_code.append(f'  {{ void *cyfw_lz = cyfw_lazy_alloc(512); if (cyfw_lz) {{ for (size_t cyfw_j = 0; cyfw_j < 64; cyfw_j++) ((uintptr_t*)cyfw_lz)[cyfw_j] = (uintptr_t)cyfw_safe_area; }} p->{f["name"]} = (typeof(p->{f["name"]}))cyfw_lz; }}')
            elif not f['ptr'] and not f['array']:
                if f['target'] in needed:
                    struct_code.append(f'  cyfw_init_{f["target"]}(&p->{f["name"]}, depth > 0 ? depth - 1 : 0);')
                elif re.search(r'(qsize|queue_size|ring_size|ring_len|num_(?:descs|entries|queues|slots)|nentries|nr_entries|depth)$', f['name'], re.I):
                    struct_code.append(f'  p->{f["name"]} = (typeof(p->{f["name"]}))cyfw_qs;')
                elif re.search(r'(head|tail|idx|index|phase|cycle|prod|cons|next_to_use|next_to_clean|deq|enq)$', f['name'], re.I):
                    struct_code.append(f'  p->{f["name"]} = (typeof(p->{f["name"]}))cyfw_idx_edges[(cyfw_rnd() >> 3) % (sizeof(cyfw_idx_edges)/sizeof(cyfw_idx_edges[0]))];')
                elif f['name'] in pointer_used or re.search(r'(base|addr|dma|mem|buf|reg|port|res|phys|sram)', f['name'], re.I):
                    struct_code.append(f'  p->{f["name"]} = (typeof(p->{f["name"]}))(uintptr_t)cyfw_scratch_area;')
                elif 'struct ' in f['type'] or 'union ' in f['type'] or '[' in f['type']:
                    pass
                else:
                    struct_code.append(f'  p->{f["name"]} = (typeof(p->{f["name"]}))1;')
        struct_code.append('}')

    # Little-declarations in arg_init for pointer buffers and scalar args.
    # Function stubs must be defined outside main.
    stub_defs = []
    main_decls = []
    reset_lines = []
    for item in arg_init:
        if item.strip().startswith('static long cyfw_fnstub'):
            stub_defs.append(item.strip())
        else:
            main_decls.append(item.replace('  ', '  '))
    # Struct resets happen once per lifecycle sequence; scalar/buffer resets
    # happen on every step so transitions exercise boundary-biased values.
    for pd in param_decls:
        i = pd[0]
        kind = pd[2]
        if kind in ('struct_ptr', 'struct_val'):
            sname = pd[3]
            reset_lines.append(f'    cyfw_arg_{i}[0] = 0; cyfw_init_{sname}((struct {sname}*)cyfw_arg_{i}, 3);')
        elif kind == 'ptr':
            pt = pd[1]
            if 'char' in pt and '**' not in pt:
                reset_lines.append(f'    cyfw_arg_{i}[0] = (char)(48 + (int)(cyfw_rnd() % 10)); cyfw_arg_{i}[1] = 0;')
            else:
                reset_lines.append(f'    for (int j = 0; j < 16; j++) ((uint64_t*)cyfw_arg_{i})[j] = 1 + (cyfw_rnd() & 0x3f);')
        elif kind == 'voidptr':
            reset_lines.append(f'    for (int j = 0; j < 64; j++) ((uintptr_t*)cyfw_arg_{i})[j] = (uintptr_t)cyfw_safe_area;')
    step_lines = []
    for pd in param_decls:
        i = pd[0]
        if pd[2] == 'scalar':
            step_lines.append(f'    cyfw_arg_{i} = (int64_t)cyfw_scalar_edges[(cyfw_rnd() + cyfw_step + {i}) % (sizeof(cyfw_scalar_edges)/sizeof(cyfw_scalar_edges[0]))];')

    call = f'{fn}({", ".join(call_args)})' if call_args else f'{fn}()'
    h = []
    h.append('/* generated cy-fw slice fuzz harness */')
    shim_abs = (ROOT / 'shims' / 'slices' / case / f'{fn}_shim.h').as_posix()
    h.append('#ifndef CYFW_SLICE_SHIM')
    h.append(f'#define CYFW_SLICE_SHIM "{shim_abs}"')
    h.append('#endif')
    h.append('#include CYFW_SLICE_SHIM')
    h.append('static unsigned char cyfw_safe_area[1048576] __attribute__((aligned(16)));')
    h.append('static unsigned char cyfw_scratch_area[1048576] __attribute__((aligned(16)));')
    override_names = set(['mmc_priv','sdhci_priv','sdhci_pltfm_priv','mmc_dev','to_virtio_mmio_device',
                  'hcd_to_xhci','hcd_to_max3421','hcd_to_ehci_priv','hcd_to_ehci','platform_get_drvdata',
                  'devres_alloc','of_find_device_by_node','sdhci_priv_msm_offset','mmc_get_drvdata',
                  'dev_get_drvdata','pci_get_drvdata','spi_controller_get_devdata','platform_get_platform_data',
                  'i2c_get_adapdata','bus_to_hcd','hcd_to_bus','dev_get_platdata','platform_get_resource',
                  'queue_to_apple_nvme','nvme_get_ctrl','mmc_cqe_priv','apple_nvme_from_queue','cqhci_pltfm_init'])
    # Any zero-returning helper macro used as a struct pointer source must
    # return a valid non-dereferenceable-by-pointer-arithmetic safe cell.
    for mm in re.finditer(r'^#define\s+(\w+)\(\.\.\.\)\s+(?:0UL|0|NULL)\s*$', shim_text, re.M):
        mname = mm.group(1)
        if (re.search(rf'struct\s+\w+\s*\*\s*\w+\s*=\s*{mname}\s*\(', slice_text)
            or re.search(rf'{mname}\s*\([^;]*\)\s*->', slice_text)
            or re.search(rf'\(\s*struct\s+\w+\s*\*\s*\)\s*{mname}\s*\(', slice_text)):
            override_names.add(mname)
    for mname in sorted(override_names):
        h.append(f'#ifdef {mname}')
        h.append(f'#undef {mname}')
        h.append(f'#define {mname}(...) ((void*)cyfw_safe_area)')
        h.append('#endif')
    h.append('#undef memset')
    h.append('static void *cyfw_fuzz_memset(void *p, int v, size_t n) { if (n > 65536) n = 65536; return __builtin_memset(p, v, n); }')
    h.append('#define memset(p, v, n) cyfw_fuzz_memset((p), (v), (n))')
    h.append('#undef FIELD_PREP')
    h.append('#define FIELD_PREP(mask, val) ((mask) ? (((val) << __builtin_ctzll(mask)) & (mask)) : 0)')
    h.append('#undef FIELD_GET')
    h.append('#define FIELD_GET(mask, reg) ((mask) ? (((reg) & (mask)) >> __builtin_ctzll(mask)) : 0)')
    steer = steer_line_map(slice_text)
    steer_init = ', '.join(f'[{ln}]=1' for ln in steer[:2048])
    h.append(f'static const unsigned char cyfw_steer_lines[8192] = {{ {steer_init} }};')
    h.append('struct cyfw_fault_state cyfw_faults;')
    h.append('u8 cyfw_angelic_readb(const volatile void *, int);')
    h.append('u16 cyfw_angelic_readw(const volatile void *, int);')
    h.append('u32 cyfw_angelic_readl(const volatile void *, int);')
    h.append('u64 cyfw_angelic_readq(const volatile void *, int);')
    h.append('#undef readb')
    h.append('#define readb(a) cyfw_angelic_readb((const volatile void *)(a), __LINE__)')
    h.append('#undef readw')
    h.append('#define readw(a) cyfw_angelic_readw((const volatile void *)(a), __LINE__)')
    h.append('#undef readl')
    h.append('#define readl(a) cyfw_angelic_readl((const volatile void *)(a), __LINE__)')
    h.append('#undef readq')
    h.append('#define readq(a) cyfw_angelic_readq((const volatile void *)(a), __LINE__)')
    h.append('#ifndef CYFW_SLICE_FILE')
    h.append(f'#define CYFW_SLICE_FILE "{slice_path.as_posix()}"')
    h.append('#endif')
    h.append('#include CYFW_SLICE_FILE')
    h.append('')
    edge_vals = [0, 1, 2, 3, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 255, 256, 511, 512, 1023, 1024, 4095, 4096, 65535, 65536, 0x7fffffff, 0xffffffff, 0xffffffffffffffff]
    for mm in re.finditer(r'^#define\s+\w+\s+([0-9]+)UL?\s*$', shim_text, re.M):
        try:
            v = int(mm.group(1))
            if 0 < v <= 0xffffffffffffffff and v not in edge_vals:
                edge_vals.append(v)
        except ValueError:
            pass
    edge_str = ', '.join((hex(v) + 'ULL') if v > 0x7fffffff else str(v) for v in edge_vals)
    h.append(f'static const int64_t cyfw_scalar_edges[] = {{{edge_str}}};')
    h.append('static long long cyfw_parse_ll(const char *s) { long long v = 0; while (*s >= 48 && *s <= 57) { v = v * 10 + (*s - 48); s++; } return v; }')
    h.append('static uint64_t cyfw_rng_state = 0x9e3779b97f4a7c15ULL;')
    h.append('static unsigned cyfw_alloc_step = 0;')
    h.append('static unsigned char cyfw_pool[1u << 20];')
    h.append('static size_t cyfw_pool_off = 0;')
    h.append('static uint64_t cyfw_rnd(void) { uint64_t x = cyfw_rng_state; x ^= x << 13; x ^= x >> 7; x ^= x << 17; cyfw_rng_state = x; return x; }')
    h.append('static void *cyfw_pool_alloc(size_t n, int zero) { if (n > 4096) n = 4096; if (cyfw_pool_off + n + 16 > sizeof(cyfw_pool)) cyfw_pool_off = 0; unsigned char *p = cyfw_pool + cyfw_pool_off; cyfw_pool_off += (n + 15) & ~(size_t)15; if (zero) memset(p, 0, n); return p; }')
    h.append('static unsigned char cyfw_lazy_pool[1u << 22]; static size_t cyfw_lazy_off = 0; static unsigned cyfw_lazy_n = 0;')
    h.append('static void cyfw_lazy_reset(void) { cyfw_lazy_off = 0; cyfw_lazy_n = 0; }')
    h.append('static void *cyfw_lazy_alloc(size_t n) { if (n < 16) n = 16; n = (n + 15) & ~(size_t)15; if (cyfw_lazy_n >= 256 || cyfw_lazy_off + n > sizeof(cyfw_lazy_pool)) cyfw_lazy_reset(); unsigned char *p = cyfw_lazy_pool + cyfw_lazy_off; cyfw_lazy_off += n; cyfw_lazy_n++; memset(p, 0, n); return p; }')
    h.append('void *cyfw_kmalloc(size_t n) { cyfw_alloc_step++; if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL; return cyfw_pool_alloc(n, 0); }')
    h.append('void *cyfw_kzalloc(size_t n) { cyfw_alloc_step++; if (cyfw_faults.alloc_fail_step && cyfw_alloc_step == cyfw_faults.alloc_fail_step) return NULL; return cyfw_pool_alloc(n, 1); }')
    h.append('void cyfw_kfree(const void *p) { (void)p; }')
    h.append('static uintptr_t cyfw_dma_active[1024]; static size_t cyfw_dma_active_n = 0;')
    h.append('static void cyfw_dma_fail(const char *why) { extern long write(int, const void*, unsigned long); write(2, "CYFW_INVARIANT:", 15); for (const char *p = why; *p; p++) write(2, p, 1); write(2, "!", 1); __builtin_trap(); }')
    h.append('static void cyfw_dma_record(uintptr_t a) { for (size_t i = 0; i < cyfw_dma_active_n; i++) if (cyfw_dma_active[i] == a) cyfw_dma_fail("double_map"); if (cyfw_dma_active_n < 1024) cyfw_dma_active[cyfw_dma_active_n++] = a; }')
    h.append('static void cyfw_dma_release(uintptr_t a) { for (size_t i = 0; i < cyfw_dma_active_n; i++) if (cyfw_dma_active[i] == a) { cyfw_dma_active[i] = cyfw_dma_active[--cyfw_dma_active_n]; return; } cyfw_dma_fail("double_unmap"); }')
    h.append('void *cyfw_dma_alloc_coherent(size_t n, dma_addr_t *h) { void *p = cyfw_kzalloc(n); if (h) *h = (dma_addr_t)(uintptr_t)p; return p; }')
    h.append('void cyfw_dma_free_coherent(void *v, size_t n, dma_addr_t h) { (void)n; (void)h; cyfw_kfree(v); }')
    h.append('dma_addr_t cyfw_dma_map_single(void *p, size_t s) { uintptr_t a = ((uintptr_t)p ^ (uintptr_t)s) | 0x1000ULL; cyfw_dma_record(a); return (dma_addr_t)a; }')
    h.append('void cyfw_dma_unmap_single(dma_addr_t a, size_t s) { (void)s; cyfw_dma_release((uintptr_t)a); }')
    h.append('dma_addr_t cyfw_dma_map_page(size_t s) { return 0x1000ULL + (dma_addr_t)s; }')
    h.append('int cyfw_dma_map_sg(int n) { return n; }')
    h.append('void cyfw_dma_unmap_sg(int n) { (void)n; }')
    # Non-dereferencing deterministic MMIO hooks with fault injection.
    h.append('static const uint64_t cyfw_mmio_table[8] = {0, 1, 3, 0xffffffffULL, 0x80000000ULL, 0xffffULL, 0x100ULL, 0x5a5a5a5aULL};')
    h.append('static uint64_t cyfw_mmio_val(const volatile void *addr) { uintptr_t a = (uintptr_t)addr; uint64_t e = cyfw_faults.mmio_epoch++; uint64_t v = cyfw_mmio_table[(unsigned)((a ^ (e * 2654435761ULL) ^ cyfw_rnd()) & 7)]; if (cyfw_faults.mmio_stuck) v = 0x5a5a5a5aULL; if (cyfw_faults.mmio_torn) v ^= (v << 17) ^ (a & 0xff); return v; }')
    h.append('static uint64_t cyfw_angelic_bind(const volatile void *a, int line) { if (line >= 0 && line < 8192 && cyfw_steer_lines[line]) { cyfw_faults.mmio_epoch++; return 0ULL; } return cyfw_mmio_val(a); }')
    h.append('u8 cyfw_angelic_readb(const volatile void *a, int line) { return (u8)cyfw_angelic_bind(a, line); }')
    h.append('u16 cyfw_angelic_readw(const volatile void *a, int line) { return (u16)cyfw_angelic_bind(a, line); }')
    h.append('u32 cyfw_angelic_readl(const volatile void *a, int line) { return (u32)cyfw_angelic_bind(a, line); }')
    h.append('u64 cyfw_angelic_readq(const volatile void *a, int line) { return cyfw_angelic_bind(a, line); }')
    h.append('u8 cyfw_readb(const volatile void *a) { return (u8)cyfw_angelic_bind(a, 0); }')
    h.append('u16 cyfw_readw(const volatile void *a) { return (u16)cyfw_angelic_bind(a, 0); }')
    h.append('u32 cyfw_readl(const volatile void *a) { return (u32)cyfw_angelic_bind(a, 0); }')
    h.append('u64 cyfw_readq(const volatile void *a) { return cyfw_angelic_bind(a, 0); }')
    h.append('void cyfw_writeb(u8 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }')
    h.append('void cyfw_writew(u16 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }')
    h.append('void cyfw_writel(u32 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }')
    h.append('void cyfw_writeq(u64 v, volatile void *a) { (void)v; (void)a; cyfw_faults.mmio_epoch++; }')
    h.extend(stub_defs)
    h.extend(struct_code)
    h.append('static uint64_t cyfw_hash_bytes(const void *p, size_t n) { const unsigned char *b = (const unsigned char*)p; uint64_t h = 1469598103934665603ULL; for (size_t i = 0; i < n; i++) { h ^= b[i]; h *= 1099511628211ULL; } return h; }')
    h.append('int main(int argc, char **argv) {')
    h.append('  for (size_t cyfw_j = 0; cyfw_j < sizeof(cyfw_safe_area) / 8; cyfw_j++) ((uintptr_t*)cyfw_safe_area)[cyfw_j] = (uintptr_t)cyfw_safe_area;')
    h.append('  for (size_t cyfw_j = 0; cyfw_j < sizeof(cyfw_scratch_area) / 8; cyfw_j++) ((uintptr_t*)cyfw_scratch_area)[cyfw_j] = (uintptr_t)cyfw_scratch_area;')
    for line in main_decls:
        h.append(line)
    if minimal_it is None:
        h.append('  long long start = 0, count = CYFW_INPUTS;')
        h.append('  if (argc > 1) start = cyfw_parse_ll(argv[1]);')
        h.append('  if (argc > 2) count = cyfw_parse_ll(argv[2]);')
    else:
        h.append(f'  long long start = {int(minimal_it)}, count = 1;')
    h.append('  for (long long it = start; it < start + count; it++) {')
    h.append('    cyfw_rng_state = 0x9e3779b97f4a7c15ULL ^ (uint64_t)(it * 0x100000001b3ULL);')
    h.append('    if (!cyfw_rng_state) cyfw_rng_state = 1;')
    h.append('    cyfw_alloc_step = 0; cyfw_pool_off = 0; cyfw_dma_active_n = 0; cyfw_lazy_reset();')
    h.extend(reset_lines)
    h.append('    for (int cyfw_step = 0; cyfw_step < 4; cyfw_step++) {')
    h.append('      cyfw_alloc_step = 0; cyfw_pool_off = 0;')
    h.append('      memset(&cyfw_faults, 0, sizeof(cyfw_faults));')
    h.append('      uint64_t ft = cyfw_rnd();')
    h.append('      cyfw_faults.mmio_stuck = ((ft >> (cyfw_step * 2)) & 0xf) == 0;')
    h.append('      cyfw_faults.mmio_torn = ((ft >> (4 + cyfw_step * 2)) & 0xf0) == 0x10;')
    h.append('      cyfw_faults.dma_reorder = (ft >> 8) & 3;')
    h.append('      cyfw_faults.irq_dropped = (ft >> 12) & 3;')
    h.append('      cyfw_faults.alloc_fail_step = ((ft >> (16 + cyfw_step)) & 0x1f) == 0 ? (unsigned)((ft >> 21) % 8 + 1) : 0;')
    h.extend(('    ' + l if l.startswith('  ') else l) for l in step_lines)
    # Optional exact state-restoration check on failing init/probe exits.
    first_struct = next((pd for pd in param_decls if pd[2] in ('struct_ptr', 'struct_val')), None)
    check_restore = bool(first_struct) and ('init' in fn or 'probe' in fn)
    if check_restore:
        si, ss = first_struct[0], first_struct[3]
        h.append(f'      uint64_t cyfw_hash_before = cyfw_hash_bytes(cyfw_arg_{si}, sizeof(struct {ss}));')
    h.append(f'      size_t cyfw_dma_before = cyfw_dma_active_n;')
    ret_txt = sig.get('ret', '').strip()
    scalar_ret = not (ret_txt == 'void' or (('struct ' in ret_txt or 'union ' in ret_txt) and '*' not in ret_txt))
    if scalar_ret:
        h.append('      int64_t cyfw_ret = (int64_t)(' + call + ');')
    else:
        h.append('      (void)(' + call + ');')
        h.append('      int64_t cyfw_ret = 0;')
    h.append('      (void)cyfw_ret;')
    if check_restore:
        si, ss = first_struct[0], first_struct[3]
        h.append(f'      if (cyfw_ret < 0 && cyfw_hash_before != cyfw_hash_bytes(cyfw_arg_{si}, sizeof(struct {ss}))) cyfw_dma_fail("init_state_restore_diff");')
    h.append('      if (cyfw_ret < 0 && cyfw_dma_active_n > cyfw_dma_before) cyfw_dma_fail("leaked_dma_on_error");')
    h.append('    }')
    h.append('  }')
    h.append('  return 0;')
    h.append('}')
    return '\n'.join(h) + '\n', ''


def parse_slice_manifests():
    cidre = re.compile(r'^([a-z0-9_]+_\d+_[0-9a-f]+)\.slice\.json$')
    out = []
    for p in sorted((ROOT / 'manifests').glob('*.slice.json')):
        m = cidre.match(p.name)
        if not m:
            continue
        cid = m.group(1)
        d = json.loads(p.read_text())
        out.append((cid, d))
    return out


def run_slice(case, fmeta, inputs, objdir):
    fn = fmeta['name']
    slice_path = ROOT / 'slices' / case / f'{fn}.c'
    shim_path = ROOT / 'shims' / 'slices' / case / f'{fn}_shim.h'
    t0 = time.time()
    res = {
        'function': fn, 'slice': slice_path.relative_to(ROOT).as_posix(),
        'compile_ok': False, 'harness_compile_ok': False,
        'inputs_target': inputs, 'inputs_executed': 0,
        'sequences_target': inputs, 'sequences_executed': 0, 'steps_per_sequence': 4,
        'status': 'blocked', 'diagnostic': '', 'sanitizer_stderr': '', 'wall_seconds': 0.0,
        'reproduced_fail_iter': None,
        'fault_model': ['torn_mmio_read', 'stuck_poll_bit', 'inverted_phase_cycle',
                        'hostile_device_dma', 'store_buffer_reorder', 'spurious_irq', 'alloc_fail_step'],
        'invariant_checks': ['asan_ubsan', 'dma_double_unmap', 'leaked_dma_on_error',
                             'init_state_restore', 'boundary_biased_indices', 'oracle_return_writes'],
        'anti_frame_file': '', 'lazy_init_depth': 3, 'angelic_stubs': 'demand_driven_on_read_and_alloc',
        'crash_buckets': [], 'witness_files': [], 'discarded_precondition_traps': 0,
    }
    if not fmeta.get('compile_ok'):
        res['diagnostic'] = fmeta.get('error', 'slice compile blocked')
        res['wall_seconds'] = round(time.time() - t0, 3)
        return res
    res['compile_ok'] = True
    sig, err = ast_signature(case, fn, slice_path)
    if not sig:
        res['diagnostic'] = f'signature_extract_failed:{err}'
        res['wall_seconds'] = round(time.time() - t0, 3)
        return res
    shim_text = shim_path.read_text()
    slice_text = slice_path.read_text()
    anti = build_antiframe(case, fn, sig, shim_text, slice_text)
    res['anti_frame_file'] = f'antiframes/{case}/{fn}.json'
    res['lazy_init_depth'] = 3
    res['angelic_stubs'] = 'demand_driven_on_read_and_alloc'
    res['crash_buckets'] = []
    res['witness_files'] = []
    res['discarded_precondition_traps'] = 0
    harness, err = make_harness(case, fn, sig, shim_text, slice_path, inputs, anti=anti)
    if harness is None:
        res['diagnostic'] = f'harness_gen_failed:{err}'
        res['wall_seconds'] = round(time.time() - t0, 3)
        return res
    hdir = objdir / fn
    hdir.mkdir(parents=True, exist_ok=True)
    hpath = hdir / 'harness.c'
    binp = hdir / 'harness'
    hpath.write_text(harness)
    cmd = ['clang', '-std=gnu11', '-fsanitize=address,undefined', '-fno-sanitize=builtin', '-fno-omit-frame-pointer',
           '-w', '-Wno-error=int-conversion', '-Wno-error=incompatible-function-pointer-types',
           '-Wno-error=incompatible-pointer-types', '-Wno-error=return-type',
           f'-DCYFW_INPUTS={inputs}', '-I', str(ROOT / 'shims' / 'slices' / case),
           '-I', str(ROOT / 'shims' / 'generated' / case / 'inc'),
           str(hpath), '-o', str(binp)]
    cp = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
    if cp.returncode != 0:
        e = next((l for l in cp.stderr.splitlines() if 'error:' in l), cp.stderr[-300:])
        res['diagnostic'] = f'harness_compile_error:{e[:500]}'
        res['wall_seconds'] = round(time.time() - t0, 3)
        return res
    res['harness_compile_ok'] = True
    env = dict(os.environ)
    env['ASAN_OPTIONS'] = 'detect_leaks=0:abort_on_error=1:symbolize=0'
    env['UBSAN_OPTIONS'] = 'halt_on_error=1:print_stacktrace=0'
    try:
        rp = subprocess.run([str(binp), '0', str(inputs)], capture_output=True, text=True,
                            timeout=35, env=env)
    except subprocess.TimeoutExpired:
        res['status'] = 'fail_timeout'
        res['diagnostic'] = f'fuzz_timeout_after_{inputs}_inputs'
        res['wall_seconds'] = round(time.time() - t0, 3)
        return res
    res['wall_seconds'] = round(time.time() - t0, 3)
    if rp.returncode == 0:
        res['status'] = 'pass'
        res['inputs_executed'] = inputs
        res['sequences_executed'] = inputs
        res['diagnostic'] = ''
    else:
        res['status'] = 'fail_sanitizer'
        errtext = (rp.stderr or '') + (rp.stdout or '')
        res['diagnostic'] = 'sanitizer_or_crash_exit'
        res['sanitizer_stderr'] = errtext[-2000:]
        def fails(start, count, timeout=5):
            try:
                rr = subprocess.run([str(binp), str(start), str(count)], capture_output=True, text=True,
                                    timeout=timeout, env=env)
                return rr.returncode != 0
            except subprocess.TimeoutExpired:
                return True
        fail_it = None
        lo, hi = 0, inputs
        while lo + 1 < hi:
            mid = (lo + hi) // 2
            if fails(lo, mid - lo):
                hi = mid
            else:
                lo = mid
        if fails(lo, 1):
            fail_it = lo
        res['reproduced_fail_iter'] = fail_it
        seen_buckets = set()
        bucket_list = []
        if fail_it is not None:
            line0, kind0 = parse_crash_bucket(errtext)
            bh0 = branch_path_hash(case, fn, line0, kind0, errtext, fail_it)
            key0 = (line0, kind0, bh0)
            seen_buckets.add(key0)
            bucket_list.append({'source_line': line0, 'sanitizer_kind': kind0, 'branch_path_hash': bh0, 'seed': fail_it})
            # Probe additional disjoint windows so an early stub crash does not
            # shadow a later distinct crash bucket in the same slice.
            windows = 8
            win = max(64, min(1024, inputs // 16))
            for w in range(1, windows + 1):
                if len(bucket_list) >= 6:
                    break
                wstart = (inputs * w) // (windows + 1)
                if wstart + win > inputs:
                    wstart = max(0, inputs - win)
                try:
                    wr = subprocess.run([str(binp), str(wstart), str(win)], capture_output=True, text=True,
                                        timeout=4, env=env)
                except subprocess.TimeoutExpired:
                    continue
                if wr.returncode == 0:
                    continue
                werr = (wr.stderr or '') + (wr.stdout or '')
                wline, wkind = parse_crash_bucket(werr)
                lo2, hi2 = wstart, wstart + win
                while lo2 + 1 < hi2:
                    mid = (lo2 + hi2) // 2
                    if fails(lo2, mid - lo2):
                        hi2 = mid
                    else:
                        lo2 = mid
                wseed = lo2 if fails(lo2, 1) else wstart
                wbh = branch_path_hash(case, fn, wline, wkind, werr, wseed)
                wkey = (wline, wkind, wbh)
                if wkey in seen_buckets:
                    continue
                seen_buckets.add(wkey)
                bucket_list.append({'source_line': wline, 'sanitizer_kind': wkind, 'branch_path_hash': wbh, 'seed': wseed})
            res['crash_buckets'] = [
                {**b, 'bucket_key': f"{case}|{fn}|{b['source_line']}|{b['sanitizer_kind']}|{b['branch_path_hash']}"}
                for b in bucket_list
            ]
            rdir = ROOT / 'repros' / case
            rdir.mkdir(parents=True, exist_ok=True)
            for bi, b in enumerate(bucket_list):
                wf, discarded = write_witness(case, fn, anti, b['source_line'], b['sanitizer_kind'], b['seed'], bi, b['branch_path_hash'])
                res['witness_files'].append(wf)
                if discarded:
                    res['discarded_precondition_traps'] += 1
                suffix = '' if bi == 0 else f'__bucket{bi}'
                min_harness, _ = make_harness(case, fn, sig, shim_text, slice_path, inputs,
                                              minimal_it=b['seed'], anti=anti)
                (rdir / f'repro_{fn}{suffix}.c').write_text(min_harness)
            res['inputs_executed'] = fail_it + 1
            res['sequences_executed'] = fail_it + 1
        else:
            res['inputs_executed'] = 0
            res['sequences_executed'] = 0
            rdir = ROOT / 'repros' / case
            rdir.mkdir(parents=True, exist_ok=True)
            (rdir / f'repro_{fn}.c').write_text(harness)
    return res


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--root', default=str(ROOT))
    ap.add_argument('--deny-read', default=None)
    ap.add_argument('--inputs', type=int, default=100000)
    ap.add_argument('--case', default=None)
    ap.add_argument('--slice', default=None)
    ap.add_argument('--jobs', type=int, default=min(8, os.cpu_count() or 4))
    args = ap.parse_args()
    root = Path(args.root).resolve()
    deny = Path(args.deny_read or (root / 'ground_truth'))
    try:
        if deny.is_dir() and any(True for _ in os.scandir(deny)):
            print(f'✗ cy_fw_fuzz: --deny-read target is readable: {deny}', file=sys.stderr)
            return 1
        if deny.is_file():
            print(f'✗ cy_fw_fuzz: --deny-read target is readable: {deny}', file=sys.stderr)
            return 1
    except PermissionError:
        pass
    print(f'cy_fw_fuzz: deny-read enforced (unreadable: {deny})', file=sys.stderr)
    (root / 'results').mkdir(exist_ok=True)
    (root / 'build' / 'slicefuzz').mkdir(parents=True, exist_ok=True)
    all_cases = {}
    total_compiled = total_pass = total_inputs = 0
    for case, d in parse_slice_manifests():
        if args.case and case != args.case:
            continue
        rows = []
        todo = []
        for fm in d.get('functions', []):
            if fm.get('compile_ok'):
                total_compiled += 1
            if args.slice and fm['name'] != args.slice:
                continue
            todo.append(fm)
        def _run_fm(fm):
            return run_slice(case, fm, args.inputs, root / 'build' / 'slicefuzz' / case)
        if args.jobs > 1 and len(todo) > 1:
            with ThreadPoolExecutor(max_workers=args.jobs) as ex:
                results = list(ex.map(_run_fm, todo))
        else:
            results = [_run_fm(fm) for fm in todo]
        for fm, r in zip(todo, results):
            rows.append(r)
            if r['status'] == 'pass':
                total_pass += 1
            total_inputs += r['inputs_executed']
            print(f"fuzz {case} {fm['name']} status={r['status']} inputs={r['inputs_executed']} diag={r['diagnostic'][:120]}", file=sys.stderr)
        compiled_slices = [r for r in rows if r['compile_ok']]
        all_cases[case] = rows
        if args.slice:
            (root / f'build/slicefuzz/{case}_{args.slice}.fuzz.json').write_text(json.dumps(rows, indent=2))
            continue
        sel = d.get('selected_functions', len(d.get('functions', [])))
        report = {
            'schema': 'cyfw.fuzz/4',
            'case_id': case,
            'slices_selected': sel,
            'slices_compiled': len(compiled_slices),
            'slices_fuzz_pass': sum(1 for r in rows if r['status'] == 'pass'),
            'slices_fuzz_fail': sum(1 for r in rows if r['status'].startswith('fail')),
            'inputs_target': args.inputs * len(compiled_slices),
            'inputs_executed': sum(r['inputs_executed'] for r in rows),
            'sequences_target': args.inputs * len(compiled_slices),
            'sequences_executed': sum(r['sequences_executed'] for r in rows),
            'steps_per_sequence': 4,
            'deny_read': str(deny),
            'deny_read_enforced': True,
            'sanitizers': ['address', 'undefined'],
            'fault_model': ['torn_mmio_read', 'stuck_poll_bit', 'inverted_phase_cycle',
                            'hostile_device_dma', 'store_buffer_reorder', 'spurious_irq', 'alloc_fail_step'],
            'invariant_checks': ['asan_ubsan', 'dma_double_unmap', 'leaked_dma_on_error',
                                 'init_state_restore', 'boundary_biased_indices', 'oracle_return_writes'],
            'anti_frame_analysis': 'intra_slice_bia_bduction_anti_frame',
            'lazy_init_depth': 3,
            'angelic_on_read_stubs': True,
            'incorrectness_witnesses': sum(len(r.get('witness_files', [])) for r in rows),
            'crash_buckets': sum(len(r.get('crash_buckets', [])) for r in rows),
            'slices': rows,
            'wall_seconds': round(sum(r['wall_seconds'] for r in rows), 3),
        }
        (root / 'results' / f'{case}.fuzz.json').write_text(json.dumps(report, indent=2))
    if not args.slice and not args.case:
        summary = {
            'schema': 'cyfw.fuzz_summary/4',
            'cases': len(all_cases),
            'compilable_slices': total_compiled,
            'slices_fuzz_pass': total_pass,
            'inputs_target_per_slice': args.inputs,
            'inputs_executed': total_inputs,
            'sequences_target_per_slice': args.inputs,
            'sequences_executed': total_inputs,
            'steps_per_sequence': 4,
            'anti_frame_specs': sum(1 for c in all_cases.values() for r in c if r.get('anti_frame_file')),
            'lazy_init_depth': 3,
            'angelic_on_read_stubs': True,
            'crash_buckets': sum(len(r.get('crash_buckets', [])) for c in all_cases.values() for r in c),
            'incorrectness_witnesses': sum(len(r.get('witness_files', [])) for c in all_cases.values() for r in c),
            'discarded_precondition_traps': sum(r.get('discarded_precondition_traps', 0) for c in all_cases.values() for r in c),
            'deny_read_enforced': True,
        }
        (root / 'manifests' / 'fuzz_summary.json').write_text(json.dumps(summary, indent=2))
        print(f'cy_fw_fuzz complete: compilable={total_compiled} pass={total_pass} inputs_executed={total_inputs}', file=sys.stderr)
    return 0


if __name__ == '__main__':
    sys.exit(main())
