---
name: operandi-export
description: Get models out of Operandi so they look right in other programs - game engines, web viewers, Blender, 3D printers. Use for any export, "send me the file", glTF/GLB, FBX, OBJ, USD, STL, 3MF, 3D printing or texture baking request in Operandi, together with operandi-basics.
---

# Exporting from Operandi

A plain export says it worked while smooth parts come out as boxes, wood turns into one flat brown and `.fbx` and `.obj` are all grey. None of that shows inside Operandi. The helper works around it, and leaves the scene as it found it.

```python
exec(open("/full/path/to/operandi-export/scripts/ship.py").read())   # first line of every python_run: nothing is remembered between calls
parts()                      # 1. what would go out, and what a plain export would lose
pack("/full/output/folder")  # 2. plain copies of the finished parts
```

3. If `pack` names a bake, call the two tools it prints: the bake, then `render_status` until `rendering` is false. The bake answers before it is done.
4. `ship("name.glb")`, one line per file, `.stl` included. It writes the file, opens it again and compares it with the scene. Every file must end with `READ BACK: ... every polygon is there`; for a `.glb` it also names the parts that kept UVs. If it doesn't, don't hand it over.
5. `tidy()`, always, also when something failed. It takes back everything the helper did. Then check with `scene_info` that the items are the ones you started with. The title may still say the scene was changed; it wasn't, so don't save it.

- `pack(folder, only=["Clock"], leave=["Stand"])` chooses parts by name or id; a group counts with everything under it. Hidden items and anything called "Studio..." stay behind by themselves. Read what `parts()` says stays behind: is it really not part of the model?
- `pack(folder, smooth=4)` makes round parts finer. Use it for 3D prints, where every flat facet shows. For games leave it out.
- `size=1024` for small web files; 2048 is the default.
- To pack again with other settings, `tidy()` first.

## Which format

| For | Give | What arrives |
|---|---|---|
| Web, games, Blender | `.glb` | Everything: colour, metal, glass, glow, pictures inside the file |
| Apple devices, film tools | `.usdz` | The same |
| 3D printing | `.3mf`, or `.stl` if asked | Shape at true size, upright. `ship` turns `.stl` to millimetres and Z up; a plain export is in metres and lying down |
| A program that takes nothing newer | `.fbx` | Shape and one plain colour per material. No pictures or metal, and glass is solid and hides what is behind it: say so, and send a `.glb` along |
| Old programs | `.obj` | Shape, colour and pictures. Send the `.mtl` and the pictures with it |

If someone asks for a format that can't carry what they want, deliver it, add the one that can, and tell them in one sentence.

## What still gets lost

Tell the person when it applies:

- **Bump** (fine relief such as rubber grain or weave) is lost. Only patterns on colour and shine are baked; one on glow or metal goes out as one even value. `parts()` says which.
- A part whose pattern is baked gets new UVs in the file; `pack` names those that had their own. If a painter needs that layout, `leave` the part out of the pack and say so, or give it a plain material first.
- Lights, cameras and the backdrop stay behind. The other program lights the model its own way, so it won't match the render exactly.
- Parts come out side by side, not inside their group. Each keeps its own centre, so wheels still turn round their axles.
- For printing: glass prints as a solid lid (leave it out with `leave`) and pictures don't print at all; loose parts that don't touch print as separate pieces, and walls thinner than about 1 mm may not print. Look at the sizes `parts()` gives.
- An instance of a part with Mesh Stack steps shows only that part's Base Mesh. `parts()` says so.

## If you export by hand

- `operandi.export_file(path, items=[ids])` answers with notes; `scene.saveAs` drops them. No note is given for smooth parts written as boxes or for lost colours.
- `items` with a group's id writes nothing of what is inside it. List the parts.
- Smooth parts need a `freeze.meshop.item` step on top to reach the file as you see them.
- Give full paths. A relative one is saved somewhere in the app's own folder, without a word.
- Reading a file back into Operandi proves the shape, not the units: it takes the numbers in an `.stl` as metres.
