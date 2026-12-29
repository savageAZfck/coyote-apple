# inference.mps — the sealed-inference v2 wire protocol as a multiparty
# session type. Server owns the model; Client owns the input. Frames carry
# magic "SI" + version 2 + tag + length; each session is freshly garbled.
session SealedInference {
  roles Server, Client;
  Server -> Client : hello(bytes);
  Client -> Server : ot_req(bytes);
  Server -> Client : ot_rep(bytes);
  Server -> Client : tables(bytes);
  Client -> Server : ack(bytes);
  Server -> Client : cert(bytes);
  end
}
