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
- **PHW-14 (deliberate difference, the maintainer, 2027-01-02).** One off-centre edge
  click was cut at the mirrored place in the reference. Ours always cuts where you click.
- **PHW-5 (answered 2027-01-02, whole-tool spec v4, Tear and Slide 1).** World X/Y plane in
  Perspective and Front. In Top and Right the reference moves the element the wrong way;
  ours follows the pointer on the view's plane: a deliberate difference, the maintainer's
  choice. Revisit if people complain.
- **PHW-25 (open, whole-tool spec v5.1, Tear 1b).** A Tear drag that runs exactly along an
  edge: which of the two polygons tears? Here the one under the press. Nor was a drag that
  turns on the way tried: here the polygon goes by the whole way from the press to the
  pointer, so it can change until the button is up.
- **PHW-15 (open).** Tear and Slide with a turned work plane. They don't look at it.
- **PHW-17 (open).** Remove on the outer corner of an open sheet, which one polygon has:
  today's behaviour stays (the polygon goes). On a border point between two polygons, 15
  points and 8 polygons of 16 and 9 are read as: the point goes and its two join.
- **PHW-16 (open).** An edge, then a polygon that has it with an odd number of sides: which
  side is opposite? That polygon gets its plain cut in half (`side_to_split`).
- **PHW-18 (open).** Add Loop: does a middle press do anything (here nothing), and does a
  right drag act like a left one (here it does)? How does the loop follow a drag on an
  edge that goes up the screen (only sideways was tried)? A click on an upright edge of a
  six-sided prism gave no loop in the reference; ours goes round the six sides.
- **PHW-19 (answered 2027-01-02, whole-tool spec v7, Duplicate).** Slide with Duplicate on
  a point: the polygon the drag heads into on screen becomes one triangle from each of its
  sides to the copy, wherever the copy ends up. On a six-sided prism the reference once took
  a side seen edge-on, which reads as a fault; ours takes one that faces the view. On an edge
  the reference gives the copy's end to only one of the two polygons beside it, which leaves
  three open edges. Ours gives it to both: a deliberate difference, so the mesh stays closed.
- **PHW-26 (open).** Bevel with Segments on an edge was measured on a flat surface only: the
  rows are evenly spaced. Where the surface bends at the edge ours rounds it, as Edge
  Bevel does.
- **PHW-20 (open).** Scale's two handles scale a polygon along one direction: which
  directions on a polygon that doesn't face straight up? Not built.
- **PHW-21 (partly answered 2027-01-02, whole-tool spec v5.4).** Joining two walls that
  face each other across a gap: pulled into the other, exactly touching it, and pushed back
  into its own block. Exactly touching leaves two loose points in the reference (12 points,
  ours 10): a deliberate difference, they belong to no polygon. Open, and not joined here: a
  wall out through its own open back, a separate block, several polygons at once, a leaning
  polygon in the way, a falloff. Extrude pushed into a plain box, with no gap beside it, also
  stays as it was (`poly_haul_join.rs`).
- **PHW-2 (open).** The setting for Push Angle Limit waits for why 45 degrees slides the
  corners and 15 doesn't; it is fixed at 1 degree, the default.
- **PHW-4 (open).** Falloff Mode waits for how Group and Polygon differ on several
  polygons; hauls go by Vertex.
- **PHW-1 (open).** Typing an amount after a drag reshapes the last haul here, as Offset
  always did.
- **Q-PH-1932G (open).** Split on a second corner that shares no polygon with the first, or
  is next to it on an edge: here it becomes the first of a new pair.
