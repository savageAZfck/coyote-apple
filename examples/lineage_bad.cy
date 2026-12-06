// lineage_bad.cy — a lineage contract that must fail.
//
// `leaky` reads the secret-cited weight `b`, but the contract declares
// the output independent of it. `lineage` (and `certify`) reject this;
// use it to see what a real dependence looks like.
//
//   coyote-apple lineage examples/lineage_bad.cy
//   coyote-apple certify examples/lineage_bad.cy   # BROKEN

// @lineage fn leaky ! param:b

provenance {
    secret_seed: "s3cret"
}

param b: frozen f16[4] lineage secret_seed

fn leaky(x: f16[4]) -> f16[4] {
    x + b
}

host fn main() -> i64 {
    return 0;
}
