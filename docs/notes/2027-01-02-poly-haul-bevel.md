## What's new

- **Poly Haul** in **Bevel** mode goes outward when you drag left, and an arrow on the
  polygon sets its height. New settings: **Segments**, **Group** and **Square Corner**.
- **Poly Haul** works with **Select Through** (**;**): click to pick polygons, then drag
  the arrow on them to haul them all.

## Build log

- Poly Haul Bevel and the arrow (whole-tool spec v4, Bevel and section 5; branch
  poly-haul-bevel, on top of poly-haul-add-loop). `poly_haul_pick.rs` `bevel_polygons`,
  `offset_selection`; `viewport/poly_haul_handle.rs`.
- Offset on a selection now gets walls like a single polygon does; it used to drag the
  neighbors along. Hauled selections stay selected (ours; the reference clears them).
- **Segments** on an edge in a flat surface are evenly spaced (`lies_flat`, spec v5, Bevel 3).
- Left out: Use Material, Thicken, Edge Rail, Offset Even and Max Smoothing Angle had no
  visible effect in any case tried (PHW-3). Open: PHW-2, PHW-4 and PHW-20 in
  `docs/questions/poly-haul.md`. Not hand-checked.
