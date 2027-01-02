# Poly Haul: the whole tool

Ids are the whole-tool spec's (2027-01-01, v2). Older entries: Q-PH in
[SPECIFICATION_QUESTIONS.md](../SPECIFICATION_QUESTIONS.md).

- **PHW-10 (answered 2027-01-02, whole-tool spec v3, Split 4 and 5).** An edge, then a
  polygon that has it: one cut from the clicked place to the opposite side. The other
  order, an edge alone, or two edges: nothing.
- **PHW-11 (answered 2027-01-02, Split 2).** The first side and side number 1 + half the
  number of sides, rounded down.
- **PHW-12 (answered 2027-01-02, whole-tool spec v3, section 2).** Ctrl and
  Ctrl+Shift drags in Offset are plain Offset (`poly_haul_drag.rs` `mode_with_keys`).
- **PHW-13 (answered 2027-01-02, same section).** In Tear, Slide and Remove, Shift, Ctrl
  and right drags act like a plain drag. Middle on a point in Tear or Slide cuts the
  polygon in half; on an edge in Remove it does nothing. Middle on an edge in Tear or
  Slide wasn't tried and does nothing here.
- **PHW-14 (waits on the maintainer).** One off-centre edge click was cut at the mirrored
  place in the reference. Ours always cuts where you click.
- **PHW-16 (open).** An edge, then a polygon that has it with an odd number of sides: which
  side is opposite? That polygon gets its plain cut in half (`side_to_split`).
- **Q-PH-1932G (open).** Split on a second corner that shares no polygon with the first, or
  is next to it on an edge: here it becomes the first of a new pair.
