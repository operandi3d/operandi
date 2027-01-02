## What's new

- **Poly Haul**: pull a block into a separate wall in the same mesh and the two become one
  solid. Push rim squares, or several polygons at once, right through and they leave clean
  notches.
- **Poly Haul**: **Offset** and **Extrude** follow the way a polygon faces on screen, and
  **Bevel** does the same on edges and points.
- **Poly Haul**: **Snap at Edge End** stops a pushed wall or box exactly where its sides end.
- **Poly Haul**: **Falloff Mode** keeps the polygons you haul under a falloff flat.
- **Poly Haul**: **Remove** on the outer corner of a flat sheet takes the corner, not the
  whole polygon.

## Build log

- Poly Haul round three (whole-tool spec v7; branch poly-haul-round-three, on top of
  poly-haul-facing-walls). `poly_haul_join.rs` now plans a haul (`plan`) before it cuts or
  fills (`joined`): other solids ahead of it, more than one polygon, and sides that only partly
  stretch. Selections go piece by piece (`piece_by_piece`).
- `poly_haul_steps.rs`: Falloff Mode, with `stepped` for joined polygons at different heights.
  The share at a middle is the mean of the corners' shares.
- `haul_side_end` finds where the sides end; the app snaps within 24 points of drag.
  `HaulDrag::raise` replaces `up`: the way the surface faces on screen.
- Deliberate differences, the maintainer's choice 2027-01-02: where the reference leaves gaps in
  the mesh, ours comes out closed. Flat squares on the symmetry plane stay separate. A wall
  with a hole in it is two polygons, since ours have no keyhole outlines.
- Open questions are in `docs/questions/poly-haul.md`. Not hand-checked.
