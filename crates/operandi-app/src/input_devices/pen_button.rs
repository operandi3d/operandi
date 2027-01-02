//! A pen's side button is the right mouse button on Windows (#3311).
//!
//! With Windows Ink on, a side-button press arrives as an ordinary pen
//! message that carries a "second button" flag. winit passes the press on as
//! a touch and drops the flag, so it would act as a left click. The event
//! loop's hook (window_menu_key.rs) shows every message here first; this
//! reads the flag and our egui-winit copy picks the button by it
//! (`operandi_pen`), for the press and the release that ends it, in the main
//! window and in floating ones alike.

/// `WM_POINTERDOWN`: a pen or finger came down, or a side button was pressed
/// with the pen in the air.
const POINTER_DOWN: u32 = 0x0246;
/// `POINTER_MESSAGE_FLAG_SECONDBUTTON`, in the upper half of the message's
/// `wParam`: the pen's side button is held.
const SECOND_BUTTON: usize = 0x0020;

/// The pointer's number and whether its side button is held, when this
/// window message is a pointer coming down.
fn pointer_down(message: u32, wparam: usize) -> Option<(u64, bool)> {
    (message == POINTER_DOWN).then_some((
        (wparam & 0xffff) as u64,
        (wparam >> 16) & SECOND_BUTTON != 0,
    ))
}

/// Looks at a window message before winit does.
pub(crate) fn note(message: u32, wparam: usize) {
    if let Some((id, side_button)) = pointer_down(message, wparam) {
        egui_winit::operandi_pen::down(id, side_button);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_winit::operandi_pen::button_of;
    use egui_winit::winit::event::MouseButton;

    /// In range, in contact, primary, first button: a plain tip press.
    const TIP: usize = 0x2000 | 0x0002 | 0x0004 | 0x0010;
    const PEN: usize = 7;

    /// One test, because the pen's state is one per process.
    #[test]
    fn the_side_button_presses_right_and_the_next_tip_press_left() {
        const POINTER_UPDATE: u32 = 0x0245;
        const KEY_DOWN: u32 = 0x0100;
        let message = |flags: usize| (flags << 16) | PEN;
        note(POINTER_DOWN, message(0x0002 | SECOND_BUTTON));
        assert_eq!(button_of(PEN as u64), MouseButton::Right);
        assert_eq!(button_of(8), MouseButton::Left, "a finger beside the pen");
        // Moves and other messages leave it alone.
        note(POINTER_UPDATE, message(TIP));
        note(KEY_DOWN, message(TIP));
        assert_eq!(button_of(PEN as u64), MouseButton::Right);
        // The same pen's tip, whichever window the last release went to.
        note(POINTER_DOWN, message(TIP));
        assert_eq!(button_of(PEN as u64), MouseButton::Left);
    }
}
