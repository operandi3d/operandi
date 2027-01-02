## What's new

- **Mesh Instances** keep showing a Move, Rotate or Scale edit of their
  source after you let go of the mouse, not only while you drag (#3317).

## Build log

- #3317: each let-go records the drag and makes the dragged scene the live
  tool's start, so the shown instances (which wait for Drop) compared
  against that and went back. `duplication/instance_live.rs`
  `document_with_live_instances` now follows from the tool session's start
  (`tools/mid_tool_undo.rs` `tweak_session_start`, what Drop records from).
  Test: `instances_keep_following_after_a_drag_is_let_go`. Not hand-checked.
  The report's on/off switch for dense meshes is not built.
