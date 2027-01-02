## What's new

- A **Material Group's board** in the **Schematic** now looks and moves like the other graphs: the same text, ports and wires, your navigation preset, and **Fit All**, **Fit Selected** and the zoom in the toolbar. On a trackpad, a two-finger swipe pans the board instead of zooming it.

## Build log

- Node graph plan 3.6, step 1 of the five Jason OK'd on #2548. The board
  (`nodes/node_board_canvas.rs`) draws through `LevelShell`;
  `rigging/material_board.rs` passes it the rig's style and the preset.
- Before the move, 12 more gestures were recorded on the old canvas.
  Three of the recorded gestures changed, all meant: a swipe pans, Fit
  uses the rig's margins, and Alt-drag over a box follows the preset
  instead of moving the box.
- Box and row sizes stay, so boxes placed by hand don't overlap. Labels are
  larger, so a box's value cells start after its longest label, and a wired
  row whose numbers don't fit says only "(driven)".
- The wire being drawn is the rig's: a straight line over the boxes.
- A view is now kept from the panel's corner, not the window's, on the
  board and "As rendered".
- Still the board's own, for the later steps: one box selected at a time,
  a drag on empty space pans, Select greyed.
- Tests: `node_board_canvas_tests.rs`, `material_board_tests.rs`.
- Tried in the app by Sylvain (Mac).
