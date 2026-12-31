## What's new

- **Light angles driven by a control in LXO scenes open to the right
  angle.** A number linked to a spotlight's cone or soft edge, or to a
  directional light's spread, was read as radians.

## Build log

- Channel links (branch lxo-light-angles, on lxo-node-angles).
  `lxo/angle_units.rs` counts a light's cone, soft edge and spread as
  angles. Test: `lxo_angle_links`. Not checked by hand.
