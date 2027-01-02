## What's new

- **Poly Haul** has an **Add Loop** mode (**3** on the keypad): click an edge to add a
  loop all the way round.
- **Poly Haul** shows the settings of the mode you are in: **Spin** for **Split**,
  **Both Sides** and **Split at the Middle** for **Add Loop**, **Duplicate** for **Slide**.

## Build log

- Poly Haul Add Loop and settings per mode (whole-tool spec v4, Add Loop, Split 6, Slide 4
  and section 7; branch poly-haul-add-loop, on top of poly-haul-tear-slide).
  `HaulOptions` in `poly_haul_modes.rs`; the loop is Add Loop's own (`edge_insert.rs`).
- Left out because they had no visible effect in any case tried (PHW-3): Preserve
  Curvature, Keep Quads, Absolute Distance, Split and the distances. No mode buttons
  (they need rendered icons).
- Open: PHW-1, PHW-18 and PHW-19 in `docs/questions/poly-haul.md`. Not hand-checked.
