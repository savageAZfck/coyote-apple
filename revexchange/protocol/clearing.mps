# clearing.mps — the clearing protocol as a multiparty session type.
#
# Three roles, one choreography: a client submits an order, the exchange
# novates it to the clearing house, the clearing house confirms, and the
# exchange reports the fill back to the client. The trace monitor checks
# the recorded clearing trace against every projected local type.

session Clearing {
  roles Client, Exchange, Clearing;
  Client -> Exchange : submit(i64);
  Exchange -> Clearing : novation(i64);
  Clearing -> Exchange : confirm(i64);
  Exchange -> Client : fill(i64);
  end
}
