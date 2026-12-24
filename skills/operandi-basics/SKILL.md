---
name: operandi-basics
description: Model in Operandi through its MCP bridge. Use before building or changing anything in Operandi, to choose between Mesh Stack steps and direct tools, set up falloffs and Action Centers, avoid the bridge's traps, and check the finished model. Load it first; other Operandi skills build on it.
---

# Operandi basics

Operandi is a polygon modeler with editable Mesh Stacks. You drive it with MCP tools: metres, radians, fractions 0-1, Y up. `command_help {command}` explains any `command_run` command. If a name's meaning isn't clear, look it up or try it and `undo`. Never guess.

## Before you build

1. `scene_info`. If you were asked to change this scene, keep its steps and change only what was asked. If it holds work nobody mentioned, stop and ask. Otherwise start with `scene_new`.
2. Write a part list with real sizes in millimetres: overall height, width and depth, then each part's size, position and what it touches. Get the big ratios right before any detail.
3. One mesh item per real part, named (`mesh.new {name}`; rename with `item.name`). Parts that join must overlap by a few millimetres, never just meet.

## Mesh Stack first

A stack is a list of steps on one mesh item. Each step stays editable, so prefer it to direct tools, and to writing finished geometry from a script. Use `setData` for outlines, paths and shapes no step can make.

- Add: `command_run meshop.create {type}` puts a step on top of the active item's stack. `command_help meshop.create` lists the types.
- Read: `item_get` gives each step's address (`op:<item>:<step>`), value names and status. Set: `meshop_set {op, values}`.
- Steps run bottom to top: shape, cuts, bevels, copies.
- Direct tools (`tool_run`, `primitive_add`) edit only the Base Mesh under the stack. To hand-edit a result, `mesh.freeze` it first; that ends the editable steps.

**Limit a step to part of the mesh** with a rule: right after making the step, `selop.create {type}`, then `selop.edit {index: 0, values}`. With no rule a step works on everything. Rules use **degrees**. The bridge doesn't list these types, so here are the useful ones:

| Type | Picks | Values |
|---|---|---|
| `operandi.edgeAngle.selop` | sharp edges | `min` 30, `max` 180, `convex`, `concave` |
| `operandi.normal.selop` | polygons facing a direction | `x y z` (0 1 0), `min` 0, `max` 45 |
| `previous.selop` | what an earlier step made | `source` (that step's number), `name`: `front` or `sides` for bevels |
| `operandi.border.selop` | open edges | none |

A rule that picks nothing leaves the mesh unchanged and still says `ok`, so confirm the polygon count changed. "Facing up" also picks rims made by earlier steps: for a recess, inset with the normal rule, then push down with `previous.selop` `front`.

## Recipes that work

- **Box with soft edges:** `prim.cube.item`, `radius` rounds it in one step. `sizeX/Y/Z` are full lengths.
- **Disc or post:** `prim.cylinder.item`. Its `sizeX/Y/Z` are **half** sizes. Use 48 or more `sides` for anything large in the picture.
- **Turned part** (bowl, bottle, knob, lid): draw half the outline as one line with `operandi.mesh.setData {item, points, polygons: [[0,1,2...]], kinds: ["line"]}`, x = radius, y = height, then `radial.sweep.item`. For a hollow part run the outline down the outside, over the rim and back up the inside, so the wall has thickness. Put 3 or more points round each corner that should look soft. A ring that never touches the axis needs `kinds: ["closed_line"]`; repeating the first point in a `line` leaves open edges. The sweep turns round Y; `axis` alone changes nothing, set `vecX/vecY/vecZ` too. It drops the line's material, so add the colour step after it. To resize a turned part later, send new outline points with `setData {item, points}`: the steps stay.
- **Handle, pipe, wire:** `primitive_add tube {points, radius, sides, segments}` gives a smooth capped tube through the points. To keep it editable: a `kinds: ["curve"]` line, then `curve.sweep` with `size` (the diameter), `capMode: 3`, `flip: true` and more `steps` for a long curve (12 looks angular). Without `flip` the tube comes out inside out. It keeps one thickness and takes no falloff, so a tapering tube (spout, horn) has to be built as rings of points with `setData`, or as a turned part if it is straight.
- **Taper:** see Falloffs.
- **Hole or cut:** make the cutter as its own item, add `boolean.meshop.item` to the part with `driver: <cutter id>`, `mode: 2` (0 union, 1 intersect, 2 subtract), then hide the cutter with `item.visibility`. If the part passes through itself the cut does nothing; only `item_get` or the checker says so.
- **Copies round a centre:** build one part and place it with `item.transform`. Make a new item with `pmodel.meshmerge {sources: [id]}` and `radial.array.item {sides: count}`, then hide the source. The count includes the original.
- **Edge softening:** `edge.bevel.item` + `operandi.edgeAngle.selop`, `segments` 3, `inset` as the real thing would have (1-3 mm on hand-held things, more on furniture). Keep `inset` under half the thinnest side: a wider bevel turns the mesh through itself and still says `ok`.
- **Colour:** `pmodel.materialTag.item {materialName}` as the top step (cut faces otherwise keep the cutter's colour), then `material_set {material: <same name>, ...}`.

## Falloffs

A falloff sets how strongly a step or tool acts across space.

- On a step: `meshop.falloffAdd {type: "linear"}` fits one to the active step (its id: the new "Linear Falloff" in `scene_info`). On a primitive it is full size at the top and **shrinks to a point** at the bottom until you set `falloffScale` on the primitive (0.6 = the thin end is 60 %). Turn it round with `meshop.falloffLinkSet {falloff: <id>, invert: true}`. Give the primitive several `segments` for a curved profile.
- On a direct tool: `tool_run` takes `falloffs: [{type: "linear", start, end}]`. Full strength is at `start`, none at `end`. `TransformRotate` with a linear falloff bends a part; give it 8 or more segments first.

## Action Centers

An Action Center is the point and axes that Move, Rotate and Scale work from. Pass it per call: `tool_run {tool, params, action_center: {mode}}`.

- Default: the middle of the selection's box, world axes.
- `{mode: "element", center: [x,y,z]}`: about an exact point, such as a hinge or a joint.
- `local`: each separate piece about its own middle. `origin`: about the world origin.

For a whole part, `item.transform` is simpler. It turns about the item's own origin, so build the part with its joint at 0,0,0.

## Check your work

Numbers first, then pictures. Do both after every part, not only at the end.

1. Send [scripts/check_scene.py](scripts/check_scene.py) as `python_run {code}`. It reads the finished meshes and reports sizes, height above the floor, failed steps, inside-out pieces, open edges, bevels wider than their part and pieces that touch nothing. Fix every line, or be able to say why it is right.
2. Look: `view_set {view}`, then `app_command {line: "viewport.fit"}`, then `viewport_capture`. Use front, right and top for proportions and gaps, perspective for the shape. Ask of each picture: would someone name this object from its outline? Does every part meet its neighbour? Is anything thinner, sharper or more faceted than the real thing?
3. Finish with `render` from a three-quarter view. Aim the camera, target T, distance d, turn y, tilt p: position `T + d*(sin y*cos p, sin p, cos y*cos p)`, rotation `[-p, y, 0]`.
4. Fix the worst thing you see, then look again. Two rounds at least. Then `scene_save`.

## Don't trust these

- Counts in the edit answers and `scene_info` are the Base Mesh's, so a stack-only part reads 0 polygons. For the real mesh use `mesh_get {evaluated: true}` or the checker.
- `scene_info` `bounds` and `viewport_capture` `frame_item` are missing or wrong for stack parts that aren't the active mesh in polygon mode. Use the checker and `viewport.fit`.
- Give `render` and `viewport_capture` absolute paths. A relative one is saved in the app's own folder.
- `command_help` doesn't know Mesh Stack step types. Add the step and read its values with `item_get`.
- Instances ignore the source's Mesh Stack and show only its Base Mesh. Use `pmodel.meshmerge` for copies.
- Status `ok` means a step ran, not that the result is good.

Craft advice adapted in part from two MIT-licensed skill sets; see [../THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
