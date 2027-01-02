## What's new

- **Extrude**, **Sketch Extrude** and **Spike** work on a mesh you have cut with a Boolean or a drill, and on one with edge selection sets, UV seams or hard edges.

## Build log

- All of those are kept as edge sets, and Extrude and Spike refused any mesh with a set on it. Now an edge keeps its sets where it is, or where it went when it moved with its polygons; new edges join none (SET-Q07). Point sets, typed maps and most polygon sets still refuse: what new geometry should take from them hasn't been measured. Tests: `tests/edge_set_extrude.rs`. Not hand-checked.
