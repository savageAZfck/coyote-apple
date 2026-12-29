# Guest-host RPC for the four-tenant reversible hypervisor.
session GuestRpc {
  roles Host, GuestA, GuestB, GuestC, GuestD;
  Host -> GuestA : launch(machine);
  Host -> GuestB : launch(machine);
  Host -> GuestC : launch(machine);
  Host -> GuestD : launch(machine);
  GuestA -> Host : report(state);
  GuestB -> Host : report(state);
  GuestC -> Host : report(state);
  GuestD -> Host : report(state);
  Host -> GuestA : rewind(plan);
  Host -> GuestB : rewind(plan);
  Host -> GuestC : rewind(plan);
  Host -> GuestD : rewind(plan);
  end
}
