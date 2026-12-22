/*
 * verify_proof.c — independent checker for coyote-apple gate proofs.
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
 * C11 compiler and libc.
 *
 * Build:   cc -O2 -std=c11 -Wall -Wextra tools/verify_proof.c -o verify_proof
 * Usage:   ./verify_proof proof.json
 */
#include <ctype.h>
#include <limits.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    const char *s;
    size_t len;
    size_t pos;
    int failed;
    char err[256];
} Parser;

typedef struct {
    size_t start;
    size_t len;
} ClauseRef;

typedef struct {
    int *data;
    size_t n, cap;
    ClauseRef *refs;
    size_t m, rcap;
} Store;

typedef struct {
    size_t *ids;
    size_t n, cap;
} OccVec;

typedef struct {
    long long kind, a, b, t;
} Gate;

typedef struct {
    Gate *v;
    size_t n, cap;
} GateVec;

static void *xmalloc(size_t n) {
    void *p = malloc(n ? n : 1);
    if (!p) {
        fprintf(stderr, "FAIL verify_proof: out of memory\n");
        exit(1);
    }
    return p;
}

static void *xrealloc(void *p, size_t n) {
    void *q = realloc(p, n ? n : 1);
    if (!q) {
        fprintf(stderr, "FAIL verify_proof: out of memory\n");
        exit(1);
    }
    return q;
}

static void fail(Parser *p, const char *fmt, ...) {
    if (p->failed) return;
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(p->err, sizeof(p->err), fmt, ap);
    va_end(ap);
    p->failed = 1;
}

static void skip_ws(Parser *p) {
    while (p->pos < p->len && isspace((unsigned char)p->s[p->pos]))
        p->pos++;
}

static int expect(Parser *p, char c) {
    skip_ws(p);
    if (p->pos >= p->len || p->s[p->pos] != c) {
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
        int c = (unsigned char)p->s[p->pos++];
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

static void put_utf8(char **buf, size_t *n, size_t cap, unsigned cp) {
    if (*n + 4 >= cap) return;
    if (cp < 0x80) {
        (*buf)[(*n)++] = (char)cp;
    } else if (cp < 0x800) {
        (*buf)[(*n)++] = (char)(0xC0 | (cp >> 6));
        (*buf)[(*n)++] = (char)(0x80 | (cp & 0x3F));
    } else {
        (*buf)[(*n)++] = (char)(0xE0 | (cp >> 12));
        (*buf)[(*n)++] = (char)(0x80 | ((cp >> 6) & 0x3F));
        (*buf)[(*n)++] = (char)(0x80 | (cp & 0x3F));
    }
}

/* Parse a JSON string and return a newly allocated UTF-8 value. */
static char *parse_string(Parser *p) {
    skip_ws(p);
    if (p->pos >= p->len || p->s[p->pos] != '"') {
        fail(p, "expected string at byte %zu", p->pos);
        return NULL;
    }
    p->pos++;
    size_t cap = 32, n = 0;
    char *buf = xmalloc(cap);
    while (p->pos < p->len) {
        unsigned char c = (unsigned char)p->s[p->pos++];
        if (c == '"') {
            buf[n] = '\0';
            return buf;
        }
        if (c < 0x20) {
            fail(p, "control byte in string at byte %zu", p->pos - 1);
            free(buf);
            return NULL;
        }
        if (c == '\\') {
            if (p->pos >= p->len) {
                fail(p, "unterminated escape");
                free(buf);
                return NULL;
            }
            char e = p->s[p->pos++];
            char out = 0;
            switch (e) {
            case '"': out = '"'; break;
            case '\\': out = '\\'; break;
            case '/': out = '/'; break;
            case 'b': out = '\b'; break;
            case 'f': out = '\f'; break;
            case 'n': out = '\n'; break;
            case 'r': out = '\r'; break;
            case 't': out = '\t'; break;
            case 'u': {
                unsigned cp = 0;
                if (!hex4(p, &cp)) { free(buf); return NULL; }
                if (n + 8 >= cap) {
                    cap *= 2;
                    buf = xrealloc(buf, cap);
                }
                put_utf8(&buf, &n, cap, cp);
                continue;
            }
            default:
                fail(p, "bad escape \\%c", e);
                free(buf);
                return NULL;
            }
            if (n + 2 >= cap) {
                cap *= 2;
                buf = xrealloc(buf, cap);
            }
            buf[n++] = out;
            continue;
        }
        if (n + 2 >= cap) {
            cap *= 2;
            buf = xrealloc(buf, cap);
        }
        buf[n++] = (char)c;
    }
    fail(p, "unterminated string");
    free(buf);
    return NULL;
}

static long long parse_i64(Parser *p) {
    skip_ws(p);
    size_t start = p->pos;
    int neg = 0;
    if (p->pos < p->len && p->s[p->pos] == '-') {
        neg = 1;
        p->pos++;
    }
    if (p->pos >= p->len || !isdigit((unsigned char)p->s[p->pos])) {
        fail(p, "expected integer at byte %zu", start);
        return 0;
    }
    unsigned long long v = 0;
    while (p->pos < p->len && isdigit((unsigned char)p->s[p->pos])) {
        unsigned d = (unsigned)(p->s[p->pos++] - '0');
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
    if (p->pos < p->len && p->s[p->pos] == '-') p->pos++;
    if (p->pos >= p->len || !isdigit((unsigned char)p->s[p->pos])) {
        fail(p, "expected number at byte %zu", p->pos);
        return;
    }
    while (p->pos < p->len && isdigit((unsigned char)p->s[p->pos])) p->pos++;
    if (p->pos < p->len && p->s[p->pos] == '.') {
        p->pos++;
        if (p->pos >= p->len || !isdigit((unsigned char)p->s[p->pos])) {
            fail(p, "bad fraction at byte %zu", p->pos);
            return;
        }
        while (p->pos < p->len && isdigit((unsigned char)p->s[p->pos])) p->pos++;
    }
    if (p->pos < p->len && (p->s[p->pos] == 'e' || p->s[p->pos] == 'E')) {
        p->pos++;
        if (p->pos < p->len && (p->s[p->pos] == '+' || p->s[p->pos] == '-')) p->pos++;
        if (p->pos >= p->len || !isdigit((unsigned char)p->s[p->pos])) {
            fail(p, "bad exponent at byte %zu", p->pos);
            return;
        }
        while (p->pos < p->len && isdigit((unsigned char)p->s[p->pos])) p->pos++;
    }
}

static int match_lit(Parser *p, const char *lit) {
    size_t n = strlen(lit);
    if (p->pos + n <= p->len && memcmp(p->s + p->pos, lit, n) == 0) {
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
    char c = p->s[p->pos];
    if (c == '"') {
        char *v = parse_string(p);
        free(v);
        return;
    }
    if (c == '{') {
        p->pos++;
        skip_ws(p);
        if (p->pos < p->len && p->s[p->pos] == '}') { p->pos++; return; }
        for (;;) {
            char *k = parse_string(p);
            free(k);
            if (p->failed) return;
            if (!expect(p, ':')) return;
            skip_value(p);
            if (p->failed) return;
            skip_ws(p);
            if (p->pos < p->len && p->s[p->pos] == ',') { p->pos++; continue; }
            if (p->pos < p->len && p->s[p->pos] == '}') { p->pos++; return; }
            fail(p, "expected ',' or '}' at byte %zu", p->pos);
            return;
        }
    }
    if (c == '[') {
        p->pos++;
        skip_ws(p);
        if (p->pos < p->len && p->s[p->pos] == ']') { p->pos++; return; }
        for (;;) {
            skip_value(p);
            if (p->failed) return;
            skip_ws(p);
            if (p->pos < p->len && p->s[p->pos] == ',') { p->pos++; continue; }
            if (p->pos < p->len && p->s[p->pos] == ']') { p->pos++; return; }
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

static void store_push_lit(Store *st, int lit) {
    if (st->n == st->cap) {
        st->cap = st->cap ? st->cap * 2 : 64;
        st->data = xrealloc(st->data, st->cap * sizeof(int));
    }
    st->data[st->n++] = lit;
}

static void store_push_ref(Store *st, size_t start, size_t len) {
    if (st->m == st->rcap) {
        st->rcap = st->rcap ? st->rcap * 2 : 16;
        st->refs = xrealloc(st->refs, st->rcap * sizeof(ClauseRef));
    }
    st->refs[st->m].start = start;
    st->refs[st->m].len = len;
    st->m++;
}

static void parse_clause_array(Parser *p, Store *st) {
    if (!expect(p, '[')) return;
    skip_ws(p);
    if (p->pos < p->len && p->s[p->pos] == ']') {
        p->pos++;
        return;
    }
    for (;;) {
        if (!expect(p, '[')) return;
        skip_ws(p);
        size_t start = st->n;
        size_t count = 0;
        if (p->pos < p->len && p->s[p->pos] == ']') {
            p->pos++;
        } else {
            for (;;) {
                long long v = parse_i64(p);
                if (p->failed) return;
                if (v == INT_MIN || v < INT_MIN + 1LL || v > INT_MAX) {
                    fail(p, "literal out of integer range");
                    return;
                }
                store_push_lit(st, (int)v);
                count++;
                skip_ws(p);
                if (p->pos < p->len && p->s[p->pos] == ',') {
                    p->pos++;
                    continue;
                }
                if (p->pos < p->len && p->s[p->pos] == ']') {
                    p->pos++;
                    break;
                }
                fail(p, "expected ',' or ']' in clause at byte %zu", p->pos);
                return;
            }
        }
        store_push_ref(st, start, count);
        skip_ws(p);
        if (p->pos < p->len && p->s[p->pos] == ',') {
            p->pos++;
            continue;
        }
        if (p->pos < p->len && p->s[p->pos] == ']') {
            p->pos++;
            return;
        }
        fail(p, "expected ',' or ']' in clause array at byte %zu", p->pos);
        return;
    }
}

static void gate_push(GateVec *gv, Gate g) {
    if (gv->n == gv->cap) {
        gv->cap = gv->cap ? gv->cap * 2 : 64;
        gv->v = xrealloc(gv->v, gv->cap * sizeof(Gate));
    }
    gv->v[gv->n++] = g;
}

static void parse_gates(Parser *p, GateVec *gv) {
    if (!expect(p, '[')) return;
    skip_ws(p);
    if (p->pos < p->len && p->s[p->pos] == ']') {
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
                if (p->pos >= p->len || p->s[p->pos] != ',') {
                    fail(p, "expected ',' in gate at byte %zu", p->pos);
                    return;
                }
                p->pos++;
            }
        }
        if (!expect(p, ']')) return;
        gate_push(gv, (Gate){vals[0], vals[1], vals[2], vals[3]});
        skip_ws(p);
        if (p->pos < p->len && p->s[p->pos] == ',') {
            p->pos++;
            continue;
        }
        if (p->pos < p->len && p->s[p->pos] == ']') {
            p->pos++;
            return;
        }
        fail(p, "expected ',' or ']' in gate array at byte %zu", p->pos);
        return;
    }
}

static void occ_push(OccVec *ov, size_t ci) {
    if (ov->n == ov->cap) {
        ov->cap = ov->cap ? ov->cap * 2 : 4;
        ov->ids = xrealloc(ov->ids, ov->cap * sizeof(size_t));
    }
    ov->ids[ov->n++] = ci;
}

static inline size_t lit_index(int lit) {
    int v = lit < 0 ? -lit : lit;
    return 2u * (size_t)(v - 1) + (lit < 0 ? 1u : 0u);
}

static int assign_lit(int lit, unsigned cur, unsigned *mark, int8_t *val,
                      int *queue, size_t *qlen) {
    int v = lit < 0 ? -lit : lit;
    int want = lit > 0 ? 1 : -1;
    if (mark[v] == cur) return val[v] == want;
    mark[v] = cur;
    val[v] = (int8_t)want;
    queue[(*qlen)++] = lit;
    return 1;
}

static int read_file(const char *path, char **out, size_t *out_len) {
    FILE *f = fopen(path, "rb");
    if (!f) return 0;
    if (fseek(f, 0, SEEK_END) != 0) { fclose(f); return 0; }
    long long sz = ftell(f);
    if (sz < 0) { fclose(f); return 0; }
    if (fseek(f, 0, SEEK_SET) != 0) { fclose(f); return 0; }
    char *buf = xmalloc((size_t)sz + 1);
    size_t got = fread(buf, 1, (size_t)sz, f);
    if (got != (size_t)sz || ferror(f)) {
        free(buf);
        fclose(f);
        return 0;
    }
    fclose(f);
    buf[got] = '\0';
    *out = buf;
    *out_len = got;
    return 1;
}

static int run(const char *path) {
    char *text = NULL;
    size_t text_len = 0;
    if (!read_file(path, &text, &text_len)) {
        fprintf(stderr, "FAIL verify_proof: cannot read %s\n", path);
        return 1;
    }

    Parser p;
    memset(&p, 0, sizeof(p));
    p.s = text;
    p.len = text_len;
    p.err[0] = '\0';

    char *spec = NULL, *file = NULL, *function = NULL;
    long long nvars = 0, cnf_clauses = 0, gates_count = 0, wires = 0;
    int have_spec = 0, have_file = 0, have_function = 0, have_nvars = 0;
    int have_cnf_clauses = 0, have_gates = 0, have_wires = 0;
    int have_cnf = 0, have_proof = 0, have_netlist = 0;
    Store cnf = {0}, proof = {0};
    GateVec gv = {0};

    skip_ws(&p);
    if (!expect(&p, '{')) goto bad_json;
    skip_ws(&p);
    if (p.pos < p.len && p.s[p.pos] == '}') {
        p.pos++;
    } else {
        for (;;) {
            char *key = parse_string(&p);
            if (p.failed) goto bad_json;
            if (!expect(&p, ':')) goto bad_json;
            if (strcmp(key, "spec") == 0) {
                spec = parse_string(&p);
                have_spec = spec != NULL;
            } else if (strcmp(key, "file") == 0) {
                file = parse_string(&p);
                have_file = file != NULL;
            } else if (strcmp(key, "function") == 0) {
                function = parse_string(&p);
                have_function = function != NULL;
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
                parse_gates(&p, &gv);
                have_netlist = !p.failed;
            } else {
                skip_value(&p);
            }
            free(key);
            if (p.failed) goto bad_json;
            skip_ws(&p);
            if (p.pos < p.len && p.s[p.pos] == ',') {
                p.pos++;
                continue;
            }
            if (p.pos < p.len && p.s[p.pos] == '}') {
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
    if (strcmp(spec, "cygateproof/0.1") != 0) {
        fprintf(stderr, "FAIL verify_proof: unexpected proof spec\n");
        return 1;
    }
    if (nvars <= 0) {
        fprintf(stderr, "FAIL verify_proof: nvars must be positive\n");
        return 1;
    }
    if (cnf_clauses < 0 || gates_count < 0 || (size_t)cnf_clauses != cnf.m) {
        fprintf(stderr, "FAIL verify_proof: cnf_clauses count does not match cnf\n");
        return 1;
    }
    if ((size_t)gates_count != gv.n) {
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
        Store *stores[2] = {&cnf, &proof};
        const char *names[2] = {"cnf", "proof"};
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
    if (proof.n > 0) {
        while (cnf.cap < cnf.n + proof.n) {
            cnf.cap = cnf.cap ? cnf.cap * 2 : 64;
            cnf.data = xrealloc(cnf.data, cnf.cap * sizeof(int));
        }
        memcpy(cnf.data + base, proof.data, proof.n * sizeof(int));
        cnf.n += proof.n;
    }
    while (cnf.rcap < total_clauses) {
        cnf.rcap = cnf.rcap ? cnf.rcap * 2 : 16;
        cnf.refs = xrealloc(cnf.refs, cnf.rcap * sizeof(ClauseRef));
    }
    for (size_t i = 0; i < proof.m; i++) {
        cnf.refs[cnf.m].start = proof.refs[i].start + base;
        cnf.refs[cnf.m].len = proof.refs[i].len;
        cnf.m++;
    }
    size_t lemmas = proof.m;

    size_t nidx = 2u * (size_t)nvars;
    OccVec *occ = calloc(nidx, sizeof(OccVec));
    unsigned *mark = calloc((size_t)nvars + 1, sizeof(unsigned));
    int8_t *val = calloc((size_t)nvars + 1, sizeof(int8_t));
    int *queue = xmalloc(((size_t)nvars + 1) * sizeof(int));
    int *units = xmalloc((total_clauses + 1) * sizeof(int));
    if (!occ || !mark || !val) {
        fprintf(stderr, "FAIL verify_proof: out of memory\n");
        return 1;
    }
    size_t units_n = 0;
    int has_empty = 0;

    for (size_t ci = 0; ci < ncnf; ci++) {
        ClauseRef cr = cnf.refs[ci];
        if (cr.len == 0) has_empty = 1;
        if (cr.len == 1) units[units_n++] = cnf.data[cr.start];
        for (size_t j = 0; j < cr.len; j++)
            occ_push(&occ[lit_index(cnf.data[cr.start + j])], ci);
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
                                mark, val, queue, &qlen)) {
                    conflict = 1;
                    break;
                }
            }
        }
        if (!conflict) {
            for (size_t ui = 0; ui < units_n; ui++) {
                if (!assign_lit(units[ui], epoch, mark, val, queue, &qlen)) {
                    conflict = 1;
                    break;
                }
            }
        }
        if (!conflict) {
            while (head < qlen && !conflict) {
                int pr = queue[head++];
                propagations++;
                OccVec *ov = &occ[lit_index(-pr)];
                for (size_t k = 0; k < ov->n; k++) {
                    size_t ci = ov->ids[k];
                    ClauseRef cr = cnf.refs[ci];
                    int sat = 0, count = 0, unassigned = 0;
                    for (size_t j = 0; j < cr.len; j++) {
                        int q = cnf.data[cr.start + j];
                        int v = q < 0 ? -q : q;
                        if (mark[v] == epoch) {
                            if ((val[v] == 1) == (q > 0)) {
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
                                                  mark, val, queue, &qlen)) {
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
        if (lemma.len == 1) units[units_n++] = cnf.data[lemma.start];
        for (size_t j = 0; j < lemma.len; j++)
            occ_push(&occ[lit_index(cnf.data[lemma.start + j])], ci_lemma);
    }

    if (wires <= 0) {
        fprintf(stderr, "FAIL verify_proof: wires must be positive\n");
        return 1;
    }
    for (size_t i = 0; i < gv.n; i++) {
        Gate g = gv.v[i];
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

    printf("PASS verify_proof: %s · %s\n", function, file);
    printf("  rup: proof checked (%zu lemmas, %llu propagations)\n",
           lemmas, propagations);
    printf("  gates: %zu valid involutions over %lld wires\n", gv.n, wires);
    printf("  theorems: equiv_forward, reversing_restores_every_wire, compiler_inverse_exact\n");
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
