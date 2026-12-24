# Build the kitchen stand mixer. Run on a fresh scene: tool.sh py <this file>
# Millimetres, Y up. Front of the mixer is +z (the bowl side), the column is at the back.
import types
SK = "/private/tmp/claude-501/s/730974844243/scratchpad/kitA/skill"

def load(path, **g):
    ns = dict(g); exec(open(path).read(), ns)
    return types.SimpleNamespace(**{k: v for k, v in ns.items() if not k.startswith("__")})

hs = load(SK + "/operandi-hard-surface/scripts/hs.py")
lk = load("/private/tmp/claude-501/s/730974844243/scratchpad/kitA/output/look_fixed.py")   # look.py with _clear's l["effect"] made l.get("effect")

# --- the moulded body: base, column and head, blended into one shape -----------------
base = hs.loft("Base", [(10, 0, 0, 330, 190), (30, 0, 0, 360, 200), (62, 0, 2, 344, 200), (88, 0, 4, 240, 170)], along="y", square=.5)
column = hs.loft("Column", [(70, 0, -50, 150, 100), (150, 0, -52, 124, 96), (230, 0, -52, 130, 100), (276, 0, -52, 150, 96)], along="y", square=.6)
head = hs.loft("Head", [(-100, 0, 296, 150, 110), (-60, 0, 298, 186, 122), (-5, 0, 296, 196, 124),
                        (45, 0, 292, 190, 118), (92, 0, 284, 160, 104), (115, 0, 276, 100, 84)], along="z", square=.5)
form = hs.blend("Form", [base, column, head], 30)

# The visible shell is a live copy of the blend, with cooling slots cut into the back of the head.
shell = hs.copy_of("Shell", form)
slots = hs.box("Slot", (90, 7, 40), at=(0, 302, -100), r=2)
hs.row(slots, 3, (0, 16, 0))
hs.cut(shell, slots)

# Steel trim band round the front of the head: a skin on the form, inside a slab.
trim_region = hs.box("TrimRegion", (400, 140, 20), at=(0, 300, 40), r=1)
trim = hs.skin("Trim", form, trim_region, 1.0)

# --- separate parts ----------------------------------------------------------------
bowl = hs.turned("Bowl", [(0, 0), (74, 0), (78, 4), (94, 58), (106, 120), (112, 136), (114, 139),
                          (108, 141), (100, 134), (90, 58), (84, 8), (0, 8)], at=(0, 85, 0))
shaft = hs.turned("BeaterShaft", [(0, 0), (8, 0), (8, 140), (0, 140)], at=(0, 100, 0))
paddle = hs.box("Beater", (14, 100, 52), at=(0, 150, 0), r=6)
top = hs.box("HandleTop", (64, 16, 30), at=(128, 200, 0), r=6)
side = hs.box("HandleSide", (12, 90, 30), at=(154, 160, 0), r=4)
low = hs.box("HandleBottom", (60, 16, 30), at=(126, 120, 0), r=6)
handle = hs.new("Handle"); hs._op(handle, "pmodel.meshmerge", sources=[top, side, low]); hs.hide(top, side, low)
lever = hs.turned("Lever", [(0, 0), (6, 0), (6, 30), (0, 30)], at=(94, 296, 30), axis="x")
knob = hs.turned("SpeedKnob", [(0, 0), (14, 0), (17, 4), (18, 18), (15, 24), (0, 24)], at=(122, 296, 30), axis="x")
lamp = hs.turned("Lamp", [(0, 0), (8, 0), (8, 4), (0, 4)], at=(105, 50, 98), axis="z")
feet = []
for n, (x, z) in enumerate(((-140, -70), (140, -70), (-140, 70), (140, 70)), 1):
    feet.append(hs.turned("Foot%d" % n, [(0, 0), (22, 0), (24, 4), (22, 12), (0, 12)], at=(x, 0, z)))
hs.hide(form, base, column, head, trim_region)

# --- materials ----------------------------------------------------------------------
lk.dress(["Shell"], "Cream Enamel", "enamel", (.66, .58, .38))
lk.grain("Cream Enamel", .03, 1)
lk.dress(["Trim"], "Steel Trim", "metal", "steel")
lk.dress(["Bowl"], "Polished Steel", "metal", "chrome")
lk.dress(["BeaterShaft", "Beater", "Handle"], "Brushed Steel", "satin", "steel")
lk.dress(["Lever"], "Steel Lever", "metal", "chrome")
lk.dress(["SpeedKnob"], "Walnut", "wood", (.12, .05, .02))
lk.wood("Walnut", light=(.30, .13, .05), dark=(.10, .035, .012), along="x", ring=5)
lk.dress(["Foot1", "Foot2", "Foot3", "Foot4"], "Black Rubber", "rubber", (.02, .02, .02))
lk.grain("Black Rubber", .04, 1)
lk.glow(["Lamp"], "Amber Lamp", (1, .45, .12), strength=1.3)

# --- UVs for the body only, one square, after every other step ----------------------
UV = load(SK + "/operandi-uvs/scripts/uv.py", HERE=SK + "/operandi-uvs/scripts")
body_uv = UV.add_uvs(shell, "Body")
print("BODY_UV_ITEM", body_uv)
hs.report()
