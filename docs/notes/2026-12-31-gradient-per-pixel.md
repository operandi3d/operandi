## What's new

- A **Gradient** on **Texture U**, **Texture V** or a distance to its locator
  shades across the surface in the 3D view, as it renders, instead of showing
  one flat colour.

## Build log

- Material colours and values that read a point's UV, place or normal outside
  a picture or pattern are drawn per pixel (#3075, branch
  gradient-per-pixel). `shader_wgsl.rs` `Program::reads_point`. Slope, camera
  distance, Back Facing and the Screen inputs still read 0 in the view. Tests:
  `inputs_that_change_across_a_polygon_draw_per_pixel`,
  `a_gradient_on_texture_u_draws_per_pixel`. Not hand-checked.
