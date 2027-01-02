## What's new

- A 3D view in **Storm** follows an Instancer while you move it, a mesh you
  move in a scene that has an Instancer, and simulated bodies.

## Build log

- Storm missed moves that a scene keeps apart from its items (branch
  storm-sees-moved-items). A view keeps an Instancer's copies, and every item
  beside them, while something moves, and holds the move in `Scene::carried`;
  simulated places are in `Scene::physics_poses`. Scene equality leaves both
  out. `render/preview.rs` `renders_differently` now compares them by value,
  so the Preview follows simulated bodies too. Tests:
  `a_move_carried_beside_an_instancer_s_kept_copies_refreshes_the_picture`,
  `simulated_places_refresh_the_picture_only_when_they_change`, and
  `a_moved_instancer_s_copies_are_sent_to_the_helper` with a stand-in helper
  (macOS and Linux).
- Not checked: the real Storm renderer.
