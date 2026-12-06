// modelproof.cy — proof-carrying model artifacts.
//
// `// @model DIR` binds this program to a model directory. `certify`
// scans DIR, hashes every file and every safetensors tensor into one
// root, checks that the layer shards form a contiguous cover, and
// verifies that each `param @ "file::tensor"` below resolves to a
// tensor with a compatible dtype and shape. A flipped weight byte, a
// missing shard, a smuggled file, or a rewritten shape breaks it.
//
//   coyote-apple model gen models/proof --layers 2
//   coyote-apple model prove models/proof -o models/proof/model.proof.json
//   coyote-apple model verify models/proof/model.proof.json --dir models/proof
//   coyote-apple certify examples/modelproof.cy -o modelproof.cert.json
//
// The proof is portable: `model verify` re-hashes the tree on another
// machine and reports every discrepancy.

// @model models/proof

invariant never_sells_self

provenance {
    author: "savage"
    purpose: "proof-carrying model artifact — the weights are the claim"
}

param q0: frozen f32[4, 4] @ "models/proof/layers_0.safetensors::model.layers.0.q"
param k0: frozen f32[4, 4] @ "models/proof/layers_0.safetensors::model.layers.0.k"
param q1: frozen f32[4, 4] @ "models/proof/layers_1.safetensors::model.layers.1.q"
param k1: frozen f32[4, 4] @ "models/proof/layers_1.safetensors::model.layers.1.k"

host fn main() -> i64 {
    // The weights are bound by the certificate, not by this body. A
    // consumer checks `model verify` before loading them.
    print("proof-carrying model artifact");
    return 0;
}
