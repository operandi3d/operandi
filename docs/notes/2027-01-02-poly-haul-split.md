## What's new

- **Poly Haul** in **Split** mode cuts polygons with any number of sides, not just four.
  Click an edge and then its polygon to cut from that spot, or click two corners to join
  them. Clicking a corner no longer leaves hidden points on top of each other.

## Build log

- Poly Haul Split (whole-tool spec v3, Split 1 to 5; answers PHW-10 and PHW-11; branch
  poly-haul-split). `poly_haul_modes.rs` `split_picked_polygon`, `side_to_split`,
  `join_corners`; `poly_haul_drag.rs` `split_press`.
- A press on an edge in Split does nothing by itself now, as measured; it used to cut
  across from there, which near a corner left two points in one place.
- Open: `docs/questions/poly-haul.md`. Not hand-checked.
