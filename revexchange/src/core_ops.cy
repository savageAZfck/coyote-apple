// core_ops.cy — reduced clearing core for all-input gate proof, xlate,
// revtrain, thermodynamic budget, and the clearing session-type binding.
//
// Struct Core is the small semantic core of the exchange kernel family:
// a crossing fill guarded by stored prices, plus a branch-free settlement
// transfer. The 52-field, 49-kernel Market family in src/exchange.cy carries the full
// day tape; these two are the machine-checked textbook core.

// @budget garbage_bits 0
// @budget landauer_joules 0
// @xlate fill_core
// @session ../protocol/clearing.mps trace=../protocol/clearing_trace.jsonl

struct Core {
    bid_price: i64,
    ask_price: i64,
    bid_qty: i64,
    ask_qty: i64,
    cash_b: i64,
    cash_s: i64,
    shares_b: i64,
    shares_s: i64,
}

// Crossing fill: fires iff the resting bid price covers the ask price.
// Prices are not modified by the branch, so the exit assertion equals the
// entry test and the inverse routes back exactly.
rev host fn fill_core(st: Core, fq: i64) -> Core {
    var bp = st.bid_price;
    var ap = st.ask_price;
    var bq = st.bid_qty;
    var aq = st.ask_qty;
    var cb = st.cash_b;
    var cs = st.cash_s;
    var sb = st.shares_b;
    var ss = st.shares_s;
    if bp >= ap {
        bq -= fq;
        aq -= fq;
        cb -= fq;
        cs += fq;
        sb += fq;
        ss -= fq;
    } else { cb += 0; } fi (bp >= ap);
    return Core {
        bid_price: bp,
        ask_price: ap,
        bid_qty: bq,
        ask_qty: aq,
        cash_b: cb,
        cash_s: cs,
        shares_b: sb,
        shares_s: ss,
    };
}

// Settlement: signed consideration and share delivery, constant delta from
// the clearing tape. A bijection on accounts with zero garbage.
rev host fn settle_core(st: Core, amt: i64, qty: i64) -> Core {
    var bp = st.bid_price;
    var ap = st.ask_price;
    var bq = st.bid_qty;
    var aq = st.ask_qty;
    var cb = st.cash_b;
    var cs = st.cash_s;
    var sb = st.shares_b;
    var ss = st.shares_s;
    cb -= amt;
    sb += qty;
    cs += amt;
    ss -= qty;
    return Core {
        bid_price: bp,
        ask_price: ap,
        bid_qty: bq,
        ask_qty: aq,
        cash_b: cb,
        cash_s: cs,
        shares_b: sb,
        shares_s: ss,
    };
}

host fn main() -> i64 {
    let c0 = Core {
        bid_price: 76200,
        ask_price: 76100,
        bid_qty: 9,
        ask_qty: 7,
        cash_b: 5000000,
        cash_s: 1000000,
        shares_b: 12,
        shares_s: 80,
    };
    var c = c0;
    c = fill_core(c, 4);
    c = settle_core(c, 304400, 4);
    print("mid_bid_qty", c.bid_qty);
    print("mid_ask_qty", c.ask_qty);
    print("mid_cash_b", c.cash_b);
    print("mid_shares_b", c.shares_b);
    c = uncall settle_core(c, 304400, 4);
    c = uncall fill_core(c, 4);
    var ok = 1;
    if c.bid_price != c0.bid_price { ok = 0; }
    if c.ask_price != c0.ask_price { ok = 0; }
    if c.bid_qty != c0.bid_qty { ok = 0; }
    if c.ask_qty != c0.ask_qty { ok = 0; }
    if c.cash_b != c0.cash_b { ok = 0; }
    if c.cash_s != c0.cash_s { ok = 0; }
    if c.shares_b != c0.shares_b { ok = 0; }
    if c.shares_s != c0.shares_s { ok = 0; }
    print("core_roundtrip", ok);
    print("result ok");
    return 0;
}
