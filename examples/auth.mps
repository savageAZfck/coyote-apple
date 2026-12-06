# auth.mps — a three-party protocol with a choice.
#
# Server chooses ok/denied for Client. Auditor is not a participant in
# that choice, but both branches reconverge on the same continuation,
# so the choice folds away in Auditor's projection. A global type that
# did not reconverge would be rejected as unprojectable.
session Auth {
  roles Client, Server, Auditor;
  Client -> Server : login(str);
  Server -> Auditor : audit(str);
  Server -> Client : {
    ok(str) {
      Server -> Auditor : outcome(str);
      Auditor -> Server : ack;
      end
    },
    denied(str) {
      Server -> Auditor : outcome(str);
      Auditor -> Server : ack;
      end
    }
  }
}
