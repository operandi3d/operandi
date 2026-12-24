# Hard surface helpers for Operandi. Load at the top of every python_run script:
#   exec(open("<this folder>/hs.py").read())
# All sizes are MILLIMETRES, all angles DEGREES, Y is up, positions are world
# positions of the part's origin: a box's middle, height 0 of a turned outline
# (loft sections already hold world positions). Every helper returns the item id and builds
# live Mesh Stack steps, so any value can be changed later.
import math, json, operandi as o

def _every(): return {i["id"] for i in o.items()}
def _op(item, type, **v):
    """Put a step on top of item's stack; returns its address."""
    o.run("select.item", item=item)
    before = {s["op"] for s in o.item_get(item).get("mesh_stack", [])}
    o.run("meshop.create", type=type)
    op = next(s["op"] for s in o.item_get(item)["mesh_stack"] if s["op"] not in before)
    if v: o.meshop_set(op, v)
    return op
def _rule(type, **v):
    """Limit the step just made."""
    o.run("selop.create", type=type)
    if v: o.run("selop.edit", index=0, values=v)
def find(name):
    """Id of the item called name."""
    return next(i["id"] for i in o.items() if i["name"] == name)
def new(name):
    if any(i["name"] == name for i in o.items()): raise ValueError(f"there is already a part called {name}")
    return o.create_item("mesh", name=name, parent=None)
def place(item, at=(0, 0, 0), turn=(0, 0, 0)):
    """Put a part at this world position with this turn, whatever it had before. turn = degrees about x, y, z."""
    o.run("item.transform", item=item, translation=[c/1000 for c in at], rotation=[math.radians(c) for c in turn])
    return item
def shift(by, *items):
    """Move parts by (x, y, z) mm from where they are now."""
    for i in items:
        w = next(m["world"] for m in o.scene_snapshot()["meshes"] if m["id"] == i)
        o.run("item.transform", item=i, translation=[w[3][k]+by[k]/1000 for k in range(3)])
def hide(*items):
    for i in items: o.run("item.visibility", item=i, visible=False)

# --- shapes -----------------------------------------------------------------
def box(name, size, at=(0, 0, 0), r=2, turn=(0, 0, 0), grid=None):
    """Box with rounded edges. size = full x, y, z. r = edge radius."""
    r = min(r, 0.49*min(size)); g = grid or max(size)/30
    seg = [max(1, round((s-2*r)/g)) for s in size]
    i = new(name)
    _op(i, "prim.cube.item", sizeX=size[0]/1000, sizeY=size[1]/1000, sizeZ=size[2]/1000, radius=r/1000,
        segmentsR=4, segmentsX=seg[0], segmentsY=seg[1], segmentsZ=seg[2])
    return place(i, at, turn)
def turned(name, outline, at=(0, 0, 0), axis="y", sides=64):
    """Round part. outline = [(radius, height), ...] along the axis, first and last radius 0 for a solid.
    axis = "x", "y" or "z": where the height direction points."""
    i = new(name)
    o.mesh_set([(r/1000, h/1000, 0) for r, h in outline], [list(range(len(outline)))], item=i, kinds=["line"])
    _op(i, "radial.sweep.item", sides=sides)
    return place(i, at, {"y": (0, 0, 0), "x": (0, 0, -90), "z": (90, 0, 0)}[axis])
def _rings(sections, along, square):
    def ring(q): k = 0.42 + 0.5*q; return [(-1, -k), (-k, -1), (k, -1), (1, -k), (1, k), (k, 1), (-k, 1), (-1, k)]
    s = [tuple(map(float, q)) if len(q) > 5 else tuple(map(float, q))+(square,) for q in sections]
    def lerp(a, b, t): return tuple(p+(q-p)*t for p, q in zip(a, b))
    s = [s[0], lerp(s[0], s[1], .12)] + s[1:-1] + [lerp(s[-1], s[-2], .12), s[-1]]   # keeps the ends firm
    put = {"y": lambda t, p, q: (p, t, q), "z": lambda t, p, q: (p, q, t), "x": lambda t, p, q: (t, p, q)}[along]
    return [tuple(c/1000 for c in put(t, a+u*w/2, b+v*d/2)) for t, a, b, w, d, q in s for u, v in ring(q)]
def loft(name, sections, along="y", square=0.6):
    """Smooth moulded shape through cross-sections, for bodies and grips.
    along "y": sections = [(y, x, z, width_x, depth_z), ...] from the bottom up.
    along "z": sections = [(z, x, y, width_x, height_y), ...] from the back forward.
    along "x": sections = [(x, y, z, height_y, depth_z), ...] from left to right.
    square: 0 = oval, 1 = square corners. A sixth number in a section sets it for that section alone."""
    P = _rings(sections, along, square); n, F = len(P)//8, []
    for j in range(n-1):
        for m in range(8): a, b = j*8+m, j*8+(m+1) % 8; F.append([a, a+8, b+8, b])
    for base, flip in ((0, False), ((n-1)*8, True)):                 # quads only on the ends
        for q in ((0, 1, 6, 7), (1, 2, 5, 6), (2, 3, 4, 5)):
            f = [base+c for c in q]; F.append(f[::-1] if flip else f)
    if along != "y": F = [f[::-1] for f in F]
    i = new(name); o.mesh_set(P, F, item=i); o.run("select.item", item=i)
    o.subdivision_set(item=i, toggle="catmull_clark", catmull_clark_level=3, catmull_clark_render_level=3)
    return i
def reshape(item, sections, along="y", square=0.6):
    """Give an existing loft new sections (the same number of them). Everything built on it follows."""
    o.mesh_set(_rings(sections, along, square), item=item); return item
def _cage(item, move):
    o.mesh_set([tuple(c/1000 for c in move([c*1000 for c in p])) for p in o.mesh_get(item)["points"]], item=item); return item   # points only: the smoothing stays
def stretch(item, axis, beyond, mm):
    """Make a loft longer: everything past `beyond` (mm on that axis) moves by mm. A minus sign shortens from the other end."""
    k = "xyz".index(axis); return _cage(item, lambda p: [c+(mm if j == k and (p[k] > beyond if mm > 0 else p[k] < beyond) else 0) for j, c in enumerate(p)])
def fatten(item, x=1, y=1, z=1):
    """Scale a loft about its own middle, e.g. x=1.2, y=1.2 for a housing that runs along z.
    Its underside drops too: shift the loft afterwards if something hangs from it."""
    P = o.mesh_get(item)["points"]; mid = [500*(min(p[k] for p in P)+max(p[k] for p in P)) for k in range(3)]
    return _cage(item, lambda p: [m+(c-m)*f for c, m, f in zip(p, mid, (x, y, z))])

# --- joining and cutting ------------------------------------------------------
def _creases(item, limit=100):
    """How many edges of the finished mesh fold sharper than limit degrees."""
    m = next(q for q in o.scene_snapshot(geometry=[item])["meshes"] if q["id"] == item); P = m["points"]; E = {}
    for f in m["polygons"]:
        n = [0.0]*3
        for a, b in zip(f, list(f[1:])+[f[0]]):
            a, b = P[a], P[b]
            for k in range(3): n[k] += (a[(k+1) % 3]-b[(k+1) % 3])*(a[(k+2) % 3]+b[(k+2) % 3])
        l = math.sqrt(sum(c*c for c in n)) or 1; n = [c/l for c in n]
        for a, b in zip(f, list(f[1:])+[f[0]]): E.setdefault((min(a, b), max(a, b)), []).append(n)
    return sum(1 for q in E.values() if len(q) == 2 and sum(a*b for a, b in zip(*q)) < math.cos(math.radians(limit)))
def blend(name, parts, width=6):
    """One moulded body from overlapping parts, with a soft fillet of width mm where they meet. Live: move a part and it follows."""
    o.run("select.item", item=parts[0]); was = _every(); o.run("meshblend.new")
    i = (_every()-was).pop(); o.run("select.item", item=i); o.run("item.name", name=name)
    for p in parts[1:]: o.run("meshblend.addSource", item=i, source=p, role="primary")
    hide(*parts); fit(i, width); return i
def fit(item, width=6):
    """Set a blend's fillet to width mm, or the widest that stays clean. Run it again after moving or reshaping its parts."""
    i, name = item, next(q["name"] for q in o.items() if q["id"] == item)
    shown = next(m["visible"] for m in o.scene_snapshot()["meshes"] if m["id"] == i)
    top = o.item_get(i)["mesh_stack"][0]; op, parts = top["op"], [q["item"] for q in top["values"]["sources"]]; probe = copy_of(name+" probe", i); _op(probe, "pmodel.triangulate.item")
    base = sum(_creases(p) for p in parts)
    for f in (1, .85, .7, .55, .4, .28, .18):                       # a fillet too wide for the shape folds over: step down until it is clean
        o.meshop_set(op, {"stripWidth": width*f/1000, "stripRows": 4})
        st = [q["status"] for q in o.item_get(i)["mesh_stack"]+o.item_get(probe)["mesh_stack"]]
        n = _creases(i)-base
        if st == ["ok"]*3 and n <= 0: break
    if f == 1: print(f"{name}: fillet {width:.1f} mm, clean")
    else: print(f"{name}: fillet narrowed to {width*f:.1f} mm so it fits" if st == ["ok"]*3 else f"{name}: PROBLEM {st}")
    o.run("item.delete", item=probe); o.run("item.visibility", item=i, visible=shown)
def copy_of(name, source):
    """Live copy of another part, so it can get its own cuts, colour or thickness. Hides the source."""
    i = new(name); _op(i, "pmodel.meshmerge", sources=[source])
    n = o.item_get(source).get("subdivision", {}).get("catmull_clark_polygons")
    if n:                                                            # a loft: smooth it with steps, 4000 polygons at most, and
        _op(i, "subdivide.tool.item")                                # not while drawing, which tears every later cut open
        while n*16 <= 4000: _op(i, "subdivide.tool.item"); n *= 4
        _op(i, "freeze.meshop.item")                                 # plain polygons from here on: smoothed ones shade smeared round a cut
        o.subdivision_set(item=i, catmull_clark_level=0, catmull_clark_render_level=0)
    hide(source); return i
def _plain(cutter):
    """A box made by box() needs no grid to cut with; without one the result stays light."""
    top = (o.item_get(cutter).get("mesh_stack") or [{}])[0]
    if top.get("type") == "prim.cube.item": o.meshop_set(top["op"], {"segmentsX": 1, "segmentsY": 1, "segmentsZ": 1})
def cut(item, *cutters):
    """Really cut the cutters out of item."""
    _op(item, "pmodel.triangulate.item")                             # flat triangles cut cleanly, bent quads tear
    for c in cutters: _plain(c); _op(item, "boolean.meshop.item", driver=c, mode=2); _op(item, "pmodel.triangulate.item")
    hide(*cutters); return item
def keep_inside(item, region):
    """Keep only what lies inside region."""
    _plain(region); _op(item, "pmodel.triangulate.item"); _op(item, "boolean.meshop.item", driver=region, mode=1); hide(region); return item
def grow(item, mm):
    """Push the whole surface out (or in, with a minus)."""
    _op(item, "xfrm.push.item", dist=mm/1000); return item
def skin(name, source, region, up=1.0):
    """A pad (rubber, label, trim band) that follows source's surface inside region and stands up mm above it.
    region = a part, usually a box(). Hides source, like copy_of: skin the hidden Form, not the Shell."""
    i = keep_inside(grow(copy_of(name, source), up), region)         # grow first: growing a cut edge makes it ragged
    if all(q["status"] == "ok" for q in o.item_get(i)["mesh_stack"]): return i
    o.run("item.delete", item=i)                                     # the whole form folds over when grown: cut first after all
    print(f"{name}: cut first, then raised. Look closely at its rim, it can come out ragged")
    return grow(keep_inside(copy_of(name, source), region), up)

# --- repeats, edges, colour ----------------------------------------------------
def row(item, count, step):
    """count copies in a line; step = (x, y, z) mm from one to the next, in the part's own axes."""
    k = max(range(3), key=lambda a: abs(step[a])); n = [1, 1, 1]; n[k] = count
    _op(item, "array.clone.item", numX=n[0], numY=n[1], numZ=n[2], offX=step[0]/1000, offY=step[1]/1000, offZ=step[2]/1000); return item
def around(item, count, axis="y"):
    """count copies round the world axis through the origin; the part must sit away from that axis.
    Then place() the RESULT where it belongs. Returns the ring as a new item."""
    i = copy_of(o.item_get(item)["name"]+" ring", item); v = {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}[axis]
    _op(i, "radial.array.item", sides=count, axis="xyz".index(axis), vecX=v[0], vecY=v[1], vecZ=v[2]); hide(item); return i
def soften(item, mm=0.6, angle=35):
    """Round every edge sharper than angle. For whole boxes and turned parts; not after cut()."""
    _op(item, "edge.bevel.item", inset=mm/1000, segments=2); _rule("operandi.edgeAngle.selop", min=angle); return item
def paint(item, name, rgb, rough=0.45, metal=0.0):
    """Colour a part. rgb 0-1. Do it last, after every cut."""
    _op(item, "pmodel.materialTag.item", materialName=name)
    o.material_set(name, diffuse_color=list(rgb), roughness=rough, metallic=metal); return item

# --- checking -------------------------------------------------------------------
def report():
    """Print every visible part's real size and place, then failed steps, parts that touch nothing, and wrong heights."""
    snap = o.scene_snapshot(geometry="all"); B, bad = {}, []
    for m in snap["meshes"]:
        for s in o.item_get(m["id"]).get("mesh_stack", []):
            if s["enabled"] and s["status"] != "ok" and not (isinstance(s["status"], dict) and s["status"].get("notes") and not any(q.get("problem") for q in s["status"]["notes"])): bad.append(f'{m["name"]}: {s["label"]} says {json.dumps(s["status"])[:200]}')
        if not m["visible"] or not m.get("points"): continue
        w = m["world"]; P = [[sum(p[r]*w[r][k] for r in range(3))+w[3][k] for k in range(3)] for p in m["points"]]
        B[m["name"]] = [[min(p[k] for p in P)*1000 for k in range(3)], [max(p[k] for p in P)*1000 for k in range(3)]]
    for n, (lo, hi) in B.items():
        print(f'{n}: x {lo[0]:.0f}..{hi[0]:.0f}  y {lo[1]:.0f}..{hi[1]:.0f}  z {lo[2]:.0f}..{hi[2]:.0f}  size ' + " x ".join(f"{b-a:.0f}" for a, b in zip(lo, hi)))
        if len(B) > 1 and not any(m != n and all(lo[k] <= h[k] and l[k] <= hi[k] for k in range(3)) for m, (l, h) in B.items()): bad.append(f"{n} touches nothing")
    if B: print("WHOLE: " + " x ".join(f"{max(b[1][k] for b in B.values())-min(b[0][k] for b in B.values()):.0f}" for k in range(3)), "mm, lowest y", round(min(b[0][1] for b in B.values()), 1))
    print("PROBLEMS:\n- " + "\n- ".join(bad) if bad else "No failed steps, nothing floating.")
def camera(turn=35, tilt=18):
    """Aim a camera at the whole model with soft lights. Then call the render tool. turn 0 = from +z, 90 = from +x."""
    names = {i["name"]: i["id"] for i in o.items()}
    P = [[sum(p[r]*m["world"][r][k] for r in range(3))+m["world"][3][k] for k in range(3)] for m in o.scene_snapshot(geometry="all")["meshes"] if m["visible"] for p in m.get("points", [])]
    lo, hi = [min(p[k] for p in P) for k in range(3)], [max(p[k] for p in P) for k in range(3)]
    T, R = [(a+b)/2 for a, b in zip(lo, hi)], math.dist(lo, hi)/2
    def aim(i, d, y, t):
        y, t = math.radians(y), math.radians(t)
        o.run("item.transform", item=i, translation=[T[0]+d*math.sin(y)*math.cos(t), T[1]+d*math.sin(t), T[2]+d*math.cos(y)*math.cos(t)], rotation=[-t, y, 0])
    cam = names.get("Check Camera") or o.create_item("camera", name="Check Camera", parent=None)
    o.camera_set(item=cam, focal_length=.07, render_camera=True); aim(cam, R*5.4, turn, tilt)
    for n, d, y, t, s, e in (("Check Key", 5, turn-60, 45, 3, 1.3), ("Check Fill", 6, turn+50, 25, 4, .8)):
        i = names.get(n) or o.create_item("light.area", name=n, parent=None)
        aim(i, R*d, y, t); o.light_set(item=i, width=R*s, height=R*s, intensity=e)
