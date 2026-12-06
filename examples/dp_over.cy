// dp_over.cy — the same serving path with a budget that cannot cover it.
//
// Three answers at epsilon=0.5 compose to 1.5, but the organism only
// budgeted 1.0. `dp` refuses: a serving boundary may not spend privacy
// it does not have.
//
//   coyote-apple dp examples/dp_over.cy     # exit 1

// @dp budget epsilon=1.0 delta=1e-9
// @dp release rr mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454
// @serve serve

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

host fn serve() -> i64 {
    let a = rr(0);
    let b = rr(1);
    let c = rr(0);
    return a + b + c;
}

host fn main() -> i64 {
    return serve();
}
