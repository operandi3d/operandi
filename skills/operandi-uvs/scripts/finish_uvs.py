# Tidies and packs UV pieces: bent strips and fans of quads become straight
# rectangles where that stretches nothing by more than the limit, up on the
# model is up in the texture, every piece gets the same resolution, and all
# are packed into the 0-1 square. The last step of the stack.
# channels:
#   map: string = "Texture"  "UV Map"
#   limit: float = 0.15  "Most Stretch Allowed (0-1)"
#   gap: float = 0.006  "Space Between Pieces (of the square)"
import math


def upward(P, loop, q):
    """The UV direction of up (or of -Z on level polygons), weighted by area."""
    a, b, c = (P[loop[i]] for i in (0, 1, 2))
    x, y = [t - s for s, t in zip(a, b)], [t - s for s, t in zip(a, c)]
    xx, yy, xy = sum(s * s for s in x), sum(s * s for s in y), sum(s * t for s, t in zip(x, y))
    det = xx * yy - xy * xy
    if det <= 1e-24:
        return 0.0, 0.0
    level = abs(x[2] * y[0] - x[0] * y[2]) > 0.95 * math.sqrt(det)
    dx, dy = (-x[2], -y[2]) if level else (x[1], y[1])
    s, t = (dx * yy - dy * xy) / math.sqrt(det), (dy * xx - dx * xy) / math.sqrt(det)
    return (s * (q[1][0] - q[0][0]) + t * (q[2][0] - q[0][0]),
            s * (q[1][1] - q[0][1]) + t * (q[2][1] - q[0][1]))


def turn(P, F, new, faces, square):
    """Turn a piece upright, by quarter turns if it is straight. Long thin
    pieces lie flat instead, so they pack side by side."""
    ways = [upward(P, F[f], new[f]) for f in faces if len(F[f]) > 2]
    u, v = sum(w[0] for w in ways), sum(w[1] for w in ways)
    angle = math.pi / 2 - math.atan2(v, u) if math.hypot(u, v) > 1e-12 else 0.0
    if square:
        angle = round(angle / (math.pi / 2)) * math.pi / 2
    spots = [p for f in faces for p in new[f]]

    def box(a):
        us = [p[0] * math.cos(a) - p[1] * math.sin(a) for p in spots]
        vs = [p[0] * math.sin(a) + p[1] * math.cos(a) for p in spots]
        return max(us) - min(us), max(vs) - min(vs)

    steps = 4 if square else 72
    flat = min((k * 2 * math.pi / steps for k in range(steps)), key=lambda a: box(a)[1])
    if box(flat)[0] > 4.0 * box(flat)[1]:
        # Of the two ways to lie flat, take the one nearer upright.
        angle = min((flat, flat + math.pi), key=lambda a: -math.cos(a - angle))
    c, s = math.cos(angle), math.sin(angle)
    for f in faces:
        new[f] = [(p[0] * c - p[1] * s, p[0] * s + p[1] * c) for p in new[f]]


def solid_area(P, loop):
    a, total = P[loop[0]], [0.0, 0.0, 0.0]
    for i in range(1, len(loop) - 1):
        x, y = [[t - s for s, t in zip(a, P[loop[i + k]])] for k in (0, 1)]
        total[0] += x[1] * y[2] - x[2] * y[1]
        total[1] += x[2] * y[0] - x[0] * y[2]
        total[2] += x[0] * y[1] - x[1] * y[0]
    return math.sqrt(sum(s * s for s in total)) / 2


def flat_area(q):
    return abs(sum(q[i - 1][0] * q[i][1] - q[i][0] * q[i - 1][1] for i in range(len(q)))) / 2


def skyline(sizes, width):
    """Places boxes, tallest first, each as low as it goes. Spots and height."""
    line, spots, top = [(0.0, 0.0, width)], {}, 0.0   # x, y, length
    for n in sorted(range(len(sizes)), key=lambda n: (-sizes[n][1], -sizes[n][0])):
        w, h = sizes[n]
        best = None
        for i, (x, _, _) in enumerate(line):
            if x + w > width + 1e-9:
                break
            y = max(s[1] for s in line[i:] if s[0] < x + w - 1e-9)
            if best is None or y < best[1] - 1e-9:
                best = (x, y)
        if best is None:
            return None, math.inf
        x, y = best
        rest = []
        for sx, sy, sl in line:
            if sx < x:
                rest.append((sx, sy, min(sl, x - sx)))
            if sx + sl > x + w + 1e-12:
                start = max(sx, x + w)
                rest.append((start, sy, sx + sl - start))
        line = sorted(rest + [(x, y + h, w)])
        spots[n], top = (x, y), max(top, y + h)
    return spots, top


def pack(P, F, new, pieces, gap):
    boxes = []
    for faces in pieces:
        flat = sum(flat_area(new[f]) for f in faces)
        k = math.sqrt(sum(solid_area(P, F[f]) for f in faces) / flat) if flat > 1e-18 else 0.0
        us, vs = zip(*(p for f in faces for p in new[f]))
        boxes.append((min(us), min(vs), (max(us) - min(us)) * k, (max(vs) - min(vs)) * k, k))
    whole = math.sqrt(sum(b[2] * b[3] for b in boxes)) or 1.0
    best = None
    for n in range(81):
        width = whole * (1.0 + n * 0.01)
        pad = gap * width
        spots, top = skyline([(b[2] + pad, b[3] + pad) for b in boxes], width)
        if best is None or max(width, top) < best[0]:
            best = (max(width, top), spots, pad)
    size, spots, pad = best
    if spots is None:   # one piece longer than all the widths tried
        size = max(b[2] for b in boxes) * (1 + 2 * gap)
        spots, top = skyline([(b[2] + pad, b[3] + pad) for b in boxes], size + pad)
        size = max(size + pad, top)
    for n, (faces, (u, v, _, _, k)) in enumerate(zip(pieces, boxes)):
        x, y = spots[n]
        for f in faces:
            new[f] = [(((p[0] - u) * k + x + pad / 2) / size, ((p[1] - v) * k + y + pad / 2) / size) for p in new[f]]


def run(mesh, channels):
    uvs = mesh.uvs.get(channels["map"])
    if not uvs:
        return None
    P, F = mesh.points, mesh.polygons
    side = {}
    for f, q in enumerate(uvs):
        if q:
            for i in range(len(q)):
                a = (F[f][i - 1], round(q[i - 1][0], 5), round(q[i - 1][1], 5))
                b = (F[f][i], round(q[i][0], 5), round(q[i][1], 5))
                side.setdefault((min(a, b), max(a, b)), []).append((f, i))
    beside = {}
    for uses in side.values():
        if len(uses) == 2:
            beside[uses[0]], beside[uses[1]] = uses[1], uses[0]

    def length(f, i):
        return math.dist(P[F[f][i - 1]], P[F[f][i]])

    done, new, pieces, count = set(), [list(q) if q else q for q in uvs], [], 0
    for first, q in enumerate(uvs):
        if not q or first in done:
            continue
        # Give each polygon a column, a row and which of its sides is the bottom.
        place, todo, grid = {first: (0, 0, 0)}, [first], True
        while todo:
            f = todo.pop()
            done.add(f)
            grid = grid and len(F[f]) == 4
            c, r, base = place[f]
            for i in range(len(F[f])):
                if (f, i) not in beside:
                    continue
                g, j = beside[(f, i)]
                way = (i - base) % 4
                spot = (c + (0, 1, 0, -1)[way], r + (-1, 0, 1, 0)[way], (j - way - 2) % 4)
                if g not in place:
                    place[g] = spot
                    todo.append(g)
                elif place[g] != spot:
                    grid = False
        pieces.append(list(place))
        cells = {p[:2] for p in place.values()}
        cols, rows = sorted({c for c, _ in cells}), sorted({r for _, r in cells})
        if not grid or len(cells) != len(place) or len(cells) != len(cols) * len(rows):
            turn(P, F, new, place, False)
            continue
        wide, tall = {c: [] for c in cols}, {r: [] for r in rows}
        for f, (c, r, base) in place.items():
            wide[c] += [length(f, base), length(f, (base + 2) % 4)]
            tall[r] += [length(f, (base + 1) % 4), length(f, (base + 3) % 4)]
        mean = [{k: sum(v) / len(v) for k, v in d.items()} for d in (wide, tall)]
        if any(abs(x - m[k]) > channels["limit"] * m[k]
               for d, m in zip((wide, tall), mean) for k, v in d.items() for x in v):
            turn(P, F, new, place, False)
            continue
        at = []
        for keys, m in zip((cols, rows), mean):
            pos, s = {}, 0.0
            for k in keys:
                pos[k] = s
                s += m[k]
            pos[keys[-1] + 1] = s
            at.append(pos)
        # Keep the size the piece had, so all pieces stay at one resolution.
        flat = sum(abs(sum(uvs[f][i - 1][0] * uvs[f][i][1] - uvs[f][i][0] * uvs[f][i - 1][1]
                           for i in range(4))) / 2 for f in place)
        k = math.sqrt(flat / (at[0][cols[-1] + 1] * at[1][rows[-1] + 1]))
        for f, (c, r, base) in place.items():
            box = ((c, r), (c + 1, r), (c + 1, r + 1), (c, r + 1))
            for n in range(4):   # side i runs from corner i - 1 to corner i
                u, v = box[n]
                new[f][(base - 1 + n) % 4] = (at[0][u] * k, at[1][v] * k)
        turn(P, F, new, place, True)
        count += 1
    pack(P, F, new, pieces, channels["gap"])
    mesh.uvs[channels["map"]] = new
    print("%d pieces, %d of them straightened" % (len(pieces), count))
    return mesh
