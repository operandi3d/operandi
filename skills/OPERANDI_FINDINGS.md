# Bugs and missing commands found while writing the skills

Seen in the test build bae6d1db8 (23 December 2026) through the MCP bridge. A title search of the
issue list on the same day found none of these filed; #2227 (Edge Chamfer folds over itself,
status ok) is close to number 3.

## Bugs

1. **`scene_info` bounds are missing or wrong for Mesh Stack parts.** Unless the part is the active mesh in polygon mode, it gives null or the Base Mesh's size (a lathe shows its flat outline). `viewport_capture` with `frame_item` then says "nothing to frame".
2. **Curve Sweep makes inside-out tubes** unless `flip` is on, whichever way the curve runs.
3. **Edge Bevel wider than half the part** turns the mesh through itself and still says `ok`.
4. **A selection rule that picks nothing says `ok`**, and `previous.selop` accepts any `name`, even a wrong one.
5. **`scene_info` calls falloffs and the Environment "mesh"**, and counts only the Base Mesh, so stack-only parts read 0 polygons.
6. **`render` with a relative path says `done`** and saves in the app's own folder without saying where.

7. **Radial Sweep drops the material** of the outline it sweeps, without a warning (five of six test AIs met this).
8. **Radial Sweep's `axis` does nothing by itself**; it still turns round Y until `vecX/vecY/vecZ` are set too.
9. **Instances ignore the source's Mesh Stack** (`put_items` with `instance_of`): an instance of a swept part shows only the flat outline.
10. **`operandi.run("operandi.mesh.setData", kinds=["line"])` fails** in `python_run` with "kinds is a list, one entry per polygon", though it is one. The same call works through `command_run`.

## Missing or hard to find

1. **Curve Sweep can't taper**: no end size and no falloff input. Spouts, horns and branches have to be built point by point.
2. `command_help` doesn't know Mesh Stack step types (`curve.sweep`: "Unknown command"), and selection rule types aren't listed anywhere on the bridge.
3. `item_get` doesn't show which falloffs a step uses.
4. `operandi.mesh.setData` says "Degenerate face 0" without the points or the reason.
5. `tool_run` "Unknown tool" doesn't list the valid names; its description says "Bevel" but the name is `poly.bevel`.
6. No bridge command found to duplicate an item or make an instance (`item.duplicate` and `item.instance` are unknown).
7. Selection rule angles are in degrees, everything else on the bridge is in radians.
8. No way found to move several points by number in one call on a part with a stack; the whole outline has to be sent again.
9. `vert.set` on a stack part says to use Edit Base Mesh but not the command name (`deformer.selectBaseMesh`). Reported by two test runs.
10. `viewport_capture` has no switch to hide wireframe and item markers, so dense metal parts look black. Reported by several test runs.
11. `python_run`'s description leaves out `mesh_set`'s `materials`, `parts`, `kinds`, `uvs` and `creases` (reported by a test run).

## Found while writing the hard surface skill (24 December 2026, same build)

Not checked against the issue list yet.

### Bugs

1. **`mesh_set(points, polygons)` drops Catmull-Clark.** Passing polygons without `kinds` turns a smooth mesh into flat facets, with no warning (three test AIs hit it; one didn't notice). Its help doesn't list the kind name `catmull_clark`, and `mesh_get` calls it `catmullClark`, which `mesh_set` refuses.
2. **Boolean on bent quads says `ok` but tears the surface**, and the next step then fails with "passes through itself". Triangulating before and after each cut avoids it.
3. **MeshBlend says `ok` while its fillet folds over**, when the strip is too wide for the shapes. On coarse boxes it also draws broken joins.
4. **Large curved cut faces from a Boolean draw as stray sheets** in the viewport until triangulated.
5. **Merge Meshes takes a smoothed source at a coarser level** than the source shows (608 polygons instead of 2432), so later cuts come out faceted.
6. **`tool_run` works on the active item without saying which one it was**, so an edit can land on the wrong part.
7. **`view3d.showGrid` and `view3d.showWorkPlane` accept wrong values** with a normal answer.
8. **`render` can keep going after the call times out.** The next call says a render is already running, and an old picture can still be at the path.

### Missing or hard to find

1. No command to move chosen points by an offset, or to put a part back on a surface that has changed.
2. No way to aim a camera or light at an item.
3. `primitive_add` has no `axis` for cylinders and no rotation for any shape.
4. `subdivision_set` can only switch smoothing over, not set it on or off.
5. The Text step can't wrap onto a curved surface, and a missing font leaves an empty mesh.
6. `scene_load` has no `discard`, though `scene_new` has.
7. `mesh_set` answers "Degenerate face 19" without the points or the reason.
8. `viewport_capture` draws the active part's edit cage, which makes smooth parts look faceted.

## Found while writing the UV skill (24 December 2026, build 109315a0f)

A search of the issue list found none of these filed, except where noted. Tried on plain
primitives and on a small watering can of 7 stack parts and 1,300 polygons.

**Fixed since the first list:** bugs 1 and 2 (bounds of stack parts, inside-out sweeps), and missing 1 and 2
(sweep taper, step and rule types in `command_help`).

### Bugs

1. **UV Unwrap with no seams tears closed shapes into one island per polygon** and says `ok` (a sphere gives 288 islands).
2. **The exact Pack UVs step is slow and blocks the app.** About 6 seconds for 128 islands on the can, run again after each change below it. In one session it held the app for minutes, and stopping the caller didn't stop it. With Bounding Box on it takes no time and filled the square as well on the shapes tried.
3. **`uv.pack` with several items selected packs only the active one**, without a word.
4. **UV Relax, Spring, 50 iterations, wrecks a clean cylinder layout**: islands shrink to almost nothing.
5. **`uv.unwrap` with `seam: "seamMap"` and no `seamName`, or a wrong one, cuts nothing** and says nothing. Selected edges are also ignored, silently, in item or polygon mode.
6. **`uv.delete` with nothing selected clears the UVs of the whole mesh.** May be intended; easy to lose work.
7. **Radial Sweep's V option maps every polygon mirrored.**
8. **Edge Bevel and Boolean leave overlapping, mirrored UVs** on a part that had good ones (bevelled cube: 42 of 54 polygons overlap, 20 mirrored). Spec question: what should they do?
9. **Create UV Map, planar, cylindrical or spherical, flattens end caps to nothing** and says `ok`. May be intended.
10. **UV Transform with no target does nothing and says `ok`.** Three of the test AIs took it for a way to scale islands.
11. **`mesh_check` reads only the Base Mesh of a stack part**, though its description says otherwise, and skips parts whose Base Mesh is empty.
12. **`render` with `samples: 64` answers `samples: 48`.** One test AI traced it to the adaptive threshold: at 0 it does 64. The answer should say so.
13. **`pymeshop_channels` ignores `set` when it isn't a list**, silently.
14. **`operandi.uv.export` writes the file but answers "Unknown command"** (already filed, #2221).
15. **The Pack UVs step ignores its tile and region.** `udim`, `region`, `regionX/Y/W/H`, `tileU/V` are accepted and shown, but a cube's UVs stay in the first tile, full size, whatever they are set to. It also makes overlapping parts look placed: one test AI gave ten parts their own regions and reported success, with every part on top of the others.
16. **`uv.pack` into a region spills over its edge** when the pieces don't fit, without saying so (one test run, not repeated).

### Missing or hard to find

1. **No live way to pack several items into one square**, and no way found to pack several items into one tile at all. Nearly every test AI asked for this.
2. **The UV Unwrap step has no seam input.** The Set Seam step doesn't reach it. Edge Split before and Vertex Merge after works, but nothing says so.
3. **Curve Sweep makes no UVs.** Handles, cables and spouts start with nothing.
4. **Transform UV Map has no scale.**
5. `operandi.uv.project` is in the guide but unknown on the bridge.
6. No report of overlap, stretch or resolution over the bridge. We wrote our own checker.
7. `mesh_get`'s help doesn't explain its `uvs` answer; two test AIs concluded UVs can't be read back.
8. `command_help` with no command answers 376 KB, too much for an AI to read.
9. One-shot UV options stay set between calls, even after `scene_new`.
10. A Python Mesh Op runs before its channels can be given values, and a script must be approved again on every computer.

## Found while writing the materials and lighting skill (24 December 2026, build 109315a0f)

Tried on test balls and on two props of our own (a lantern and a table radio). Not checked against
the issue list. "Test AIs" are the ones that dressed those props through the bridge.

### Bugs

1. **`put_items` with `item` and `material` does nothing** to a part that already exists, and answers as if it had worked. The part keeps its old material.
2. **Glass is invisible by default.** A new material's Refractive Index is 1, so `transparent_amount: 1` makes the part vanish from the render, without a word. Every AI has to know to set 1.5.
3. **`light_set`'s help names the wrong shapes.** It says "Rectangular, Elliptical"; only "Rectangle" and "Ellipse" are accepted, and the whole call is refused (one test AI hit it).
4. **`render_settings_set`'s help gives the wrong starting values.** It says 256 samples, 4 diffuse bounces, 8 reflection bounces and caustics Both; a new scene has 64, 8, 4 and Refraction Only.
5. **`item.name` can't rename a part by its number.** `item: 19` is refused with "item must be a string", `item: "19"` with "Use item:op:...". The part has to be selected first (three test AIs or scripts hit it).
6. **`render` lists a `renderer` argument that the running app refuses.** The help does say headless only.

### Easy to get wrong, without a warning

1. **New textures are 1 metre big**, so on anything hand-sized a wood, noise or weave texture shows as one flat colour.
2. **An Image Map on a part with no UVs** renders as one flat colour. No note.
3. **A Diffuse Amount texture on a Principled material** has no effect. The guide says so; the bridge accepts it silently.
4. **`material_set` with a misspelled material name** makes a new, unused material instead of saying it doesn't exist.
5. **Bump starts at 5 mm deep**, far too much for small parts.
6. **A Mesh Light with `visible_to_camera` off hides the mesh it uses**, though that mesh is a visible part of its own. One test AI also saw it as a flat white shape through glass. Spec question: what should happen?
7. **`poly.setMaterial` on a part with a Mesh Stack** suggests Edit Base Mesh or Freeze, not the Material Tag step, which is the live way.
8. **The scene's own light and sky already reach white**, so adding any light burns out a pale floor.

### Missing or hard to find

1. **No texture size on the bridge.** It is the scale of a separate locator item, and `shader_layer_add` doesn't answer that item's number. A `size` in metres would do.
2. **No way to say which way wood or weave runs.** Wood grows along the texture's X and weave only looks woven on faces along X; nothing says so. One large AI gave up on weave after several tries.
3. No way to aim a light or camera at a part (also listed under hard surface). Every test AI worked out the angles by hand.
4. **Tone mapping isn't on `render_settings_set`**, only on `item.channel` of the Final Color output, and its names (ReinhardRgb, ReinhardLuminance) are only given in the error.
5. No curved studio backdrop to add. Without one, the small test AIs working without the skill all left a hard horizon line.
6. No ready-made materials (brass, glass, rubber). Every AI types the numbers from memory.
7. `shader_layer_add` can't say where in the group the layer goes. A second texture with the same effect hides the first.
8. Shader Tree layers and items use the same small numbers for different things.
9. `shader_tree_get` shows the material's name under "effect" for groups and materials.
10. **Gradients seem to lose fine detail in the render**: thin dial ticks came out uneven until their keys sat on multiples of 1/63. One test AI's reading, not checked in the code.
11. The bridge's help cuts the list of gradient inputs short with "..."; only the error message gives all of them.
12. A new camera's Near Clip is 4 m. Clipping is off, so nothing happens, but switching it on hides any small prop.
13. `scene_load` has no `discard` option when there are unsaved changes; `scene_new {discard: true}` has to come first. The error says so.
14. `smoothing.set`'s help says one rule covers every mesh, yet each material has its own `smoothing_angle`. Which wins isn't said.

## Found while writing the export skill (24 December 2026, build 109315a0f)

A test scene and two props of our own (a mantel clock and a toy truck) were written in 20 formats.
The files were opened again in Operandi and, for obj, glb, fbx, usdz, usda, abc, stl and ply, in
Blender 5.3.1. Not checked against the issue list.

What was right: positions, sizes, mirrored, turned and stretched parts, polygons with inward
corners, UVs, materials and pictures in GLB and USD, 3MF in millimetres and upright, and clear
errors for a bad folder, format or item number.

### Bugs

1. **Smoothed parts are exported as their rough cage** in OBJ, FBX, Alembic, GLB/glTF, STL and PLY, without a note. A bell made from a smoothed cube arrives as a box. STEP and IGES write the smooth shape and say so; USD writes a proper subdivision surface. Every small test AI without the skill delivered boxes and none noticed. Way round: a `freeze.meshop.item` step on top.
2. **OBJ, FBX and 3MF write every Shader Tree colour as the same grey** (.mtl Kd 0.48, FBX 0.6, 3MF #CBCBCB) and drop the pictures, without a note.
3. **`scene.saveAs` through `command_run` throws the export notes away.** Only Python's `export_file` returns them, so an AI using the plain command never hears what was lost.
4. **An instance of a part with a Mesh Stack** shows the finished shape in GLB, but only the Base Mesh in every other format and in the render. Spec question: which is meant?
5. **`items` with a group's number** answers "Nothing to export", or, next to other items, silently leaves out everything in the group.
6. **Vertex colours set with `mesh_set(colors=...)` don't reach GLB**, though the guide says they do. USD carries them.
7. **One material becomes several in GLB and USD** when it has a procedural texture ("Brass", "Brass 2", "Brass 3").
8. **A second UV map is dropped from OBJ** without a note.
9. **USD names lose letters that aren't plain English ones.**

### Easy to get wrong, without a warning

1. **STL and PLY are in metres with Y up.** A slicer reads a 28 cm clock as 0.28 mm, lying down. The unit is only in Preferences, and there is no choice of up axis.
2. **A relative file name** answers "ok" and saves in the app's own working folder, without saying where.
3. **A plain export takes the photo backdrop along**, and an empty Mesh. The clock file was 13 m wide.
4. **OBJ and Alembic carry no normals or hard edges**, so plain boxes look rounded in other programs.
5. **A picture on a part with no UVs** is exported as one flat colour.
6. The bake command answers before the bake is done and doesn't mention `render_status`.
7. A picture used as a cut-out is reported as "procedural or layered".

### Missing or hard to find

1. **No export options on the bridge**: unit, up axis, smooth or cage, apply pictures, only the model.
2. **No "bake what this file can't carry"** for procedural textures. It takes about eight commands to do by hand. The large test AI managed it, the small ones only mentioned it or left it out.
3. No command to choose which UV map a picture uses.
4. Bump isn't written to GLB, not even as a baked normal map. The export notes do say so.
5. **An instance keeps its own smoothing level.** Making the source finer leaves its copies coarse, with a gap where they should match (one of four clock feet came out shorter). Nothing on the bridge says so.
6. `viewport_capture` and `render` save into Pictures/Operandi Renders unless told otherwise. Test AIs asked to stay in one folder left strays there.

## Found in the full run with all five skills (24 December 2026, build 109315a0f)

One small AI built, unwrapped, dressed and exported a stand mixer ([test](full-run-test/README.md)).
Everything here was tried again by hand unless it says otherwise. Not checked against the issue list.

### Bugs

1. **Cutting a smoothed part tears it open along the cut.** After a Boolean the old surface is still Catmull-Clark and is smoothed again when drawn, but the new cut walls are not, so the two no longer meet. All steps say `ok`. Smallest case: a Catmull-Clark box shape copied into a stack (Merge Meshes, Subdivide), one box cut out: closed before, a row of open edges after. With the part's own smoothing level at 0 the edges meet again. On the mixer it also turned 6,076 polygons into 45,324. Spec question: which kind should cut faces get?
2. **A script step that ran too long is run again by every later call.** After a UV step hit the 10-second limit, plain questions such as `item_get` took 20 to 30 seconds each. Seen in the call log, not repeated.

3. **`scene_snapshot` leaves out the UVs of smoothed parts.** A cube with a UV map has `uvs`; the same cube as Catmull-Clark has none, though `maps="all"` lists the map with every value. Anything that reads the snapshot, renderer kits included, may miss them.

### Easy to get wrong, without a warning

1. **Push after a Boolean gives a ragged rim**: the points on the cut edge move by different amounts and directions. Push first, then cut, is clean.
2. **`item_get`'s `evaluated` count leaves out the part's own smoothing**: 6,076 polygons where 45,324 are drawn and exported.

### Missing or hard to find

1. Python's `mesh_get` has no `evaluated` or `uvs`, though the bridge tool of the same name does.

### Faults in our own skills, not in Operandi

Fixed after the run, and tried on the mixer, a steam iron and the clock. The versions the run used are at commit 058944f72.

1. **The export helper dropped the UVs of smoothed parts** (because of bug 3) and its read-back didn't look.
2. **`skin` cut first and pushed after**, which made the ragged rim above. It now pushes first; where the whole form would fold over, it falls back to the old order and says so.
3. **`copy_of` left the part's own smoothing on**, which caused bug 1 and made parts too heavy for the UV scripts. This cost the test AI about 5 minutes and four rebuilds.
4. `box` made small cutters far too dense.
5. The UV skill didn't say how to check only some parts.
6. The scene checker listed harmless notes under PROBLEMS, and called pockets "inside out".
7. The hard surface skill says to use `camera`, the lighting skill `studio`; nothing said when to switch.

**Still open:** on a flowing body with slots, the UV helper leaves 3 or 4 overlapping polygons at its best settings.

## Retest on build 94f552910 (24 December 2026)

Tried by hand after the fix PRs (#2366, #2368, #2372, #2375 and others) landed. Only what is listed here was retried.

**Fixed:** cutting a smoothed part no longer tears it; `scene_snapshot` has the UVs of smoothed parts; an instance
of a stack part shows the finished shape, in the render, GLB and FBX too; Radial Sweep's `axis` works alone;
Curve Sweep makes UVs; `mesh_set(points, polygons)` keeps smoothing; `put_items` with `item` and `material` works;
OBJ has real colours; STL is smooth; GLB and OBJ say when a shape goes out rough, and `export_file(smooth=True)` writes
GLB and FBX smooth; exporting a parent item takes what is inside it; `texture_size` sets a texture's size; a script
that ran too long no longer slows later calls.

**As before, by design or documented:** Radial Sweep drops the outline's material; a new texture is 1 metre big on a part
whose Base Mesh is empty, which is every part built only from steps.

**New to know:** `shader_tree_get` leaves `effect` out for Material and Material Group layers. Scripts that read
`layer["effect"]` stop with a KeyError.

**UV skill, fixed later the same day:** the overlaps came from pieces that curled round and lay on themselves after
unwrapping. The helper now cuts them there. Two more faults turned up and are fixed: it failed on parts with creased
edges, which left thousands of loose islands that the checker called `ok`, and borders on rounded forms were ragged.
Both mixer bodies, an iron, a drill and nine simpler shapes now pass the checker.

**Found in the telephone test (same build):** a loft smoothed with steps, then cut with a Boolean, and with its own
smoothing level at 0, renders with smeared shading round the cut. The exported `.glb` of the same part looks clean.
A Freeze step before the cut avoids it. Not checked against the issue list.
