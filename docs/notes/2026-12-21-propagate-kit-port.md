## What's new

- **Propagate Item** on the **Duplicate** tab puts an instance of the mesh you picked last at every other selected item, in its place and turn.
- **Replace with Instance** on the same tab turns the other selected items into instances of the mesh you picked last; they keep their names, places and children.
- **Center to Bounding Box** and **Center to Pivot** now work on a mesh that has instances, and the instances stay where they are.

## Build log

- Propagate kit port (h3d_propagate_tools, MIT, branch propagate-kit-port; the maintainer's smaller version, 2026-12-24). `duplication/propagate_item.rs` (`item.propagate`, `mode:copy`, `group:true`), `propagate_children.rs` (`item.propagateChildren`), `replace_with_instance.rs` (`item.replaceWithInstance`); only the first and last have buttons. `scene_items/center_pivot.rs` `keep_instances`: a source's center edits move its Mesh Instances by the opposite rebase; an instance's own center stays refused. Tests `tests/propagate_kit.rs`, `duplicate_tab_propagate_and_replace_rows_grey_and_run`. Spec questions PKT-Q01..Q05, Q10. Buttons have no icons yet. Not hand-checked.
