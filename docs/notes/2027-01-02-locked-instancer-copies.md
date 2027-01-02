## What's new

- **Lock** on an Instancer also stops **Move**, **Rotate**, **Scale** and
  **Transform** on copies you picked with a double-click. They used to move.

## Build log

- Locked Instancer's picked copies (CP-A02, branch locked-instancer-copies).
  The picked-copies path in `editor/preview_transform.rs`
  `preview_item_transform` returned before the lock check. Test:
  `a_locked_instancer_s_copies_stay_put` (tests/copy_pick.rs).
- Left as they are on a locked Instancer: the typed **Picked Copies** rows,
  **Hide Copies**, **Reset Copies**, **Detach Selected** and
  `operandi.replicator.set`. They change its settings, which Lock doesn't
  cover today; whether it should is an open question. Not hand-checked.
