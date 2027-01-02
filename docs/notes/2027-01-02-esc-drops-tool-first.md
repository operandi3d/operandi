## What's new

- **Esc** now drops the active tool first and keeps your falloff and Action
  Center, so you can switch tools and carry on with both. The next **Esc**
  clears the falloff and the Action Center together, then the selection, then
  the selected items.

## Build log

- Esc order as measured (ESC-01, #3308, branch esc-drops-tool-first, on top
  of #3320). `input_devices/drop_keys.rs` `escape_clears_falloff_and_center`,
  `clear_falloff_and_center`. Every kind of tool goes first now, also Weld,
  Skeleton, Pose and the brushes, where the Action Center used to clear first
  in some cases. Tests:
  `escape_drops_tool_then_falloff_and_center_then_selection_then_items`,
  `escape_drops_side_tools_before_the_falloff_and_action_center`.
- Not measured yet: where Constrain to Background comes in the order
  (BG-Q14). It still clears first, as before. Not hand-checked.
