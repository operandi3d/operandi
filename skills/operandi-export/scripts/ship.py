# Export helpers for Operandi. Start a python_run script with:  exec(open("/full/path/to/scripts/ship.py").read())
#   parts()                        what would go out, what stays behind, what a plain export would lose
#   pack("/full/folder", only=None, leave=(), size=2048, smooth=None)
#                                  plain copies of the finished parts, with procedural patterns set up for baking
#   ship("clock.glb")              writes one file from the copies into that folder, reads it back and reports
#   tidy()                         undoes everything the helper did; run it last, always
# ship() knows .glb .gltf .usdz .usd .fbx .obj .abc .ply .3mf .stl; .stl goes out in millimetres, Z up, standing on 0.
import json, math, os, struct, tempfile, zlib, operandi

STATE = os.path.join(tempfile.gettempdir(), "operandi-ship-%d.json" % os.getpid())   # python_run remembers nothing between calls
START = operandi.history()["mark"]   # everything after this is done by the script that is running now
BAKED = {"Diffuse Color": "diffuse_color", "Roughness": "roughness"}
NO_LOOK = (".stl", ".abc", ".ply", ".3mf")   # formats that carry no pictures

def _snap():
    out = [m for m in operandi.scene_snapshot(geometry="all", maps="all")["meshes"] if m["visible"]]
    for m in out:   # Operandi leaves "uvs" out for smoothed parts, but the maps have them
        maps = {v["name"]: v["values"] for v in m.get("maps", []) if v["kind"] == "uv" and any(c is not None for c in v["values"])}
        if maps: m["uvs"] = maps.get("Texture") or next(iter(maps.values()))
    return out
def _load():
    if not os.path.exists(STATE): raise SystemExit("Run pack() first.")
    return json.load(open(STATE))
def _save(s): json.dump(s, open(STATE, "w"))
def _world(m, p): return [sum(p[i] * m["world"][i][k] for i in range(3)) + m["world"][3][k] for k in range(3)]
def _faces(m):   # curves come along with no normals: leave them out
    out, at = [], 0
    for f, tag in zip(m.get("polygons", []), m.get("tags", [])):
        if len(f) > 2 and any(m["normals"][at]): out.append((f, tag, m["uvs"][at:at + len(f)] if m.get("uvs") else None))
        at += len(f)
    return out
def _box(points): return [min(p[k] for p in points) for k in range(3)], [max(p[k] for p in points) for k in range(3)]
def _glb(path): b = open(path, "rb").read(); return json.loads(b[20:20 + struct.unpack("<I", b[12:16])[0]])
def _average(path):
    """The average colour of a .png in the numbers a material uses; None for a kind it can't read."""
    b = open(path, "rb").read()
    if b[:8] != b"\x89PNG\r\n\x1a\n": return None
    w, h, depth, kind, _, _, laced = struct.unpack(">IIBBBBB", b[16:29]); n = {2: 3, 6: 4}.get(kind)
    if depth != 8 or laced or not n or w * h > 1100000: return None
    at, data = 8, b""
    while at < len(b):
        size = struct.unpack(">I", b[at:at + 4])[0]
        if b[at + 4:at + 8] == b"IDAT": data += b[at + 8:at + 8 + size]
        at += size + 12
    data, line, total = zlib.decompress(data), bytearray(w * n), [0, 0, 0]
    linear = [(v / 255 / 12.92 if v < 11 else ((v / 255 + .055) / 1.055) ** 2.4) for v in range(256)]
    for y in range(h):
        k = y * (w * n + 1); how, row, up = data[k], bytearray(data[k + 1:k + 1 + w * n]), line
        for i in range(w * n if how else 0):
            a, c = (row[i - n], up[i - n]) if i >= n else (0, 0); u = up[i]
            if how == 4: pa, pu, pc = abs(u - c), abs(a - c), abs(a + u - 2 * c); a = a if pa <= pu and pa <= pc else u if pu <= pc else c
            row[i] = (row[i] + (a if how in (1, 4) else u if how == 2 else (a + u) // 2)) & 255
        line = row
        for c in range(3): total[c] += sum(linear[v] for v in row[c::n])
    return [t / (w * h) for t in total]
def _mm(v): return " x ".join("%.1f" % (c * 1000) for c in v)

def _materials():
    """tag -> the texture layers in its group."""
    tree = operandi.shader_tree_get()["layers"]
    tags = {l["layer"]: l["tag"] for l in tree if l.get("tag")}
    out = {t: [] for t in tags.values()}
    for l in tree:
        if l["parent"] in tags and l["type"] != "Material": out[tags[l["parent"]]].append(l)
    return out

def _pick(only, leave):
    items = {i["id"]: i for i in operandi.query("operandi.item.list")}
    def under(i, names):
        while i in items:
            if i in names or items[i]["name"] in names: return True
            i = items[i]["parent"]
        return False
    go, stay = [], []
    for m in _snap():
        if not _faces(m): continue
        out = m["name"].startswith("Studio") or under(m["id"], leave) or (only is not None and not under(m["id"], only))
        (stay if out else go).append(m)
    return go, stay

def parts(only=None, leave=()):
    go, stay = _pick(only, leave)
    mats, pts = _materials(), []
    for m in go:
        w = [_world(m, p) for p in m["points"]]; pts += w; lo, hi = _box(w); info = operandi.item_get(m["id"])
        notes = []
        if len(m["polygons"]) != info["mesh"].get("evaluated", info["mesh"])["faces"] and info.get("subdivision"): notes.append("smoothed: a plain export writes its rough cage")
        src = m.get("instance_of")
        if src and operandi.item_get(src).get("mesh_stack"): notes.append("instance of a part with steps: shows only that part's Base Mesh")
        for t in sorted({t for _, t, _ in _faces(m)}):
            for l in mats.get(t, []):
                if l["type"] != "Image Map": notes.append("%s has a %s pattern on %s: %s" % (t, l["type"], l["effect"], "bake it" if l["effect"] in BAKED else "will be lost" if "Bump" in l["effect"] or "Normal" in l["effect"] else "goes out as one even value"))
                elif not m.get("uvs"): notes.append("%s has a picture but the part has no UVs" % t)
        print("%s (id %d): %d polygons, %s mm%s" % (m["name"], m["id"], len(_faces(m)), _mm([b - a for a, b in zip(lo, hi)]), "".join("\n    " + n for n in notes)))
    if pts: lo, hi = _box(pts); print("WHOLE: %s mm, lowest point y = %.1f mm" % (_mm([b - a for a, b in zip(lo, hi)]), lo[1] * 1000))
    print("Stays behind:", ", ".join(m["name"] for m in stay) or "nothing", "(and every hidden item)")

def pack(folder, only=None, leave=(), size=2048, smooth=None):
    if os.path.exists(STATE): raise SystemExit("Already packed. Run tidy() first.")
    if not os.path.isabs(folder): raise SystemExit("Give the full path of the folder.")
    os.makedirs(folder, exist_ok=True)
    go, _ = _pick(only, leave)
    if not go: raise SystemExit("No visible part to export.")
    state = {"folder": folder, "mark": operandi.history()["mark"], "parts": [], "bake": {}}
    if smooth is not None:   # finer round shapes; tidy() puts the old level back
        for i in {i for m in go for i in (m["id"], m.get("instance_of")) if i}:   # an instance has a level of its own
             operandi.subdivision_set(item=i, catmull_clark_render_level=smooth, subdivision_render_level=smooth)
        go, _ = _pick(only, leave)
    entries = []
    for m in go:
        t = operandi.item_get(m["id"])["transform"]
        entries.append(dict(name=m["name"], kind="mesh", points=m["points"], polygons=[f for f, _, _ in _faces(m)],
                            position=t["translation"], rotation=t["rotation"], scale=t["scale"], **({"parent": m["parent"]} if m["parent"] else {})))
    ids = operandi.put_items(entries, label="Export copies")
    _save(state)   # from here on tidy() can take it back
    now = {m["id"]: m for m in _snap()}
    for i, m in zip(ids, go):
        old, new = _box([_world(m, p) for p in m["points"]]), _box([_world(now[i], p) for p in now[i]["points"]])
        if max(abs(a - b) for p, q in zip(old, new) for a, b in zip(p, q)) > 1e-5: raise ValueError("%s doesn't land in the same place as its copy, so it can't be packed" % m["name"])
        faces = _faces(m)
        operandi.mesh_set(m["points"], [f for f, _, _ in faces], item=i, materials=[t for _, t, _ in faces],
                          **({"uvs": {"Texture": [[c and tuple(c) for c in u] for _, _, u in faces]}} if m.get("uvs") else {}))
        state["parts"].append({"id": i, "name": m["name"], "uvs": bool(m.get("uvs")) and all(None not in u for _, _, u in faces), "triangles": sum(len(f) - 2 for f, _, _ in faces), "size": [b - a for a, b in zip(*old)]})
    # patterns made by Operandi exist in no other program: bake them into pictures that all parts share
    mats = _materials()
    todo = {}
    for tag in {t for m in go for _, t, _ in _faces(m)}:
        effects = sorted({l["effect"] for l in mats.get(tag, []) if l["type"] != "Image Map" and l["effect"] in BAKED})
        if effects: todo[tag] = effects
    if todo:
        quick = os.path.join(tempfile.gettempdir(), "operandi-ship-%d.glb" % os.getpid())   # Operandi's own average of each pattern, for .fbx
        operandi.export_file(quick, items=ids); state["even"] = {m["name"]: m["pbrMetallicRoughness"]["baseColorFactor"][:3] for m in _glb(quick).get("materials", []) if "baseColorFactor" in m.get("pbrMetallicRoughness", {})}; os.remove(quick)
        users = [(i, m) for i, m in zip(ids, go) if any(t in todo for _, t, _ in _faces(m))]
        _lay_out(users, todo)
        for p in state["parts"]: p["uvs"] = p["uvs"] or p["id"] in [i for i, _ in users]
        own = [m["name"] for _, m in users if m.get("uvs")]
        if own: print("Baked parts get new UVs in the file. These had their own:", ", ".join(own))
        outs = []
        for e in sorted({e for v in todo.values() for e in v}):
            before = {l["layer"] for l in operandi.shader_tree_get()["layers"]}
            operandi.run("operandi.render.addOutput", effect=e)
            outs.append([l["layer"] for l in operandi.shader_tree_get()["layers"] if l["layer"] not in before][0])
            operandi.shader_layer_set(outs[-1], name="Ship " + e)
        operandi.run("operandi.bake.item.add", name="Ship", uvMap="Texture", save=True, width=size, height=size, folder=folder,
                     fromSource=True, distance=.0002, pattern="<output>")
        for name, what in (("targets", [i for i, _ in users]), ("sources", [m["id"] for _, m in users]), ("outputs", outs)):
            operandi.run("operandi.bake.item.link", item="Ship", list=name, mode="set", ids=",".join(map(str, what)))
        state["bake"] = todo
        for e in BAKED:   # an old picture must not pass for a new one
            f = os.path.join(folder, "Ship %s.png" % e)
            if os.path.exists(f): os.remove(f)
    _save(state)
    print("Packed %d parts." % len(ids))
    if todo:
        print("Patterns to bake: %s. Call these tools, then ship():" % ", ".join(sorted(todo)))
        print('  command_run {"command": "operandi.bake.item.bake", "args": {"items": "Ship"}}')
        print("  render_status {}   again until rendering is false: the bake answers before it is done")

def _lay_out(users, todo):
    """One sheet for everything that is baked: each part's own unwrap in its own square, sized by its surface."""
    areas = []
    for i, m in users:
        a = 0
        for f, _, _ in _faces(m):
            p = [_world(m, m["points"][k]) for k in f]
            for b, c in zip(p[1:], p[2:]):
                u, v = [b[k] - p[0][k] for k in range(3)], [c[k] - p[0][k] for k in range(3)]
                a += math.dist((0, 0, 0), (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])) / 2
        areas.append(a ** .5)
    order = sorted(range(len(users)), key=lambda n: -areas[n]); sides = [max(a / max(areas), .12) for a in areas]; scale = 1.0
    while True:   # rows of squares, shrunk until they fit
        x = y = row = 0; spots = {}
        for n in order:
            s = sides[n] * scale
            if x + s > 1.0001: x, y, row = 0, y + row, 0
            spots[n] = (x, y, s); x += s; row = max(row, s)
        if y + row <= 1.0001: break
        scale *= .98
    for n, (i, m) in enumerate(users):
        old = operandi.mesh_get(i, data=True)["uvs"].get("Texture")
        operandi.select_items([i]); operandi.run("operandi.uv.atlas", name="Texture", angle=math.radians(50), gaps=6, resolution=1024)
        d = operandi.mesh_get(i, data=True); x, y, s = spots[n]; new = []
        for k, (f, tag) in enumerate(zip(d["uvs"]["Texture"], d["materials"])):
            if tag not in todo and old and old[k] and None not in old[k]:   # a picture keeps its UVs, moved by whole tiles out of the baked square
                away = 1 + math.ceil(max(0, -min(u for u, _ in old[k])))
                new.append([(u + away, v) for u, v in old[k]])
            else: new.append([(x + s * u, y + s * v) for u, v in f])
        operandi.mesh_set(d["points"], d["polygons"], item=i, materials=d["materials"], uvs={"Texture": new})

def _use_pictures(state):
    if not state["bake"]: return
    files = {e: os.path.join(state["folder"], "Ship %s.png" % e) for v in state["bake"].values() for e in v}
    for f in files.values():
        if not os.path.exists(f): raise SystemExit("Not baked yet: %s is missing. Run the bake that pack() named, wait for render_status, then ship() again." % f)
    for tag, effects in state["bake"].items():
        old = operandi.material_get(material=tag)
        operandi.material_set(material=tag + " baked", shading_model=old["shading_model"], channels=old["channels"])
        for e in effects: operandi.shader_layer_add(type="image_map", material=tag + " baked", effect=e, image=files[e])
    for p in state["parts"]:
        d = operandi.mesh_get(p["id"], data=True)
        if any(t in state["bake"] for t in d["materials"]):
            operandi.mesh_set(d["points"], d["polygons"], item=p["id"], uvs=d["uvs"], materials=[t + " baked" if t in state["bake"] else t for t in d["materials"]])
    state["bake"] = {}; _save(state)

def ship(name):
    state = _load(); path = os.path.join(state["folder"], name); ext = os.path.splitext(name)[1].lower()
    if ext not in NO_LOOK: _use_pictures(state)
    ids = [p["id"] for p in state["parts"]]
    if ext == ".stl":   # a slicer takes the numbers as millimetres and Z as up
        entries, pts = [], []
        for m in _snap():
            if m["id"] not in ids: continue
            a, b, c = m["world"][:3]
            mirrored = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]) < 0
            entries.append(dict(name=m["name"], kind="mesh", points=[[1000 * w[0], -1000 * w[2], 1000 * w[1]] for w in (_world(m, p) for p in m["points"])],
                                polygons=[f[::-1] if mirrored else f for f, _, _ in _faces(m)])); pts += entries[-1]["points"]
        lo, hi = _box(pts)
        for e in entries: e["points"] = [[p[0] - (lo[0] + hi[0]) / 2, p[1] - (lo[1] + hi[1]) / 2, p[2] - lo[2]] for p in e["points"]]
        temp = operandi.put_items(entries, label="STL copies")
        notes = operandi.export_file(path, items=temp)
        for i in temp: operandi.run("item.delete", item=i)
    else: notes = operandi.export_file(path, items=ids)
    if ext in (".fbx", ".obj"): notes.append(_paint(path, ext, state))
    print("%s: %d KB" % (path, os.path.getsize(path) // 1024))
    for n in notes: print("  note:", n)
    _read_back(path, ext, state)

def _plain(c):   # a lamp is often black with a glow: show the glow, not the black
    return [min(1, v) for v in c["luminous_color"]] if c["luminous_intensity"] > 0 and max(c["diffuse_color"]) < .05 else c["diffuse_color"]

def _paint(path, ext, state):
    """Operandi writes every colour in .fbx and .obj as the same grey: put the real ones in."""
    look, tree = {}, _materials()
    for tag in {t for p in state["parts"] for t in operandi.mesh_get(p["id"], data=True)["materials"]}:
        c = operandi.material_get(material=tag)["channels"]
        pic = next((operandi.material_group(tag)["images"][str(operandi.shader_tree_get(l["layer"])["image"])] for l in tree.get(tag, [])
                    if l["type"] == "Image Map" and l["effect"] == "Diffuse Color"), None)
        look[tag] = (c, pic)
    if ext == ".fbx":
        b = bytearray(open(path, "rb").read()); done = 0
        for tag, (c, pic) in look.items():
            at = b.find(tag.encode() + b"\0\1Material"); at = b.find(b"DiffuseColor", at) if at >= 0 else -1
            if at < 0: continue
            even = state.get("even", {}).get(tag[:-6]) if tag.endswith(" baked") else pic and _average(pic)
            for v in even or _plain(c):
                at = b.index(b"D", at + 12 if b[at:at + 12] == b"DiffuseColor" else at)
                b[at + 1:at + 9] = struct.pack("<d", v); at += 9
            done += 1
        open(path, "wb").write(b)
        return "%d plain colours put in; .fbx from Operandi has no pictures, metal, shine or glass" % done
    out = []
    for tag, (c, pic) in sorted(look.items()):
        out += ["newmtl " + tag, "Kd %.4f %.4f %.4f" % tuple([1, 1, 1] if pic else _plain(c)), "Pm %.3f" % c["metallic"], "Pr %.3f" % c["roughness"], "d %.3f" % (1 - .8 * c["transparent_amount"])]
        if pic:
            here = os.path.join(state["folder"], os.path.basename(pic).replace(" ", "_"))
            if os.path.abspath(pic) != here: open(here, "wb").write(open(pic, "rb").read())
            out.append("map_Kd " + os.path.basename(here))
    open(path[:-4] + ".mtl", "w", encoding="utf-8").write("\n".join(out) + "\n")
    return "colours and pictures written into the .mtl; send it and the pictures along with the .obj"

def _read_back(path, ext, state):
    """Opens the written file again and compares it with the parts that were packed."""
    got = operandi.file_meshes(path)["meshes"]; want = state["parts"]; bad = []
    tris = lambda g: sum(len(f) - 2 for f in g["polygons"])
    if ext in (".stl", ".ply"): got = [{"name": "everything", "n": sum(tris(g) for g in got)}]; want = [{"name": "everything", "triangles": sum(p["triangles"] for p in want)}]
    if len(got) != len(want): bad.append("%d parts in the file, %d packed" % (len(got), len(want)))
    for g, p in zip(got, want):
        n = g["n"] if "n" in g else tris(g)
        if n != p["triangles"]: bad.append("%s: %d triangles in the file, %d in the scene" % (p["name"], n, p["triangles"]))
    has = []
    if ext == ".stl":
        lo, hi = _box([q for g in operandi.file_meshes(path)["meshes"] for q in g["points"]])
        print("  a slicer reads it as %s mm (width x depth x height), standing on %.2f" % (" x ".join("%.1f" % (b - a) for a, b in zip(lo, hi)), lo[2]))
    if ext == ".glb":
        g = _glb(path); flat = {n.get("name") for n in g["nodes"] if "mesh" in n and any("TEXCOORD_0" not in q["attributes"] for q in g["meshes"][n["mesh"]]["primitives"])}
        has = [p["name"] for p in state["parts"] if p.get("uvs")]; bad += ["%s: its UVs are missing" % n for n in has if n in flat]
        for m in g.get("materials", []):
            p = m.get("pbrMetallicRoughness", {})
            print("  material %s: %s%s" % (m["name"], "picture" if "baseColorTexture" in p else "colour " + str([round(c, 2) for c in p.get("baseColorFactor", [1, 1, 1])[:3]]),
                                          "".join(", " + n for n, k in (("shine picture", "metallicRoughnessTexture" in p), ("metal", p.get("metallicFactor", 1) > .5 and "metallicRoughnessTexture" not in p), ("glass", "KHR_materials_transmission" in m.get("extensions", {})), ("glows", any(m.get("emissiveFactor", [])) or "emissiveTexture" in m)) if k)))
    print("  READ BACK: " + ("; ".join(bad) if bad else "%d part(s), every polygon is there%s" % (len(want), ", UVs on " + ", ".join(has) if has else "")))

def tidy():
    state = _load(); n = 0
    while operandi.history()["undo"] and operandi.history()["undo"][-1]["mark"] > state["mark"]:
        step = operandi.history()["undo"][-1]; label = step["label"]
        if step["mark"] <= START and not label.startswith("Script"): raise SystemExit("Stopped: '%s' was done after pack(), not by this helper. Ask before undoing it; then run tidy() again." % label)
        operandi.undo(); n += 1
    os.remove(STATE); print("Took back %d steps. The scene is as it was." % n)
