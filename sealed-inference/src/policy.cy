// policy.cy — the release boundary of sealed inference.
//
// The raw score stays a secret internal value. Only one bit crosses the
// public boundary: the threshold decision (score >= 32), released by the
// audited `release` function. `flow` proves the score itself cannot reach
// main's return value.

// @secret arg:entry.score
// @secret arg:bit_of.score
// @secret arg:release.bit
// @declassify release
// @sink main

host fn bit_of(score: i64) -> i64 {
    // arithmetic right shift of a negative value is all ones in i64;
    // shr is logical, so use a comparison-free sign mask instead.
    return 1 - shr(score - 32, 63);
}

host fn release(bit: i64) -> i64 {
    return bit;
}

host fn entry(score: i64) -> i64 {
    return release(bit_of(score));
}

host fn main() -> i64 {
    return entry(43);
}
