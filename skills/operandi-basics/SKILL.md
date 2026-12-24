---
name: operandi-basics
description: Traps and checks for modeling in Operandi through its MCP bridge. Use before building or changing anything in Operandi. Load it first; other Operandi skills build on it.
---

# Operandi basics

You drive Operandi with MCP tools: metres, radians, fractions 0-1, Y up. This skill lists what the bridge doesn't tell you, or tells you wrongly. If a name's meaning isn't clear, look it up with `command_help {command}`, or try it and `undo`. Never guess.

Written for test builds from 94f552910 (24 December 2026) on. Older builds have more traps than this list.

## Working rules

- `scene_info` first. If you were asked to change this scene, keep its steps and change only what was asked. If it holds work nobody mentioned, stop and ask. Otherwise start with `scene_new {empty_mesh: false}`, which leaves out the empty starting mesh; add `discard: true` to start over from your own unsaved work.
- Write a part list with real sizes first. One named mesh item per real part. Parts that join overlap by a few millimetres.
- Build with Mesh Stack steps (`meshop.create`, then `meshop_set`), so the model stays editable. Steps run bottom to top. Use `operandi.mesh.setData` for outlines, paths and shapes no step can make, not for finished geometry.
- To resize a turned part later, send new outline points with `setData {item, points}`. The steps stay.

## Mesh Stack traps

- Status `ok` means a step ran, not that the result is good.
- `command_help {command: "<step type>"}` lists a step's values, units and defaults. `command_help meshop.create` lists the types.
- **Sizes:** `prim.cube.item` `sizeX/Y/Z` are full lengths, `prim.cylinder.item`'s are **half**. `curve.sweep` `size` is the diameter.
- **`radial.sweep.item`** drops the outline's material, so add the colour step after it. It turns round Y; set `axis` for another direction. A ring that never touches the axis needs `kinds: ["closed_line"]`; a `line` that repeats its first point leaves open edges.
- **`curve.sweep`**: `capMode: 3` closes the ends; use more than the default 12 `steps` for a long curve. For a spout or horn, `scale` takes keys along the curve: `[{at: 0, out: 1}, {at: 1, out: 0.5}]`.
- **`edge.bevel.item`** wider than half the thinnest side turns the mesh through itself and still says `ok`.
- **`boolean.meshop.item`:** `driver` is the cutter's id; `mode` 0 union, 1 intersect, 2 subtract. If the part passes through itself, nothing is cut and only `item_get` says so. Cut faces keep the cutter's colour, so put `pmodel.materialTag.item` on top. Hide the cutter with `item.visibility`.
- **Copies:** `put_items` with `instance_of` for an exact repeat, `pmodel.meshmerge {sources: [id]}` in a new item for a copy that gets steps of its own. `radial.array.item` `sides` counts the original too.

**Limit a step to part of the mesh:** right after making it, `selop.create {type}`, then `selop.edit {index: 0, values}`. `command_help selop.create` lists them all; their angles are in **degrees**:

| Type | Picks | Values |
|---|---|---|
| `operandi.edgeAngle.selop` | sharp edges | `min` 30, `max` 180, `convex`, `concave` |
| `operandi.normal.selop` | polygons facing a direction | `x y z` (0 1 0), `min` 0, `max` 45 |
| `previous.selop` | what an earlier step made | `source` (that step's number), `name`: `front` or `sides` for bevels |
| `operandi.border.selop` | open edges | none |

A rule that picks nothing still says `ok`, so confirm the polygon count changed. "Facing up" also picks rims made by earlier steps: for a recess, inset with the normal rule, then push down with `previous.selop` `front`.

## Falloffs and Action Centers

- On a step: `meshop.falloffAdd {type: "linear"}`. A primitive then **shrinks to a point** at the bottom until you set its `falloffScale` (0.6 = the thin end is 60 %). Turn it round with `meshop.falloffLinkSet {falloff: <id>, invert: true}`. Not every step takes one.
- On a direct tool: `tool_run` takes `falloffs: [{type: "linear", start, end}]`, full strength at `start`, none at `end`.
- `tool_run` also takes `action_center: {mode}`, the point and axes to work from. `{mode: "element", center: [x,y,z]}` is an exact point such as a hinge; `local` is each piece about its own middle; `origin` is the world origin. The default is the middle of the selection's box.

## Check your work

Numbers first, then pictures, after every part.

1. Send [scripts/check_scene.py](scripts/check_scene.py) as `python_run {code}`. It reads the finished meshes and reports sizes, failed steps, inside-out pieces, open edges, folded bevels and pieces that touch nothing. Fix every line, or be able to say why it is right.
2. Look with `render`, not only `viewport_capture`, whose wireframe makes dense metal parts look black. Give absolute paths; a relative one is saved in the app's own folder. Aim the camera, target T, distance d, turn y, tilt p: position `T + d*(sin y*cos p, sin p, cos y*cos p)`, rotation `[-p, y, 0]`.
3. Fix the worst thing you see and look again, two rounds at least. Then `scene_save`.

`mesh_check` reads only the Base Mesh of a stack part, so its verdict there means nothing. `scene_info` `evaluated` and `bounds` do count the steps, but `faces` and `vertices` don't. Use the checker or `mesh_get {evaluated: true}`.

Craft advice adapted in part from two MIT-licensed skill sets; see [../THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
