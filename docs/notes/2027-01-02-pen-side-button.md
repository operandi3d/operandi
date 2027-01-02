## What's new

- **Pen side button on Windows:** with Windows Ink on and the side button set to right-click, it now works as the right mouse button: menus, lasso selection and right-drags.

## Build log

- #3311: winit drops the side button, so the press became a left click. `input_devices/pen_button.rs` reads the flag from `WM_POINTERDOWN` in the existing message hook; our egui-winit copy (`operandi_pen`) presses and releases that button, per window, so floating windows can't leave it stuck. Pressing the side button while the tip is already down doesn't change the stroke. Test: `the_side_button_presses_right_and_the_next_tip_press_left`. Not tried with a real pen.
