# Send this whole file as the `code` of python_run. It changes nothing.
# Reads the FINISHED meshes (Mesh Stacks applied, world space) and prints one
# line per visible mesh, then the problems it found.
import math, operandi

FOLD = 120  # degrees; a bevel wider than the part folds edges back past this
snap = operandi.scene_snapshot(geometry="all")
problems, boxes, total = [], [], None

def apply(w, p):
    return tuple(p[0]*w[0][k] + p[1]*w[1][k] + p[2]*w[2][k] + w[3][k] for k in range(3))

def newell(pts):
    n = [0.0, 0.0, 0.0]
    for a, b in zip(pts, pts[1:] + pts[:1]):
        n[0] += (a[1]-b[1])*(a[2]+b[2]); n[1] += (a[2]-b[2])*(a[0]+b[0]); n[2] += (a[0]-b[0])*(a[1]+b[1])
    l = math.sqrt(sum(c*c for c in n))
    return [c/l for c in n] if l > 1e-14 else None

def box(pts):
    return [min(p[k] for p in pts) for k in range(3)], [max(p[k] for p in pts) for k in range(3)]

fmt = lambda v: "(" + ", ".join(f"{c*1000:.1f}" for c in v) + ")"
for m in snap["meshes"]:
    name = m["name"]
    for op in operandi.item_get(m["id"]).get("mesh_stack", []):
        notes = op["status"].get("notes") if isinstance(op["status"], dict) else None   # plain remarks aren't problems
        if op["enabled"] and op["status"] != "ok" and not (notes and not any(n.get("problem") for n in notes)):
            problems.append(f"{name}: step {op['op']} {op['label']} says {op['status']}")
    if not m["visible"] or not m.get("points") or name.startswith("Studio"):  # the photo backdrop isn't part of the model
        continue
    pts = [apply(m["world"], p) for p in m["points"]]
    same = list(range(len(pts)))
    if any("boolean" in op["type"] for op in operandi.item_get(m["id"]).get("mesh_stack", [])):
        first = {}  # cut walls come with their own copies of the rim's points: count those as joined
        same = [first.setdefault(tuple(round(c, 7) for c in p), i) for i, p in enumerate(pts)]
    polys, at = [], 0
    for p in m["polygons"]:  # curves come along with no normals: leave them out
        if len(p) > 2 and any(m["normals"][at]): polys.append([same[i] for i in p])
        at += len(p)
    if not polys:
        problems.append(f"{name}: no polygons to render"); continue
    parent = list(range(len(pts)))
    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]; i = parent[i]
        return i
    edges, normals, flat = {}, [], 0
    for f, poly in enumerate(polys):
        n = newell([pts[i] for i in poly]); normals.append(n); flat += n is None
        for a, b in zip(poly, poly[1:] + poly[:1]):
            parent[root(a)] = root(b); edges.setdefault((min(a, b), max(a, b)), []).append(f)
    pieces = {}
    for f, poly in enumerate(polys):
        pieces.setdefault(root(poly[0]), []).append(f)
    open_pieces = {root(e[0]) for e, fs in edges.items() if len(fs) == 1}
    folds = sum(1 for fs in edges.values() if len(fs) == 2 and normals[fs[0]] and normals[fs[1]]
                and sum(a*b for a, b in zip(normals[fs[0]], normals[fs[1]])) < math.cos(math.radians(FOLD)))
    inside = 0
    for r, fs in pieces.items():
        boxes.append((name, *box([pts[i] for f in fs for i in polys[f]])))
        mid = [(a+b)/2 for a, b in zip(*boxes[-1][1:])]
        vol, near = 0.0, lambda i: [a-b for a, b in zip(pts[i], mid)]
        for f in fs:
            a = near(polys[f][0])
            for i, j in zip(polys[f][1:], polys[f][2:]):
                b, c = near(i), near(j)
                vol += a[0]*(b[1]*c[2]-b[2]*c[1]) - a[1]*(b[0]*c[2]-b[2]*c[0]) + a[2]*(b[0]*c[1]-b[1]*c[0])
        inside += vol < 0
    lo, hi = box([pts[i] for p in polys for i in p])
    total = (lo, hi) if total is None else ([min(a, b) for a, b in zip(lo, total[0])], [max(a, b) for a, b in zip(hi, total[1])])
    print(f"{name} (id {m['id']}): {len(polys)} polygons, {len(pieces)} piece(s), min {fmt(lo)} max {fmt(hi)} mm")
    if inside: problems.append(f"{name}: {inside} piece(s) inside out (flip the polygons, unless it is an open lining meant to be seen from inside)")
    if open_pieces: problems.append(f"{name}: {len(open_pieces)} piece(s) with open edges (fine only for sheets)")
    if folds: problems.append(f"{name}: {folds} edge(s) folded sharper than {FOLD} deg (a bevel wider than the part, or a thin rim or slot; square-cut bands and slots are fine: look closely)")
    if flat: problems.append(f"{name}: {flat} polygon(s) with no area")
for i, (name, lo, hi) in enumerate(boxes):
    if len(boxes) > 1 and not any(all(lo[k] <= h[k] + 1e-5 and l[k] <= hi[k] + 1e-5 for k in range(3))
                                  for j, (_, l, h) in enumerate(boxes) if j != i):
        problems.append(f"{name}: a piece at {fmt(lo)} mm touches nothing")
if total: print(f"WHOLE: size {fmt([b-a for a, b in zip(*total)])} mm, lowest point y = {total[0][1]*1000:.2f} mm")
print("PROBLEMS:" if problems else "No problems found.", *problems, sep="\n- " if problems else "")
