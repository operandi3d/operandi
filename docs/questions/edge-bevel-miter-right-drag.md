# Edge Bevel: Mitering Offset on the right drag

- **MRD-01 (decided, Jason 2027-01-02, a deliberate departure).** DT-12
  measured Mitering Offset on the left drag, up/down, next to Width. People
  added a miter by accident while making a bevel, so it moved to the right
  drag, up/down. The left drag is Width only. The right drag still changes
  Segments sideways (DT-04), and one drag changes only the value it starts
  towards. DT-04's "up/down does nothing" no longer holds for Edge Bevel.
  Speed (DT-03, 0.28 of the pointer), the Mitering arrow and the field are
  unchanged. Polygon Bevel has no mitering: its left up/down drag is Shift
  and stays.
- **MRD-02 (decided, Jason 2027-01-02, a deliberate departure).** The Edge
  Chamfer step in the Mesh Stack follows: Mitering moved from the left
  up/down drag (MSH-10) to the right up/down drag. Speed is unchanged.
