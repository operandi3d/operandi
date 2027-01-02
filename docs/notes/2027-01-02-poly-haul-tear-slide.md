## What's new

- **Poly Haul** in **Tear** and **Slide** mode keeps the point or edge under the pointer,
  and **Slide** moves a point freely. **Tear** works with **Symmetry** everywhere.
- **Poly Haul** in **Remove** mode leaves an edge on an open border alone, and takes only
  the point you click there.

## Build log

- Poly Haul Tear, Slide, Scale and Remove (whole-tool spec v4; answers PHW-5; branch
  poly-haul-tear-slide, on top of poly-haul-buttons). `poly_haul_drag.rs` `haul_plane`:
  world X/Y in Perspective and Front. Scale: 60 points are 20 %, at any view size.
- Deliberate differences (the maintainer, 2027-01-02): in Top and Right, Tear and Slide
  follow the pointer, and Split from an edge always cuts where you click. The reference
  moves the element the wrong way, and once cut at the mirrored place.
- `mirrored_haul_target`: a torn polygon across the mirror plane is its own partner.
- Open: PHW-15 and PHW-17 in `docs/questions/poly-haul.md`. Not hand-checked.
