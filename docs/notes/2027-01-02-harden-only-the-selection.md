## What's new

- **Harden** and **Soften** only change the edges you pick. They used to
  smooth the rest of the mesh too, sharp corners included.
- **Harden** and **Soften** start on **Automatic**, which follows your
  selection: edges, points or the outline of polygons. Right-click for more
  choices, now with **Endpoints**, **Polygon Boundary** and **UV Boundary**,
  and **by Angle** for Soften.
- **Recalculate Vertex Normals** keeps the edges you hardened sharp.

## Build log

- Tester report and most of #3334 (rules HNS-01 to HNS-13, KC-61, branch
  harden-only-the-selection). The Game set and the Smoothing tab ran `Harden
  Vertex Normals`, which rebuilds the whole mesh's normal map; they now run
  `hardedge.set`. Its modes are in `polygons/hard_edge_modes.rs`.
- Convert to Hard Edges (the command) marks the Hard Edge map, not the
  `HardEdges` set (KC-69). Recalculate splits at both: the maintainer's choice.
- `Harden Vertex Normals` and its relatives stay for scripts, unchanged.
- Tests: `tests/hard_edge_map.rs` (the measured edge counts;
  `hardening_changes_only_corners_on_the_marked_edges`). Not hand-checked.
- Left: see `docs/questions/hard-edges.md`.
