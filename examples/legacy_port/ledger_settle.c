// ledger_settle.c — deterministic fixed-point ledger arithmetic.
//
// This file is the SPECIFICATION. `coyote-apple port` lifts it to `.cy` and
// refuses to write the result unless `oracle_main.c` (built from this same
// file) agrees with the lifted host program bit-for-bit. Every operation is
// 64-bit integer arithmetic: no floats, no pointers, no allocation.
//
// Build the oracle:
//   cc -O2 -fwrapv -fno-strict-overflow -o ledger_oracle oracle_main.c
//
// Port:
//   coyote-apple port ledger_settle.c --oracle ./ledger_oracle \
//       -o ledger_settle.cy --cert ledger_settle.cycert

#include <stdint.h>

typedef struct {
    int64_t balance; // running balance, minor units
    int64_t fee;     // accumulated fee, minor units
} Ledger;

// settle_ledger: apply one transaction and align the balance to `rate`.
//
//   balance' = balance + amount
//   fee'     = fee + (balance' >> 3)   when balance' > 0
//            = fee + 1                 otherwise
//   then fold the fee into the balance four times, and finally floor the
//   balance to a multiple of `rate` (when rate != 0).
Ledger settle_ledger(Ledger st, int64_t amount, int64_t rate) {
    int64_t b = st.balance;
    int64_t f = st.fee;

    b = b + amount;
    if (b > 0) {
        f = f + (b >> 3);
    } else {
        f = f + 1;
    }

    // four rounds of mixing — exercises a counted loop and shifts
    for (int64_t i = 0; i < 4; i++) {
        b = b ^ (f << 1);
        b = b + (i * 7);
    }

    // align down to a whole `rate`; guard the division because C integer
    // division by zero is undefined and the oracle would trap, and guard
    // -1 because INT64_MIN % -1 overflows
    if (rate != 0 && rate != -1) {
        b = b - (b % rate);
    }

    Ledger out;
    out.balance = b;
    out.fee = f;
    return out;
}

// fold_mix: a pure two-argument mixer used to demonstrate the exhaustive
// `--bits K` sweep. Its whole result depends on both inputs.
int64_t fold_mix(int64_t x, int64_t y) {
    int64_t z = x + y;
    z = z ^ (x << 1);
    z = z + (y >> 2);
    if (z < 0) {
        z = ~z;
    }
    return z;
}

// advance_ledger is genuinely bijective in the state for fixed context: the
// balance is translated by `amount` and the fee is XOR-masked by `mask`.
// `--reversible` lowers this to a `rev host fn` whose inverse the toolchain
// derives and proves, and leaves `settle_ledger`/`fold_mix` as ordinary
// `host fn`s because they are not bijective.
Ledger advance_ledger(Ledger st, int64_t amount, int64_t mask) {
    st.balance += amount;
    st.fee ^= mask;
    return st;
}

// mask_secret derives a public tag from a secret key. `@secret param:key`
// makes the key confidential and `@declassify mask_secret` declares its
// return an audited public channel, so the lifted program's flow policy is
// noninterfering by construction.
// @secret param:key
// @declassify mask_secret
int64_t mask_secret(int64_t key, int64_t data) {
    int64_t tag = key & 0xff;
    return data ^ tag;
}

// publish_tag calls mask_secret so the declassification is actually used:
// the flow check records one audited release, not just a declared policy.
int64_t publish_tag(int64_t key, int64_t data) {
    return mask_secret(key & 0xff, data);
}
