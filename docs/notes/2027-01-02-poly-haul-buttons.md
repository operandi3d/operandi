## What's new

- **Poly Haul**: **Shift**-drag in **Offset** extrudes, middle-click cuts a polygon in
  half, and right-drag works like left-drag.
- **Poly Haul** keeps what you just hauled when you change its **Mode**.
- **Undo** in **Poly Haul** takes back one haul at a time. After the first it did nothing
  until you left the tool.

## Build log

- Poly Haul's keys and buttons (whole-tool spec, sections 2 and 3; branch
  poly-haul-buttons, on top of poly-haul-split). `poly_haul_drag.rs` `mode_with_keys`,
  `poly_haul_button_press`; `Parameters::poly_haul_once` holds what the haul in hand
  does, so the mode stays.
- Every drag starts its amounts from the defaults: a typed Offset is replaced.
- Right and middle drags with a value assigned to that button, and the falloff's own
  right-drag, still come first.
- Not hand-checked.
