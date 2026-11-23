rev fn step(st: i32[8], inp: i32[8]) -> i32[8] {
    var acc = st;
    acc += inp;
    acc ^= inp;
    acc -= inp;
    acc
}
host fn main() -> i64 { return 0; }
