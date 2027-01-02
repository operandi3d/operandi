## What's new

- Extrude and Spike work on a mesh that has point or polygon selection sets,
  or weight, color and morph maps, and new geometry joins the right sets.

## Build log

- Extrude: raised points take their base point's sets and map values; sides
  take the sets of the polygon next to them (EXS-01 to EXS-12).
- Spike: the triangles take their polygon's sets, the tip joins a point set
  only when every corner is in it, and gets the average weight, a missing one
  counting as 0 (EXS-20 to EXS-25).
- An edge that goes up with its polygons now leaves its selection sets
  (EXS-08). Boolean seams, UV seams and hard edges still go along.
- Spike failed after extruding a mesh with a weight map: its corner values
  weren't rebuilt.
- Still refused: other typed maps and values on single polygon corners
  ([questions](../questions/extrude-selection-sets.md)).
- Tests: `selection_set_extrude.rs`.
