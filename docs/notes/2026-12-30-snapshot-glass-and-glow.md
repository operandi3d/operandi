## What's new

- Renderer kits get **Transparent Amount**, **Transparent Color**,
  **Refractive Index** and **Refraction Roughness**. Glass reached them as an
  opaque surface before.
- They also get **Luminous Color** and **Luminous Intensity**, so glowing
  materials can glow in their renders.
- They also get Operandi's own triangles for polygons with many corners, so
  openings in a plate stay open in their renders.

## Build log

- `operandi.scene.snapshot` gives a material's `ior`, and for a see-through
  one `transmission`, `transmission_color`, `transmission_ior` and
  `transmission_roughness`, plus `transmission_tex` and `transmission_osl`
  for a textured amount. Optional keys: an opaque material only gains `ior`.
  A glowing material has `emission_strength`, `emission_color`,
  `emission_tex` and `emission_osl`. Absorption, scatter and dispersion
  inside the glass are still left out.
- A geometry mesh has `cuts` (`scene_snapshot_cuts.rs`): the triangles of
  polygons with more than four corners and of concave quads, by corner. They
  are the viewport's; one with doubled corners is cut without the doubles.
