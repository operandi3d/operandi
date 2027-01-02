## What's new

- **Esc** now drops the active tool first and keeps your falloff, Action
  Center and Constrain to Background, so you can switch tools and carry on
  with them. The next **Esc** clears those three together, then the
  selection, then the selected items.

## Build log

- Esc order as measured (ESC-01, ESC-12 to ESC-16, #3308, branch
  esc-drops-tool-first, on top of #3320). `input_devices/drop_keys.rs`
  `escape_clears_tool_setup`, `clear_tool_setup`. Every kind of tool goes
  first now, also Weld, Skeleton, Pose and the brushes, where the Action
  Center used to clear first in some cases. Tests:
  `escape_drops_tool_then_falloff_and_center_then_selection_then_items`,
  `escape_drops_side_tools_before_the_falloff_and_action_center`,
  `escape_clears_the_background_constraint_with_the_falloff_and_center`.
- Undo is as before; it wasn't measured. Not hand-checked.
