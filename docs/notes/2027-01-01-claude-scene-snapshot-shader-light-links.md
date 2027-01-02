# Scene snapshot: a Shader's light linking (#3240)

- `operandi.scene.snapshot` now gives a Shader's Light Linking as
  `light_links` (`mode`, `items`) on its `materials` entries, the same
  shape as ORS; absent when no Shader rule applies.
- One helper (`render_snapshot_lights::shader_light_links`) now builds the
  rule for both snapshots, so they can't drift apart.
- Test: `a_shaders_light_linking_comes_on_its_materials`.
