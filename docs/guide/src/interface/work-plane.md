<!-- help-ids: Work Plane, Work Plane Settings, operandi.workPlane.alignToScreen, operandi.workPlane.tool, operandi.workPlane.addBookmark, operandi.workPlane.useBookmark, operandi.workPlane.renameBookmark, operandi.workPlane.removeBookmark, operandi.workPlane.alignToGeometry, operandi.workPlane.alignToSelection, operandi.workPlane.alignToView, operandi.workPlane.offsetToSurface, operandi.workPlane.reset, operandi.workPlane.walk, operandi.workPlane.rotate, operandi.workPlane.offset, operandi.workPlane.edit, operandi.workPlane.matchPosition, operandi.workPlane.matchRotation, operandi.workPlane.matchItemPosition, operandi.workPlane.matchItemRotation, operandi.workPlane.matchCenterPosition, operandi.workPlane.matchCenterRotation, operandi.workPlane.matchPivotPosition, operandi.workPlane.matchPivotRotation ; template: concept ; since: 0.1.0 -->
# Work Plane

The work plane is the flat surface you draw on: new shapes and new points
land on it. Leave it alone and it picks a side for you; fix it when you
want to build on a wall, a roof or any slanted polygon.

## Automatic or fixed

- **Automatic** is how it starts. The plane turns to the side that faces
  your view most: the ground when you look down, an upright plane when you
  look from the side. The **Work Plane** button in the
  [Mode bar](window.md) is grey.
- **Fixed** means it stays where you put it while you orbit. The button is
  lit and the plane shows its own grid. A fixed plane is saved with the
  scene.

Each change to the plane is one undo step. The line under the axis marker
in the corner of the view names the plane you are on.

## Build on a slanted polygon

1. Press **3** for **Polygons** and click the polygon.
2. Click **Work Plane** in the **Mode bar**, or press **Shift+Home**. The
   plane lies on the polygon, with its grid along the polygon's longest
   side.
3. Draw a [Cube](../modeling/cube.md) or any other shape. It stands on the
   polygon, tilted with it.
4. Click **Work Plane** again, or press **End**, when you are done. The
   plane goes back to automatic and its grid goes away.

## What the plane lines up with

**Align Work Plane to Selection** (the button, or **Shift+Home**) depends on
what you have selected:

| Selected | Where the plane goes |
| --- | --- |
| One polygon | On the polygon, along its longest side. |
| Several polygons | The middle of them, lined up with the way their edges run. |
| One point | Only the center moves to the point. The tilt stays. |
| Two points, or one edge | Along the line between them, centered on an edge. |
| Three points | Through all three, centered on the first one. |
| Four points or more | The flat plane that fits them best. |
| An item | The item's position and axes. |
| Nothing, in **Vertices**, **Edges** or **Polygons** | The middle of the visible polygons, lined up with their edges. |
| Nothing, in **Items** | Flat on the ground, at the origin. |

## What follows the plane

With a fixed plane:

- **New shapes**: **Position**, size and **Axis** count along the plane's own
  X, Y and Z, from its center. The item itself isn't turned, only its points.
- **Curves and the Pen**: each click of **Curve**, **B-Spline**, **Bezier**,
  **Pen** and **Sketch** lands on the plane, and the point fields count along
  it.
- **Moving, rotating and scaling**: with no **Action Center** or with
  **Automatic**, the handles turn with the plane. See
  [Action Centers](action-centers.md#automatic-axes-follow-the-work-plane).
- **Symmetry**: new shapes mirror across the plane. For points you already
  have, it depends on an option: see
  [where the mirror plane is](action-centers.md#where-the-mirror-plane-is).
- **Grid snapping**: points snap to the plane's grid. See
  [Snapping](snapping.md).

With the plane on automatic, the numbers are world values.

## Keys

| Key | What it does |
| --- | --- |
| **Home** | Align the plane to the surface under the pointer. |
| **Shift+Home** | Align the plane to the selection. |
| **Control+Home** | Align the plane to the view, through the point the camera looks at. |
| **End** | Reset to automatic. |
| **Page Up** / **Page Down** | Move the plane out or in by one grid step. |
| **Shift+Page Up** / **Shift+Page Down** | Turn it 90° about its X or Z axis. |
| **Alt+O** | Move the center to the surface under the pointer and keep the tilt. |
| **Shift+End** | Open **Work Plane Settings**. |
| **Numpad \*** | Show or hide the plane's grid in this view. |

## Work Plane Settings

Option-click or right-click **Work Plane**, or press **Shift+End**. The
panel closes when you click outside it. To keep it open, click the circle at
its top right: it then stays while you work, moves when you drag its top
strip, and comes back the next time you start Operandi. Click the circle
again to close it.

| Row | What it does |
| --- | --- |
| **Reset Work Plane** | Back to the automatic plane. |
| **Align Work Plane to Selection** | Lays the plane on the selection, as the button does. |
| **Rotate Work Plane…** | Asks for one of the plane's own axes and an **Angle**, and turns the plane about its center. The angle counts the opposite way to **Rotation** in **Edit Work Plane**. |
| **Offset Work Plane…** | Asks for one of the plane's own axes and an **Offset**, and moves the plane that far. |
| **Edit Work Plane…** | The center and rotation in world coordinates. The angles apply in Y, X, Z order. Set all six fields to zero to return to automatic. |
| **Work Plane Tool** | Places the plane with handles in the view: see [below](#place-the-plane-by-hand). |
| **Align to Screen** | For drawing freely in space: while the plane is automatic, points you click with the Pen, the curve tools and similar land on a plane facing you, through the plane's center. The grid doesn't turn. The **Work Plane** button shows a star while it's on. |
| **Draw Axes** | Draws the plane's own axes. |
| **Assign Bookmark…** | Names the selected polygons, or the whole mesh with none selected, so you can bring the plane back to them later. **Mode** can also **Remove** a name or **Rename** it. The plane doesn't move. |
| **Use Bookmark** | Pick a name to select its polygons and align the plane to where they are now. |
| **Grid and Work Plane Settings** | Opens [that page of Preferences](../panels/preferences.md#grid-and-work-plane). |
| **Work Plane Opacity** | How strongly the plane's grid draws, from 0% to 100%. It starts at 50%. |

**Rotate**, **Offset** and **Edit** open a small window. The plane moves when
you click **OK**; **Cancel** leaves it where it was. The panel hides while
the window is open, unless you pinned it.

## Place the plane by hand

The **Work Plane Tool** lets you try a place out before you commit to it.

1. Option-click **Work Plane** and click **Work Plane Tool**.
2. Click in the 3D view. The center goes to the point of the current plane
   under the pointer, and the handles appear there. Click or drag again to
   move it.
3. Drag the red or blue square to turn the plane, or the green arrow to
   raise or lower it. You can also type **Center** and **Rotation** in
   [Tool Properties](../panels/tool-properties.md).
4. Untick **Preview**. The work plane goes there and its grid shows.

While **Preview** is ticked nothing in your scene changes, so dropping the
tool (**Q**) leaves nothing behind. Clicking again ticks it again; the plane
you set stays until you untick it once more. While the tool is on, **Undo**
first takes back setting the plane, then your last click. The tool remembers
its last numbers.

## The two grids

The **ground grid** and the **work plane's grid** are separate, and each view
has its own switches for them. Press **O** over a view to open **Viewport
Properties**, and look under **Visibility**:

| Setting | What it does |
| --- | --- |
| **Show Grid** | The ground grid. |
| **Show Work Plane** | The work plane's grid: **Active** (only while the plane is fixed), **Always** or **Never**. |
| **Ground X/Z Axes** | The two axis lines on the ground. They hide with the ground grid. |
| **Actual Plane Badge** | The axis marker in the corner, with the plane's name. |

How far apart the lines are is in
[Preferences](../panels/preferences.md#grid-and-work-plane).

To keep the automatic plane on **XZ**, **XY** or **YZ** while you orbit, pick
it there as **Preferred Plane** and turn on **Lock Preferred Plane**.

## Put an item on the plane

1. Select an edge loop in the 3D view.
2. In **Setup**, click **Work Plane > Align to Selection**.
3. Press **5** for **Items** and select the item to place, such as a locator.
4. In **Setup > Set > Work Plane**, click **To Work Plane Position** to put
   its origin at the loop's center.
5. Click **To Work Plane Rotation** to line up its axes with the plane.
6. Press **End** to return the work plane to automatic.

Each button changes one part of the transform and gives you one undo step.
With several items selected, each matches the same plane. In a component
mode, the buttons match the whole item that owns the selected components.
In [Center or Pivot mode](../modeling/center-pivot.md), they match the
selected frame. With the plane on automatic, they use the world origin and
axes.

The Input Map also offers `operandi.workPlane.matchItemPosition` and
`operandi.workPlane.matchItemRotation` to act on the item selection in any
mode. The `matchCenterPosition` and `matchCenterRotation` commands keep the
points of an independent base mesh in place while moving or turning its
origin. The `matchPivotPosition` and `matchPivotRotation` commands change
the pivot while holding the item in place. Use the `operandi.workPlane.`
prefix when typing these commands.

## Related

- [Action Centers](action-centers.md)
- [Snapping](snapping.md)
- [Centers and Pivots](../modeling/center-pivot.md)
