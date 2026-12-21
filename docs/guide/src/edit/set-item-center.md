<!-- help-ids: item.centerTo ; template: tool ; since: 0.1.0 -->
# Set Item Center

**Edit > Set Item Center** moves or turns the center of the selected meshes without moving their geometry. Unlike the other center edits, it also works on a mesh that has instances: the instances move with the center so they still show the mesh where it was.

1. Select the meshes.
2. Choose an entry in **Edit > Set Item Center**.

Each entry is one undo step. The center keeps its scale.

| Entry | Where the center goes |
|---|---|
| **Aligned to Selection** | onto the selected vertices, edges or polygons, turned to them (as **Align Work Plane** fits them) |
| **Position to Selection** | the same place, without turning |
| **Rotation to Selection** | turned to the selection, without moving |
| **Aligned to Item** | onto the center of the item you picked last |
| **Position to Item** | to that item's center, without turning |
| **Rotation to Item** | turned to that item's axes, without moving |
| **Aligned to World Origin** | to the world origin, with the world axes |
| **Position to World Origin** | to the world origin, without turning |
| **Position to Bounding Box Top**, **Center**, **Bottom** | to that point of the mesh's bounding box in the world |

- **To Selection** in **Vertices**, **Edges** or **Polygons** mode uses the active mesh's selected elements. In **Items** mode each selected mesh is fitted to all its own polygons.
- **To Item**: select the meshes first, then pick the target item last.
- Instances, empty meshes and meshes with a Mesh Stack, multiresolution levels or a Solid Sketch are left out.

## Commands

| Command | What it does |
|---|---|
| `item.centerTo [to:selection\|item\|world\|top\|center\|bottom] [position:false] [rotation:false] [keepInstances:false]` | **Set Item Center**; `keepInstances:false` refuses a mesh that has instances instead of moving them |

## Related

- [Centers and Pivots](../modeling/center-pivot.md)
- [Center](center.md)
