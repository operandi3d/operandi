## What's new

- Renderer kits that draw with a command of their own can follow
  **Transparent Background** and a Material's **Shading Model** from the kit.

## Build log

- `operandi.scene.snapshot` gives `render.transparent_film` and, per material,
  `shader` (`kind`, `version`, `values`, `mixed`), both as the render snapshot
  does. A renderer with `command` and `snapshot = "none"` could declare
  `uses = ["transparent_background"]` and `[[material]]` with `renderer`, but
  couldn't read them. Tests: `the_snapshot_says_whether_the_background_is_transparent`,
  `the_snapshot_gives_a_kit_shading_model`.
