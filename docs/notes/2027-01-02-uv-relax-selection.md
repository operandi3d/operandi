## What's new

- **UV Relax** keeps to what you selected: select polygons or points and only those relax. With nothing selected the whole map relaxes, as before. Locked polygons now stay still too.

## Build log

- #3325, URS-01..12 (measured 2027-01-02; replaces the older rule that a polygon selection doesn't limit Relax). `uv/uv_relax/area.rs` decides which UVs take part, for the tool, the `uv.relax` command and the transform handles. Tests: `tests/uv_relax_selection.rs`. Unchanged, because not measured: Ignore Edge Selection off with an edge selected, pins (Interactive) with a selection (`docs/questions/uv-relax-selection.md`), Unwrap & Relax, and the Mesh Stack's steps. How far selected points move among held neighbours isn't measured; ours solves with the neighbours held. Not hand-checked.
