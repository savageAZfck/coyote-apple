// published_stats.cy — differentially private clearing statistic.
//
// The exchange publishes a single yes/no market-direction bit under
// randomized response at epsilon=0.5 per release, three releases per serving
// window, composed to 1.5 <= the declared 2.0 budget. The checker recomputes
// the flip probability from epsilon and composes the serving schedule.

// @dp budget epsilon=2.0 delta=1e-9
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454
// @serve serve

param w: frozen f16[8]

fn score(x: f16[8]) -> f16[8] {
    relu(x * w) + x
}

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
