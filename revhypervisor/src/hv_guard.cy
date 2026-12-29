// hv_guard.cy — the monitor boundary: a secret tenant key stays internal; the
// public monitor verdict is the one audited release (`@declassify`).
//
// The RPC between host and the four guests follows src/guest_rpc.mps; the
// live trace src/guest_rpc_trace.jsonl is produced by `hv_shell rpc`, replayed
// by `sessions`, and bound into `certify` as the session_types claim.

// @secret arg:tenant_ok.k
// @declassify tenant_ok
// @session guest_rpc.mps trace=guest_rpc_trace.jsonl

host fn tenant_ok(k: i64) -> i64 {
    if k == 1515870810 {
        return 1;
    }
    return 0;
}

host fn main() -> i64 {
    let ok = tenant_ok(1515870810);
    print("monitor tenant_ok =", ok);
    return ok;
}
