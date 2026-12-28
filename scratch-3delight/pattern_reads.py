#!/usr/bin/env python3
"""What does a Hydra renderer read for a pattern's nodes?

pattern_reads.py <helper program> [--renderer <Hydra id>] [--glow 1]

--glow is what "1" is as emission_luminance: 1000 for an Arnold that counts
in nits, 1 elsewhere.

A. The angle between a card and the viewer, step by step. The card is turned
   30 degrees, so its normal . view is 0.866. Each step is shown as glow and
   as the colour of a card lit head on, against a plain white one.
B. How wide an edge between black and white is drawn.
"""
import argparse, math, os, pathlib, subprocess, tempfile

a = argparse.ArgumentParser()
a.add_argument("helper"); a.add_argument("--renderer"); a.add_argument("--glow", type=float, default=1)
a = a.parse_args()
OUT = pathlib.Path(tempfile.mkdtemp(prefix="patterns-"))
ENV = {**os.environ, **({"OPERANDI_KIT_RENDERER": a.renderer} if a.renderer else {})}


def node(name, kind, inputs, out="float"):
    return f' def Shader "{name}" {{\n  uniform token info:id = "ND_{kind}"\n' + "".join(
        f"  {i}\n" for i in inputs) + f"  {out} outputs:out\n }}\n"


def wire(t, i, n):
    return f"{t} inputs:{i}.connect = </M/{n}.outputs:out>"


def draw(nodes, glow, turn=0, shift=0):
    """The middle pixel's red, `nodes` ending in the number `x`."""
    u, e = OUT / "f.usda", OUT / "f.exr"
    e.unlink(missing_ok=True)
    nodes += node("o", "multiply_color3FA", ["color3f inputs:in1 = (1, 1, 1)", wire("float", "in2", "x")], "color3f")
    surface = (f"color3f inputs:base_color = (0, 0, 0)\n  float inputs:emission_luminance = {a.glow}\n  "
               + wire("color3f", "emission_color", "o")) if glow else wire("color3f", "base_color", "o")
    u.write_text(f'''#usda 1.0
( metersPerUnit = 1
 upAxis = "Y" )
def Camera "Cam" {{
 token projection = "orthographic"
 float horizontalAperture = 3.2
 float verticalAperture = 3.2
 float2 clippingRange = (0.1, 100)
 double3 xformOp:translate = ({shift}, 0, 5)
 uniform token[] xformOpOrder = ["xformOp:translate"]
}}
def DistantLight "Sun" {{
 float inputs:angle = 0
 float inputs:intensity = {0 if glow else 3}
 bool inputs:normalize = 1
 float3 xformOp:rotateXYZ = (0, {turn}, 0)
 uniform token[] xformOpOrder = ["xformOp:rotateXYZ"]
}}
def Mesh "Card" (prepend apiSchemas = ["MaterialBindingAPI"]) {{
 int[] faceVertexCounts = [4]
 int[] faceVertexIndices = [0, 1, 2, 3]
 point3f[] points = [(-2, -2, 0), (2, -2, 0), (2, 2, 0), (-2, 2, 0)]
 normal3f[] normals = [(0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1)] ( interpolation = "faceVarying" )
 uniform token subdivisionScheme = "none"
 float3 xformOp:rotateXYZ = (0, {turn}, 0)
 uniform token[] xformOpOrder = ["xformOp:rotateXYZ"]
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
        return f"{float(s.split('centre')[1].split()[0]):.3f}"
    return "failed: " + (r.stderr or r.stdout).strip()[-200:].splitlines()[-1]



def lit(nodes, turn):
    got = draw(nodes, False, turn)
    try:
        return f"{float(got) / WHITE:.3f}"
    except (ValueError, ZeroDivisionError):
        return got


SPACE = lambda s: [f'string inputs:space = "{s}"'] if s else []
view = lambda s="world": node("v", "viewdirection_vector3", SPACE(s), "float3")
normal = node("n", "normal_vector3", SPACE("world"), "float3")
place = node("p", "position_vector3", SPACE("world"), "float3")
part = lambda of, k, to="d": node(to, "extract_vector3", [wire("float3", "in", of), f"int inputs:index = {k}"])
half = lambda of, to="x": node("h", "multiply_float", [wire("float", "in1", of), "float inputs:in2 = 0.5"]) + node(
    to, "add_float", [wire("float", "in1", "h"), "float inputs:in2 = 0.5"])
dot = lambda s="world": view(s) + normal + node("d", "dotproduct_vector3", [wire("float3", "in1", "v"), wire("float3", "in2", "n")])
size = lambda to="s": node(to, "absval_float", [wire("float", "in", "d")])
clamp = node("c", "clamp_float", [wire("float", "in", "s"), "float inputs:low = -1", "float inputs:high = 1"])
acos = lambda of, to="r": node(to, "acos_float", [wire("float", "in", of)])
third = lambda of: node("x", "multiply_float", [wire("float", "in1", of), f"float inputs:in2 = {1 / math.pi}"])
const = lambda v, to: node(to, "constant_float", [f"float inputs:value = {v}"])
other = (node("q", "multiply_float", [wire("float", "in1", "c"), wire("float", "in2", "c")])
         + node("u", "subtract_float", ["float inputs:in1 = 1", wire("float", "in2", "q")])
         + node("w", "sqrt_float", [wire("float", "in", "u")])
         + node("r", "atan2_float", [wire("float", "iny", "w"), wire("float", "inx", "c")]))
STEPS = {
    "a plain 0.5": (const(0.5, "x"), 0.5),
    "arccosine of a plain 0.5, / pi": (const(0.5, "k") + acos("k") + third("r"), 1 / 3),
    "arccosine of a plain 0.866, / pi": (const(0.8660254, "k") + acos("k") + third("r"), 1 / 6),
    "normal x, halved + 0.5": (normal + part("n", 0) + half("d"), 0.75),
    "normal z, halved + 0.5": (normal + part("n", 2) + half("d"), 0.933),
    "view x, halved + 0.5": (view() + part("v", 0) + half("d"), 0.5),
    "view z, halved + 0.5": (view() + part("v", 2) + half("d"), 0),
    "view z, no space given": (view("") + part("v", 2) + half("d"), 0),
    "view . normal, halved + 0.5": (dot() + half("d"), 0.067),
    "its size": (dot() + size("x"), 0.866),
    "the angle / pi, as we send it": (dot() + size() + clamp + acos("c") + third("r"), 1 / 6),
    "the angle / pi, by arctangent": (dot() + size() + clamp + other + third("r"), 1 / 6),
}
WHITE = float(draw(const(1, "x"), False, 30).split()[-1])
print(f"A. {'':34}{'should be':>10}{'as glow':>10}{'as colour':>10}")
for name, (nodes, want) in STEPS.items():
    print(f"   {name:34}{want:10.3f}{draw(nodes, True, 30):>10}{lit(nodes, 30):>10}", flush=True)
far = place + part("p", 0) + node("x", "absval_float", [wire("float", "in", "d")])
print(f"   {'position x, 0.4 to the right':34}{0.4:10.3f}{draw(far, True, 0, 0.4):>10}{'':10}")

print("\nB. White right of the middle, black left of it: glow this many pixels from the edge.")
edge = place + part("p", 0) + node("x", "ifgreater_float", [
    wire("float", "value1", "d"), "float inputs:value2 = 0", "float inputs:in1 = 1", "float inputs:in2 = 0"])
# The pixel read is half a pixel right of the picture's middle; a pixel is
# 0.01 m: an aperture is in tenths of a unit.
for px in (-4, -3, -2, -1.5, -1, -0.5, 0, 0.5, 1, 1.5, 2, 3, 4):
    print(f"   {px:5} {draw(edge, True, 0, (px - 0.5) * 0.01):>8}", flush=True)
