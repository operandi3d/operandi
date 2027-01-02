# Light Shadow Color: what the measurements don't cover

Built for Cycles from the measured rules SHC-01 to SHC-11
(`operandi-cycles/src/shadow_color.rs`).

- **SHC-Q01 (open).** Light in a light's visible beam, smoke or cloudy glass.
  The rule doesn't hold there: only part of the missing light comes back
  (SHC-14). Until it's known they get the light as if its Shadow Color were
  black.
- **SHC-Q02 (open).** A face turned away from the light picks up a little of
  the color with nothing blocking the light (SHC-12, one angle measured).
  Until the amount by angle is known it picks up none.
- **SHC-Q03 (open).** Mesh Lights. Not measured, and Cycles gets them as
  glowing meshes, which can't be split into copies. Their shadows stay black.
- **SHC-Q04 (open).** Cylinder and Dome Lights follow the same rule (SHC-10),
  but Cycles gets them as a glowing mesh and as part of the world. Needs
  another way to build it, not a measurement. Their shadows stay black.
- **SHC-Q05 (open).** A light with an image: is the fill the plain Shadow
  Color, or is it patterned by the image? Until it's measured its shadows stay
  black.
- **SHC-Q06 (open).** A mirror that reflects a tinted shadow. In Cycles the
  mirror shows the tinted shadow, because the color is light on the floor.
- **SHC-Q07 (open).** Indirect light: does the added color bounce on to other
  surfaces? In Cycles it does, for the same reason. The measured slope hints
  at it (+0.035 red with indirect light, +0.030 without), but no test isolates
  it.
- **SHC-Q08 (open).** A negative Shadow Color from an imported file. Partial
  shadows follow the rule (SHC-13); whether a full shadow stops at 0 isn't
  known. In Cycles it can go below 0. The app doesn't accept negative values.
