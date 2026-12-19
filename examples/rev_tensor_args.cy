// rev_tensor_args — fixed-shape tensor arguments in the reversible stratum.
// The tensor dimensions are part of the type, so every element lane is
// flattened into fixed-width wire blocks (64 bits per i64 element).

rev fn tadd(st: i64[4], k: i64[4]) -> i64[4] {
    var y = st;
    y += k;
    y
}

host fn main() -> i64 {
    return 0;
}
