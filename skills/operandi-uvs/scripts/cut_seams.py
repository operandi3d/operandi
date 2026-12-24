# Cuts a mesh open along good UV seams, so that a UV Unwrap step above it has
# borders to work from. Seams follow sharp edges, or the hidden side of
# rounded shapes. A Vertex Merge step after the unwrap closes the mesh again.
# channels:
#   sharp: float = 60.0  "Always Cut Edges Sharper Than (degrees)"
#   bend: float = 180.0  "Most Curvature in One Piece (degrees)"
#   hide: xyz = (0.0, -0.6, -1.0)  "Side Where Seams Should Go"
import math


def unit(a):
    n = math.sqrt(sum(x * x for x in a)) or 1.0
    return tuple(x / n for x in a)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def newell(pts):
    n = [0.0, 0.0, 0.0]
    for i in range(len(pts)):
        a, b = pts[i - 1], pts[i]
        for k in range(3):
            j, l = (k + 1) % 3, (k + 2) % 3
            n[k] += (a[j] - b[j]) * (a[l] + b[l]) / 2
    return n


class Groups:
    def __init__(self, n):
        self.up = list(range(n))

    def find(self, i):
        while self.up[i] != i:
            self.up[i] = self.up[self.up[i]]
            i = self.up[i]
        return i


def name_sides(P, faces, loops, edges, normal, area):
    """For boxy parts, rounded or not: 1 top, -1 bottom, 0 the walls round them,
    so that walls stay one strip. Round and slanted parts get no names."""
    part, sides = Groups(max(faces, default=0) + 1), {}
    for fs in edges.values():
        for g in fs[1:]:
            part.up[part.find(g)] = part.find(fs[0])
    whole = {}
    for f in faces:
        whole.setdefault(part.find(f), []).append(f)
    for fs in whole.values():
        flat = sum(area[f] for f in fs if max(abs(x) for x in normal[f]) > 0.99)
        if flat < 0.6 * sum(area[f] for f in fs):
            continue
        looks = {(k, normal[f][k] > 0) for f in fs for k in range(3) if abs(normal[f][k]) > 0.99}
        if len(looks) < 6:
            continue
        points = [P[v] for f in fs for v in loops[f]]
        size = [max(p[k] for p in points) - min(p[k] for p in points) for k in range(3)]
        thin = sorted(range(3), key=lambda k: size[k])
        axis = thin[0] if size[thin[0]] < 0.5 * size[thin[1]] else 1
        for f in fs:
            n = normal[f][axis]
            sides[f] = 0 if abs(n) < 0.5 else (1 if n > 0 else -1)
    return sides


def run(mesh, channels):
    P, solid = mesh.points, ("face", "subdiv", "catmull_clark", "patch")
    faces = [f for f, k in enumerate(mesh.kinds) if k in solid and len(mesh.polygons[f]) > 2]
    loops = {f: mesh.polygons[f] for f in faces}
    big = {f: newell([P[v] for v in loops[f]]) for f in faces}
    normal = {f: unit(n) for f, n in big.items()}
    area = {f: math.sqrt(dot(n, n)) for f, n in big.items()}
    hide = unit(channels["hide"])

    edges, around, turn = {}, {}, {}
    for f in faces:
        q = loops[f]
        for i, v in enumerate(q):
            edges.setdefault((min(q[i - 1], v), max(q[i - 1], v)), []).append(f)
            around.setdefault(v, []).append(f)
            a, b = unit(sub(P[q[i - 1]], P[v])), unit(sub(P[(q[(i + 1) % len(q)])], P[v]))
            turn[v] = turn.get(v, 0.0) + math.degrees(math.acos(max(-1.0, min(1.0, dot(a, b)))))
    rim = {v for e, fs in edges.items() if len(fs) != 2 for v in e}
    # How far each point is from lying on a sheet that can be flattened.
    curve = {v: abs(360.0 - t) for v, t in turn.items() if v not in rim}
    spike = {v for v, c in curve.items() if c > 35.0}

    sides = name_sides(P, faces, loops, edges, normal, area)
    inner = []
    for e, fs in edges.items():
        if len(fs) == 2:
            a, b = normal[fs[0]], normal[fs[1]]
            bend = math.degrees(math.acos(max(-1.0, min(1.0, dot(a, b)))))
            inner.append((round(bend, 1), round(dot(unit([x + y for x, y in zip(a, b)]), hide), 3), e, fs))
    inner.sort()

    # 1. Join polygons into pieces while they still flatten well.
    piece, inside = Groups(len(mesh.polygons)), {f: [f] for f in faces}

    def load(members):
        own = set(members)
        points = {v for f in own for v in loops[f] if v in curve and v not in spike}
        return sum(curve[v] for v in points if all(f in own for f in around[v]))

    def join(fs, most):
        a, b = piece.find(fs[0]), piece.find(fs[1])
        if a == b:
            return
        if (a, b) in refused or load(inside[a] + inside[b]) > most:
            refused.add((a, b))
            refused.add((b, a))
            return
        if len(inside[a]) < len(inside[b]):
            a, b = b, a
        piece.up[b] = a
        inside[a] += inside.pop(b)

    refused = set()
    for bend, _, e, fs in inner:
        if bend < channels["sharp"] and sides.get(fs[0]) == sides.get(fs[1]):
            join(fs, channels["bend"])
    total = sum(area.values())
    refused = set()
    for bend, _, e, fs in inner:   # leftovers too small to paint go to a neighbour
        small = min(sum(area[f] for f in inside[piece.find(x)]) for x in fs)
        if bend < 100.0 and sides.get(fs[0]) == sides.get(fs[1]) and small < 0.004 * total:
            join(fs, channels["bend"] * 2)

    # Straighten ragged borders on smooth surfaces: a polygon mostly among another
    # piece's polygons moves over. A few rounds only, so no piece melts away.
    label = {f: piece.find(f) for f in faces}
    soft = {}
    for bend, _, e, fs in inner:
        if bend < channels["sharp"] and sides.get(fs[0]) == sides.get(fs[1]):
            soft.setdefault(fs[0], []).append(fs[1])
            soft.setdefault(fs[1], []).append(fs[0])
    ring = {}
    for _ in range(10):
        moves = 0
        for f in faces:
            beyond = {label[g] for g in soft.get(f, ())} - {label[f]}
            if not beyond:
                continue
            if f not in ring:
                ring[f] = sorted({g for v in loops[f] for g in around[v]} - {f})
            votes = {}
            for g in ring[f]:
                votes[label[g]] = votes.get(label[g], 0.0) + area[g]
            best = max(sorted(beyond), key=lambda p: votes.get(p, 0.0))
            if votes.get(best, 0.0) > 1.001 * votes.get(label[f], 0.0):
                label[f] = best
                moves += 1
        if not moves:
            break
    inside = {}
    for f in faces:
        inside.setdefault(label[f], []).append(f)

    # 2. Inside each piece, sew edges in order from seen to hidden. The last
    #    ones stay cut, so closed shapes open up on the hidden side.
    sheet, sewn, cut_at = Groups(len(mesh.polygons)), set(), {}
    for bend, h, e, fs in sorted(inner, key=lambda x: (x[1], x[0])):
        if label[fs[0]] != label[fs[1]]:
            continue
        a, b = sheet.find(fs[0]), sheet.find(fs[1])
        if a != b:
            sheet.up[a] = b
            sewn.add(e)
        else:
            for v in e:
                cut_at.setdefault(v, set()).add(e)
    todo = [v for v in cut_at]
    border = {v for e, fs in edges.items() if len(fs) != 2 or label[fs[0]] != label[fs[1]] for v in e}
    for members in inside.values():   # a closed smooth shape needs one cut from end to end
        points = list({v for f in members for v in loops[f]})
        if not any(v in border or v in spike for v in points):
            a = max(points, key=lambda v: dot(sub(P[v], P[points[0]]), sub(P[v], P[points[0]])))
            border.update((a, max(points, key=lambda v: dot(sub(P[v], P[a]), sub(P[v], P[a])))))
    while todo:   # close every cut that ends in the middle of a piece
        v = todo.pop()
        if v in border or v in spike or len(cut_at.get(v, ())) != 1:
            continue
        e = cut_at[v].pop()
        other = e[0] if e[1] == v else e[1]
        cut_at[other].discard(e)
        sewn.add(e)
        todo.append(other)

    # 3. Give every side of a cut its own points.
    out, uses = mesh.copy(), {}
    for v, fs in around.items():
        fans = {f: f for f in fs}

        def top(f):
            while fans[f] != f:
                f = fans[f]
            return f

        for f in fs:
            q = loops[f]
            i = q.index(v)
            for w in (q[i - 1], q[(i + 1) % len(q)]):
                e = (min(v, w), max(v, w))
                if e in sewn:
                    a, b = edges[e]
                    fans[top(a)] = top(b)
        for f in fs:
            uses.setdefault((v, top(f)), []).append(f)
    polygons = [list(q) for q in mesh.polygons]
    seen = set()
    for (v, _), fs in uses.items():
        n = v
        if v in seen:
            n = out.add_point(P[v])
        seen.add(v)
        for f in fs:
            polygons[f] = [n if (w == v) else w for w in polygons[f]]
    out.polygons = polygons
    if mesh.creases:   # both sides of a cut keep the edge's weight, on their own points
        out.creases = {}
        for old, new in zip(mesh.polygons, polygons):
            for i in range(len(old)):
                w = mesh.creases.get((min(old[i - 1], old[i]), max(old[i - 1], old[i])))
                if w is not None and new[i - 1] != new[i]:
                    out.creases[min(new[i - 1], new[i]), max(new[i - 1], new[i])] = w
    print("%d UV pieces" % len({sheet.find(f) for f in faces}))
    return out
