<!-- help-ids: Chamfer Edit, Poly Haul, Sketch Extrude ; template: tool ; since: 0.1.0 -->
# Chamfer Edit, Poly Haul and Sketch Extrude

Three more interactive polygon tools.

## The tools

| Tool | Key | What it does |
|---|---|---|
| **Chamfer Edit** |  | Edits an existing chamfer or bevel: its width and rounding. |
| **Poly Haul** |  | Pull, bevel, scale, split, remove, tear or slide whatever is under the pointer. |
| **Sketch Extrude** | **Alt+B** | Draw a stroke in the view; the selected polygons extrude along it. |

## Using Chamfer Edit

1. Select the polygons of a chamfer or bevel strip (or the two polygons on
   either side of it), in Polygon mode.
2. Pick **Chamfer Edit**. It works under any Action Center setting.
3. Drag anywhere in the viewport: **right** widens the chamfer, **left**
   narrows it. A drag with the right mouse button changes **Segments**,
   and with the middle button **Depth** (how round it is).
4. Or type **Offset**, **Segments** and **Depth** in the tool's panel.

| Option | What it does |
|---|---|
| **Offset** | How far the chamfer's borders move, measured from the sharp corner the chamfer replaced. |
| **Mode** | **Inset** moves the borders by **Offset**. **Width** moves them less, by an amount that depends on the corner's angle. On an even chamfer at a right angle, the chamfer gets wider by exactly **Offset**. |
| **Absolute Size** | **Offset** becomes the size itself instead of a change to it. With **Inset** on an even chamfer, 0.1 m puts both borders 0.1 m from the sharp corner, and 0 closes the chamfer into that corner. |
| **Segments** | How many polygons run across the chamfer. |
| **Source Segments** | How many polygons run across the chamfer you selected. |
| **Depth** | How round the chamfer is: 100 % is an arc, 0 % is flat, and below 0 % it bows inward. |
| **Swap Editing Side** | **Offset** moves the strip's two ends instead of its long borders, and **Segments** cuts it the other way. Works on one strip at a time, with **Source Segments** 1. |

If the chamfer's two sides are different sizes, they keep their proportions:
the larger one changes by the full **Offset** and the smaller one by its
share. The same goes for a ring, such as the one
[Bevel](../modeling/polygon-bevel.md) leaves around a polygon, and for several
chamfers selected together: the border point farthest from its sharp corner
moves by the full **Offset**, and everything else keeps its proportion to it.

With **Absolute Size** on, start by typing an **Offset**: at 0 the chamfer
closes up or gets very narrow.

Narrowing stops before the chamfer would close up; the status line says
so.

A [falloff](../deform/index.md) fades **Offset**: where it is at half
strength, the border moves half as far as it would without it. **Segments**
and **Depth** ignore it.

## Related

- [Polygon tab](index.md)
- [Selection modes](../selection/selection-modes.md)


## Using Sketch Extrude

1. Select the polygons to extrude, in Polygon mode.
2. Press **Alt+B**, or pick **Sketch Extrude**.
3. Drag in the view. The polygons follow your stroke, with a new section
   every **Precision** pixels.
4. Drag again to carry on from the end of the last stroke. Turn the view
   first if the next part goes another way.
5. Press **Q** to drop the tool.

Each stroke is its own undo step. **Esc** takes back only the stroke you
drew last.

## Using Poly Haul

Pick **Poly Haul**, choose a **Mode**, and drag on the mesh. Nothing
needs to be selected: only the point, edge or polygon under the pointer
changes, in any selection mode.

| Mode | Works on | Drag |
|---|---|---|
| **Offset** | a polygon | Drag the way it faces to move it out, the other way to move it in. Sides that meet their neighbor squarely stretch; the others, and sides on an open border, get new walls. |
| **Extrude** | a polygon | The same, with new walls on every side each time. |
| **Bevel** | a polygon, edge or point | On a polygon, right insets and left goes outward; then drag the arrow on it for its height. Drag an edge or point the way it faces to bevel it. |
| **Scale** | a polygon or edge | Right grows it, left shrinks it. |
| **Split** | a polygon, or an edge or corner first | Click a polygon to cut it in half; drag left or right on it to move the cut. To cut from a place on an edge, click there, then click the polygon. To join two corners, click one, then the other. |
| **Add Loop** | an edge | Click it to add a loop all the way round, where you clicked; drag left or right to slide the loop along, also on an upright edge. Each click adds another. |
| **Remove** | a polygon, edge or point | Click it. Removing an edge or point joins the polygons round it. An edge on an open border stays; the outer corner of a flat sheet goes and its polygon keeps the rest. |
| **Tear** | an edge or point | Pulls it loose from its neighbors. On a point that several polygons share, drag toward the polygon you want to tear. |
| **Slide** | an edge or point | Moves a point freely, and an edge along the edges beside it. |

**Tear** and **Slide** follow the pointer. In a flat view such as **Top** or
**Right** they move in that view's plane. In **Perspective** they move up, down
and sideways in the world, never in depth (along **Z**).

Tool Properties shows the settings of the mode you are in:

| Mode | Setting | What it does |
|---|---|---|
| **Offset**, **Extrude** | **Snap at Edge End** | A box, a wall or anything else whose sides all run along with it stops where those sides end when you push it that far in. Turn it off to stop just short of the end. |
| **Offset**, **Extrude** | **Falloff Mode** | What a [falloff](../deform/index.md) moves by its own amount: each corner (**Vertex**), each polygon, which then stays flat (**Polygon**), or neighbors together, flat (**Group**). |
| **Bevel** | **Segments** | Cuts the new sides into this many rows. |
| **Bevel** | **Group** | Raises selected neighbors together, with one outline. Off, each goes on its own. |
| **Bevel** | **Square Corner** | Leaves a small square at each corner of an inset polygon. |
| **Split** | **Spin** | Starts the cut on the next side round, for each step. On a square, **1** cuts it the other way. |
| **Add Loop** | **Both Sides** | Adds a second loop, mirrored about the middle of the edge. |
| **Add Loop** | **Split at the Middle** | Keeps the loop halfway along, wherever you click or drag. |
| **Slide** | **Duplicate** | Leaves the edge or point where it is and slides a copy. At a point, the polygon you drag towards becomes triangles that meet at the copy. |

Push a polygon of a closed object right through to the other side with **Offset** or
**Extrude** and it leaves a clean hole, or a notch at the edge. Push a box in
all the way and it's gone. Pull a wall across a gap into the wall that faces
it, or into a separate object in the same mesh, and the two join into one
solid with nothing left inside. An object with open edges, or a
[falloff](../deform/index.md), gets none of this: the polygons pass through
each other.

You can also type the amount of the last drag there, such as **Offset** or
**Position**.

### Hauling several polygons

Turn on **Select Through** (**;**). Now a click or a drag on the mesh only
selects, and **Shift** adds, without leaving the tool. An arrow stands on the
selected polygons in **Offset**, **Extrude** and **Bevel**: drag it to haul them
all together, with no walls between neighbors.

### Keys and buttons

You don't have to change the mode for the two most common switches:

| Gesture | What it does |
|---|---|
| **Shift**-drag in **Offset** | Extrudes: new walls on every side. |
| Middle-click a polygon in **Offset**, **Extrude**, **Bevel** or **Scale** | Cuts it in half, as a click in **Split** does. |

In **Tear** and **Slide**, a middle-click on a point cuts the polygon there in
half too. A drag with the right mouse button does the same as the left one in
every mode.

A drag that starts off the mesh in **Offset**, **Extrude** or **Scale**
hauls the selected polygons instead.

## Haul again from the current result

With **Poly Haul** active, release the mouse and drag again to haul from
the current result. Each new haul keeps the previous edit as its own undo
step. Changing the **Mode** keeps it too, and the next drag goes on from there.
In **Extrude** mode, dragging the same polygon again adds another step;
in **Offset** mode it just moves further.

While **Poly Haul** is active, the numeric keypad picks its **Mode**:
**0** Offset, **1** Extrude, **2** Split, **3** Add Loop, **4** Scale and **5** Bevel. The
keys only change the mode; drag to use it. Drop the tool and they do their
usual jobs again.

## Poly Haul with a falloff

With a [falloff](../interface/falloffs.md) on, **Extrude**, **Offset** and
**Bevel** go by its strength at each corner: a corner at half strength goes half
as far. On an edge, **Bevel** goes by the strength at each end, and on a point by
the strength there. A corner the falloff doesn't reach stays where it is, and
the sides there close into triangles.

You can pick the falloff before or after you haul, and drag its handles to see
the corners follow. **Scale**, **Split**, **Remove**, **Tear** and **Slide**
work as usual and ignore it.
