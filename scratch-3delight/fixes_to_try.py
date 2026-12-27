#!/usr/bin/env python3
"""Two 3Delight work-arounds, tried by hand before they go into the kit.

fixes_to_try.py <helper program> [--renderer <Hydra id>]

A. Normal map lean. 3Delight seems to lean a map along each triangle's own
   edges, not along the UVs. The two triangles of a face are read apart here,
   then again with the UVs' direction sent along on the mesh.
B. Gloss. 3Delight seems to reflect at full strength whatever the angle, so its
   strength is written into specular_color instead.
"""
import argparse, os, pathlib, re, subprocess, struct, tempfile, zlib

a = argparse.ArgumentParser()
a.add_argument("helper"); a.add_argument("--renderer")
a = a.parse_args()
OUT = pathlib.Path(tempfile.mkdtemp(prefix="fixes-"))
ENV = {**os.environ, **({"OPERANDI_KIT_RENDERER": a.renderer} if a.renderer else {})}


def png(name, rgb):
    raw = b"".join(b"\0" + bytes(rgb) * 4 for _ in range(4))
    part = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    p = OUT / f"{name}.png"
    p.write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", 4, 4, 8, 2, 0, 0, 0))
                  + part(b"IDAT", zlib.compress(raw)) + part(b"IEND", b""))
    return p


def draw(text):
    u, e = OUT / "f.usda", OUT / "f.exr"
    e.unlink(missing_ok=True)
    u.write_text(text)
    r = subprocess.run([a.helper, "usd", str(u), str(e), "--width", "32", "--height", "32", "--camera", "/Cam"],
                       env=ENV, capture_output=True, text=True)
    s = subprocess.run([a.helper, "stats", str(e)], capture_output=True, text=True).stdout
    if "centre" in s:
        return f"{float(s.split('centre')[1].split()[0]):.4f}"
    print((r.stderr or r.stdout).strip()[-300:])
    return "failed"


def scene(light, surface, nodes="", mesh="", turn="", across=0.0, up=0.0):
    """A card; the camera looks at its point (across, up)."""
    return f'''#usda 1.0
( metersPerUnit = 1
 upAxis = "Y" )
def Camera "Cam" {{
 token projection = "orthographic"
 float horizontalAperture = 10
 float verticalAperture = 10
 float2 clippingRange = (0.1, 100)
 double3 xformOp:translate = ({across}, {up}, 5)
 uniform token[] xformOpOrder = ["xformOp:translate"]
}}
{light}
def Mesh "Card" (prepend apiSchemas = ["MaterialBindingAPI"]) {{
 int[] faceVertexCounts = [3, 3]
 int[] faceVertexIndices = [0, 1, 2, 2, 3, 0]
 point3f[] points = [(-2, 2, 0), (-2, -2, 0), (2, -2, 0), (2, 2, 0)]
 normal3f[] normals = [(0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1)] ( interpolation = "faceVarying" )
 texCoord2f[] primvars:st = [(0, 1), (0, 0), (1, 0), (1, 0), (1, 1), (0, 1)] ( interpolation = "faceVarying" )
 {mesh}
 uniform token subdivisionScheme = "none"
 rel material:binding = </M>
 {turn}
}}
def Material "M" (prepend apiSchemas = ["MaterialXConfigAPI"]) {{
 uniform string config:mtlx:version = "1.39"
 token outputs:mtlx:surface.connect = </M/surface.outputs:out>
 def Shader "surface" {{
  uniform token info:id = "ND_open_pbr_surface_surfaceshader"
  {surface}
  token outputs:out
 }}
{nodes}}}
'''


def node(name, kind, inputs, out="float3"):
    return f' def Shader "{name}" {{\n  uniform token info:id = "{kind}"\n' + "".join(
        f"  {i}\n" for i in inputs) + f"  {out} outputs:out\n }}\n"


def wire(t, i, n):
    return f"{t} inputs:{i}.connect = </M/{n}.outputs:out>"


def sun(turn, intensity=3):
    return f'''def DistantLight "L" {{
 float inputs:angle = 0
 float inputs:intensity = {intensity}
 bool inputs:normalize = 1
 float3 xformOp:rotateXYZ = {turn}
 uniform token[] xformOpOrder = ["xformOp:rotateXYZ"]
}}'''


SUNS = {"right": sun("(0, 45, 0)"), "above": sun("(-45, 0, 0)")}
DOME = 'def DomeLight "L" {\n float inputs:intensity = 1\n}'
LEANS = {"+red": (218, 128, 218), "-red": (38, 128, 218), "+green": (128, 218, 218), "-green": (128, 38, 218)}
files = {k: png(str(i), v) for i, (k, v) in enumerate(LEANS.items())}


def lean_nodes(picture, sent):
    s = node("uv", "ND_texcoord_vector2", [], "float2") + node("img", "ND_image_vector3", [
        f"asset inputs:file = @{picture}@", wire("float2", "texcoord", "uv")])
    frame = []
    for port, name in (("tangent", "uvTangent"), ("bitangent", "uvBitangent")) if sent else ():
        s += node(f"{port}_o", "ND_geompropvalue_vector3", [f'string inputs:geomprop = "{name}"'])
        s += node(f"{port}_w", "ND_transformvector_vector3", [
            wire("float3", "in", f"{port}_o"), 'string inputs:fromspace = "object"', 'string inputs:tospace = "world"'])
        frame.append(wire("float3", port, f"{port}_{'w' if sent == 'turned by nodes' else 'o'}"))
    return s + node("n", "ND_normalmap_float", [wire("float3", "in", "img"), *frame])


FRAME = '''float3[] primvars:uvTangent = [(1, 0, 0), (1, 0, 0), (1, 0, 0), (1, 0, 0), (1, 0, 0), (1, 0, 0)] ( interpolation = "faceVarying" )
 float3[] primvars:uvBitangent = [(0, 1, 0), (0, 1, 0), (0, 1, 0), (0, 1, 0), (0, 1, 0), (0, 1, 0)] ( interpolation = "faceVarying" )'''
QUARTER = 'float xformOp:rotateZ = 90\n uniform token[] xformOpOrder = ["xformOp:rotateZ"]'
GREY = "color3f inputs:base_color = (0.8, 0.8, 0.8)\n  float inputs:specular_weight = 0"
print("A. Normal map. Light right: +red bright, -red dark, greens alike. Light above: the reverse.")
print(f"{'':52}" + "".join(f"{k:>9}" for k in LEANS))
print("On a card turned a quarter, red leans up and green leans left.")
VECTOR = FRAME.replace("float3[]", "vector3f[]")
for name, sent, turn, mesh in (
        ("as we send it", "", "", ""), ("direction on the mesh", "plain", "", FRAME),
        ("turned: as we send it", "", QUARTER, ""), ("turned: plain numbers", "plain", QUARTER, FRAME),
        ("turned: marked as vector", "plain", QUARTER, VECTOR),
        ("turned: turned by nodes", "turned by nodes", QUARTER, FRAME),
        ("turned: vector and nodes", "turned by nodes", QUARTER, VECTOR)):
    for corner, (x, y) in {"lower left": (-0.8, -0.8), "upper right": (0.8, 0.8)}.items():
        for light, l in SUNS.items():
            if turn and light == "above":
                continue  # Light from the right tells them apart.
            row = [draw(scene(l, GREY + "\n  " + wire("float3", "geometry_normal", "n"), lean_nodes(files[k], sent),
                              mesh, turn, x, y)) for k in LEANS]
            print(f"{name:27}{corner:12} light {light:7}" + "".join(f"{v:>9}" for v in row), flush=True)

print("\nB. Gloss, roughness 0.4. Base 0.5, then black, under a dome and a sun from the right.")
print(f"{'':44}{'dome 0.5':>10}{'black':>9}{'sun 0.5':>10}{'black':>9}")
SURFACES = {
    "normal": "",
    "specular_weight 0": "float inputs:specular_weight = 0",
    "specular_color 0": "color3f inputs:specular_color = (0, 0, 0)",
    "specular_color 0.04": "color3f inputs:specular_color = (0.04, 0.04, 0.04)",
    "specular_color 0.04, ior 3": "color3f inputs:specular_color = (0.04, 0.04, 0.04)\n  float inputs:specular_ior = 3",
    "specular_ior 1": "float inputs:specular_ior = 1",
    "specular_ior 3": "float inputs:specular_ior = 3",
    "metal": "float inputs:base_metalness = 1",
    "metal, specular_color 0.04": "float inputs:base_metalness = 1\n  color3f inputs:specular_color = (0.04, 0.04, 0.04)",
    "coat 1": "float inputs:coat_weight = 1",
    "coat 1, specular_color 0": "float inputs:coat_weight = 1\n  color3f inputs:specular_color = (0, 0, 0)",
}
for name, extra in SURFACES.items():
    row = [draw(scene(l, f"color3f inputs:base_color = ({b}, {b}, {b})\n  float inputs:specular_roughness = 0.4\n  {extra}"))
           for l in (DOME, SUNS["right"]) for b in (0.5, 0)]
    print(f"{name:44}{row[0]:>10}{row[1]:>9}{row[2]:>10}{row[3]:>9}", flush=True)
