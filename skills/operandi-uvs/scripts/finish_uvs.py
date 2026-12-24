# Tidies and packs UV pieces: bent strips and fans of quads become straight
# rectangles where that stretches nothing by more than the limit, pieces with
# arms (an unfolded rounded box) are cut into their sides, up on the
# model is up in the texture, every piece gets the same resolution, and all
# are packed into the 0-1 square. The last step of the stack.
# channels:
#   map: string = "Texture"  "UV Map"
#   limit: float = 0.15  "Most Stretch Allowed (0-1)"
#   gap: float = 0.006  "Space Between Pieces (of the square)"
import heapq
import math
import random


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
    if not square:   # square to its box, the way nearest upright
        lean = -tight(spots)[1]
        angle = lean + round((angle - lean) / (math.pi / 2)) * math.pi / 2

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


def tight(points):
    """Area and direction of the smallest box round the points, at any angle."""
    pts, hull = sorted(set(points)), []
    for way in (pts, pts[::-1]):
        side = []
        for p in way:
            while len(side) > 1 and ((side[-1][0] - side[-2][0]) * (p[1] - side[-2][1])
                                     - (side[-1][1] - side[-2][1]) * (p[0] - side[-2][0])) <= 0:
                side.pop()
            side.append(p)
        hull += side[:-1]
    best = (math.inf, 0.0)
    for n, b in enumerate(hull):
        a = hull[n - 1]
        s = math.dist(a, b) or 1.0
        x, y = (b[0] - a[0]) / s, (b[1] - a[1]) / s
        us, vs = [p[0] * x + p[1] * y for p in hull], [p[1] * x - p[0] * y for p in hull]
        best = min(best, ((max(us) - min(us)) * (max(vs) - min(vs)), math.atan2(y, x)))
    return best


def fill(points, area):
    """Share of its tightest box that a piece covers."""
    box = tight(points)[0]
    return area / box if area > 1e-18 and box < math.inf else 1.0


def split(P, F, uvs, beside, piece):
    """Cut a piece with arms, such as an unfolded rounded box, into its sides.
    Each large flat polygon takes the small ones round it, the largest most."""
    spots = lambda faces: [p for f in faces for p in uvs[f]]
    size = {f: flat_area(uvs[f]) for f in piece}
    whole = sum(size.values())
    seeds = [f for f in piece if size[f] > 0.004 * whole]
    # Only for flat sides among small polygons. Round shapes have no sides.
    middle = sorted(size.values())[len(size) // 2]
    sides = [s for s in size.values() if s > max(0.03 * whole, 5 * middle)]
    if len(sides) < 2 or sum(sides) < 0.4 * whole or fill(spots(piece), whole) > 0.6:
        return [piece]

    def normal(f):
        a, total = P[F[f][0]], [0.0, 0.0, 0.0]
        for i in range(1, len(F[f]) - 1):
            x, y = [[t - s for s, t in zip(a, P[F[f][i + k]])] for k in (0, 1)]
            total = [total[n] + x[n - 2] * y[n - 1] - x[n - 1] * y[n - 2] for n in range(3)]
        long = math.sqrt(sum(s * s for s in total)) or 1.0
        return [s / long for s in total]

    way = {f: normal(f) for f in piece}
    owner, queue = {}, [(0.0, f, f) for f in seeds]
    heapq.heapify(queue)
    while queue:
        cost, f, seed = heapq.heappop(queue)
        if f in owner:
            continue
        owner[f] = seed
        for i in range(len(F[f])):
            g = beside.get((f, i), (f, 0))[0]
            if g not in owner:
                bend = math.acos(max(-1.0, min(1.0, sum(s * t for s, t in zip(way[f], way[g])))))
                heapq.heappush(queue, (cost + (bend + 0.01) / math.sqrt(size[seed]), g, seed))
    parts = {}
    for f, seed in owner.items():
        parts.setdefault(seed, []).append(f)
    area = {s: sum(size[f] for f in faces) for s, faces in parts.items()}
    # Join sides again where that still packs well.
    while True:
        pairs = {tuple(sorted((owner[f], owner[g]))) for (f, _), (g, _) in beside.items()
                 if f in owner and g in owner and owner[f] != owner[g]}
        best = max(((fill(spots(parts[a] + parts[b]), area[a] + area[b])
                     + (0.25 if min(area[a], area[b]) < 0.03 * whole else 0.0), a, b)   # crumbs join sooner
                    for a, b in pairs), default=(0, 0, 0))
        if best[0] < 0.8:
            return list(parts.values())
        _, a, b = best
        for f in parts[b]:
            owner[f] = a
        parts[a] += parts.pop(b)
        area[a] += area.pop(b)


def skyline(sizes, width, order=None):
    """Places boxes, tallest first or in the order given, each as low as it goes. Spots and height."""
    line, spots, top = [(0.0, 0.0, width)], {}, 0.0   # x, y, length
    for n in order or sorted(range(len(sizes)), key=lambda n: (-sizes[n][1], -sizes[n][0])):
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


def shorten(P, F, new, pieces):
    """Cut strips longer than the square will be, straight across."""
    boxes = []
    for faces in pieces:
        flat, solid = sum(flat_area(new[f]) for f in faces), sum(solid_area(P, F[f]) for f in faces)
        us, vs = zip(*(p for f in faces for p in new[f]))
        k = math.sqrt(solid / flat) if flat > 1e-18 else 0.0
        boxes.append((min(us), (max(us) - min(us)) * k, (max(vs) - min(vs)) * k, k))
    longest, out = 0.9 * math.sqrt(sum(w * h for _, w, h, _ in boxes)), []
    for faces, (left, w, h, k) in zip(pieces, boxes):
        n = math.ceil(w / longest) if longest and w > 8 * h else 1
        bins = [[] for _ in range(n)]
        for f in faces:
            middle = sum(p[0] for p in new[f]) / len(new[f]) - left
            bins[min(n - 1, int(middle * k / w * n)) if n > 1 else 0].append(f)
        out += [b for b in bins if b]
    return out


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
        pad = gap * max(width, 1.3 * whole)
        spots, top = skyline([(b[2] + pad, b[3] + pad) for b in boxes], width)
        if best is None or max(width, top) < best[0]:
            best = (max(width, top), spots, pad)
    size, spots, pad = best
    if spots is None:   # one piece longer than all the widths tried
        size = max(b[2] for b in boxes) * (1 + 2 * gap)
        spots, top = skyline([(b[2] + pad, b[3] + pad) for b in boxes], size + pad)
        size = max(size + pad, top)
    # Squeeze into ever smaller squares by moving pieces in the packing order and
    # lying long thin ones the other way. The same moves, so the same result, each time.
    dice, few = random.Random(1), len(boxes)
    order, now = sorted(range(few), key=lambda n: (-boxes[n][3], -boxes[n][2])), math.inf
    thin = [n for n in range(few) if max(boxes[n][2:4]) > 4.0 * min(boxes[n][2:4])]
    turned, kept = set(), set()
    for _ in range(min(1500, 60000 // few) if few > 2 else 0):
        goal = size * 0.997
        room, trial, quarter = gap * goal, list(order), set(turned)
        for _ in range(dice.choice((1, 1, 2, 3))):
            trial.insert(dice.randrange(few), trial.pop(dice.randrange(few)))
        if thin and dice.random() < 0.4:
            quarter ^= {dice.choice(thin)}
        found, top = skyline([(b[3] + room, b[2] + room) if n in quarter else (b[2] + room, b[3] + room)
                              for n, b in enumerate(boxes)], goal, trial)
        if top <= now + dice.random() ** 4 * 0.06 * goal:
            order, turned, now = trial, quarter, top
        if top <= goal:
            size, spots, pad, kept, now = goal, found, room, quarter, math.inf
    for n in kept:
        for f in pieces[n]:
            new[f] = [(-p[1], p[0]) for p in new[f]]
        u, v, w, h, k = boxes[n]
        boxes[n] = (-v - (h / k if k else 0.0), u, h, w, k)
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

    def joined(faces):
        """The faces in groups that hang together in the UV map."""
        left, out = set(faces), []
        for first in faces:
            if first in left:
                left.discard(first)
                out.append([first])
                for f in out[-1]:   # grows while it runs
                    for i in range(len(F[f])):
                        g = beside.get((f, i), (f, 0))[0]
                        if g in left:
                            left.discard(g)
                            out[-1].append(g)
        return out

    groups = [(piece, True) for piece in joined([f for f, q in enumerate(uvs) if q])]

    new, pieces, count = [list(q) if q else q for q in uvs], [], 0

    model = sum(solid_area(P, loop) for loop in F if len(loop) > 2)

    def sprawls(group):
        return fill([p for f in group for p in uvs[f]], sum(flat_area(uvs[f]) for f in group)) < 0.4

    def loose(group, whole):
        """A piece that isn't a straight grid: cut it once, or take it as it is."""
        big = sum(solid_area(P, F[f]) for f in group) > 0.01 * model   # small ones waste little
        parts = split(P, F, uvs, beside, group) if whole and big else [group]
        caps = [f for f in group if len(F[f]) != 4]
        if len(parts) == 1 and whole and 0 < len(caps) < 3 and len(caps) < len(group) and sprawls(group):
            parts = [[f] for f in caps] + joined([f for f in group if len(F[f]) == 4])   # a hose with its ends on
        if len(parts) > 1:
            groups.extend((piece, False) for part in parts for piece in joined(part))
        else:
            turn(P, F, new, group, False)
            pieces.append(group)

    for group, whole in groups:   # grows while it runs
        # Give each polygon a column, a row and which of its sides is the bottom.
        inside, first = set(group), group[0]
        place, todo, grid = {first: (0, 0, 0)}, [first], True
        while todo:
            f = todo.pop()
            grid = grid and len(F[f]) == 4
            c, r, base = place[f]
            for i in range(len(F[f])):
                if (f, i) not in beside or beside[(f, i)][0] not in inside:
                    continue
                g, j = beside[(f, i)]
                way = (i - base) % 4
                spot = (c + (0, 1, 0, -1)[way], r + (-1, 0, 1, 0)[way], (j - way - 2) % 4)
                if g not in place:
                    place[g] = spot
                    todo.append(g)
                elif place[g] != spot:
                    grid = False
        cells = {p[:2] for p in place.values()}
        cols, rows = sorted({c for c, _ in cells}), sorted({r for _, r in cells})
        if not grid or len(cells) != len(place) or len(cells) != len(cols) * len(rows):
            loose(group, whole)
            continue
        wide, tall = {c: [] for c in cols}, {r: [] for r in rows}
        for f, (c, r, base) in place.items():
            wide[c] += [length(f, base), length(f, (base + 2) % 4)]
            tall[r] += [length(f, (base + 1) % 4), length(f, (base + 3) % 4)]
        mean = [{k: sum(v) / len(v) for k, v in d.items()} for d in (wide, tall)]
        # A bent hose may stretch more: left curved, it wastes most of the square.
        limit = channels["limit"] * (3 if max(len(cols), len(rows)) > 8 * min(len(cols), len(rows))
                                     and sprawls(group) else 1)
        if any(abs(x - m[k]) > limit * m[k]
               for d, m in zip((wide, tall), mean) for k, v in d.items() for x in v):
            loose(group, whole)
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
        turn(P, F, new, group, True)
        pieces.append(group)
        count += 1
    pieces = shorten(P, F, new, pieces)
    pack(P, F, new, pieces, channels["gap"])
    mesh.uvs[channels["map"]] = new
    print("%d pieces, %d of them straightened" % (len(pieces), count))
    return mesh
