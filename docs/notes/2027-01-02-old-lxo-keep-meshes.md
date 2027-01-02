## What's new

- **Opening older LXO scenes** (formats 4.0 and 4.1) no longer leaves out a whole mesh because of one bad polygon. The mesh comes in, and the import report says how many polygons have no area and how many edges the tools won't edit.

## Build log

- #3307 (LEG-14): `lxo/convert.rs` `mark_bad_geometry` marks zero-area and point-repeating polygons and edges used more than twice as protected, then `interchange::finish_mesh` splits keyholes and counts the rest, as `phase1.rs` does for newer files. A mesh that still can't be read is left out alone, as before. Tests: the two `leg_14_` tests in `tests/lxo_legacy.rs`. Checked on invented files only, not on a real old scene.
