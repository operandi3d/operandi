## What's new

- **Edge Bevel** has **Stop At Edge**, like **Edge Chamfer**: the bevel stops
  where its sides first meet or reach the end of an edge. A closed loop stops
  in the middle. Off until you tick it.
- **Edge Bevel** has **Edge End**. **Profile** keeps the point where a bevel
  ends inside a surface, and the edges beyond stay as they are. **Triangle
  Fan** is how it always ended, and is still what you start with.
- The Mesh Stack's **Edge Bevel** step has both too.

## Build log

- The maintainer asked for it (2027-01-02), next to Auto Weld, which stops in
  other places. Edge Chamfer's measured rule (CSE-01..13) in
  `edges/edge_chamfer_stop.rs` `held_bevel`; Mode Inset holds everything
  together, Mode Width lets each point stop (`chamfer_room`).
- Ours, not measured: a closed loop stops where it closes (EBC-Q-CSE1; Edge
  Chamfer still has no stop there), and an end sliding along the edges beyond
  counts. With it on, Edge Bevel doesn't push nearby points out of its way.
- Two new options, `hold_at_edge` and `keep_end_points`, because every saved
  Edge Bevel already carries Edge Chamfer's `stop_at_edge` and `edge_end`.
  The step saves its own only once changed
  (`edge_bevel_step_stop_at_edge.feature`).
- By script: `tool.attr edge.bevel stopAtEdge` and `edgeEnd`.
- Seen: in Mode Width with Segments 2 or more, a strip whose ends stop at very
  different places can round slightly out of the old shape.
- Tests: `tests/edge_bevel_stop_at_edge.rs`,
  `edge_bevel_stop_at_edge_and_edge_end_match_the_tool`,
  `edge_bevel_stop_at_edge_and_edge_end_script_attributes`. Not hand-checked.
