## What's new

- **Poly Haul** in **Offset** mode builds walls on open borders and when you push a
  corner polygon in, instead of stretching its neighbors.

## Build log

- Poly Haul Offset at open edges and pushed in at a corner (whole-tool spec, Offset 2,
  3, 4 and 6; answers Q-PH-1932A; branch poly-haul-offset-walls). `poly_haul_pick.rs`
  `offset`. A side stretches within 1 degree of square, the default Push Angle Limit.
- Ours: the polygon beside a pushed-in corner gets the new corner point on its side
  (`cut_spike`), so there is no gap, and none past the next row of points either, where
  the reference leaves open edges (PHW-9).
- Tests: `tests/poly_haul_whole_tool.rs`. Not hand-checked. The setting itself isn't in
  the panel yet.
