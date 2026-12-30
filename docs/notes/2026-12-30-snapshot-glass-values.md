## What's new

- Renderer kits get **Transparent Amount**, **Transparent Color**,
  **Refractive Index** and **Refraction Roughness**. Glass reached them as an
  opaque surface before.
- They also get **Luminous Color** and **Luminous Intensity**, so glowing
  materials can glow in their renders.

## Build log

- `operandi.scene.snapshot` gives a material's `ior`, and for a see-through
  one `transmission`, `transmission_color`, `transmission_ior` and
  `transmission_roughness`, plus `transmission_tex` and `transmission_osl`
  for a textured amount. Optional keys: an opaque material only gains `ior`.
  A glowing material has `emission_strength`, `emission_color`,
  `emission_tex` and `emission_osl`. Absorption, scatter and dispersion inside the glass are still left out.
