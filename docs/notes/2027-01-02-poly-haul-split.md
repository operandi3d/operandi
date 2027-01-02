## What's new

- **Poly Haul** in **Split** mode cuts any polygon with an even number of sides, not
  just four. Click two corners of a polygon to join them with an edge. Clicking a corner
  no longer leaves hidden points on top of each other.

## Build log

- Poly Haul Split on six or more sides and corner to corner (whole-tool spec, Split 1, 2,
  3 and 5; branch poly-haul-split). `poly_haul_modes.rs` `split_picked_polygon`,
  `join_corners`; `poly_haul_drag.rs` `split_corner_press`.
- A press on an edge in Split does nothing now, as measured; it used to cut across from
  there, which near a corner left two points in one place.
- Open: `docs/questions/poly-haul.md`. Not hand-checked.
