## What's new

- **Unbevel** right after **Edge Bevel**, with the whole bevel still selected, no longer removes the sides of the shape instead. It says what to select and changes nothing.

## Build log

- Found while checking measured cases. With every edge of a bevel selected and three rows or more, Unbevel left a cube with 6 points and 5 polygons and called it done. Chosen edges blocked the way across the rows, so `edges/unbevel.rs` `rows_between` took the way round the rest of the shape for the bevel. It now leaves an edge alone when its narrower way is the blocked one (UNB-13, UNB-30; `docs/questions/unbevel.md` UNB-Q04 is unchanged).
- Test: `every_edge_of_a_bevel_changes_nothing` (one edge, a ring and a whole cube, 1 to 6 rows). Not hand-checked.
