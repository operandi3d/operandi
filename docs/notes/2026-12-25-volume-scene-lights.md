## What's new

- **VDB Volumes** have **Use Scene Lights** in their Light section: in the Advanced view the smoke is lit by the scene's own lights (colour, intensity, falloff, spot cones and IES profiles), each with the smoke's own shadow, and meshes in a light's way shadow it, as in renders. Off, or in a view without scene lights, the volume's own light shades it as before.

## Build log

- `graphics/volume_scene_lights.rs`: picks the 4 brightest scene lights at the volume (not the headlight), puts them in the volume uniform in box space and binds the Advanced view's light table and shadow maps (`item_kinds_gpu::SceneLights`, filled in `gpu.rs` `prepare_kinds`) as group 1 of the ray marcher. The light grid (`volume_light.rs`) now keeps one transmittance channel per light (RGBA16F was already 4 channels) and is made again when a light moves. Shading copies `viewport_lighting.wgsl`'s light falloff, cone, IES and shadow lookups without the surface terms. Smoke beyond the shadow maps' depth (fitted to meshes) counts as behind every caster.
- New saved data: `Volume::scene_lights` (`vdbSceneLights`, `scene-features/volume_scene_lights.feature`), written only when on.
- Decisions: no 1/4π phase factor, so a light of intensity 1 matches the item light at white; Ambient stays a share of white; area and cylinder lights light from their centre (no emitter sampling); one filtered shadow compare per sample, no PCF.
- Not built: the smoke casting shadows onto meshes (needs deep shadow maps), more than 4 lights per volume, scene lights in the non-Advanced views. Tests: `volume_scene_lights_tests.rs` (llvmpipe), `use_scene_lights_is_a_channel_that_saves_as_its_version`. Not hand-checked on a Mac GPU yet.
