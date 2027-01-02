# Poly Haul: the whole tool

Ids are the whole-tool spec's (2027-01-01, v2). Older entries: Q-PH in
[SPECIFICATION_QUESTIONS.md](../SPECIFICATION_QUESTIONS.md).

- **PHW-10 (open).** Split on a polygon and then one of its edges: does any order or
  edge give a cut from that edge? A click on an edge does nothing in Split
  (`poly_haul_drag.rs`, 2027-01-02).
- **PHW-11 (open).** Which two sides does Split cut on a polygon with three or five
  sides? An odd number of sides is refused (`poly_haul_modes.rs`, 2027-01-02).
- **Q-PH-1932G (open).** Split on a second corner that shares no polygon with the first, or
  is next to it on an edge: here it becomes the first of a new pair.
