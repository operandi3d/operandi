# Select Loop on edges

Rules LOOP-01..07, measured 2027-01-02 for #3319. Everything here keeps what
Operandi did before (`LoopWalk` in `selections/selection.rs`).

- **LOOP-Q01 (open).** How does a loop go on at a point with two edges, or
  with eight and more? Eight in a closed triangle fan cross (#1772).
- **LOOP-Q02 (open).** What does it do at an edge with three or more
  polygons, and on a border where more than two border edges meet?
- **LOOP-Q03 (open).** Three or more selected edges, or two on anything but
  a cube: an edge that can't go on just stays selected.
- **LOOP-Q04 (open).** Do Loop on two points, Loop in the UV view, Next and
  Previous Loop, and the Topology Pen's Edge Loop follow the same rule?
