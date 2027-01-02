## What's new

- **Select Loop** (L or a double-click) works from a cube edge: it selects the four edges round one side instead of giving up. It also goes straight on through points where six edges meet.

## Build log

- #3319, LOOP-01..07 (measured 2027-01-02). The walk is in `selections/edge_loop.rs`; `LoopWalk` keeps the earlier steps for what isn't measured (`docs/questions/select-loop.md`): Loop on points, the UV view, Next and Previous Loop, the Topology Pen, three or more edges. A loop that reaches an n-gon partway now stops there instead of following it (LOOP-04). Tests: `tests/select_loop_measured.rs`. Not hand-checked.
