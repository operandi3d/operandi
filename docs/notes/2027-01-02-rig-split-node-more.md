## What's new

- **Split Node** works on the selections and falloffs of a **Mesh Stack**
  graph too: the row below comes into one node, the result leaves the other.
- Importing an Operandi scene keeps an item's split nodes and the channels
  shown on its nodes in the Schematic. A duplicated mesh keeps where the
  selections were put on its **Mesh Stack** graph, and which were split. **Add Selected** and
  **Add Rig** put all of an item's nodes on the page.

## Build log

- NG-14a, on top of branch rig-split-node. `meshops/stack_split.rs`:
  `StepNodes::of` says what was split (step, selection, falloff); saved as
  `split_rows.feature` when it isn't a step. Deleting a row joins it first,
  so it starts with one node when linked again (NG-12).
- Import: `item_nodes::carry` brings `Rig::node_maps` and `Rig::item_nodes`
  with new ids; `stack_split::relink` renumbers a stack's split rows, and its
  node places and elbows, which kept the old ids before; also for a copied
  mesh's own selection items (`meshop_selection_items::settle`).
- Base Mesh and linked items have outputs only, so they don't split.
- Not yet: an import leaves Schematic pages and groups behind; Copy and
  Paste of items, and Duplicate, don't bring rig pieces at all.
- Tests: `stack_split_nodes::`, `rig_item_nodes::`, `schematic_split_tests`.
