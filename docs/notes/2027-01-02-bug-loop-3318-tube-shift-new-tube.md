## What's new

- **Tube**: **Shift**+click in empty space keeps the tube you drew and
  starts a new one with the same settings (#3318).

## Build log

- #3318: a Shift press during the Tube tool was blocked. It now drops the
  tube and starts Tube again (the Drop and Start paths that already exist),
  in Add mode and off a point only; the press adds no point, as with the
  Curve and Spiral tools. `viewport/numeric_drag.rs` `start_another_tube`,
  routed from `pointer_press_gesture.rs` `numeric_session_press`. Test:
  `tube_shift_click_starts_a_new_tube`. Not hand-checked in the GUI.
