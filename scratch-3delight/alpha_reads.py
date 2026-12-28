#!/usr/bin/env python3
"""What does a Hydra renderer read from a picture with alpha?

alpha_reads.py <helper program> [--renderer <Hydra id>]

A. Each read shown as light coming off a card (no other light).
B. A normal map with a solid alpha, written several ways, lit from the right.
"""
import argparse, os, pathlib, struct, subprocess, tempfile, zlib

a = argparse.ArgumentParser()
a.add_argument("helper"); a.add_argument("--renderer")
a = a.parse_args()
OUT = pathlib.Path(tempfile.mkdtemp(prefix="alpha-"))
ENV = {**os.environ, **({"OPERANDI_KIT_RENDERER": a.renderer} if a.renderer else {})}


def png(name, px):
    raw = b"".join(b"\0" + bytes(px) * 4 for _ in range(4))
    part = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    p = OUT / f"{name}.png"
    p.write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", 4, 4, 8, 6 if len(px) == 4 else 2, 0, 0, 0))
                  + part(b"IDAT", zlib.compress(raw)) + part(b"IEND", b""))
    return p


def node(name, kind, inputs, out):
    return f' def Shader "{name}" {{\n  uniform token info:id = "{kind}"\n' + "".join(
        f"  {i}\n" for i in inputs) + "".join(f"  {t} outputs:{o}\n" for o, t in (out if isinstance(out, list) else [("out", out)])) + " }\n"


def wire(t, i, n, o="out"):
    return f"{t} inputs:{i}.connect = </M/{n}.outputs:{o}>"


UV = node("uv", "ND_texcoord_vector2", [], "float2")


def image(kind, out, p, space="lin_rec709", extra=()):
    tag = f' ( colorSpace = "{space}" )' if space else ""
    return UV + node("img", f"ND_image_{kind}", [f"asset inputs:file = @{p}@{tag}", wire("float2", "texcoord", "uv"), *extra], out)


SUN = '''def DistantLight "L" {
 float inputs:angle = 0
 float inputs:intensity = 3
 bool inputs:normalize = 1
 float3 xformOp:rotateXYZ = (0, 45, 0)
 uniform token[] xformOpOrder = ["xformOp:rotateXYZ"]
}'''
DARK = SUN.replace("intensity = 3", "intensity = 0")


def draw(surface, nodes, light):
    u, e = OUT / "f.usda", OUT / "f.exr"
    e.unlink(missing_ok=True)
    u.write_text(f'''#usda 1.0
( metersPerUnit = 1
 upAxis = "Y" )
def Camera "Cam" {{
 token projection = "orthographic"
 float horizontalAperture = 10
 float verticalAperture = 10
 float2 clippingRange = (0.1, 100)
 double3 xformOp:translate = (-0.8, -0.8, 5)
 uniform token[] xformOpOrder = ["xformOp:translate"]
}}
{light}
def Mesh "Card" (prepend apiSchemas = ["MaterialBindingAPI"]) {{
 int[] faceVertexCounts = [3, 3]
 int[] faceVertexIndices = [0, 1, 2, 2, 3, 0]
 point3f[] points = [(-2, -2, 0), (2, -2, 0), (2, 2, 0), (-2, 2, 0)]
 normal3f[] normals = [(0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1)] ( interpolation = "faceVarying" )
 texCoord2f[] primvars:st = [(0, 0), (1, 0), (1, 1), (1, 1), (0, 1), (0, 0)] ( interpolation = "faceVarying" )
 uniform token subdivisionScheme = "none"
 rel material:binding = </M>
}}
def Material "M" (prepend apiSchemas = ["MaterialXConfigAPI"]) {{
 uniform string config:mtlx:version = "1.39"
 token outputs:mtlx:surface.connect = </M/surface.outputs:out>
 def Shader "surface" {{
  uniform token info:id = "ND_open_pbr_surface_surfaceshader"
  {surface}
  color3f inputs:specular_color = (0, 0, 0)
  float inputs:specular_weight = 0
  token outputs:out
 }}
{nodes}}}
''')
    r = subprocess.run([a.helper, "usd", str(u), str(e), "--width", "32", "--height", "32", "--camera", "/Cam"],
                       env=ENV, capture_output=True, text=True)
    s = subprocess.run([a.helper, "stats", str(e)], capture_output=True, text=True).stdout
    if "centre" in s:
        return " ".join(f"{float(v):.3f}" for v in s.split("centre")[1].split()[:3])
    return "failed: " + (r.stderr or r.stdout).strip()[-200:]


GLOW = "color3f inputs:base_color = (0, 0, 0)\n  float inputs:emission_luminance = 1\n  " + wire("color3f", "emission_color", "o")
grey = lambda t, n, o="out": node("o", "ND_multiply_color3FA", ["color3f inputs:in1 = (1, 1, 1)", wire("float", "in2", n, o)], "color3f")
pick = lambda kind, t, k: node("x", f"ND_extract_{kind}", [wire(t, "in", "img"), f"int inputs:index = {k}"], "float")
mix = lambda f: node("o", "ND_mix_color3", ["color3f inputs:bg = (0, 0, 1)", "color3f inputs:fg = (1, 0, 0)", wire("float", "mix", f)], "color3f")
C4 = lambda p: image("color4", "color4f", p)
V4 = lambda p: image("vector4", "float4", p, None)
READS = {
    "colour of colour4": lambda p: C4(p) + node("o", "ND_convert_color4_color3", [wire("color4f", "in", "img")], "color3f"),
    "colour of colour3": lambda p: image("color3", "color3f", p) + node("o", "ND_multiply_color3FA", [wire("color3f", "in1", "img"), "float inputs:in2 = 1"], "color3f"),
    "alpha, extract colour4": lambda p: C4(p) + pick("color4", "color4f", 3) + grey("float", "x"),
    "green, extract colour4": lambda p: C4(p) + pick("color4", "color4f", 1) + grey("float", "x"),
    "alpha, extract vector4": lambda p: V4(p) + pick("vector4", "float4", 3) + grey("float", "x"),
    "alpha, separate colour4": lambda p: C4(p) + node("x", "ND_separate4_color4", [wire("color4f", "in", "img")], [("outr", "float"), ("outg", "float"), ("outb", "float"), ("outa", "float")]) + grey("float", "x", "outa"),
    "blue to red by the alpha": lambda p: C4(p) + pick("color4", "color4f", 3) + mix("x"),
    "same, alpha clamped": lambda p: C4(p) + pick("color4", "color4f", 3) + node("c", "ND_clamp_float", [wire("float", "in", "x"), "float inputs:low = 0", "float inputs:high = 1"], "float") + mix("c"),
}
print("A. Picture 230 128 51: solid alpha, half alpha (128), no alpha. Numbers are 0.902 0.502 0.200.")
pics = [png("solid", (230, 128, 51, 255)), png("half", (230, 128, 51, 128)), png("none", (230, 128, 51))]
for name, f in READS.items():
    print(f"{name:28}" + "".join(f"{draw(GLOW, f(p), DARK):>24}" for p in pics), flush=True)

LEANS = [png(n, v) for n, v in (("flat", (128, 128, 255, 255)), ("right", (166, 128, 249, 255)), ("left", (90, 128, 249, 255)))]
MAP = node("n", "ND_normalmap_float", [wire("float3", "in", "v")], "float3")
CLAMP = node("c", "ND_clamp_float", [wire("float", "in", "x"), "float inputs:low = 0", "float inputs:high = 1"], "float")
c4 = lambda p, m: C4(p) + node("rgb", "ND_convert_color4_color3", [wire("color4f", "in", "img")], "color3f") + pick("color4", "color4f", 3) + CLAMP + node(
    "m", "ND_mix_color3", ["color3f inputs:bg = (0.5, 0.5, 1)", wire("color3f", "fg", "rgb"), m], "color3f") + node("v", "ND_convert_color3_vector3", [wire("color3f", "in", "m")], "float3") + MAP
v4 = lambda p: V4(p) + node("rgb", "ND_convert_vector4_vector3", [wire("float4", "in", "img")], "float3") + pick("vector4", "float4", 3) + CLAMP + node(
    "v", "ND_mix_vector3", ["float3 inputs:bg = (0.5, 0.5, 1)", wire("float3", "fg", "rgb"), wire("float", "mix", "c")], "float3") + MAP
v3v4 = lambda p: image("vector3", "float3", p, None) + UV.replace('"uv"', '"uv2"') + node("img4", "ND_image_vector4", [f"asset inputs:file = @{p}@", wire("float2", "texcoord", "uv2")], "float4") + node(
    "x", "ND_extract_vector4", [wire("float4", "in", "img4"), "int inputs:index = 3"], "float") + CLAMP + node(
    "v", "ND_mix_vector3", ["float3 inputs:bg = (0.5, 0.5, 1)", wire("float3", "fg", "img"), wire("float", "mix", "c")], "float3") + MAP
FORMS = {
    "colour4, as we send it": lambda p: c4(p, wire("float", "mix", "c")),
    "colour4, mix written as 1": lambda p: c4(p, "float inputs:mix = 1"),
    "colour4, no mix": lambda p: C4(p) + node("rgb", "ND_convert_color4_color3", [wire("color4f", "in", "img")], "color3f") + node("v", "ND_convert_color3_vector3", [wire("color3f", "in", "rgb")], "float3") + MAP,
    "vector4 throughout": v4,
    "vector3, alpha of vector4": v3v4,
    "vector3 alone": lambda p: image("vector3", "float3", p, None).replace('"img"', '"v"') + MAP,
}
print("\nB. Normal map, light from the right: flat, leaning right (brighter), leaning left (darker).")
GREY = "color3f inputs:base_color = (0.8, 0.8, 0.8)\n  " + wire("float3", "geometry_normal", "n")
for name, f in FORMS.items():
    print(f"{name:28}" + "".join(f"{draw(GREY, f(p), SUN):>24}" for p in LEANS), flush=True)
