## What's new

- **Rotations driven by nodes in LXO scenes turn by the right angle.** A
  Math or Expression that drove a rotation turned it about 57 times too far,
  one that read a rotation got it 57 times too small, and an angle slider
  linked straight to a rotation turned it 57 times too little.

## Build log

- LXO-AR-Q03, answered by measurement (branch lxo-node-angles).
  `lxo/angle_units.rs`: links carry degrees, so a modifier that reads or
  drives an angle becomes an Expression that converts; an angle to an angle
  stays a plain link. A Math's Divide keeps the Math's rule that a
  divisor of 1e-12 or less gives 0. A pivot's rotation counts as an angle
  too. Tests: `lxo_angle_links`. Not covered: a light's angles, controls on
  assemblies, and Channel Relationships, whose units aren't known. Not
  checked by hand.
