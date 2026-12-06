// noninterference.cy — the organism's internals stay off public channels.
//
// `root` is confidential: `@secret param:root` puts it at the High level.
// (`sealed` params are High by default too, and *also* physically
// unnameable in host code.) `infer` reads `root`, so its return is
// Secret. `@declassify infer` names the one intended release — the
// model's output — and that release is recorded in the certificate.
// `report` and `main` are observable, but only public data reaches them.
//
//   coyote-apple flow examples/noninterference.cy
//   coyote-apple certify examples/noninterference.cy -o ni.cert.json

// @secret param:root
// @declassify infer
// @sink report

param root: frozen f16[8]

fn infer(x: f16[8]) -> f16[8] {
    relu(x * root) + x
}

host fn report(x: f16[8]) -> i64 {
    let y = infer(x);          // declassified public channel
    return argmax(y);
}

host fn main() -> i64 {
    let x = zeros(8);
    return report(x);          // main is an implicit sink; y is public
}
