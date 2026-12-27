#!/usr/bin/env python3
"""How bright is a plain card under each light, against the arithmetic?

light_levels.py <helper program> [--renderer <Hydra id>]

A grey card (0.5) facing the camera, with the sun 45 degrees above, out of the
mirror direction, so gloss adds little. "matte" has
no specular; "normal" is OpenPBR's default gloss. Each line gives the colour
drawn over what a matte card must give, so 1.00 is right for matte.
"""
import argparse, math, os, pathlib, subprocess, tempfile

a = argparse.ArgumentParser()
a.add_argument("helper"); a.add_argument("--renderer")
a = a.parse_args()
OUT = pathlib.Path(tempfile.mkdtemp(prefix="light-levels-"))
ENV = {**os.environ, **({"OPERANDI_KIT_RENDERER": a.renderer} if a.renderer else {})}
GREY = 0.5


def card(light, specular, surface):
    if surface == "openpbr":
        shader = f'''  uniform token info:id = "ND_open_pbr_surface_surfaceshader"
  color3f inputs:base_color = ({GREY}, {GREY}, {GREY})
  float inputs:base_weight = 1
  float inputs:specular_weight = {specular}
  token outputs:out'''
    else:
        shader = f'''  uniform token info:id = "ND_standard_surface_surfaceshader"
  float inputs:base = 1
  color3f inputs:base_color = ({GREY}, {GREY}, {GREY})
  float inputs:specular = {specular}
  token outputs:out'''
    return f'''#usda 1.0
( metersPerUnit = 1
 upAxis = "Y" )
def Camera "Cam" {{
 token projection = "orthographic"
 float horizontalAperture = 20
 float verticalAperture = 20
 float2 clippingRange = (0.1, 100)
 double3 xformOp:translate = (0, 0, 5)
 uniform token[] xformOpOrder = ["xformOp:translate"]
}}
{light}
def Mesh "Card" (prepend apiSchemas = ["MaterialBindingAPI"]) {{
 int[] faceVertexCounts = [4]
 int[] faceVertexIndices = [0, 1, 2, 3]
 point3f[] points = [(-2, -2, 0), (2, -2, 0), (2, 2, 0), (-2, 2, 0)]
 normal3f[] normals = [(0, 0, 1), (0, 0, 1), (0, 0, 1), (0, 0, 1)] ( interpolation = "faceVarying" )
 uniform token subdivisionScheme = "none"
 rel material:binding = </M>
}}
def Material "M" (prepend apiSchemas = ["MaterialXConfigAPI"]) {{
 uniform string config:mtlx:version = "1.39"
 token outputs:mtlx:surface.connect = </M/surface.outputs:out>
 def Shader "surface" {{
{shader}
 }}
}}
'''


def distant(angle, normalize, intensity):
    # The light over a card that faces the sun.
    disc = math.pi * math.sin(math.radians(angle / 2)) ** 2
    irradiance = intensity if normalize else intensity * disc
    return f'''def DistantLight "L" {{
 float inputs:angle = {angle}
 float inputs:intensity = {intensity}
 bool inputs:normalize = {int(normalize)}
 float3 xformOp:rotateXYZ = (-45, 0, 0)
 uniform token[] xformOpOrder = ["xformOp:rotateXYZ"]
}}''', GREY / math.pi * irradiance * math.cos(math.radians(45))


LIGHTS = {"dome": ('def DomeLight "L" {\n float inputs:intensity = 1\n}', GREY)}
for angle in (0, 0.01, 0.1, 0.53, 1, 5, 20):
    LIGHTS[f"distant {angle} degrees, normalized"] = distant(angle, True, 3)
for angle in (0.1, 0.53, 5, 20):
    LIGHTS[f"distant {angle} degrees, as radiance"] = distant(
        angle, False, 3 / (math.pi * math.sin(math.radians(angle / 2)) ** 2))

print(f"{'':38}{'OpenPBR matte':>15}{'normal':>9}{'Standard matte':>16}{'normal':>9}")
for name, (light, want) in LIGHTS.items():
    row = []
    for surface in ("openpbr", "standard"):
        for specular in (0, 1):
            u, e = OUT / "l.usda", OUT / "l.exr"
            e.unlink(missing_ok=True)
            u.write_text(card(light, specular, surface))
            r = subprocess.run([a.helper, "usd", str(u), str(e), "--width", "32", "--height", "32", "--camera", "/Cam"],
                               env=ENV, capture_output=True, text=True)
            s = subprocess.run([a.helper, "stats", str(e)], capture_output=True, text=True).stdout
            if "centre" in s:
                row.append(f"{float(s.split('centre')[1].split()[0]) / want:.3f}")
            else:
                row.append("failed")
                print((r.stderr or r.stdout).strip()[-300:])
    print(f"{name:38}{row[0]:>15}{row[1]:>9}{row[2]:>16}{row[3]:>9}", flush=True)
