// fleet_session.cy — the serving pipeline bound to its fleet sentence type.
//
// The `@session` directive names the global choreography this program's
// fleet must obey and the message trace it has emitted. `certify` binds
// the projection of every role and the trace-conformance result as
// `session_types`, so the certificate covers how the organism talks,
// not just what it computes.
//
//   coyote-apple sessions examples/fleet.mps \
//       --trace examples/fleet_trace.jsonl --prefix
//   coyote-apple certify examples/fleet_session.cy -o fleet.cert.json

// @session fleet.mps trace=fleet_trace.jsonl prefix

param w: frozen f16[8]

fn score(x: f16[8]) -> f16[8] {
    relu(x * w) + x
}

host fn main() -> i64 {
    let x = zeros(8);
    return argmax(score(x));
}
