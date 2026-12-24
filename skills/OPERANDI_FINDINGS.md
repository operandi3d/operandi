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

## Missing or hard to find

1. **Curve Sweep can't taper**: no end size and no falloff input. Spouts, horns and branches have to be built point by point.
2. `command_help` doesn't know Mesh Stack step types (`curve.sweep`: "Unknown command"), and selection rule types aren't listed anywhere on the bridge.
3. `item_get` doesn't show which falloffs a step uses.
4. `operandi.mesh.setData` says "Degenerate face 0" without the points or the reason.
5. `tool_run` "Unknown tool" doesn't list the valid names; its description says "Bevel" but the name is `poly.bevel`.
6. No bridge command found to duplicate an item or make an instance (`item.duplicate` and `item.instance` are unknown).
7. Selection rule angles are in degrees, everything else on the bridge is in radians.
8. `python_run`'s description leaves out `mesh_set`'s `materials`, `parts`, `kinds`, `uvs` and `creases` (reported by a test run).
