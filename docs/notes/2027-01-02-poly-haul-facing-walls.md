## What's new

- **Poly Haul**: pull a wall across a gap into the wall that faces it, in **Offset** or
  **Extrude** mode, and the two join into one solid.
- **Poly Haul**: **Duplicate** in **Slide** mode works on points too.
- **Poly Haul**: after pushing a hole right through a mesh, **Extrude** works on it again.

## Build log

- Poly Haul joins facing walls and duplicates points (whole-tool spec v5.4, Joining and
  Duplicate; branch poly-haul-facing-walls, on top of poly-haul-join). `joined` in
  `poly_haul_join.rs` replaces `hole_through`: pushed in it cuts the swept space out, pulled
  out it fills it, both on the Boolean engine. For Offset, `unwalled` then takes the walls
  into the neighbors that stretch.
- A join leaves no Boolean seam on the mesh: with one, the next Extrude was refused.
- Deliberate differences: no loose points where two walls exactly touch, and no open edges
  after Duplicate on an edge.
- What isn't measured stays as it was: PHW-21 in `docs/questions/poly-haul.md`.
  Not hand-checked.
