## What's new

- Moving a prototype's center no longer moves its **Instancer** copies, also with a **Surface Generator** or a visible mesh as Point Source. **Copies Follow Center** on the Instancer tab puts them on their points by the new center again.

## Build log

- Instancer copies stay put on a prototype center edit (REPC-Q01, Leo, branch replicator-prototype-center). `duplication/replica_center.rs` `keep_copies`, called from `center_pivot.rs` `keep_geometry`; `Replicator::center_offsets` is the last factor of each copy's offset in `replicator.rs` `place`, so renders, exports and Freeze Instancer read the same copies. New saved data: `scene-features/replica_centers.feature`. Tests `tests/replica_center.rs`, `copies_follow_center_clears_the_kept_matrices`. Not hand-checked.
