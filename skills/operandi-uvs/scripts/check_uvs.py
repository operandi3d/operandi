"""Check the UVs of the finished meshes (Mesh Stack steps included). Run it with python_run.

Set these first if the defaults don't fit:
ITEMS = [ids]     only these meshes (default: every shown mesh)
MAP = "Texture"   the UV map to check
SHARED = True     the meshes share one texture, so they mustn't overlap each other
SIZE = 1024       texture size in pixels, for the gaps
"""
import math
import operandi

_g = globals()
ITEMS, MAP = _g.get("ITEMS"), _g.get("MAP", "Texture")
SHARED, SIZE = _g.get("SHARED", False), _g.get("SIZE", 1024)
GRID = 512


def _sub(a, b):
    return [x - y for x, y in zip(a, b)]


def _tri_stretch(p, q):
    """Singular values (largest, smallest) of the 3D to UV map of a triangle, and its 3D area."""
    e1, e2 = _sub(p[1], p[0]), _sub(p[2], p[0])
    l1 = math.sqrt(sum(x * x for x in e1))
    if l1 < 1e-12:
        return None
    x2 = sum(a * b for a, b in zip(e1, e2)) / l1
    y2 = math.sqrt(max(sum(x * x for x in e2) - x2 * x2, 0))
    if y2 < 1e-12:
        return None
    u1, u2 = _sub(q[1], q[0]), _sub(q[2], q[0])
    ax, ay = u1[0] / l1, u1[1] / l1
    bx, by = (u2[0] - ax * x2) / y2, (u2[1] - ay * x2) / y2
    s, d = ax * ax + ay * ay + bx * bx + by * by, abs(ax * by - ay * bx)
    r = math.sqrt(max(s * s - 4 * d * d, 0))
    return math.sqrt((s + r) / 2), math.sqrt(max((s - r) / 2, 0)), l1 * y2 / 2


def _area(q):
    return sum(q[i - 1][0] * q[i][1] - q[i][0] * q[i - 1][1] for i in range(len(q))) / 2


def _cells(q):
    """Grid cells whose centre lies in the polygon (even-odd rule)."""
    lo = max(int(math.floor(min(v for _, v in q) * GRID - .5)), -GRID)
    hi = min(int(math.ceil(max(v for _, v in q) * GRID)), 4 * GRID)
    for y in range(lo, hi + 1):
        c, xs = (y + .5) / GRID, []
        for i in range(len(q)):
            (u0, v0), (u1, v1) = q[i - 1], q[i]
            if (v0 <= c) != (v1 <= c):
                xs.append(u0 + (c - v0) * (u1 - u0) / (v1 - v0))
        xs.sort()
        for a, b in zip(xs[::2], xs[1::2]):
            for x in range(math.ceil(a * GRID - .5), math.ceil(b * GRID - .5)):
                yield x, y


def _islands(polys, uvs):
    """Island number per polygon: polygons that share an edge in 3D and in UV."""
    parent = list(range(len(polys)))

    def find(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    seen = {}
    for f, (loop, q) in enumerate(zip(polys, uvs)):
        if not q:
            continue
        for i in range(len(loop)):
            ends = sorted([(loop[i - 1], q[i - 1]), (loop[i], q[i])])
            known = seen.setdefault((ends[0][0], ends[1][0]), [])
            for g, spots in known:
                if all(math.dist(p, e[1]) < 2e-5 for p, e in zip(spots, ends)):
                    parent[find(f)] = find(g)
            known.append((f, [e[1] for e in ends]))
    return [find(i) for i in range(len(polys))]


def _meshes():
    shot = operandi.query("operandi.scene.snapshot geometry:all maps:all")
    for m in shot["meshes"]:
        if m["visible"] and m["polygons"] and (not ITEMS or int(m["id"]) in ITEMS):
            yield m


def _read(m):
    rows = [r[:3] for r in m["world"][:3]]
    pts = [[sum(a * b for a, b in zip(r, p)) for r in rows] for p in m["points"]]
    values = next((v["values"] for v in m["maps"] if v["kind"] == "uv" and v["name"] == MAP), None)
    uvs, n = [], 0
    for loop in m["polygons"]:
        q = values[n:n + len(loop)] if values else [None]
        uvs.append(None if None in q else q)
        n += len(loop)
    # Outline and path curves arrive as polygons without UVs that share no edge.
    uses = {}
    for loop in m["polygons"]:
        for i in range(len(loop)):
            e = frozenset((loop[i - 1], loop[i]))
            uses[e] = uses.get(e, 0) + 1
    keep = [f for f, loop in enumerate(m["polygons"]) if uvs[f] or len(m["polygons"]) == 1 or any(
        uses[frozenset((loop[i - 1], loop[i]))] > 1 for i in range(len(loop)))]
    return pts, [m["polygons"][f] for f in keep], [uvs[f] for f in keep]


def _gap(owner, limit):
    """Smallest distance in grid cells between two islands, up to limit."""
    near = ((1, 0), (-1, 0), (0, 1), (0, -1))
    rim = [(c, who) for c, who in owner.items() if any(owner.get((c[0] + i, c[1] + j)) != who for i, j in near)]
    for d in range(1, limit + 1):
        ring = [(x, y) for x in range(-d, d + 1) for y in range(-d, d + 1) if max(abs(x), abs(y)) == d]
        for (x, y), who in rim:
            if any(owner.get((x + i, y + j), who) != who for i, j in ring):
                return d - 1
    return limit


def check():
    owner, dens_all, everyone = {}, [], set()
    for m in _meshes():
        pts, polys, uvs = _read(m)
        name = "%s (%s)" % (m["name"], m["id"])
        bad = []
        none = [f for f, q in enumerate(uvs) if q is None]
        if len(none) == len(polys):
            print("FIX  %s: no UVs in map %r" % (name, MAP))
            continue
        if none:
            bad.append("%d of %d polygons have no UVs" % (len(none), len(polys)))
        isl = _islands(polys, uvs)
        if not SHARED:
            owner = {}
        flipped = zero = outside = 0
        clash, twice, cells, dens, stretch, area_all = set(), 0, 0, {}, 0, 0
        for f, (loop, q) in enumerate(zip(polys, uvs)):
            if not q:
                continue
            a = _area(q)
            flipped += a < -1e-12
            zero += abs(a) <= 1e-12
            outside += any(c < -1e-4 or c > 1.0001 for p in q for c in p)
            for i in range(1, len(loop) - 1):
                s = _tri_stretch([pts[loop[k]] for k in (0, i, i + 1)], [q[k] for k in (0, i, i + 1)])
                if s:
                    big, small, ar = s
                    stretch += (big / small > 1.5 if small > 1e-9 else True) * ar
                    area_all += ar
                    d = dens.setdefault(isl[f], [0, 0])
                    d[0] += big * small * ar
                    d[1] += ar
            who = (m["id"], isl[f])
            for c in _cells(q):
                cells += 1
                if c in owner:
                    clash.add(f)
                    twice += 1
                    everyone.add(c)
                owner[c] = who
        scale = sorted(math.sqrt(a / b) for a, b in dens.values() if b)
        total = math.sqrt(sum(a for a, _ in dens.values()) / max(sum(b for _, b in dens.values()), 1e-12))
        dens_all.append((total, name))
        if outside:
            bad.append("%d polygons outside 0-1" % outside)
        if flipped:
            bad.append("%d mirrored polygons" % flipped)
        if zero:
            bad.append("%d polygons with no UV area" % zero)
        if clash:
            mids = [[1000 * sum(pts[i][k] for i in polys[f]) / len(polys[f]) for k in range(3)] for f in sorted(clash)]
            bad.append("%d polygons overlap others (%.2f %% of the used area), near x y z mm: %s" % (
                len(clash), 100 * twice / max(cells, 1), "; ".join("%.0f %.0f %.0f" % tuple(c) for c in mids[::max(1, math.ceil(len(mids) / 5))])))
        if stretch > .1 * area_all:
            bad.append("%d %% of the surface is stretched more than 1.5 to 1" % round(100 * stretch / area_all))
        if scale and scale[-1] > 1.3 * scale[0]:
            bad.append("islands differ in scale %.1f to 1" % (scale[-1] / max(scale[0], 1e-9)))
        used = len([c for c in owner if 0 <= c[0] < GRID and 0 <= c[1] < GRID]) / GRID ** 2
        n = len(set(i for i, q in zip(isl, uvs) if q))
        gap = _gap(owner, 8) * SIZE / GRID
        if n > 60 and n > len(polys) / 4:
            bad.append("torn into %d islands: a script step isn't approved or failed, or the mesh has loose or doubled polygons" % n)
        if n > 1 and gap < 4 * SIZE / 1024 and not SHARED:
            bad.append("islands closer than %d pixels" % (4 * SIZE / 1024))
        print("%s %s: %d polygons, %d islands, %d %% of the square used, %d pixels per metre%s" % (
            "FIX " if bad else "ok  ", name, len(polys), n, round(used * 100), round(total * SIZE),
            "".join("\n       - " + b for b in bad)))
    if SHARED and dens_all:
        used = len(owner) / GRID ** 2
        print("Together: %d %% of the square used, smallest gap about %d pixels" % (
            round(used * 100), _gap(owner, 8) * SIZE / GRID))
        lo, hi = min(dens_all), max(dens_all)
        if hi[0] > 1.3 * lo[0]:
            print("FIX  %s has %.1f times the resolution of %s" % (hi[1], hi[0] / max(lo[0], 1e-9), lo[1]))


check()
