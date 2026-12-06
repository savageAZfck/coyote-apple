// @budget garbage_bits 0
// @budget landauer_joules 0

// revtrain — reversible training with exact unlearning.
//
// The optimizer step is a `rev host fn`: `w -= g` is a bijection on
// the model for a fixed gradient. The compiler derives
// `sgd_step_inv`, so `uncall sgd_step` walks the training run
// backwards and recovers the exact initial weights, bit-for-bit, with
// no checkpoint. The gradient tape is one integer per step, not a
// copy of the model.
//
// `coyote-apple revtrain examples/revtrain.cy --steps 8` proves the
// chain generically; `revcheck` proves the step; `rev_emit` lowers
// the step to a garbage-free NOT/CNOT/Toffoli netlist.
//
// The model is a fixed-point (Q8) linear regressor y = w*x, trained
// on (x=4, y=14) so the true weight is 3.5 (896 in Q8).

// one optimizer step. `g` already folds in the learning rate, which
// keeps the body pure subtraction — exactly the gate-lowerable
// reversible surface.
rev host fn sgd_step(st: i64, g: i64) -> i64 {
    var w = st;
    w -= g;
    return w;
}

host fn main() -> i64 {
    let x = 1024;   // 4.0 in Q8
    let t = 3584;   // 14.0 in Q8
    let lr = 64;    // 1/64 in Q8

    var w = 0;      // Q8 weight
    var gs: [i64] = [];

    // ---- train ----
    for k in 0..8 {
        let pred = (w * x) / 256;
        let e = pred - t;
        let grad = (2 * e * x) / 256;
        let g = grad / lr;
        push(gs, g);
        w = sgd_step(w, g);
        print("step", k, "w", w, "loss_q8", e * e);
    }

    // ---- unlearn: invert the run, newest gradient first ----
    var uw = w;
    var k = len(gs);
    while k > 0 {
        k -= 1;
        uw = uncall sgd_step(uw, gs[k]);
    }

    print("trained   ", w);
    print("unlearned ", uw);
    var ok = 0;
    if uw == 0 { ok = 1; }
    print("exact unlearn =", ok);
    return ok;
}
