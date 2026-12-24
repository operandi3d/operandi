## What's new

- **Piled-up cloth comes to rest.** With the VBD solver, a heap of
  cloth with self-collision no longer keeps trembling, whatever the
  substep count.

## Build log

- VBD holds a cloth's layers apart inside its solve (branch
  physics-cloth-self-contact-in-solve). `cloth_vbd.rs` `Touch`: each
  point-triangle touch is a stiff penalty in the points' Newton blocks;
  `cloth_self.rs` `touches` builds them and `rub_touches` applies the
  layers' friction after the solve from each touch's force. Ground
  friction moves into the solve as IPC's lagged smoothed friction
  (`Grip`), with a held Newton step for gripped points. Test:
  `cloth_rest_tests.rs` `a_heap_comes_to_rest_at_any_substep_count`
  (fastest point after toppling below 0.1 m/s at 1, 2 and 4 times the
  substeps; 0.42 m/s at 4 times before).
- Not done or not checked: the GPU solver keeps its half-load friction
  and its colour-order sweeps still let a heap tremble (Chebyshev
  acceleration tried, not robust); VBD with self-collision runs at
  about 10 instead of 19 fps in `cloth_heap_speed`; not hand-checked in
  the app.
