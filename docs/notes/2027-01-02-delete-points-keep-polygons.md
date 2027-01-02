## What's new

- **Delete** and **Backspace** on a selected point now take out only the point. Its polygons stay, with one corner fewer.

## Build log

- Delete on points follows DEL-01 to DEL-05 and DEL-07 (issue #3306, branch
  delete-points-keep-polygons) and replaces the 2026-11-10 rule that took
  the polygons too. `polygons/polygon_remove.rs` `delete_points`, sharing
  `vertex_commands::take_points_out` with Remove (DEL-06), which now also
  accepts a polygon left flat instead of refusing. Tests:
  `tests/delete_points.rs`. Curves and
  patches weren't measured and behave as before (DEL-Q01). Not hand-checked.
