// dp_serve.cy — graded differential privacy on the serving boundary.
//
// A binary membership query over a frozen model is answered with
// randomized response. Each answer costs epsilon=0.5; the serving
// schedule is three answers, composed to 1.5, inside the declared
// budget of 2.0. The checker derives the schedule from the call graph,
// recomputes the flip probability from epsilon, and composes.
//
//   coyote-apple dp examples/dp_serve.cy

// @dp budget epsilon=2.0 delta=1e-9
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454
// @serve serve

param w: frozen f16[8]

fn score(x: f16[8]) -> f16[8] {
    relu(x * w) + x
}

// randomized response on one bit. `rand()` is the deterministic PRNG;
// the flip probability is exactly 1/(e^0.5 + 1).
host fn rr(q: i64) -> i64 {
    let u = rand();
    if u < 0.3775406687981454 {
        if q == 1 {
            return 0;
        }
        return 1;
    }
    return q;
}

host fn serve(x: f16[8]) -> i64 {
    let q = bitand(argmax(score(x)), 1);
    let a = rr(q);
    let b = rr(q);
    let c = rr(q);
    return a + b + c;
}

host fn main() -> i64 {
    let x = zeros(8);
    return serve(x);
}
