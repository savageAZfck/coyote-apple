// lineage.cy — lineage-carrying values.
//
// Every value carries the source atoms it was computed from. The weight
// `w` cites provenance key `dataset`, so the contract can name the
// dataset rather than enumerating tensors; `b` cites `secret_seed`.
//
//   coyote-apple lineage examples/lineage.cy
//   coyote-apple lineage examples/lineage.cy --atom lineage:dataset
//   coyote-apple certify examples/lineage.cy -o lineage.cert.json
//
// `mix` must depend only on its input and the dataset weights, and must
// not depend on the secret bias at all — the deny contract is a
// non-dependence proof, the same fact exact unlearning needs.

// @lineage fn mix: io:x, param:w, lineage:dataset
// @lineage fn mix ! param:b, lineage:secret_seed
// @lineage fn stamp: arg:v
// @lineage fn stamp ! arg:seed

provenance {
    dataset: "shard-a@2026-05-01"
    secret_seed: "s3cret"
}

param w: frozen f16[4] lineage dataset
param b: frozen f16[4] lineage secret_seed

fn mix(x: f16[4]) -> f16[4] {
    x * w
}

host fn stamp(v: i64, seed: i64) -> i64 {
    // `seed` is accepted but not read; the deny contract proves it.
    return v;
}

host fn main() -> i64 {
    return stamp(7, 0);
}
