// sealed_order.cy — encrypted reversible order ticket for enc_rev.
//
// `enc_rev` lowers sealed_order to a NOT/CNOT/Toffoli netlist, garbles every
// wire version into 128-bit labels with forward and backward tables, and
// checks faithful forward evaluation, exact initial-label recovery on the
// backward pass, and zero wrong-key collisions. A private order can travel to
// the clearing node as labels only.

// @enc rev sealed_order
// @budget garbage_bits 0
// @budget landauer_joules 0

struct Ticket {
    side: i64,
    price: i64,
    qty: i64,
}

rev host fn sealed_order(st: Ticket, key: i64) -> Ticket {
    var side = st.side;
    var price = st.price;
    var qty = st.qty;
    price += rotl(qty, 7);
    price ^= key;
    qty += bitxor(side, key);
    qty ^= ror(price, 11);
    side += rotl(price, 5);
    side ^= bitxor(qty, ror(key, 3));
    price += bitxor(side, rotl(qty, 13));
    return Ticket { side: side, price: price, qty: qty };
}

host fn main() -> i64 {
    let t0 = Ticket { side: 1, price: 76115, qty: 6 };
    let key = 424242;
    let ct = sealed_order(t0, key);
    let pt = uncall sealed_order(ct, key);
    print("cipher_side", ct.side);
    print("cipher_price", ct.price);
    print("cipher_qty", ct.qty);
    var ok = 0;
    if pt.side == t0.side && pt.price == t0.price && pt.qty == t0.qty { ok = 1; }
    print("ticket_roundtrip", ok);
    print("result ok");
    return 0;
}
