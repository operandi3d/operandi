## What's new

- **A very quick tap of a tool key** keeps the tool on. Before, the tool could close by itself later, when you clicked another window.

## Build log

- #3313 (MN-02.3): a key pressed and released within one frame started a hold that never ended. `key_toggles.rs` `already_up` now treats it as a tap. Suspend Tool on the same key (`drop_hold.rs`) had the same fault and the same fix: the dropped tool could come back. Tests: `a_tap_within_one_frame_keeps_the_tool_on`, `a_release_and_new_press_in_one_frame_is_a_hold`, `a_tap_within_one_frame_leaves_the_tool_dropped`.
