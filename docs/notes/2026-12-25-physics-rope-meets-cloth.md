## What's new

- **Ropes meet cloth and each other.** A sheet dropped on a taut rope
  hangs over it and weighs it down, and a rope dropped across another
  lies on it. Both need Push Bodies on, and the cloth that meets the
  rope has to use the XPBD solver.

## Build log

- Ropes meet the other cloths (branch physics-rope-meets-cloth).
  `cloth_strands.rs`: a cloth's lines, where the frame before left them,
  are capsules twice its Thickness round. Another cloth's points,
  rope pieces (segment against segment) and triangles (segment against
  triangle, keeping the side the triangle was on) are put out of them,
  with friction, and the push goes to the rope's two points for the
  next frame. `resettle` sends a rope piece that passed another rope
  between frames back to its side. `cloth_cloth.rs` `meet_strands`,
  `put_out`, `shift`. `ClothWorld::cloths_meet` replaces the "more than
  one sheet" check, so rope-only cloths count. Tests:
  `cloth_strand_tests.rs` (3), `cloth_strands::tests` (2).
- Not done or not checked:
  - VBD cloths don't meet ropes. Put out after the solve, or with
    contact planes in it, a VBD sheet on a rope threw itself off within
    half a second.
  - A sheet over a thin line slowly slides off after about a second,
    because there is no capstan friction.
  - A rope piece meets another cloth's triangles only at its points.
  - Nothing stops a point that crosses a rope within one substep.
  - The GPU path is not covered: such cloths step on the CPU.
  - Not hand-checked in the app.
