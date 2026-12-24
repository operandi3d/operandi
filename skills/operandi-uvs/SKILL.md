---
name: operandi-uvs
description: Give models in Operandi clean UVs for texturing or painting, on parts built with Mesh Stack steps, without freezing them. Use for any UV, unwrap, seam, packing, texel density or "ready for texturing" request in Operandi, together with operandi-basics.
---

# UVs in Operandi

`status: ok` says nothing about UVs. Unwrap, pack and atlas all answer `ok` on a layout that is torn to bits, overlapping or outside the square. Measure and look, every time.

## The quick way

The helper adds live steps: cut seams, unwrap, close up again, straighten and turn the pieces, pack. Parts keep their own Mesh Stack, and the UVs follow later edits. Use this skill's real folder:

```python
HERE = "/full/path/to/operandi-uvs/scripts"
exec(open(HERE + "/uv.py").read())
add_uvs([5, 6, 7], "Can")     # several parts, one shared texture: a new item that shows them all
# add_uvs(5)                  # one part with its own texture: the steps go on that part
test_picture()                # numbered grid on everything, for checking
```

1. Send that with `python_run`. It prints two `pymeshop_set_code` calls. Make both: until then the UVs are rubbish. They approve the skill's own two scripts, [cut_seams.py](scripts/cut_seams.py) and [finish_uvs.py](scripts/finish_uvs.py).
2. Send [scripts/check_uvs.py](scripts/check_uvs.py) with `python_run`, with `SIZE = 2048` (the texture size) and `ITEMS = [ids]` (only the parts that need UVs) as lines above it. Every line must say `ok`.
3. `render` and open the picture. Squares must be square and about the same size on every part, and the numbers readable, not mirrored. Look from the back too: that is where the seams are.
4. Switch the test picture off when you're done, unless it was asked for: `shader_layer_set {layer, enable: false}`, with the number `test_picture` printed. Call it once: each call adds another.

If the check complains:

| It says | Do |
|---|---|
| stretched or mirrored | set `bend` to 90 (more, flatter pieces) |
| overlapping | try `bend` 45, then 90, and keep the one with the fewest: which is better depends on the shape. A handful under 0.1 % of the area that you can't get rid of: look at the places it names, and tell the user |
| far more islands than expected | a script step isn't approved, or the mesh has loose or doubled polygons |
| seams in plain sight | `hide=(x, y, z)`: the direction seams should face. Default is back and below |
| a hard edge you want kept whole | `sharp=100` (degrees; sharper edges are always cut) |
| closer than N pixels | `gap=0.01` (share of the square) |
| still a few overlapping | known weak spot on rings (a plain torus): tell the user which part |
| under 40 % of the square used | one part is much longer or more branched than the rest: look at the picture for torn pieces, try `bend=90` |

Change a setting on the steps you have, without undoing them: `pymeshop_channels {op, set: [{name, value}]}`; `set` must be a list, and `bend` and `sharp` are plain degrees, type `float`. Don't stack a second set of steps on top.

**Finish the shape before anyone paints:** every edit packs the square again, so pieces move and paint already done no longer lines up. Texture the new item, not the hidden parts. Edit the hidden parts, not the new item. The scripts are approved for this computer only: tell the user that a painter on another machine must approve them in Properties, or export the mesh for them. Above about 10,000 polygons they get slow and can hit the 10-second script limit. Then do the parts one at a time, or take a Subdivide step off the part first. Until you do, every call waits for the script again.

## If you work by hand

- **The one-shot commands (`uv.unwrap`, `uv.pack`, `operandi.uv.*`) refuse a part with a Mesh Stack.** Use steps instead: `uv.create.item`, `uv.unwrap.item`, `uvpack.meshop.item`. Freezing also works but ends easy editing, so ask first.
- **Unwrap without seams tears closed shapes into one island per polygon**, and says `ok`. The step has no seam setting: an edge rule on it only picks polygons, and Set Seam doesn't reach it. To cut seams live, put **Edge Split** (`pmodel.splitEdges.item`, with an edge rule) before the unwrap and Vertex Merge after it. A tube also needs one cut along its length, or it folds flat onto itself. The helper does both.
- **`uvpack.meshop.item`: set `bbox: true`.** The exact packer took 6 seconds on a 1,300-polygon can, runs again after each change below it, and once froze the app for minutes. `gaps` 0.2 is about right. It ignores `udim` and every `region` value: each part it packs fills the whole first tile, on top of the others.
- **Several parts, one texture:** `uv.pack` with several items selected packs only the active one, and `region: "byItem"` gives each its own tile. Merge the parts (`pmodel.meshmerge`, with `line` and `curve` false) and pack the result.
- **UV Transform (`uvtransform`) moves points onto another mesh, not UVs.** Without a `target` it does nothing and says `ok`. Transform UV Map (`pmodel.transformMap`) moves and turns them, but has no scale.
- **Modeling steps leave bad UVs.** Edge Bevel and Boolean leave them overlapping or mirrored. Put UV steps last in the stack.
- **One-shot options stick** from call to call, even into a new scene. Send every option each time: `{iter: 100, project: "groupNormal", mode: 0, seam: "selectedEdges", gaps: 0.2, layout: true, name: "Texture"}`. `mode` 0, 1 and 2 differ little on simple shapes.
- On a plain mesh, select the seam edges in **edge mode** before `uv.unwrap`; in item mode it ignores them. A seam map needs `seam: "seamMap"` **and** `seamName: "UV Seam"`; a wrong or missing name cuts nothing, without a word.
- Quick fallback for a plain block: `uv.create.item` with `proj: 6` (cubic), then pack. Never use `proj` 0-2 on a closed shape: ends collapse to nothing.

## What good looks like

- Few pieces, each one a thing a painter can name: wall, floor, grip, plate.
- Seams on sharp edges, or lengthwise along the back or underside of round parts.
- Walls and strips straight, so stripes and labels run true.
- One resolution everywhere, unless a part is seen much closer.
- At least 4 pixels between pieces at 1024, 8 at 2048.

Craft advice adapted in part from two MIT-licensed skill sets; see [../THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
