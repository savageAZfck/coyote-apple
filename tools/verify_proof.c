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
 *   3. gate-to-CNF linkage: every netlist gate is replayed with the same
 *      symbolic Tseitin encoding as the miter encoder, and every derived
 *      NOT/CNOT/Toffoli transition clause must appear verbatim (up to
 *      literal order) as one contiguous block in the embedded CNF.
 *
 * This file shares no code with the Rust implementation. It needs only a
 * C11 compiler and libc. All storage is fixed static storage: there is no
 * heap allocation (no malloc/calloc/realloc/free) and no pointer tricks
 * (only ordinary arrays and indices; no pointer casts or aliasing games).
 *
 * Build:   cc -O2 -std=c11 -Wall -Wextra -Werror tools/verify_proof.c -o verify_proof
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
#define MAX_WIRES      (2u * 1024u * 1024u)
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
static int g_net_wires[MAX_WIRES];
static long long g_gate_cnf_vars;
static long long g_gate_cnf_clauses;
static long long g_gate_cnf_m;
static size_t g_gate_cnf_start;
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
                    fail(p, "gate-to-CNF: gate %zu malformed: expected ',' at byte %zu", *n, p->pos);
                    return;
                }
                p->pos++;
            } else {
                if (p->pos >= p->len || g_text[p->pos] != ']') {
                    fail(p, "gate-to-CNF: gate %zu malformed: expected exactly four integer fields at byte %zu", *n, p->pos);
                    return;
                }
                p->pos++;
            }
        }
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
        fail(p, "gate-to-CNF: expected ',' or ']' after gate %zu at byte %zu", *n, p->pos);
        return;
    }
}

/* Fixed-storage SHA-256 for the canonical gate-list digest. */
typedef struct {
    uint32_t h[8];
    uint64_t total;
    unsigned char block[64];
    size_t used;
} Sha256;

static const uint32_t g_sha_k[64] = {
    0x428a2f98u, 0x71374491u, 0xb5c0fbcfu, 0xe9b5dba5u,
    0x3956c25bu, 0x59f111f1u, 0x923f82a4u, 0xab1c5ed5u,
    0xd807aa98u, 0x12835b01u, 0x243185beu, 0x550c7dc3u,
    0x72be5d74u, 0x80deb1feu, 0x9bdc06a7u, 0xc19bf174u,
    0xe49b69c1u, 0xefbe4786u, 0x0fc19dc6u, 0x240ca1ccu,
    0x2de92c6fu, 0x4a7484aau, 0x5cb0a9dcu, 0x76f988dau,
    0x983e5152u, 0xa831c66du, 0xb00327c8u, 0xbf597fc7u,
    0xc6e00bf3u, 0xd5a79147u, 0x06ca6351u, 0x14292967u,
    0x27b70a85u, 0x2e1b2138u, 0x4d2c6dfcu, 0x53380d13u,
    0x650a7354u, 0x766a0abbu, 0x81c2c92eu, 0x92722c85u,
    0xa2bfe8a1u, 0xa81a664bu, 0xc24b8b70u, 0xc76c51a3u,
    0xd192e819u, 0xd6990624u, 0xf40e3585u, 0x106aa070u,
    0x19a4c116u, 0x1e376c08u, 0x2748774cu, 0x34b0bcb5u,
    0x391c0cb3u, 0x4ed8aa4au, 0x5b9cca4fu, 0x682e6ff3u,
    0x748f82eeu, 0x78a5636fu, 0x84c87814u, 0x8cc70208u,
    0x90befffau, 0xa4506cebu, 0xbef9a3f7u, 0xc67178f2u
};

static uint32_t sha_rotr(uint32_t x, unsigned n) {
    return (x >> n) | (x << (32u - n));
}

static void sha256_block(Sha256 *s, const unsigned char blk[64]) {
    uint32_t w[64];
    for (int i = 0; i < 16; i++) {
        w[i] = ((uint32_t)blk[4 * i] << 24) |
               ((uint32_t)blk[4 * i + 1] << 16) |
               ((uint32_t)blk[4 * i + 2] << 8) |
               (uint32_t)blk[4 * i + 3];
    }
    for (int i = 16; i < 64; i++) {
        uint32_t s0 = sha_rotr(w[i - 15], 7) ^ sha_rotr(w[i - 15], 18) ^
                      (w[i - 15] >> 3);
        uint32_t s1 = sha_rotr(w[i - 2], 17) ^ sha_rotr(w[i - 2], 19) ^
                      (w[i - 2] >> 10);
        w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    uint32_t a = s->h[0], b = s->h[1], c = s->h[2], d = s->h[3];
    uint32_t e = s->h[4], f = s->h[5], g = s->h[6], h = s->h[7];
    for (int i = 0; i < 64; i++) {
        uint32_t S1 = sha_rotr(e, 6) ^ sha_rotr(e, 11) ^ sha_rotr(e, 25);
        uint32_t ch = (e & f) ^ (~e & g);
        uint32_t t1 = h + S1 + ch + g_sha_k[i] + w[i];
        uint32_t S0 = sha_rotr(a, 2) ^ sha_rotr(a, 13) ^ sha_rotr(a, 22);
        uint32_t maj = (a & b) ^ (a & c) ^ (b & c);
        uint32_t t2 = S0 + maj;
        h = g;
        g = f;
        f = e;
        e = d + t1;
        d = c;
        c = b;
        b = a;
        a = t1 + t2;
    }
    s->h[0] += a;
    s->h[1] += b;
    s->h[2] += c;
    s->h[3] += d;
    s->h[4] += e;
    s->h[5] += f;
    s->h[6] += g;
    s->h[7] += h;
}

static void sha256_init(Sha256 *s) {
    s->h[0] = 0x6a09e667u;
    s->h[1] = 0xbb67ae85u;
    s->h[2] = 0x3c6ef372u;
    s->h[3] = 0xa54ff53au;
    s->h[4] = 0x510e527fu;
    s->h[5] = 0x9b05688cu;
    s->h[6] = 0x1f83d9abu;
    s->h[7] = 0x5be0cd19u;
    s->total = 0;
    s->used = 0;
}

static void sha256_update(Sha256 *s, const unsigned char *data, size_t len) {
    s->total += (uint64_t)len;
    while (len > 0) {
        size_t take = 64u - s->used;
        if (take > len) take = len;
        for (size_t i = 0; i < take; i++) s->block[s->used + i] = data[i];
        s->used += take;
        data += take;
        len -= take;
        if (s->used == 64u) {
            sha256_block(s, s->block);
            s->used = 0;
        }
    }
}

static void sha256_final(Sha256 *s, unsigned char out[32]) {
    uint64_t bits = s->total * 8u;
    unsigned char pad = 0x80u;
    sha256_update(s, &pad, 1u);
    unsigned char zero = 0;
    while (s->used != 56u) sha256_update(s, &zero, 1u);
    unsigned char lenbuf[8];
    for (int i = 0; i < 8; i++)
        lenbuf[i] = (unsigned char)(bits >> (56 - 8 * i));
    sha256_update(s, lenbuf, 8u);
    for (int i = 0; i < 8; i++) {
        out[4 * i] = (unsigned char)(s->h[i] >> 24);
        out[4 * i + 1] = (unsigned char)(s->h[i] >> 16);
        out[4 * i + 2] = (unsigned char)(s->h[i] >> 8);
        out[4 * i + 3] = (unsigned char)(s->h[i]);
    }
}

static void sha_hex(const unsigned char digest[32], char out[65]) {
    static const char hex[] = "0123456789abcdef";
    for (int i = 0; i < 32; i++) {
        out[2 * i] = hex[digest[i] >> 4];
        out[2 * i + 1] = hex[digest[i] & 15u];
    }
    out[64] = '\0';
}

static int verify_netlist_sha256(const Gate *gates, size_t n, const char *want) {
    Sha256 s;
    sha256_init(&s);
    sha256_update(&s, (const unsigned char *)"[", 1u);
    char buf[160];
    for (size_t i = 0; i < n; i++) {
        Gate g = gates[i];
        int len;
        if (i > 0) sha256_update(&s, (const unsigned char *)",", 1u);
        if (g.kind == 0) {
            len = snprintf(buf, sizeof(buf), "[\"n\",%lld]", g.t);
        } else if (g.kind == 1) {
            len = snprintf(buf, sizeof(buf), "[\"c\",%lld,%lld]", g.a, g.b);
        } else {
            len = snprintf(buf, sizeof(buf), "[\"t\",%lld,%lld,%lld]",
                           g.a, g.b, g.t);
        }
        if (len <= 0 || (size_t)len >= sizeof(buf)) return 0;
        sha256_update(&s, (const unsigned char *)buf, (size_t)len);
    }
    sha256_update(&s, (const unsigned char *)"]", 1u);
    unsigned char digest[32];
    char got[65];
    sha256_final(&s, digest);
    sha_hex(digest, got);
    return strcmp(got, want) == 0;
}

/* Symbolic wire constants. Literal wire values are signed CNF variables. */
#define WIRE_F INT_MIN
#define WIRE_T (INT_MIN + 1)

typedef struct {
    int input_bits;
    int next_var;
    int compare;
    const Store *store;
    size_t cnf_pos;
    size_t cnf_n;
    int failed;
    char err[256];
    long long emitted;
    int first_len;
    int first_lits[4];
} GateSim;

static void sim_fail(GateSim *s, const char *fmt, ...) {
    va_list ap;
    if (s->failed) return;
    va_start(ap, fmt);
    vsnprintf(s->err, sizeof(s->err), fmt, ap);
    va_end(ap);
    s->failed = 1;
}

static int wire_neg(int v) {
    if (v == WIRE_F) return WIRE_T;
    if (v == WIRE_T) return WIRE_F;
    return -v;
}

static int clause_matches_lits(const Store *st, size_t idx, const int *lits, int len) {
    if (idx >= st->m) return 0;
    ClauseRef cr = st->refs[idx];
    if (cr.len != (size_t)len) return 0;
    for (int i = 0; i < len; i++) {
        int found = 0;
        for (size_t j = 0; j < cr.len; j++) {
            if (st->data[cr.start + j] == lits[i]) {
                found = 1;
                break;
            }
        }
        if (!found) return 0;
    }
    return 1;
}

static void sim_emit(GateSim *s, const int *lits, int len) {
    if (s->failed) return;
    s->emitted++;
    if (s->compare) {
        if (s->cnf_pos >= s->cnf_n) {
            sim_fail(s, "derived netlist transition clause %lld is beyond the embedded CNF",
                     s->emitted);
            return;
        }
        if (!clause_matches_lits(s->store, s->cnf_pos, lits, len)) {
            sim_fail(s, "netlist transition clause %lld does not match embedded CNF clause %zu",
                     s->emitted, s->cnf_pos);
            return;
        }
        s->cnf_pos++;
    } else if (s->first_len == 0) {
        if (len <= 0 || len > 4) {
            sim_fail(s, "internal Tseitin clause width %d out of range", len);
            return;
        }
        s->first_len = len;
        for (int i = 0; i < len; i++) s->first_lits[i] = lits[i];
    }
}

static int sim_fresh(GateSim *s) {
    if (s->next_var >= (int)MAX_VARS) {
        sim_fail(s, "netlist Tseitin variable capacity exceeded");
        return 0;
    }
    s->next_var++;
    return s->next_var;
}

static int sim_and(GateSim *s, int a, int b) {
    if (a == WIRE_F || b == WIRE_F) return WIRE_F;
    if (a == WIRE_T) return b;
    if (b == WIRE_T) return a;
    if (a == b) return a;
    if (a != WIRE_F && a != WIRE_T && b != WIRE_F && b != WIRE_T && a == -b)
        return WIRE_F;
    int v = sim_fresh(s);
    if (s->failed) return WIRE_F;
    int c1[2] = {-v, a};
    int c2[2] = {-v, b};
    int c3[3] = {v, -a, -b};
    sim_emit(s, c1, 2);
    sim_emit(s, c2, 2);
    sim_emit(s, c3, 3);
    return v;
}

static int sim_xor(GateSim *s, int a, int b) {
    if (a == WIRE_F) return b;
    if (b == WIRE_F) return a;
    if (a == WIRE_T) return wire_neg(b);
    if (b == WIRE_T) return wire_neg(a);
    if (a == b) return WIRE_F;
    if (a != WIRE_F && a != WIRE_T && b != WIRE_F && b != WIRE_T && a == -b)
        return WIRE_T;
    int v = sim_fresh(s);
    if (s->failed) return WIRE_F;
    int c1[3] = {-v, -a, -b};
    int c2[3] = {-v, a, b};
    int c3[3] = {v, -a, b};
    int c4[3] = {v, a, -b};
    sim_emit(s, c1, 3);
    sim_emit(s, c2, 3);
    sim_emit(s, c3, 3);
    sim_emit(s, c4, 3);
    return v;
}

static void sim_gates(GateSim *s, const Gate *gates, size_t ngates, int wires) {
    for (int i = 0; i < wires; i++)
        g_net_wires[i] = i < s->input_bits ? (i + 1) : WIRE_F;
    for (size_t gi = 0; gi < ngates && !s->failed; gi++) {
        Gate g = gates[gi];
        if (g.kind == 0) {
            size_t t = (size_t)g.t;
            g_net_wires[t] = wire_neg(g_net_wires[t]);
        } else if (g.kind == 1) {
            size_t a = (size_t)g.a;
            size_t b = (size_t)g.b;
            g_net_wires[b] = sim_xor(s, g_net_wires[a], g_net_wires[b]);
        } else if (g.kind == 2) {
            size_t a = (size_t)g.a;
            size_t b = (size_t)g.b;
            size_t t = (size_t)g.t;
            int ab = sim_and(s, g_net_wires[a], g_net_wires[b]);
            if (s->failed) return;
            g_net_wires[t] = sim_xor(s, ab, g_net_wires[t]);
        } else {
            sim_fail(s, "unknown gate kind in simulation");
        }
    }
}

static int map_template_clause(const int *t, int len, int input_bits, long long m,
                               int *out) {
    for (int i = 0; i < len; i++) {
        int l = t[i];
        long long al = l < 0 ? -(long long)l : (long long)l;
        if (al > input_bits) {
            long long rel = al - input_bits;
            long long actual = m + rel;
            if (actual <= 0 || actual > (long long)MAX_VARS) return 0;
            out[i] = l < 0 ? -(int)actual : (int)actual;
        } else {
            out[i] = l;
        }
    }
    return 1;
}

static int validate_gate_list(const Gate *gates, size_t n, long long wires) {
    for (size_t i = 0; i < n; i++) {
        Gate g = gates[i];
        if (g.kind == 0) {
            if (g.a != 0 || g.b != 0 || g.t < 0 || g.t >= wires) {
                fprintf(stderr,
                        "FAIL verify_proof: gate-to-CNF: gate %zu malformed NOT (a=%lld b=%lld t=%lld wires=%lld)\n",
                        i, g.a, g.b, g.t, wires);
                return 0;
            }
        } else if (g.kind == 1) {
            if (g.t != 0 || g.a < 0 || g.b < 0 || g.a >= wires || g.b >= wires ||
                g.a == g.b) {
                fprintf(stderr,
                        "FAIL verify_proof: gate-to-CNF: gate %zu malformed CNOT (a=%lld b=%lld t=%lld wires=%lld)\n",
                        i, g.a, g.b, g.t, wires);
                return 0;
            }
        } else if (g.kind == 2) {
            if (g.a < 0 || g.b < 0 || g.t < 0 || g.a >= wires || g.b >= wires ||
                g.t >= wires || g.a == g.b || g.a == g.t || g.b == g.t) {
                fprintf(stderr,
                        "FAIL verify_proof: gate-to-CNF: gate %zu malformed Toffoli (a=%lld b=%lld t=%lld wires=%lld)\n",
                        i, g.a, g.b, g.t, wires);
                return 0;
            }
        } else {
            fprintf(stderr,
                    "FAIL verify_proof: gate-to-CNF: gate %zu has unknown kind %lld\n",
                    i, g.kind);
            return 0;
        }
    }
    return 1;
}

static int verify_gate_cnf_link(const Gate *gates, size_t ngates, long long wires,
                                long long input_bits, long long nvars,
                                const Store *cnf, size_t ncnf, const char *netlist_sha) {
    if (!verify_netlist_sha256(gates, ngates, netlist_sha)) {
        fprintf(stderr,
                "FAIL verify_proof: gate-to-CNF: netlist_sha256 mismatch: gate list does not match committed netlist digest\n");
        return 0;
    }
    GateSim t;
    memset(&t, 0, sizeof(t));
    t.input_bits = (int)input_bits;
    t.next_var = t.input_bits;
    sim_gates(&t, gates, ngates, (int)wires);
    if (t.failed) {
        fprintf(stderr, "FAIL verify_proof: gate-to-CNF: %s\n", t.err);
        return 0;
    }
    long long netvars = (long long)t.next_var - input_bits;
    long long netclauses = t.emitted;
    if (netvars <= 0 || netclauses <= 0) {
        fprintf(stderr,
                "FAIL verify_proof: gate-to-CNF: netlist has no Tseitin transition clauses (%lld vars, %lld clauses, unlinked gates)\n",
                netvars, netclauses);
        return 0;
    }
    if (t.first_len <= 0) {
        fprintf(stderr, "FAIL verify_proof: gate-to-CNF: no initial transition clause\n");
        return 0;
    }
    int ph_pos = -1;
    long long ph_rel = 0;
    int ph_sign = 0;
    for (int i = 0; i < t.first_len; i++) {
        long long al = t.first_lits[i] < 0 ? -(long long)t.first_lits[i]
                                            : (long long)t.first_lits[i];
        if (al > input_bits) {
            if (ph_pos >= 0) {
                fprintf(stderr, "FAIL verify_proof: gate-to-CNF: malformed initial clause\n");
                return 0;
            }
            ph_pos = i;
            ph_rel = al - input_bits;
            ph_sign = t.first_lits[i] < 0 ? -1 : 1;
        }
    }
    if (ph_pos < 0 || ph_rel <= 0) {
        fprintf(stderr, "FAIL verify_proof: gate-to-CNF: initial clause lacks fresh variable\n");
        return 0;
    }
    long long matches = 0;
    long long found_m = 0;
    size_t found_start = 0;
    for (size_t ci = 0; ci < ncnf; ci++) {
        ClauseRef cr = cnf->refs[ci];
        if (cr.len != (size_t)t.first_len) continue;
        for (size_t j = 0; j < cr.len; j++) {
            long long lit = cnf->data[cr.start + j];
            long long m;
            if (ph_sign < 0) {
                if (lit >= 0) continue;
                m = (-lit) - ph_rel;
            } else {
                if (lit <= 0) continue;
                m = lit - ph_rel;
            }
            if (m < input_bits) continue;
            if (m > nvars - netvars) continue;
            int actual[4];
            if (!map_template_clause(t.first_lits, t.first_len, t.input_bits, m,
                                     actual))
                continue;
            if (!clause_matches_lits(cnf, ci, actual, t.first_len)) continue;
            GateSim c;
            memset(&c, 0, sizeof(c));
            c.input_bits = (int)input_bits;
            c.next_var = (int)m;
            c.compare = 1;
            c.store = cnf;
            c.cnf_pos = ci;
            c.cnf_n = ncnf;
            sim_gates(&c, gates, ngates, (int)wires);
            if (c.failed) continue;
            if (c.emitted != netclauses) continue;
            if ((long long)c.next_var - m != netvars) continue;
            matches++;
            if (matches == 1) {
                found_m = m;
                found_start = ci;
            }
        }
    }
    if (matches == 0) {
        fprintf(stderr,
                "FAIL verify_proof: gate-to-CNF: no contiguous Tseitin clause block in embedded CNF matches all %zu gates (%lld vars, %lld clauses)\n",
                ngates, netvars, netclauses);
        return 0;
    }
    if (matches != 1) {
        fprintf(stderr,
                "FAIL verify_proof: gate-to-CNF: ambiguous netlist block: %lld matches in embedded CNF\n",
                matches);
        return 0;
    }
    g_gate_cnf_vars = netvars;
    g_gate_cnf_clauses = netclauses;
    g_gate_cnf_m = found_m;
    g_gate_cnf_start = found_start;
    return 1;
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
    long long input_bits = 0, lemmas_field = 0, cutpoints_field = 0;
    int have_spec = 0, have_file = 0, have_function = 0, have_nvars = 0;
    int have_cnf_clauses = 0, have_gates = 0, have_wires = 0;
    int have_cnf = 0, have_proof = 0, have_netlist = 0;
    int have_input_bits = 0, have_lemmas = 0, have_cutpoints = 0;
    int have_netlist_sha = 0;
    unsigned long long seen = 0;
    char netlist_sha[80];
    netlist_sha[0] = '\0';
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
            unsigned long long bit = 0;
            if (strcmp(key, "spec") == 0) bit = 1ULL << 0;
            else if (strcmp(key, "file") == 0) bit = 1ULL << 1;
            else if (strcmp(key, "function") == 0) bit = 1ULL << 2;
            else if (strcmp(key, "netlist_sha256") == 0) bit = 1ULL << 3;
            else if (strcmp(key, "nvars") == 0) bit = 1ULL << 4;
            else if (strcmp(key, "cnf_clauses") == 0) bit = 1ULL << 5;
            else if (strcmp(key, "input_bits") == 0) bit = 1ULL << 6;
            else if (strcmp(key, "gates") == 0) bit = 1ULL << 7;
            else if (strcmp(key, "wires") == 0) bit = 1ULL << 8;
            else if (strcmp(key, "lemmas") == 0) bit = 1ULL << 9;
            else if (strcmp(key, "cutpoints") == 0) bit = 1ULL << 10;
            else if (strcmp(key, "theorems") == 0) bit = 1ULL << 11;
            else if (strcmp(key, "proof") == 0) bit = 1ULL << 12;
            else if (strcmp(key, "cnf") == 0) bit = 1ULL << 13;
            else if (strcmp(key, "netlist_gates") == 0) bit = 1ULL << 14;
            else {
                fail(&p, "proof.json has unknown field `%s`", key);
                goto bad_json;
            }
            if (seen & bit) {
                fail(&p, "proof.json has duplicate field `%s`", key);
                goto bad_json;
            }
            seen |= bit;
            if (strcmp(key, "spec") == 0) {
                have_spec = parse_string(&p, g_spec, sizeof(g_spec));
            } else if (strcmp(key, "file") == 0) {
                have_file = parse_string(&p, g_file, sizeof(g_file));
            } else if (strcmp(key, "function") == 0) {
                have_function = parse_string(&p, g_function, sizeof(g_function));
            } else if (strcmp(key, "netlist_sha256") == 0) {
                have_netlist_sha = parse_string(&p, netlist_sha, sizeof(netlist_sha));
            } else if (strcmp(key, "nvars") == 0) {
                nvars = parse_i64(&p);
                have_nvars = !p.failed;
            } else if (strcmp(key, "cnf_clauses") == 0) {
                cnf_clauses = parse_i64(&p);
                have_cnf_clauses = !p.failed;
            } else if (strcmp(key, "input_bits") == 0) {
                input_bits = parse_i64(&p);
                have_input_bits = !p.failed;
            } else if (strcmp(key, "gates") == 0) {
                gates_count = parse_i64(&p);
                have_gates = !p.failed;
            } else if (strcmp(key, "wires") == 0) {
                wires = parse_i64(&p);
                have_wires = !p.failed;
            } else if (strcmp(key, "lemmas") == 0) {
                lemmas_field = parse_i64(&p);
                have_lemmas = !p.failed;
            } else if (strcmp(key, "cutpoints") == 0) {
                cutpoints_field = parse_i64(&p);
                have_cutpoints = !p.failed;
            } else if (strcmp(key, "theorems") == 0) {
                skip_value(&p);
            } else if (strcmp(key, "cnf") == 0) {
                parse_clause_array(&p, &cnf);
                have_cnf = !p.failed;
            } else if (strcmp(key, "proof") == 0) {
                parse_clause_array(&p, &proof);
                have_proof = !p.failed;
            } else if (strcmp(key, "netlist_gates") == 0) {
                parse_gates(&p, &gv_n);
                have_netlist = !p.failed;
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
        !have_input_bits || !have_netlist_sha || !have_file || !have_function) {
        fail(&p, "proof.json is missing required fields");
        goto bad_json;
    }
    if (strlen(netlist_sha) != 64u) {
        fprintf(stderr, "FAIL verify_proof: netlist_sha256 must be 64 hex characters\n");
        return 1;
    }
    if (strcmp(g_spec, "cygateproof/0.1") != 0) {
        fprintf(stderr, "FAIL verify_proof: unexpected proof spec\n");
        return 1;
    }
    if (nvars <= 0 || nvars > (long long)MAX_VARS) {
        fprintf(stderr, "FAIL verify_proof: nvars must be in 1..=%u\n", MAX_VARS);
        return 1;
    }
    if (wires <= 0 || wires > (long long)MAX_WIRES) {
        fprintf(stderr, "FAIL verify_proof: wires must be in 1..=%u\n", MAX_WIRES);
        return 1;
    }
    if (input_bits <= 0 || input_bits > wires || input_bits > nvars) {
        fprintf(stderr, "FAIL verify_proof: input_bits must be in 1..=min(wires,nvars)\n");
        return 1;
    }
    if (cnf_clauses < 0 || (size_t)cnf_clauses != cnf.m) {
        fprintf(stderr, "FAIL verify_proof: cnf_clauses count does not match cnf\n");
        return 1;
    }
    if (gates_count < 0 || (size_t)gates_count != gv_n) {
        fprintf(stderr,
                "FAIL verify_proof: gate-to-CNF: gates field %lld does not match netlist_gates count %zu (missing or trailing gates)\n",
                gates_count, gv_n);
        return 1;
    }
    if (have_lemmas &&
        (lemmas_field < 0 || (size_t)lemmas_field != proof.m)) {
        fprintf(stderr, "FAIL verify_proof: lemmas field does not match proof\n");
        return 1;
    }
    if (have_cutpoints && cutpoints_field < 0) {
        fprintf(stderr, "FAIL verify_proof: cutpoints field must be non-negative\n");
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
    if (!validate_gate_list(g_gates, gv_n, wires)) return 1;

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

    if (!verify_gate_cnf_link(g_gates, gv_n, wires, input_bits, nvars, &cnf, ncnf,
                              netlist_sha))
        return 1;

    printf("PASS verify_proof: %s · %s\n", g_function, g_file);
    printf("  rup: proof checked (%zu lemmas, %llu propagations)\n",
           lemmas, propagations);
    printf("  gates: %zu valid involutions over %lld wires\n", gv_n, wires);
    printf("  gate-cnf: %zu gates linked to %lld Tseitin clauses (fresh vars %lld..%lld at CNF clause %zu)\n",
           gv_n, g_gate_cnf_clauses, g_gate_cnf_m + 1,
           g_gate_cnf_m + g_gate_cnf_vars, g_gate_cnf_start);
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
