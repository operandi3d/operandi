## What's new

- **Edge Bevel**: dragging with the left button now only changes the width. **Mitering Offset** moved to a right-drag up or down, so you no longer add a miter by accident while making a bevel.

## Build log

- MRD-01, a deliberate departure from DT-12 (Jason 2027-01-02; `docs/questions/edge-bevel-miter-right-drag.md`). `factory-hauls.toml` EdgeBevel row, `viewport/handle_drag.rs` `bevel_family_haul`, `view/haul_view.rs` `haul_rate` (same 0.28 speed as before). Tests: `mrd01_*`. Polygon Bevel has no mitering and is unchanged. Not hand-checked.
