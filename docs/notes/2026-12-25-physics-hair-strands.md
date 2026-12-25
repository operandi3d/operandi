## What's new

- **Strands** on a cloth (Cloth tab, Strands section) make its lines act as hair, fur or cables: their own **Twist Softness**, roots that turn with the body they hang on (**Roots Follow**), a **Style Hold** that keeps a groom's shape on a moving head, and **Volume**, so a mass of hair keeps its volume and moves together.
- **Grow Strands** (Mesh Stack, Curves) grows strands out of a surface for hair, fur or grass, with Length, Segments, Lean, Curl and Seed, and writes the roots into a weight map for attaching.

## Build log

- Solver: `operandi-physics/src/strands.rs` (settings, `ClothDesc::strands`), `strand_run.rs` (strands found from the lines, root frames, style hold), `strand_volume.rs` (grid friction and repulsion after Petrovic, Henne and Anderson 2005 and McAdams et al. 2009). The cloth step calls `hold_roots` before and `after_rods` after the rod projections, nothing else. `cloth_rod.rs`: bend and twist get their own compliance (Darboux vector's third part is the twist). `cloth_attach.rs`: `Attached::start_turn`, `turned`. Built on the Cosserat rods of PR #2445 (branch physics-rope-curls).
- Core: `physics/physics_strands.rs` (`ClothSettings::strands`, `ClothEdit::Strand`, `clothStrand*` channels, `operandi.physics.cloth.set attr:strands|strandTwist|rootsFollow|styleHold|styleTip|strandVolume|volumeCell|volumeFriction|volumeRepulsion`, scene feature `strand_cloths`). `meshops/meshop_strand_grow.rs` (`strand.grow`). App: `items/physics_strand_ui.rs`.
- Tests: `strand_tests.rs` (style hold, roots follow, cache resume, hair on a ball, refused settings), `strand_volume::tests`, `cloth_rod::tests::a_rod_free_to_twist_keeps_its_twist_but_not_its_bend`; core `tests/physics_strands.rs`, `tests/meshop_strand_grow.rs`.
- Not done: VBD rods (twist and roots follow need XPBD), the GPU cloth path, guide-hair interpolation for dense fur, roots on deforming (skinned) surfaces, strand thickness for rendering. Not checked by hand in the app.
