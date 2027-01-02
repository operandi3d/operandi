<!-- help-ids: uv.relax ; template: tool ; since: 0.1.2 -->
# Relax UVs

Relax smooths UV islands to reduce stretching without moving the mesh in 3D.

## How to use

1. Open a UV view and choose the map to edit.
2. In the UV tab, choose **Relax**.
3. Drag right in the UV view or raise **Iterations** in Tool Properties.
4. Drop the tool to keep the result. Undo restores the map as it was before you started Relax.

## What it relaxes

- **Polygons selected** (Polygons mode): only their UVs relax, including the outline of the selection. Polygons next to them follow at the points they share.
- **Points selected** (Vertices mode): only those points relax.
- **Nothing selected**, or edges selected: the whole map relaxes.

Only the selection of the mode you are in counts. Polygons you selected earlier don't limit Relax while you are in Items mode, for example.

Hidden and locked polygons stay still, except at points they share with polygons that relax. Set **Boundary** to **Locked** to hold the outline of a selected patch. With **Interactive** on, the whole map relaxes whatever is selected.

## Spring

**Spring** pulls the UVs together like a net of springs, so islands shrink as **Iterations** go up. Set **Boundary** to **Locked** to hold each island's outline and relax only the inside.

## Pins and symmetry

| Property | What it does | Default |
| --- | --- | --- |
| **Interactive** | Click a UV point to pin it. Ctrl-click a pin to remove it. With two or more pins, drag one to pull the UVs while the other pins hold them. | Off |
| **Pause** | With **Interactive** on, holds the current result while you place or move pins. Turn it off to solve again. | Off |
| **Save Constraints** | With **Interactive** on, keeps the pins when you drop Relax so you can use them again on the same mesh and map in the open document. | Off |
| **UV Symmetry** | Choose **U** or **V** to mirror the solve across the UV Symmetry line. This is the same setting as the UV view's **UV Symmetry**. | Off |

## Transform handles

Turn on **Show Transform Handles** to adjust the relaxed UVs as a group. Drag inside the box to move. Right-drag a side or corner to scale, or drag the round handle to rotate. Drag the cross to move the pivot.

| Property | What it does | Default |
| --- | --- | --- |
| **Offset U** and **V** | Move the result along each axis. | 0 |
| **Scale U** and **V** | Scale the result along each axis. | 100% |
| **Pivot U** and **V** | Position the centre for rotation and typed scaling. | 0.5, 0.5 |
| **Angle** | Turn the result counter-clockwise around the pivot. | 0° |

Turn off **Show Transform Handles** to hide the box while keeping the adjustment.
