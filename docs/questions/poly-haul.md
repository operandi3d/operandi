# Poly Haul: the whole tool

Ids are the whole-tool spec's (2027-01-01, v2). Older entries: Q-PH in
[SPECIFICATION_QUESTIONS.md](../SPECIFICATION_QUESTIONS.md).

- **PHW-10 (open).** Split on a polygon and then one of its edges: does any order or
  edge give a cut from that edge? A click on an edge does nothing in Split
  (`poly_haul_drag.rs`, 2027-01-02).
- **PHW-11 (open).** Which two sides does Split cut on a polygon with three or five
  sides? An odd number of sides is refused (`poly_haul_modes.rs`, 2027-01-02).
- **PHW-12 (answered 2027-01-02, whole-tool spec v3, section 2).** Ctrl and
  Ctrl+Shift drags in Offset are plain Offset (`poly_haul_drag.rs` `mode_with_keys`).
- **PHW-13 (answered 2027-01-02, same section).** In Tear, Slide and Remove, Shift, Ctrl
  and right drags act like a plain drag. Middle on a point in Tear or Slide cuts the
  polygon in half; on an edge in Remove it does nothing. Middle on an edge in Tear or
  Slide wasn't tried and does nothing here.
- **Q-PH-1932G (open).** Split on a second corner that shares no polygon with the first, or
  is next to it on an edge: here it becomes the first of a new pair.
