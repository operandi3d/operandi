<!-- help-ids: Edge Split, edge.split, Split Normals, edge.splitNormals, hardedge.set, hardedge.select, Vertex Normal Tools... ; template: tool ; since: 0.1.0 -->
# Split, Split Normals and Vertex Normal Tools

Commands that separate the mesh, or its shading, along edges.

## The commands

| Button | What it does |
|---|---|
| **Split...** | Cuts the mesh apart along the selected edges, so each side gets its own points. |
| **Split Normals** | Makes the selected edges shade sharp without cutting the mesh. |
| **Vertex Normal Tools** | Opens the Vertex Normal Tools palette: hard edges and the vertex normal map. |

## Gap and Cap Sections

Split has two settings:

| Setting | What it does |
|---|---|
| **Cap Sections** | Closes each side of the cut with a polygon. Works when the selected edges make a closed loop; other cuts stay open. |
| **Gap** | Opens the cut by this distance. Each side moves back by half of it. |

**Split...** opens a dialog with both. Choose **OK** to cut, or **Cancel** to
leave the mesh as it was. The dialog remembers your last values.

You can also set them in two other places:

- In the [Mesh Stack](../panels/mesh-stack-tool-steps.md), add an **Edge Split** step and
  set them in its properties. You can change them at any time.
- As a typed command, for example `edge.split caps:true gap:10mm`.

Points move along the edges beside the cut, so on slanted edges, and on the
outside of a corner, the opening isn't the same width everywhere. A point
stops when it reaches the end of the edge it moves along.

After Split nothing stays selected.

## Hard edges

Mark an edge as hard and smooth shading breaks there, in the views, in
renders and in exports that carry normals. The mesh isn't cut and needs no
vertex normal map. Only the edges you pick change; the rest of the mesh keeps
its look.

Open the **Game** tool set and find **Hard Edges**, or open **Vertex Normal
Tools** and use its **Smoothing** tab:

- **Harden** marks edges as hard. **Soften** makes them soft again.
- **Select Hard** and **Select Soft** select the edges that are marked, or all
  the others.
- **Convert to Hard Edges** marks every edge where the shading already breaks.

Right-click (or hold) **Harden** or **Soften** to choose which edges change:

| Choice | Edges |
|---|---|
| **Automatic** | Follows the selection mode: **Vertices**, **Edges** or **Polygons** below. In **Items** mode, every edge. |
| **Vertices** | Every edge that touches a selected point. |
| **Edges** | The selected edges. With polygons selected, their outline. |
| **Endpoints** | Only edges with both end points selected. With polygons selected, their outline and the edges inside. |
| **Polygons** | **Harden** marks the outline of the selected polygons, and the edges inside go soft. **Soften** softens both. |
| **Polygon Boundary** | The outline of the selected polygons and nothing else. |
| **by Angle** | **Harden** takes edges folded more than **Angle**, **Soften** takes edges folded less. Only the selected edges, if you have some. |
| **UV Boundary** | **Harden** takes the borders of the UV islands, **Soften** takes the edges that aren't one. |
| **Harden Edges, Soften Others** | The selected edges go hard and every other edge goes soft. |

With nothing selected, most of these take every edge. **Polygons** counts every
polygon then, so all edges go soft except the open border, and **Polygon
Boundary** does nothing. The open border of a mesh never counts as an outline.
With several meshes selected, each one uses its own selection.

**Angle** starts at 40° and is the same setting as **Angle** under **Options**
in **Vertex Normal Tools**.

The commands are `hardedge.set` (`hardedge.set soft` to soften) and
`hardedge.select`. Add `mode:`, `clear:true` and `angle:` to choose as above.

- One hard edge in the middle of a surface looks the same as before at both
  its ends, because the shading blends round the other side. Mark a line of
  edges, or a closed loop, to see a clear break.
- A vertex normal map wins. While the mesh has one, hard edges don't change
  how it looks. **Toggle Vertex Normal Maps** takes the map off.
- Subdivision surfaces ignore hard edges. Freezing keeps them, on the smaller
  edges.
- To shade as if there were none, turn off **Crease by Hard Edges** under
  **Smoothing** in **Properties**.

**Recalculate Vertex Normals** is different: it rebuilds the normal map of the
whole mesh, whatever is selected, and smooths everywhere except across hard
edges. Harden the edges you want to keep crisp first.

## Related

- [Edge tab](index.md)
- [Selection: loops and rings](../selection/loops.md)
