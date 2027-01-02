## What's new

- **Poly Haul** pushed right through a solid in **Offset** or **Extrude** mode leaves a clean
  hole instead of polygons passing through each other.
- **Poly Haul**: raise two polygons that touch at a corner by the same amount and they share
  one point there, instead of two in one place.

## Build log

- Poly Haul holes (whole-tool spec v4, Joining; branch poly-haul-join, on top of
  poly-haul-bevel). New `poly_haul_join.rs`, on the Boolean engine. It looks at boxes first,
  so a pocket that reaches nothing doesn't pay for a cut on every move.
- Only one polygon of a closed solid, with no falloff. The other joining cases are PHW-21 in
  `docs/questions/poly-haul.md`. Not hand-checked.
- `meeting_corners` joins them (the comparison of 2027-01-02). Squares side by side keep
  their two walls: PHW-21.
- Equal drags haul by exactly equal amounts wherever they start: `travel` in
  `poly_haul_drag.rs` takes the rounding out of the pointer's way (steps of 1/256 point).
- New area link, on purpose: `core/deformers -> core/slicing` in
  `scripts/area-deps-baseline.txt`, so that Poly Haul cuts with the one Boolean engine.
