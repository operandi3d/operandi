## What's new

- **Controls wired into an LXO Mesh Operation keep working.** A control
  linked to, say, a box's size now resizes the imported mesh, also after
  save and reopen. A control linked to an operation's on/off, or keys on
  it, turn the step on and off through its switch channel. Links into or
  out of an angle setting carry degrees, as in the file.

## Build log

- Channel links on Mesh Operation settings (branch lxo-step-links, on
  main with #3110). `lxo/step_links.rs` runs once the stacks are made;
  `rig_import.rs` leaves these links to it. A wire between a step
  setting and a rig node is reported and not made: the modifier import
  can't read step settings until its rework (#2863), so the rig node keeps
  its own value (found by independent review). The file's `enable` maps to the step switch
  channel `op<id>.enabled` (step_switch.rs), for links and keys; its rule
  (on above 0, a negative number from a channel is off) is kept as it is.
  Tests: `tests/lxo_mesh_step_links.rs`, `keys_on_a_steps_switch`. An
  operation on several meshes still has one step (on the first mesh); a
  separate change makes one on each. Not checked by hand.
- Angle settings (PL-C4): `step_links::is_angle` adds a step's angle
  setting (`meshop_channels::unit`) to the item rule; a plain number into
  an angle is degrees, an angle into an angle passes unchanged. Agreed:
  `angle_units::is_angle` (the angle-links import fix) gains step settings,
  and whichever lands second switches this over to it.
- Round Level links (branch lxo-round-level-links, on lxo-mesh-op-links):
  a link into a step's `level` drives `op<id>.segments` through an
  Expression, `max(1, 2 * trunc(A))`, the same 2 L (one at 0) as the
  stored level (EBC-B3-02); the cut towards zero is PL-C4's whole-number
  rule, provisional until that rule is reviewed. Keys on a Round Level are
  still left out. A rig node wired into it is reported like other step
  settings. Tests: `a_round_level_and_width_from_controls_bevel_the_box`,
  `the_bevel_follows_its_level_and_width_controls`. Not checked by hand.
