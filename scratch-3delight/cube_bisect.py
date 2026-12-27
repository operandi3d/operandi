#!/usr/bin/env python3
"""Why does the cube Operandi sends lose its normal map in a renderer?

cube_bisect.py <helper program> [--renderer <Hydra id>]

Draws cube_as_sent.usda (next to this file) with one thing changed at a time
and prints the front face's red for five leans of the normal map. Where the map
counts, more red is far brighter than less red, and more green than less green.
"""
import argparse, os, pathlib, re, struct, subprocess, tempfile, zlib

a = argparse.ArgumentParser()
a.add_argument("helper"); a.add_argument("--renderer")
a = a.parse_args()
OUT = pathlib.Path(tempfile.mkdtemp(prefix="cube-bisect-"))
SENT = pathlib.Path(__file__).with_name("cube_as_sent.usda").read_text()
ENV = {**os.environ, **({"OPERANDI_KIT_RENDERER": a.renderer} if a.renderer else {})}


def png(name, rgb):
    raw = b"".join(b"\0" + bytes(rgb) * 4 for _ in range(4))
    part = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    p = OUT / f"{name}.png"
    p.write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", 4, 4, 8, 2, 0, 0, 0))
                  + part(b"IDAT", zlib.compress(raw)) + part(b"IEND", b""))
    return p


LEANS = {"flat": (128, 128, 255), "+red": (218, 128, 218), "-red": (38, 128, 218),
         "+green": (128, 218, 218), "-green": (128, 38, 218)}


def swap(s, old, new, count=1):
    assert old in s, old
    return s.replace(old, new, count)


def items(s, name):
    """The entries of array `name`, and where they are."""
    m = re.search(re.escape(name) + r" = \[(.*?)\]", s)
    text = m[1]
    found = re.findall(r"\([^)]*\)", text) if "(" in text else [t.strip() for t in text.split(",")]
    return found, m.span(1)


def put(s, name, values):
    _, (i, j) = items(s, name)
    return s[:i] + ", ".join(values) + s[j:]


def own_points(s, corners=None):
    """Every corner with a point of its own; only `corners` when given."""
    index = [int(i) for i in items(s, "faceVertexIndices")[0]]
    points = items(s, "] points")[0]
    corners = list(range(len(index))) if corners is None else corners
    normals, uvs = items(s, "] normals")[0], items(s, "primvars:st")[0]
    s = put(s, "] points", [points[index[c]] for c in corners])
    s = put(s, "] normals", [normals[c] for c in corners])
    s = put(s, "primvars:st", [uvs[c] for c in corners])
    s = put(s, "faceVertexIndices", [str(k) for k in range(len(corners))])
    return put(s, "faceVertexCounts", ["3"] * (len(corners) // 3))


FRONT = list(range(6, 12))
one_sided = lambda s: swap(s, "doubleSided = 1", "doubleSided = 0")
front = lambda s: own_points(s, FRONT)
NAMED = "asset inputs:file = @PICTURE@ (\n                        colorSpace = \"lin_rec709\"\n                    )\n                    string inputs:filtertype"


def as_vector(s):
    s = swap(s, 'ND_image_color3"', 'ND_image_vector3"')
    s = swap(s, "color3f outputs:out", "float3 outputs:out")
    return swap(s, "surface_normal_in1.outputs:out>", "n2_image4.outputs:out>")


VARIANTS = {
    "as sent": lambda s: s,
    "one-sided": one_sided,
    "each corner its own point": own_points,
    "front face alone": front,
    "front face alone, one-sided": lambda s: one_sided(front(s)),
    "picture named linear": lambda s: re.sub(r"asset inputs:file = @PICTURE@\s+string inputs:filtertype", NAMED, s),
    "vector3 picture": as_vector,
    "no filter or edge settings": lambda s: re.sub(r"\n +string inputs:(filtertype|[uv]addressmode) = .*", "", s),
    "no specular": lambda s: swap(s, "specular_weight = 1", "specular_weight = 0"),
    "surface with base colour and normal only": lambda s: re.sub(
        r"\n +(float|color3f) inputs:(base_diff|base_metal|coat|emission|fuzz|geometry_opacity|specular|subsurface)\w* = .*", "", s),
    "no UsdPreviewSurface": lambda s: re.sub(r"\n +token outputs:surface\.connect = \S*PreviewSurface\S*", "", s),
    "no node group": lambda s: swap(re.sub(r"\n +token outputs:surface\.connect = \S*Network/surface\S*", "", s),
                                    "Network.outputs:surface>", "Network/surface.outputs:out>"),
}
files = {k: png(str(i), v) for i, (k, v) in enumerate(LEANS.items())}
print(f"{'':42}" + "".join(f"{k:>9}" for k in LEANS))
for name, change in VARIANTS.items():
    base, row = change(SENT.replace("/tmp/PICTURE.png", "PICTURE")), []
    for k in LEANS:
        u, e = OUT / "c.usda", OUT / "c.exr"
        e.unlink(missing_ok=True)
        u.write_text(base.replace("PICTURE", str(files[k])))
        r = subprocess.run([a.helper, "usd", str(u), str(e), "--width", "64", "--height", "48", "--camera", "/World/Camera"],
                           env=ENV, capture_output=True, text=True)
        s = subprocess.run([a.helper, "stats", str(e)], capture_output=True, text=True).stdout
        if "centre" in s:
            row.append(f"{float(s.split('centre')[1].split()[0]):9.4f}")
        else:
            row.append("   failed")
            print((r.stderr or r.stdout).strip()[-300:])
    print(f"{name:42}" + "".join(row), flush=True)
