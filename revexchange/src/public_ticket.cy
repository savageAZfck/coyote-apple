// public_ticket.cy — the desk key stays off every public channel.
//
// `desk_key` is a secret param (High). `ticket_ack` reads it and is the one
// audited release: it returns only a public ticket decision to `publish`,
// which is the declared sink. No other public output can depend on the key.

// @secret param:desk_key
// @declassify ticket_ack
// @sink publish

param desk_key: frozen f16[8]

fn ticket_ack(x: f16[8]) -> f16[8] {
    relu(x * desk_key) + x
}

host fn publish(x: f16[8]) -> i64 {
    let y = ticket_ack(x);
    return argmax(y);
}

host fn main() -> i64 {
    let x = zeros(8);
    return publish(x);
}
