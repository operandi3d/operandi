## What's new

- **Split Node** in the Schematic: right-click an item's node to give its
  outputs a node of their own, so the graph runs one way instead of through
  one busy node. A step in a Mesh Stack graph splits the same way: one node
  takes the mesh, one gives it. **Join Nodes** puts them back together.
  Nothing in the scene changes.
- Nodes in a **Mesh Stack** graph are wide enough for their whole name; short
  ones such as **Twist** were cut to "T…" beside the step number.

## Build log

- NG-14a on the rig level, branch rig-split-node. `rigging/item_nodes.rs`:
  `Rig::item_nodes` holds an item's nodes after the first (`item:5#2`), each
  with its mapping and the inputs its wires end in; the first node stays in
  `node_maps`. The rig's pieces never name a node, so results can't change.
  `operandi.graph.splitNode`, `joinNode`, `removeNode`; `linkAdd` and
  `modifierSet` take a node in a channel (`driver:5#2:pos.X`), which is how a
  wire is drawn at one. Saved scenes: `item_nodes.feature`, only when used.
- Mesh Stack steps (NG-15: domain ports behave as channel ports),
  `meshops/stack_split.rs`: `MeshStack::step_nodes` marks split steps, a built
  level gets the second node last, and every edit joins the level first, so the
  stack's own lines never change.
- `stack_canvas::box_size` leaves room for the step number or the padlock
  (NG-75a).
- App: `schematic_split.rs` (menu, lit siblings), channel menu, drops and
  values on later nodes.
- Not yet: pasting an item's node (NG-213), a second node made without
  splitting, an output on several nodes of one step, and material levels
  (docs/questions/split-nodes.md).
- Tests: `rig_item_nodes::`, `stack_split_nodes::`, `schematic_split_tests`.
