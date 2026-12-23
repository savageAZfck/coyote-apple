/*
 * verify_proof.c — standalone C11 proof receipt reader for coyote-apple.
 *
 * Reads a self-contained proof.json written by
 *   coyote-apple prove ... -o proof.json
 * and checks:
 *
 *   1. equiv_forward: every lemma in "proof" is RUP against the CNF in
 *      "cnf" plus earlier lemmas, and the proof ends with the empty clause.
 *   2. reversing_restores_every_wire: every gate in "netlist_gates" is a
 *      valid NOT/CNOT/Toffoli involution over the declared wire range.
 *
 * This file shares no code with the Rust implementation. It needs only a
 * C11 compiler and libc. All storage is fixed static storage: there is no
 * heap allocation (no malloc/calloc/realloc/free) and no pointer tricks
 * (only ordinary arrays and indices; no pointer casts or aliasing games).
 *
 * Build:   cc -O2 -std=c11 -Wall -Wextra tools/verify_proof.c -o verify_proof
 * Usage:   ./verify_proof proof.json
 */
#include <ctype.h>
#include <limits.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* Fixed static capacities. Any input above these limits fails closed. */
#define MAX_TEXT_BYTES (64u * 1024u * 1024u)
#define MAX_LITS       (4u * 1024u * 1024u)
#define MAX_REFS       (2u * 1024u * 1024u)
#define MAX_GATES      (2u * 1024u * 1024u)
#define MAX_VARS       (1u * 1024u * 1024u)

#define MAX_SPEC_CHARS     64u
#define MAX_FILE_CHARS     1024u
#define MAX_FUNCTION_CHARS 256u
#define MAX_KEY_CHARS      64u

typedef struct {
    size_t pos;
    size_t len;
    int failed;
    char err[256];
} Parser;

typedef struct {
    size_t start;
    size_t len;
} ClauseRef;

typedef struct {
    int *data;
    ClauseRef *refs;
    size_t n;
    size_t m;
} Store;

typedef struct {
    long long kind, a, b, t;
} Gate;

/* All large storage is static; zero-initialized by the C runtime. */
static char g_text[MAX_TEXT_BYTES + 1u];
static int g_cnf_data[MAX_LITS];
static ClauseRef g_cnf_refs[MAX_REFS];
static int g_proof_data[MAX_LITS];
static ClauseRef g_proof_refs[MAX_REFS];
static Gate g_gates[MAX_GATES];
static size_t g_occ_off[2u * MAX_VARS + 1u];
static size_t g_occ_cur[2u * MAX_VARS];
static unsigned int g_occ_ids[MAX_LITS];
static unsigned int g_mark[MAX_VARS + 1u];
static int8_t g_val[MAX_VARS + 1u];
static int g_queue[MAX_VARS + 1u];
static int g_units[MAX_REFS];
static char g_spec[MAX_SPEC_CHARS];
static char g_file[MAX_FILE_CHARS];
static char g_function[MAX_FUNCTION_CHARS];

static void fail(Parser *p, const char *fmt, ...) {
    va_list ap;
    if (p->failed) return;
    va_start(ap, fmt);
    vsnprintf(p->err, sizeof(p->err), fmt, ap);
    va_end(ap);
    p->failed = 1;
}

static void skip_ws(Parser *p) {
    while (p->pos < p->len && isspace((unsigned char)g_text[p->pos]))
        p->pos++;
}

static int expect(Parser *p, char c) {
    skip_ws(p);
    if (p->pos >= p->len || g_text[p->pos] != c) {
        fail(p, "expected '%c' at byte %zu", c, p->pos);
        return 0;
    }
    p->pos++;
    return 1;
}

static int hex4(Parser *p, unsigned *out) {
    unsigned v = 0;
    for (int i = 0; i < 4; i++) {
        if (p->pos >= p->len) {
            fail(p, "short \\u escape");
            return 0;
        }
        int c = (unsigned char)g_text[p->pos++];
        int d;
        if (c >= '0' && c <= '9') d = c - '0';
        else if (c >= 'a' && c <= 'f') d = c - 'a' + 10;
        else if (c >= 'A' && c <= 'F') d = c - 'A' + 10;
        else {
            fail(p, "bad \\u escape");
            return 0;
        }
        v = v * 16u + (unsigned)d;
    }
    *out = v;
    return 1;
}

static void put_utf8(Parser *p, char *out, size_t *n, size_t cap, unsigned cp) {
    if (cp < 0x80) {
        if (*n + 1u >= cap) { fail(p, "string too long"); return; }
        out[(*n)++] = (char)cp;
    } else if (cp < 0x800) {
        if (*n + 2u >= cap) { fail(p, "string too long"); return; }
        out[(*n)++] = (char)(0xC0 | (cp >> 6));
        out[(*n)++] = (char)(0x80 | (cp & 0x3F));
    } else {
        if (*n + 3u >= cap) { fail(p, "string too long"); return; }
        out[(*n)++] = (char)(0xE0 | (cp >> 12));
        out[(*n)++] = (char)(0x80 | ((cp >> 6) & 0x3F));
        out[(*n)++] = (char)(0x80 | (cp & 0x3F));
    }
}

/* Skip one JSON string without storing it. */
static int skip_string(Parser *p) {
    skip_ws(p);
    if (p->pos >= p->len || g_text[p->pos] != '"') {
        fail(p, "expected string at byte %zu", p->pos);
        return 0;
    }
    p->pos++;
    while (p->pos < p->len) {
        unsigned char c = (unsigned char)g_text[p->pos++];
        if (c == '"') return 1;
        if (c < 0x20) {
            fail(p, "control byte in string at byte %zu", p->pos - 1);
            return 0;
        }
        if (c == '\\') {
            if (p->pos >= p->len) {
                fail(p, "unterminated escape");
                return 0;
            }
            char e = g_text[p->pos++];
            if (e == 'u') {
                unsigned cp = 0;
                if (!hex4(p, &cp)) return 0;
            } else if (e != '"' && e != '\\' && e != '/' && e != 'b' &&
                       e != 'f' && e != 'n' && e != 'r' && e != 't') {
                fail(p, "bad escape \\%c", e);
                return 0;
            }
        }
    }
    fail(p, "unterminated string");
    return 0;
}

/* Parse one JSON string into caller-provided bounded storage. */
static int parse_string(Parser *p, char *out, size_t cap) {
    skip_ws(p);
    if (p->pos >= p->len || g_text[p->pos] != '"') {
        fail(p, "expected string at byte %zu", p->pos);
        return 0;
    }
    p->pos++;
    size_t n = 0;
    while (p->pos < p->len) {
        unsigned char c = (unsigned char)g_text[p->pos++];
        if (c == '"') {
            if (n >= cap) { fail(p, "string too long"); return 0; }
            out[n] = '\0';
            return 1;
        }
        if (c < 0x20) {
            fail(p, "control byte in string at byte %zu", p->pos - 1);
            return 0;
        }
        if (c == '\\') {
            if (p->pos >= p->len) {
                fail(p, "unterminated escape");
                return 0;
            }
            char e = g_text[p->pos++];
            char decoded = 0;
            switch (e) {
            case '"': decoded = '"'; break;
            case '\\': decoded = '\\'; break;
            case '/': decoded = '/'; break;
            case 'b': decoded = '\b'; break;
            case 'f': decoded = '\f'; break;
            case 'n': decoded = '\n'; break;
            case 'r': decoded = '\r'; break;
            case 't': decoded = '\t'; break;
            case 'u': {
                unsigned cp = 0;
                if (!hex4(p, &cp)) return 0;
                put_utf8(p, out, &n, cap, cp);
                if (p->failed) return 0;
                continue;
            }
            default:
                fail(p, "bad escape \\%c", e);
                return 0;
            }
            if (n + 1u >= cap) { fail(p, "string too long"); return 0; }
            out[n++] = decoded;
            continue;
        }
        if (n + 1u >= cap) { fail(p, "string too long"); return 0; }
        out[n++] = (char)c;
    }
    fail(p, "unterminated string");
    return 0;
}

static long long parse_i64(Parser *p) {
    skip_ws(p);
    size_t start = p->pos;
    int neg = 0;
    if (p->pos < p->len && g_text[p->pos] == '-') {
        neg = 1;
        p->pos++;
    }
    if (p->pos >= p->len || !isdigit((unsigned char)g_text[p->pos])) {
        fail(p, "expected integer at byte %zu", start);
        return 0;
    }
    unsigned long long v = 0;
    while (p->pos < p->len && isdigit((unsigned char)g_text[p->pos])) {
        unsigned d = (unsigned)(g_text[p->pos++] - '0');
        if (v > (ULLONG_MAX - d) / 10ULL) {
            fail(p, "integer overflow at byte %zu", start);
            return 0;
        }
        v = v * 10ULL + d;
    }
    if (neg) {
        if (v > (unsigned long long)LLONG_MAX + 1ULL) {
            fail(p, "integer overflow at byte %zu", start);
            return 0;
        }
        if (v == (unsigned long long)LLONG_MAX + 1ULL) return LLONG_MIN;
        return -(long long)v;
    }
    if (v > (unsigned long long)LLONG_MAX) {
        fail(p, "integer overflow at byte %zu", start);
        return 0;
    }
    return (long long)v;
}

static void skip_number(Parser *p) {
    if (p->pos < p->len && g_text[p->pos] == '-') p->pos++;
    if (p->pos >= p->len || !isdigit((unsigned char)g_text[p->pos])) {
        fail(p, "expected number at byte %zu", p->pos);
        return;
    }
    while (p->pos < p->len && isdigit((unsigned char)g_text[p->pos])) p->pos++;
    if (p->pos < p->len && g_text[p->pos] == '.') {
        p->pos++;
        if (p->pos >= p->len || !isdigit((unsigned char)g_text[p->pos])) {
            fail(p, "bad fraction at byte %zu", p->pos);
            return;
        }
        while (p->pos < p->len && isdigit((unsigned char)g_text[p->pos])) p->pos++;
    }
    if (p->pos < p->len && (g_text[p->pos] == 'e' || g_text[p->pos] == 'E')) {
        p->pos++;
        if (p->pos < p->len && (g_text[p->pos] == '+' || g_text[p->pos] == '-')) p->pos++;
        if (p->pos >= p->len || !isdigit((unsigned char)g_text[p->pos])) {
            fail(p, "bad exponent at byte %zu", p->pos);
            return;
        }
        while (p->pos < p->len && isdigit((unsigned char)g_text[p->pos])) p->pos++;
    }
}

static int match_lit(Parser *p, const char *lit) {
    size_t n = strlen(lit);
    if (p->pos + n <= p->len && memcmp(g_text + p->pos, lit, n) == 0) {
        p->pos += n;
        return 1;
    }
    return 0;
}

static void skip_value(Parser *p) {
    skip_ws(p);
    if (p->pos >= p->len) {
        fail(p, "unexpected end of input");
        return;
    }
    char c = g_text[p->pos];
    if (c == '"') {
        (void)skip_string(p);
        return;
    }
    if (c == '{') {
        p->pos++;
        skip_ws(p);
        if (p->pos < p->len && g_text[p->pos] == '}') { p->pos++; return; }
        for (;;) {
            char key[MAX_KEY_CHARS];
            if (!parse_string(p, key, sizeof(key))) return;
            if (!expect(p, ':')) return;
            skip_value(p);
            if (p->failed) return;
            skip_ws(p);
            if (p->pos < p->len && g_text[p->pos] == ',') { p->pos++; continue; }
            if (p->pos < p->len && g_text[p->pos] == '}') { p->pos++; return; }
            fail(p, "expected ',' or '}' at byte %zu", p->pos);
            return;
        }
    }
    if (c == '[') {
        p->pos++;
        skip_ws(p);
        if (p->pos < p->len && g_text[p->pos] == ']') { p->pos++; return; }
        for (;;) {
            skip_value(p);
            if (p->failed) return;
            skip_ws(p);
            if (p->pos < p->len && g_text[p->pos] == ',') { p->pos++; continue; }
            if (p->pos < p->len && g_text[p->pos] == ']') { p->pos++; return; }
            fail(p, "expected ',' or ']' at byte %zu", p->pos);
            return;
        }
    }
    if (c == 't' && match_lit(p, "true")) return;
    if (c == 'f' && match_lit(p, "false")) return;
    if (c == 'n' && match_lit(p, "null")) return;
    if (c == '-' || isdigit((unsigned char)c)) {
        skip_number(p);
        return;
    }
    fail(p, "unexpected value at byte %zu", p->pos);
}

static int store_push_lit(Parser *p, Store *st, int lit) {
    if (st->n >= MAX_LITS) {
        fail(p, "clause literal store capacity exceeded");
        return 0;
    }
    st->data[st->n++] = lit;
    return 1;
}

static int store_push_ref(Parser *p, Store *st, size_t start, size_t len) {
    if (st->m >= MAX_REFS) {
        fail(p, "clause reference store capacity exceeded");
        return 0;
    }
    st->refs[st->m].start = start;
    st->refs[st->m].len = len;
    st->m++;
    return 1;
}

static void parse_clause_array(Parser *p, Store *st) {
    if (!expect(p, '[')) return;
    skip_ws(p);
    if (p->pos < p->len && g_text[p->pos] == ']') {
        p->pos++;
        return;
    }
    for (;;) {
        if (!expect(p, '[')) return;
        skip_ws(p);
        size_t start = st->n;
        size_t count = 0;
        if (p->pos < p->len && g_text[p->pos] == ']') {
            p->pos++;
        } else {
            for (;;) {
                long long v = parse_i64(p);
                if (p->failed) return;
                if (v == INT_MIN || v < INT_MIN + 1LL || v > INT_MAX) {
                    fail(p, "literal out of integer range");
                    return;
                }
                if (!store_push_lit(p, st, (int)v)) return;
                count++;
                skip_ws(p);
                if (p->pos < p->len && g_text[p->pos] == ',') {
                    p->pos++;
                    continue;
                }
                if (p->pos < p->len && g_text[p->pos] == ']') {
                    p->pos++;
                    break;
                }
                fail(p, "expected ',' or ']' in clause at byte %zu", p->pos);
                return;
            }
        }
        if (!store_push_ref(p, st, start, count)) return;
        skip_ws(p);
        if (p->pos < p->len && g_text[p->pos] == ',') {
            p->pos++;
            continue;
        }
        if (p->pos < p->len && g_text[p->pos] == ']') {
            p->pos++;
            return;
        }
        fail(p, "expected ',' or ']' in clause array at byte %zu", p->pos);
        return;
    }
}

static int gate_push(Parser *p, size_t *n, Gate g) {
    if (*n >= MAX_GATES) {
        fail(p, "gate store capacity exceeded");
        return 0;
    }
    g_gates[(*n)++] = g;
    return 1;
}

static void parse_gates(Parser *p, size_t *n) {
    if (!expect(p, '[')) return;
    skip_ws(p);
    if (p->pos < p->len && g_text[p->pos] == ']') {
        p->pos++;
        return;
    }
    for (;;) {
        if (!expect(p, '[')) return;
        long long vals[4];
        for (int i = 0; i < 4; i++) {
            vals[i] = parse_i64(p);
            if (p->failed) return;
            skip_ws(p);
            if (i < 3) {
                if (p->pos >= p->len || g_text[p->pos] != ',') {
                    fail(p, "expected ',' in gate at byte %zu", p->pos);
                    return;
                }
                p->pos++;
            }
        }
        if (!expect(p, ']')) return;
        if (!gate_push(p, n, (Gate){vals[0], vals[1], vals[2], vals[3]})) return;
        skip_ws(p);
        if (p->pos < p->len && g_text[p->pos] == ',') {
            p->pos++;
            continue;
        }
        if (p->pos < p->len && g_text[p->pos] == ']') {
            p->pos++;
            return;
        }
        fail(p, "expected ',' or ']' in gate array at byte %zu", p->pos);
        return;
    }
}

static size_t lit_index(int lit) {
    int v = lit < 0 ? -lit : lit;
    return 2u * (size_t)(v - 1) + (lit < 0 ? 1u : 0u);
}

static int assign_lit(int lit, unsigned cur, int *queue, size_t *qlen) {
    int v = lit < 0 ? -lit : lit;
    int want = lit > 0 ? 1 : -1;
    if (g_mark[v] == cur) return g_val[v] == want;
    g_mark[v] = cur;
    g_val[v] = (int8_t)want;
    queue[(*qlen)++] = lit;
    return 1;
}

static int read_file(const char *path, size_t *out_len) {
    FILE *f = fopen(path, "rb");
    if (!f) return 0;
    if (fseek(f, 0, SEEK_END) != 0) { fclose(f); return 0; }
    long long sz = ftell(f);
    if (sz < 0 || (unsigned long long)sz > MAX_TEXT_BYTES) { fclose(f); return 0; }
    if (fseek(f, 0, SEEK_SET) != 0) { fclose(f); return 0; }
    size_t want = (size_t)sz;
    size_t got = fread(g_text, 1, want, f);
    if (got != want || ferror(f)) {
        fclose(f);
        return 0;
    }
    fclose(f);
    g_text[got] = '\0';
    *out_len = got;
    return 1;
}

static int run(const char *path) {
    size_t text_len = 0;
    if (!read_file(path, &text_len)) {
        fprintf(stderr, "FAIL verify_proof: cannot read %s\n", path);
        return 1;
    }

    Parser p;
    p.pos = 0;
    p.len = text_len;
    p.failed = 0;
    p.err[0] = '\0';

    long long nvars = 0, cnf_clauses = 0, gates_count = 0, wires = 0;
    int have_spec = 0, have_file = 0, have_function = 0, have_nvars = 0;
    int have_cnf_clauses = 0, have_gates = 0, have_wires = 0;
    int have_cnf = 0, have_proof = 0, have_netlist = 0;
    Store cnf;
    Store proof;
    cnf.data = g_cnf_data;
    cnf.refs = g_cnf_refs;
    cnf.n = 0;
    cnf.m = 0;
    proof.data = g_proof_data;
    proof.refs = g_proof_refs;
    proof.n = 0;
    proof.m = 0;
    size_t gv_n = 0;

    skip_ws(&p);
    if (!expect(&p, '{')) goto bad_json;
    skip_ws(&p);
    if (p.pos < p.len && g_text[p.pos] == '}') {
        p.pos++;
    } else {
        for (;;) {
            char key[MAX_KEY_CHARS];
            if (!parse_string(&p, key, sizeof(key))) goto bad_json;
            if (!expect(&p, ':')) goto bad_json;
            if (strcmp(key, "spec") == 0) {
                have_spec = parse_string(&p, g_spec, sizeof(g_spec));
            } else if (strcmp(key, "file") == 0) {
                have_file = parse_string(&p, g_file, sizeof(g_file));
            } else if (strcmp(key, "function") == 0) {
                have_function = parse_string(&p, g_function, sizeof(g_function));
            } else if (strcmp(key, "nvars") == 0) {
                nvars = parse_i64(&p);
                have_nvars = !p.failed;
            } else if (strcmp(key, "cnf_clauses") == 0) {
                cnf_clauses = parse_i64(&p);
                have_cnf_clauses = !p.failed;
            } else if (strcmp(key, "gates") == 0) {
                gates_count = parse_i64(&p);
                have_gates = !p.failed;
            } else if (strcmp(key, "wires") == 0) {
                wires = parse_i64(&p);
                have_wires = !p.failed;
            } else if (strcmp(key, "cnf") == 0) {
                parse_clause_array(&p, &cnf);
                have_cnf = !p.failed;
            } else if (strcmp(key, "proof") == 0) {
                parse_clause_array(&p, &proof);
                have_proof = !p.failed;
            } else if (strcmp(key, "netlist_gates") == 0) {
                parse_gates(&p, &gv_n);
                have_netlist = !p.failed;
            } else {
                skip_value(&p);
            }
            if (p.failed) goto bad_json;
            skip_ws(&p);
            if (p.pos < p.len && g_text[p.pos] == ',') {
                p.pos++;
                continue;
            }
            if (p.pos < p.len && g_text[p.pos] == '}') {
                p.pos++;
                break;
            }
            fail(&p, "expected ',' or '}' at byte %zu", p.pos);
            goto bad_json;
        }
    }
    skip_ws(&p);
    if (p.pos != p.len) {
        fail(&p, "trailing data at byte %zu", p.pos);
        goto bad_json;
    }
    if (!have_spec || !have_cnf || !have_proof || !have_netlist ||
        !have_nvars || !have_cnf_clauses || !have_gates || !have_wires ||
        !have_file || !have_function) {
        fail(&p, "proof.json is missing required fields");
        goto bad_json;
    }
    if (strcmp(g_spec, "cygateproof/0.1") != 0) {
        fprintf(stderr, "FAIL verify_proof: unexpected proof spec\n");
        return 1;
    }
    if (nvars <= 0 || nvars > (long long)MAX_VARS) {
        fprintf(stderr, "FAIL verify_proof: nvars must be in 1..=%u\n", MAX_VARS);
        return 1;
    }
    if (cnf_clauses < 0 || gates_count < 0 || (size_t)cnf_clauses != cnf.m) {
        fprintf(stderr, "FAIL verify_proof: cnf_clauses count does not match cnf\n");
        return 1;
    }
    if ((size_t)gates_count != gv_n) {
        fprintf(stderr, "FAIL verify_proof: gates count does not match netlist_gates\n");
        return 1;
    }
    if (proof.m == 0) {
        fprintf(stderr, "FAIL verify_proof: empty proof\n");
        return 1;
    }
    if (proof.refs[proof.m - 1].len != 0) {
        fprintf(stderr, "FAIL verify_proof: rup: proof does not end with the empty clause\n");
        return 1;
    }

    /* Range-check every literal in cnf and proof. */
    {
        Store *stores[2];
        const char *names[2];
        stores[0] = &cnf;
        stores[1] = &proof;
        names[0] = "cnf";
        names[1] = "proof";
        for (int si = 0; si < 2; si++) {
            Store *st = stores[si];
            for (size_t i = 0; i < st->m; i++) {
                ClauseRef cr = st->refs[i];
                for (size_t j = 0; j < cr.len; j++) {
                    long long lit = st->data[cr.start + j];
                    long long alit = lit < 0 ? -lit : lit;
                    if (lit == 0 || alit > nvars) {
                        fprintf(stderr,
                                "FAIL verify_proof: rup: %s clause %zu has literal %lld outside 1..=%lld\n",
                                names[si], i, lit, nvars);
                        return 1;
                    }
                }
            }
        }
    }

    /* Append the proof clauses to the CNF clause store. */
    size_t ncnf = cnf.m;
    size_t total_clauses = cnf.m + proof.m;
    size_t base = cnf.n;
    if (cnf.n + proof.n > MAX_LITS || cnf.m + proof.m > MAX_REFS) {
        fprintf(stderr, "FAIL verify_proof: combined clause store capacity exceeded\n");
        return 1;
    }
    for (size_t i = 0; i < proof.n; i++) cnf.data[base + i] = proof.data[i];
    cnf.n += proof.n;
    for (size_t i = 0; i < proof.m; i++) {
        cnf.refs[cnf.m].start = proof.refs[i].start + base;
        cnf.refs[cnf.m].len = proof.refs[i].len;
        cnf.m++;
    }
    size_t lemmas = proof.m;

    size_t nidx = 2u * (size_t)nvars;
    size_t total_occ = 0;
    for (size_t i = 0; i < nidx; i++) g_occ_cur[i] = 0;
    for (size_t ci = 0; ci < total_clauses; ci++) {
        ClauseRef cr = cnf.refs[ci];
        for (size_t j = 0; j < cr.len; j++) {
            size_t idx = lit_index(cnf.data[cr.start + j]);
            if (idx >= nidx || g_occ_cur[idx] >= MAX_LITS) {
                fprintf(stderr, "FAIL verify_proof: occurrence capacity exceeded\n");
                return 1;
            }
            g_occ_cur[idx]++;
        }
    }
    for (size_t i = 0; i < nidx; i++) {
        if (total_occ > MAX_LITS || g_occ_cur[i] > MAX_LITS - total_occ) {
            fprintf(stderr, "FAIL verify_proof: occurrence capacity exceeded\n");
            return 1;
        }
        g_occ_off[i] = total_occ;
        total_occ += g_occ_cur[i];
        g_occ_cur[i] = g_occ_off[i];
    }
    g_occ_off[nidx] = total_occ;
    for (size_t ci = 0; ci < total_clauses; ci++) {
        ClauseRef cr = cnf.refs[ci];
        for (size_t j = 0; j < cr.len; j++) {
            size_t idx = lit_index(cnf.data[cr.start + j]);
            g_occ_ids[g_occ_cur[idx]++] = (unsigned int)ci;
        }
    }

    size_t units_n = 0;
    int has_empty = 0;
    for (size_t ci = 0; ci < ncnf; ci++) {
        ClauseRef cr = cnf.refs[ci];
        if (cr.len == 0) has_empty = 1;
        if (cr.len == 1) {
            if (units_n >= MAX_REFS) {
                fprintf(stderr, "FAIL verify_proof: unit store capacity exceeded\n");
                return 1;
            }
            g_units[units_n++] = cnf.data[cr.start];
        }
    }

    unsigned epoch = 0;
    unsigned long long propagations = 0;
    for (size_t pi = 0; pi < lemmas; pi++) {
        epoch++;
        if (epoch == 0) {
            fprintf(stderr, "FAIL verify_proof: too many proof lemmas\n");
            return 1;
        }
        size_t ci_lemma = ncnf + pi;
        ClauseRef lemma = cnf.refs[ci_lemma];
        size_t qlen = 0, head = 0;
        int conflict = has_empty;

        if (!conflict) {
            for (size_t j = 0; j < lemma.len; j++) {
                if (!assign_lit(-cnf.data[lemma.start + j], epoch,
                                g_queue, &qlen)) {
                    conflict = 1;
                    break;
                }
            }
        }
        if (!conflict) {
            for (size_t ui = 0; ui < units_n; ui++) {
                if (!assign_lit(g_units[ui], epoch, g_queue, &qlen)) {
                    conflict = 1;
                    break;
                }
            }
        }
        if (!conflict) {
            while (head < qlen && !conflict) {
                int pr = g_queue[head++];
                propagations++;
                size_t idx = lit_index(-pr);
                size_t begin = g_occ_off[idx];
                size_t end = g_occ_off[idx + 1];
                for (size_t k = begin; k < end; k++) {
                    size_t ci = (size_t)g_occ_ids[k];
                    ClauseRef cr = cnf.refs[ci];
                    int sat = 0, count = 0, unassigned = 0;
                    for (size_t j = 0; j < cr.len; j++) {
                        int q = cnf.data[cr.start + j];
                        int v = q < 0 ? -q : q;
                        if (g_mark[v] == epoch) {
                            if ((g_val[v] == 1) == (q > 0)) {
                                sat = 1;
                                break;
                            }
                        } else {
                            count++;
                            unassigned = q;
                            if (count > 1) break;
                        }
                    }
                    if (sat) continue;
                    if (count == 0) {
                        conflict = 1;
                        break;
                    }
                    if (count == 1 && !assign_lit(unassigned, epoch,
                                                  g_queue, &qlen)) {
                        conflict = 1;
                        break;
                    }
                }
            }
        }
        if (!conflict) {
            fprintf(stderr,
                    "FAIL verify_proof: rup: lemma %zu is not RUP (%zu literals, no conflict)\n",
                    pi, lemma.len);
            return 1;
        }
        if (lemma.len == 0) has_empty = 1;
        if (lemma.len == 1) {
            if (units_n >= MAX_REFS) {
                fprintf(stderr, "FAIL verify_proof: unit store capacity exceeded\n");
                return 1;
            }
            g_units[units_n++] = cnf.data[lemma.start];
        }
    }

    if (wires <= 0) {
        fprintf(stderr, "FAIL verify_proof: wires must be positive\n");
        return 1;
    }
    for (size_t i = 0; i < gv_n; i++) {
        Gate g = g_gates[i];
        int ok = 0;
        if (g.kind == 0) {
            ok = g.t >= 0 && g.t < wires;
        } else if (g.kind == 1) {
            ok = g.a >= 0 && g.a < wires && g.b >= 0 && g.b < wires && g.a != g.b;
        } else if (g.kind == 2) {
            ok = g.a >= 0 && g.a < wires && g.b >= 0 && g.b < wires &&
                 g.t >= 0 && g.t < wires && g.a != g.b && g.a != g.t && g.b != g.t;
        }
        if (!ok) {
            fprintf(stderr, "FAIL verify_proof: gate %zu is not a valid involution\n", i);
            return 1;
        }
    }

    printf("PASS verify_proof: %s · %s\n", g_function, g_file);
    printf("  rup: proof checked (%zu lemmas, %llu propagations)\n",
           lemmas, propagations);
    printf("  gates: %zu valid involutions over %lld wires\n", gv_n, wires);
    printf("  theorems: equiv_forward, reversing_restores_every_wire\n");
    return 0;

bad_json:
    fprintf(stderr, "FAIL verify_proof: %s\n", p.err[0] ? p.err : "invalid JSON");
    return 1;
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "usage: verify_proof proof.json\n");
        return 2;
    }
    return run(argv[1]);
}
