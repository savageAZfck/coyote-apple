// oracle_main.c — protocol harness around the legacy implementation.
//
// The legacy functions in `ledger_settle.c` are the specification; this
// adapter only marshals values. It speaks the `coyote-apple port` oracle
// protocol on stdin/stdout, one call per line:
//
//   → <fn> <n> <arg...>       n flattened i64 argument words
//   ← ok <m> <out...>         m flattened i64 output words
//   ← err <reason>            input outside the function's domain
//
// Struct values are flattened in declaration order, so `Ledger{balance,fee}`
// is two words. The adapter never computes anything: it calls the real
// function and copies the result. That is what makes the parity proof mean
// something.
//
// Build:
//   cc -O2 -fwrapv -fno-strict-overflow -o ledger_oracle oracle_main.c

#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ledger_settle.c"

#define MAX_WORDS 256

static int dispatch(const char *fn, const int64_t *a, int n, int64_t *out, int *m) {
    if (strcmp(fn, "settle_ledger") == 0 && n == 4) {
        Ledger st;
        st.balance = a[0];
        st.fee = a[1];
        Ledger r = settle_ledger(st, a[2], a[3]);
        out[0] = r.balance;
        out[1] = r.fee;
        *m = 2;
        return 1;
    }
    if (strcmp(fn, "fold_mix") == 0 && n == 2) {
        out[0] = fold_mix(a[0], a[1]);
        *m = 1;
        return 1;
    }
    if (strcmp(fn, "advance_ledger") == 0 && n == 4) {
        Ledger st;
        st.balance = a[0];
        st.fee = a[1];
        Ledger r = advance_ledger(st, a[2], a[3]);
        out[0] = r.balance;
        out[1] = r.fee;
        *m = 2;
        return 1;
    }
    if (strcmp(fn, "mask_secret") == 0 && n == 2) {
        out[0] = mask_secret(a[0], a[1]);
        *m = 1;
        return 1;
    }
    if (strcmp(fn, "publish_tag") == 0 && n == 2) {
        out[0] = publish_tag(a[0], a[1]);
        *m = 1;
        return 1;
    }
    return 0;
}

int main(void) {
    char fn[128];
    while (scanf("%127s", fn) == 1) {
        int n = 0;
        if (scanf("%d", &n) != 1) {
            printf("err bad-count\n");
            fflush(stdout);
            break;
        }
        if (n < 0 || n > MAX_WORDS) {
            printf("err arity-range\n");
            fflush(stdout);
            break;
        }
        int64_t a[MAX_WORDS];
        int bad = 0;
        for (int i = 0; i < n; i++) {
            long long v;
            if (scanf("%lld", &v) != 1) {
                printf("err bad-arg\n");
                fflush(stdout);
                bad = 1;
                break;
            }
            a[i] = (int64_t)v;
        }
        if (bad) {
            break;
        }
        int64_t out[MAX_WORDS];
        int m = 0;
        if (!dispatch(fn, a, n, out, &m)) {
            printf("err unknown-fn-or-arity\n");
        } else {
            printf("ok %d", m);
            for (int i = 0; i < m; i++) {
                printf(" %lld", (long long)out[i]);
            }
            printf("\n");
        }
        fflush(stdout);
    }
    return 0;
}
