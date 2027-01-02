# Bridge with a profile

Rules BRP-01..11, measured 2027-01-02 for #3276 (`edges/bridge/bridge_profile.rs`).
Everything open here is refused with a reason, unless it says otherwise.

- **BRP-Q01 (open).** A profile whose two ends aren't level: numbers exist,
  no rule. The panel leaves those profiles out of its list.
- **BRP-Q02 (open).** Twist with a profile: numbers exist, no rule.
- **BRP-Q03 (open).** Edges: runs that bend, loops, lines without polygons, and
  polygons level with the bridge (which way is inward?).
- **BRP-Q04 (open).** A falloff, a curve, or sides with different numbers of
  points, each with a profile.
- **BRP-Q05 (open).** Segments above twice the profile's stretches. Operandi
  splits them all once more, again from the start (BRP-02 was tried up to 5
  for a profile of 3).
- **BRP-Q06 (open).** Keep Aspect off between edges. Operandi uses BRP-05 as
  for polygons.
- **BRP-Q07 (open).** Make UVs with a profile (Make UVs isn't built).
