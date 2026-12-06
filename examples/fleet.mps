# fleet.mps — the inference pipeline as a multiparty session type.
#
# Four roles, one choreography. The global type projects to a local
# type per rank; a fleet that follows its local type cannot deadlock.
# The loop is a long-lived serving session, so a trace is checked as a
# prefix (`sessions --prefix`).
session InferencePipeline {
  roles Coord, Rank0, Rank1, Rank2;
  Coord -> Rank0 : tokens(f16[64]);
  rec Pipeline {
    Rank0 -> Rank1 : hidden(f16[64]);
    Rank1 -> Rank2 : hidden(f16[64]);
    Rank2 -> Coord : logits(f16[8]);
    Coord -> Rank0 : next(f16[64]);
    continue Pipeline;
  }
}
