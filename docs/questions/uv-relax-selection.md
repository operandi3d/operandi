# UV Relax and the selection

Rules URS-01..12, measured 2027-01-02 for #3325.

- **URS-Q01 (open).** Do pins (Interactive) keep to the selected polygons or
  points? Until it's measured, Interactive relaxes the whole map, as before
  (`uv_relax/area.rs`, 2027-01-02).
- **URS-Q02 (open).** With Ignore Edge Selection off and an edge selected,
  two measurements disagree: everything held still, or only the islands with
  a selected edge. Operandi holds those islands, as before
  (`uv_relax.rs`, `held_islands`, 2027-01-02).
- **URS-Q03 (open).** Do selected points relax with their unselected
  neighbours held, or does the whole map relax and only the selected points
  take the result? Operandi holds the neighbours (`uv_relax.rs`,
  `Passes::pinned`, 2027-01-02).
