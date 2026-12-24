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
