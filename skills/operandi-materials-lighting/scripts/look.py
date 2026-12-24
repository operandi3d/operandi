# Helpers for materials, studio lighting and cameras in Operandi. Millimetres and degrees, Y up.
# Start a python_run script with:  exec(open("/full/path/to/scripts/look.py").read())
#   items()                                  names and ids of the parts to dress
#   dress(parts, tag, kind, color, **more)   one material on whole parts, Mesh Stack or not
#   wood(tag, light, dark, along, ring)      wood grain        cloth(tag, a, b, thread)  woven fabric
#   worn(tag, amount, size)                  uneven shine      grain(tag, depth, size)   fine bumps
#   studio(style, turn, tilt, ...)           ground, background, lights and camera, sized to the model
#   glow(parts, tag, color, strength)        a lit part  check()  forgotten or broken materials
#   judge("/full/path/picture.png")          is the picture burned out, too dark or flat?
import math, struct, zlib, operandi

STUDIO = "Studio"  # everything studio() makes starts with this name, and is replaced by the next studio()

def _ask(line, **args):
    r = operandi.query(line, **args)
    return r

def _all():
    q = _ask("operandi.item.list")
    return q if isinstance(q, list) else q["items"]

def items():
    out = [(i["id"], i["name"]) for i in _all() if i["kind"] == "mesh" and i.get("visible", True) and not i["name"].startswith(STUDIO)]
    for i in out: print(*i)
    return [i for i, _ in out]

def _ids(parts):
    parts = parts if isinstance(parts, (list, tuple)) else [parts]
    out = []
    for p in parts:
        hit = [i["id"] for i in _all() if i["kind"] == "mesh" and (i["id"] == p or i["name"] == p)]
        if not hit: raise ValueError(f"No mesh item {p!r}")
        out += hit
    return out

# ---- materials -------------------------------------------------------------------------------

# Colours are linear, so they look lighter than the numbers: 0.2 is a middle grey.
KINDS = {
    "enamel":  dict(roughness=.25, specular_amount=.5, clearcoat_amount=.6, clearcoat_roughness=.05),
    "paint":   dict(roughness=.45, specular_amount=.5),
    "plastic": dict(roughness=.35, specular_amount=.5),
    "rubber":  dict(roughness=.8, specular_amount=.3),
    "wood":    dict(roughness=.4, specular_amount=.5),
    "varnish": dict(roughness=.4, specular_amount=.5, clearcoat_amount=.8, clearcoat_roughness=.08),
    "cloth":   dict(roughness=.95, specular_amount=.15, sheen=.3),
    "paper":   dict(roughness=.9, specular_amount=.2),
    "metal":   dict(metallic=1, roughness=.22),
    "satin":   dict(metallic=1, roughness=.4),
    "glass":   dict(transparent_amount=1, roughness=0, refractive_index=1.5, use_refractive_index=True, diffuse_color=[1, 1, 1]),
    "glow":    dict(diffuse_color=[0, 0, 0], specular_amount=0, luminous_intensity=1.2),
}
METALS = {"brass": (.80, .53, .20), "copper": (.90, .45, .30), "gold": (.95, .65, .25), "steel": (.56, .55, .53),
          "chrome": (.62, .64, .66), "aluminium": (.80, .81, .82), "iron": (.20, .19, .18)}

def dress(parts, tag, kind, color=None, **more):
    vals = dict(KINDS[kind])
    if isinstance(color, str): color = METALS[color]
    if color is not None:
        vals["luminous_color" if kind == "glow" else "transparent_color" if kind == "glass" else "diffuse_color"] = list(color)
    vals.update(more)
    for i in _ids(parts):
        stack = operandi.item_get(i).get("mesh_stack")
        if not stack:
            operandi.select("item", item=i); operandi.run("poly.setMaterial", name=tag); continue
        tags = [s for s in stack if s["type"] == "pmodel.materialTag.item"]
        if len(tags) == 1 and stack[-1] is tags[0]: op = tags[0]["op"]
        else:
            operandi.select_items([i]); operandi.run("meshop.create", type="pmodel.materialTag.item")
            op = operandi.item_get(i)["mesh_stack"][-1]["op"]
        operandi.meshop_set(op, {"materialName": tag})
    operandi.material_set(material=tag, **vals)

def _clear(tag, effect):
    # running a helper twice replaces its texture instead of piling up a second one
    tree = operandi.shader_tree_get()["layers"]
    groups = [l["layer"] for l in tree if l.get("tag") == tag]
    for l in tree:
        if l["parent"] in groups and l.get("effect") == effect and l["type"] != "Material": operandi.run("texture.delete", item=l["layer"])

def _texture(tag, type, effect, size, turn=(0, 0, 0), **more):
    _clear(tag, effect)
    layer = operandi.shader_layer_add(type=type, material=tag, effect=effect, **more)["layer"]
    loc = operandi.shader_tree_get(layer)["locator"]
    size = size if isinstance(size, (list, tuple)) else (size,) * 3
    for a, s, r in zip("XYZ", size, turn):
        operandi.run("transform.channel", item=loc, name="scl." + a, value=s / 1000)   # new textures are 1 m: far too big for a prop
        operandi.run("transform.channel", item=loc, name="rot." + a, value=math.radians(r))
    return layer

def _own_axis(tag, axis=None):
    """The part's own axis that points along a world axis, or its longest one. Textures turn with the part."""
    found = []
    for m in operandi.scene_snapshot(geometry="all")["meshes"]:
        if not m["visible"] or tag not in m.get("tags", []): continue
        used = {p for f, t in zip(m["polygons"], m["tags"]) if t == tag for p in f}
        size = [max(m["points"][p][k] for p in used) - min(m["points"][p][k] for p in used) for k in range(3)]
        size = [s * math.dist((0, 0, 0), m["world"][k][:3]) for k, s in enumerate(size)]
        lean = [abs(m["world"][k]["xyz".index(axis)]) / (math.dist((0, 0, 0), m["world"][k][:3]) or 1) if axis else size[k] for k in range(3)]
        found.append((max(size), "xyz"[lean.index(max(lean))], m["name"]))
    if not found: return axis or "x"
    best = max(found)[1]; other = [n for _, a, n in found if a != best]
    if other: print(f"{tag}: the pattern can't suit all its parts; it runs another way on {', '.join(other)}. Give those a material of their own.")
    return best

TURNS = {"x": (0, 0, 0), "y": (0, 0, 90), "z": (0, 90, 0)}  # the wood texture grows along its own X

def wood(tag, light=(.30, .13, .05), dark=(.10, .035, .012), along=None, ring=12):
    """Grain along the longest side of the part, or along world x, y or z; ring is the distance between grain lines."""
    long = [ring * 12, ring * 4, ring * 4]  # stretched along the grain, or the lines look like blobs
    return _texture(tag, "wood", "Diffuse Color", long, TURNS[_own_axis(tag, along)], filler_color=list(light), ring_color=list(dark))

def cloth(tag, yarn, gap, faces="z", thread=1.5):
    """Woven yarn over a darker gap, with relief. faces: the axis the cloth faces; from the side it is only stripes."""
    turn = {"x": (0, 0, 0), "y": (0, 0, 90), "z": (0, 90, 0)}[_own_axis(tag, faces)]
    look = dict(yarn_width=.8, roundness=.8)
    operandi.material_set(material=tag, bump_amplitude=thread / 4000)
    _texture(tag, "weave", "Bump", thread * 2, turn, **look)
    return _texture(tag, "weave", "Diffuse Color", thread * 2, turn, yarn_color=list(yarn), gap_color=list(gap), **look)

def glow(parts, tag, color=(1, .45, .12), strength=1.3):
    """A lit part: pale in the middle, coloured at the edge, so it keeps its colour instead of burning out."""
    dress(parts, tag, "glow", color, luminous_intensity=strength)
    pale = [1 - (1 - c) * .8 for c in color]
    _clear(tag, "Luminous Color")
    operandi.shader_layer_add(type="gradient", material=tag, effect="Luminous Color", input="Incidence",
                              color_keys=[{"at": 0, "color": pale}, {"at": 1.4, "color": list(color)}])

def worn(tag, amount=.12, size=40):
    """Uneven shine, as from handling: roughness goes up and down by about amount."""
    r = operandi.material_get(material=tag)["channels"]["roughness"]
    return _texture(tag, "noise", "Roughness", size, zone_1_value=max(.02, r - amount / 2), zone_2_value=min(1, r + amount))

def grain(tag, depth=.05, size=1):
    """Fine bumps, as on moulded plastic, rubber, leather or cast metal."""
    operandi.material_set(material=tag, bump_amplitude=depth / 1000)
    return _texture(tag, "noise", "Bump", size)

# ---- studio ----------------------------------------------------------------------------------

def _bounds(ids):
    lo, hi = [1e9] * 3, [-1e9] * 3
    for m in operandi.scene_snapshot(geometry="all")["meshes"]:
        if m["id"] not in ids: continue
        w = m["world"]
        for p in m["points"]:
            for k in range(3):
                v = p[0] * w[0][k] + p[1] * w[1][k] + p[2] * w[2][k] + w[3][k]
                lo[k] = min(lo[k], v); hi[k] = max(hi[k], v)
    return lo, hi

def _around(at, d, turn, tilt):
    y, p = math.radians(turn), math.radians(tilt)
    return ([at[0] + d * math.sin(y) * math.cos(p), at[1] + d * math.sin(p), at[2] + d * math.cos(y) * math.cos(p)], [-p, y, 0])

STYLES = {  # ground colour, sky, then the brightness of key, fill and rim
    "light": ((.55, .55, .55), .35, .75, .25, .8),
    "dark":  ((.05, .05, .055), .06, .8, .15, 1.3),
    "warm":  ((.30, .22, .15), .15, .8, .2, 1.0),
}

def studio(style="light", turn=25, tilt=12, lens=85, fill=.9, size=(1200, 900), key=1, rim=1, ground=None, key_side=-1):
    """Curved backdrop, three soft lights and an aimed camera, all sized to the visible parts.
    turn 0 looks at the front (+z), 90 from +x. fill is how much of the picture the model takes."""
    color, sky, k, f, r = STYLES[style]
    for i in _all():
        if i["name"].startswith(STUDIO) or i["name"] in ("Check Camera", "Check Key", "Check Fill"): operandi.run("item.delete", item=i["id"])
    for i in _all():
        if i["kind"] == "light": operandi.light_set(i["id"], render="No")
    ids = [i["id"] for i in _all() if i["kind"] == "mesh" and i.get("visible", True)]
    lo, hi = _bounds(ids)
    mid = [(a + b) / 2 for a, b in zip(lo, hi)]
    R = math.dist(lo, hi) / 2
    # backdrop: floor, a wide curve, a wall; turned to face the camera
    y = math.radians(turn); run = [(14, 0), (-7, 0)] + [(-7 - 6 * math.sin(a), 6 - 6 * math.cos(a)) for a in (math.pi / 2 * n / 24 for n in range(1, 25))] + [(-13, 24)]
    pts = [[mid[0] + R * (x * math.cos(y) + z * math.sin(y)), lo[1] + R * h, mid[2] + R * (-x * math.sin(y) + z * math.cos(y))] for z, h in run for x in (-30, 30)]
    operandi.put_items([{"name": STUDIO + " Backdrop", "kind": "mesh", "points": pts, "material": STUDIO + " Backdrop",
                         "polygons": [[2 * n, 2 * n + 1, 2 * n + 3, 2 * n + 2] for n in range(len(run) - 1)]}])
    operandi.material_set(material=STUDIO + " Backdrop", diffuse_color=list(ground or color), roughness=.6, specular_amount=.25)
    operandi.environment_set(type="Constant", zenith_color=[1, 1, 1], intensity=sky)
    # lights: size and distance follow the model, so the brightness does too
    for name, bright, t, up, d, s in (("Key", k * key, turn + 50 * key_side, 45, 4, 2.4), ("Fill", f, turn - 60 * key_side, 15, 5, 4), ("Rim", r * rim, turn - 150 * key_side, 40, 4, 2)):
        pos, rot = _around(mid, d * R, t, up)
        i = operandi.create_item("light.area", name=f"{STUDIO} {name}", position=pos, rotation=rot)
        operandi.light_set(i, width=s * R, height=s * R, intensity=math.pi * bright * (d / s) ** 2)
    cam = [i["id"] for i in _all() if i["kind"] == "camera"]
    cam = cam[0] if cam else operandi.create_item("camera", name="Camera")
    film_w = .036; film_h = film_w * size[1] / size[0]
    corners = [(a, b, c) for a in (lo[0], hi[0]) for b in (lo[1], hi[1]) for c in (lo[2], hi[2])]
    p = math.radians(tilt)
    back = (math.sin(y) * math.cos(p), math.sin(p), math.cos(y) * math.cos(p)); right = (math.cos(y), 0, -math.sin(y))
    up = (back[1] * right[2] - back[2] * right[1], back[2] * right[0] - back[0] * right[2], back[0] * right[1] - back[1] * right[0])
    dot = lambda a, b: sum(i * j for i, j in zip(a, b))
    d = max(dot(v, back) + max(abs(dot(v, right)) / film_w, abs(dot(v, up)) / film_h) * 2 * lens / 1000 / fill
            for v in ([c[k] - mid[k] for k in range(3)] for c in corners))
    pos, rot = _around(mid, d, turn, tilt)
    operandi.run("item.transform", item=cam, translation=pos, rotation=rot)
    operandi.camera_set(cam, focal_length=lens / 1000, film_width=film_w, film_height=film_h, focus_distance=d, target_distance=d, resolution=list(size), render_camera=True)
    print(f"Studio ready: model {[round((b - a) * 1000) for a, b in zip(lo, hi)]} mm, camera {cam} at {round(d * 1000)} mm")

# ---- checking --------------------------------------------------------------------------------

def check():
    bad, copies = [], {m["id"] for m in operandi.scene_snapshot()["meshes"] if m.get("instance_of")}   # an instance wears its source's material
    for i in _all():
        if i["kind"] != "mesh" or not i.get("visible", True) or i["id"] in copies: continue
        stack = operandi.item_get(i["id"]).get("mesh_stack") or []
        if any(s["type"] == "pmodel.materialTag.item" for s in stack): continue
        tags = operandi.mesh_get(i["id"], data=True).get("materials") or []
        if stack or not tags or "Default" in tags: bad.append(f"{i['name']}: has polygons without a material of its own")
    for l in operandi.shader_tree_get()["layers"]:
        if l["type"] == "Material":
            c = operandi.material_get(layer=l["layer"])["channels"]
            if c["transparent_amount"] > .5 and c["refractive_index"] < 1.05: bad.append(f"{l['name']}: refractive index 1, so it renders invisible")
            if c["luminous_intensity"] > 0 and max(c["diffuse_color"]) > .1: bad.append(f"{l['name']}: glows on top of a light colour and burns out white; make diffuse_color black")
        elif l["type"] in ("Noise", "Wood", "Weave", "Cellular", "Checker", "Grid", "Dots", "Ripples"):
            size = operandi.item_get(operandi.shader_tree_get(l["layer"])["locator"])["transform"]["scale"]
            if min(size) >= 1: bad.append(f"{l['name']}: texture is still {size[0]:g} m big")
    print("\n".join("- " + b for b in bad) or "Materials are fine.")

def judge(path):
    data = open(path, "rb").read(); at, raw = 8, b""
    while at < len(data):
        n, kind = struct.unpack(">I4s", data[at:at + 8]); body = data[at + 8:at + 8 + n]; at += 12 + n
        if kind == b"IHDR": w, h, bits, ctype = struct.unpack(">IIBB", body[:10])
        if kind == b"IDAT": raw += body
    c = {0: 1, 2: 3, 4: 2, 6: 4}[ctype] * bits // 8; raw = zlib.decompress(raw); row = w * c; prev = bytearray(row)
    burned = black = total = 0; levels = []
    for y in range(h):
        f = raw[y * (row + 1)]; cur = bytearray(raw[y * (row + 1) + 1:(y + 1) * (row + 1)])
        if f == 1:
            for i in range(c, row): cur[i] = (cur[i] + cur[i - c]) & 255
        elif f == 2: cur = bytearray((a + b) & 255 for a, b in zip(cur, prev))
        elif f == 3:
            for i in range(row): cur[i] = (cur[i] + (((cur[i - c] if i >= c else 0) + prev[i]) >> 1)) & 255
        elif f == 4:
            for i in range(row):
                a = cur[i - c] if i >= c else 0; b = prev[i]; e = prev[i - c] if i >= c else 0
                pa, pb, pc = abs(b - e), abs(a - e), abs(a + b - 2 * e)
                cur[i] = (cur[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else e)) & 255
        prev = cur
        if y % 4 == 0:
            for x in range(0, row, c * 4):
                px = cur[x:x + 3 * (bits // 8):bits // 8]; v = max(px); levels.append(v)
                burned += min(px) >= 253; black += v <= 5
    n = len(levels); levels.sort(); lo, md, hi = (levels[int(n * q)] for q in (.05, .5, .95))
    print(f"burned out {100 * burned / n:.1f} %, black {100 * black / n:.1f} %, dark/middle/bright {lo}/{md}/{hi} of 255")
    if burned > .01 * n: print("- Too much pure white: lower the lights (key=, rim=) or a glow's luminous_intensity.")
    if black > .1 * n: print("- Large pure black areas: raise the fill or use a lighter ground.")
    if hi - lo < 90: print("- Flat: more difference needed between key and fill, or between model and ground.")
    if burned <= .01 * n and black <= .1 * n and hi - lo >= 90: print("Brightness is fine. Now look at the picture itself.")
