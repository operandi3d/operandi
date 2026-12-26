# Instancer copies and their prototype's center

- **REPC-Q01 (open).** When a prototype's center moves, do its Instancer
  copies stay where they are or sit on their points by the new center? No
  spec covers it. At Leo's request (2026-12-25) Operandi keeps them in
  place: each Instancer keeps a matrix per copied mesh
  (`duplication/replica_center.rs`), and **Copies Follow Center** on the
  Instancer tab drops it, which gives the earlier behaviour back. With Use
  Source Transforms on, the change of the mesh's own turn and size is taken
  out too. A mesh whose axes collapse (zero scale) can't be undone, so its
  copies move. `operandi.replicator.set merge:true` can't clear the
  matrices with an empty object (merge keeps what isn't given); the
  button sends the whole settings.
