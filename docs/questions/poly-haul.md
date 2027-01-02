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
- **PHW-17 (answered 2027-01-02, whole-tool spec v7, Remove).** On the outer corner of an open
  sheet, which one polygon has, the corner goes and the polygon keeps its other three. On a
  border point between two polygons the point goes and its two join. A triangle's corner
  wasn't tried: the triangle goes.
- **PHW-16 (answered 2027-01-02, v7, Split 4).** An edge, then a polygon that has it with an odd
  number of sides: the cut goes to the side half the number of sides on, rounded down,
  anticlockwise from the clicked one.
- **PHW-18 (partly answered 2027-01-02, v7, Add Loop 2).** A middle press makes no loop and a
  right drag acts like a left one. Only sideways counts, and on the one upright edge that was
  tried a drag to the right went to its lower end, so that's the rule here for edges that
  stand upright on screen (`UPRIGHT`). Open: which end in general. A click on an upright edge
  of a six-sided prism gave no loop in the reference; ours goes round the six sides.
- **PHW-19 (answered 2027-01-02, whole-tool spec v7, Duplicate).** Slide with Duplicate on
  a point: the polygon the drag heads into on screen becomes one triangle from each of its
  sides to the copy, wherever the copy ends up. On a six-sided prism the reference once took
  a side seen edge-on, which reads as a fault; ours takes one that faces the view. On an edge
  the reference gives the copy's end to only one of the two polygons beside it, which leaves
  three open edges. Ours gives it to both: a deliberate difference, so the mesh stays closed.
- **PHW-26 (answered 2027-01-02, v7, Bevel 3).** Bevel with Segments on an edge where the
  surface bends: the rows lie on an arc that touches both sides, at equal angles, as ours did.
- **PHW-22 (answered 2027-01-02, v7, Offset 1).** Only the part of a drag along the polygon's
  normal on screen counts. Where the normal points at the view, up or down raises it.
- **PHW-23 (answered 2027-01-02, v7, Bevel 6a).** The same for Bevel on an edge or point, with
  the mean of the polygons' directions there, at a third of the pace.
- **PHW-8 (partly answered 2027-01-02, v7, Offset 5).** Snap at Edge End takes hold 23 to 25
  points of drag before the sides end, and holds past it. Ours: 24. One viewing angle was
  tried, so whether it counts the drag or the distance seen on screen is open. Ours snaps only
  inward and only where every side runs along with the polygon; squares cut into thirds went
  through in the reference too.
- **PHW-6 (deliberate difference, the maintainer's side, 2027-01-02).** With symmetry, the
  reference's Offset joins flat squares that lie on the middle line into one polygon. Ours
  keeps them separate. The shape is the same.
- **PHW-20 (partly answered 2027-01-02, v7, Scale 2).** Scale's two handles run along world X
  and Z on a polygon that faces up, and X and Y on one that faces front. Open: a polygon that
  leans. Not built yet.
- **PHW-21 (partly answered 2027-01-02, v7, Joining).** Facing walls, a separate block or wall,
  several polygons, and pushing out through the back or the rim all join. Where the reference
  leaves open edges (a rim square, neighbors or opposite corners pushed through, a block that
  exactly touches a wall) ours comes out closed: the maintainer's choice. Open, and not joined
  here: a leaning wall of the same solid in the way, and a falloff (`poly_haul_join.rs`).
- **PHW-2 (open).** The setting for Push Angle Limit waits for why 45 degrees slides the
  corners and 15 doesn't; it is fixed at 1 degree, the default.
- **PHW-4 (answered 2027-01-02, v7, section 6).** Falloff Mode: Vertex, Polygon and Group. Only
  Extrude was measured; Offset uses the same shares here.
- **PHW-1 (open).** Typing an amount after a drag reshapes the last haul here, as Offset
  always did.
- **Q-PH-1932G (open).** Split on a second corner that shares no polygon with the first, or
  is next to it on an edge: here it becomes the first of a new pair.
