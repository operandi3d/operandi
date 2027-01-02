<!-- help-ids: select.editSet, select.useSet, select.deleteSet, select.convertGroup, selset.ungroup ; template: concept ; since: 0.1.0 -->
# Selection sets

A selection set saves a selection under a name, so you can get it back later. Each set belongs to one mode: points, edges or polygons.

![The Assign Selection Set dialog over a selected loop](../images/selection-sets.png)

## How to use

1. Select the points, edges or polygons.
2. Click **Assign Selection Set...** on the **Select** tab, type a **Name**
   and click **OK**. A set that already has that name gains the selection.
3. Later, click **Use Selection Set...**, pick the **Set**, and choose a
   **Mode**: **Replace** the selection, **Select** (add the set) or
   **Deselect** (remove it).

**Delete Selection Set...** deletes a set (or, with **All Sets**, every set
of the mode); the geometry itself is never deleted. **Create Selection Set
Group...** collects sets into a named group.

Sets stay with the mesh while you model, and some tools add what they make:

- **[Extrude](../polygon/extrude.md)**: a raised point joins the point sets of
  the point below it. A side joins the polygon sets of the polygon next to it
  that you didn't extrude, or of the extruded polygon at an open border. Old
  edges keep their sets. An edge between two polygons extruded together is
  gone afterwards, so it leaves its sets. With more than one segment, the
  edges between the bottom and the top join the sets of the edge below them.
- **[Spike](../polygon/spike.md)**: the new triangles join the polygon sets of
  the polygon they replace. The tip joins a point set only when every corner
  of the polygon is in it. New edges join no set.

## Related

- [Selection modes](selection-modes.md)
- [Select tab](select-tab.md)
