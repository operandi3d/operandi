# Stand mixer build, part 1: shapes and materials (mm, Y up)
SK = "KIT/skill"
exec(open(SK + "/operandi-hard-surface/scripts/hs.py").read())
exec(open(SK + "/operandi-materials-lighting/scripts/look.py").read())
def plain_copy(name, source):   # merge only: copy_of would also add its own smoothing step
    i = new(name); _op(i, "pmodel.meshmerge", sources=[source]); hide(source); return i
o.run("item.delete", item=1)   # the empty starting mesh

# Body: base, column and head as one moulded loft (y, x, z, width_x, depth_z), bottom up
form = loft("BodyForm", [
    (12, 0, 12, 200, 325), (50, 0, 12, 204, 325), (72, 0, 10, 198, 315), (92, 0, -5, 165, 250),
    (130, 0, -60, 128, 122), (200, 0, -62, 118, 120), (258, 0, -35, 150, 170),
    (292, 0, 5, 196, 250), (330, 0, 30, 196, 290), (352, 0, 35, 186, 300), (358, 0, 35, 140, 240)],
    along="y", square=0.45)
o.subdivision_set(item=form, catmull_clark_level=0, catmull_clark_render_level=0)   # smoothing is added by explicit steps below, keeps the body light
hide(form)
body = plain_copy("Body", form)
_op(body, "subdivide.tool.item")
_op(body, "subdivide.tool.item")
slots = box("CoolSlot", (7, 36, 40), at=(0, 330, -115), r=1, grid=12)
row(slots, 7, (15, 0, 0))
cut(body, slots)
dress(body, "Cream Enamel", "enamel", (.66, .60, .44))

# Steel trim band round the head: a skin of the form inside a thin box
region = box("TrimRegion", (240, 16, 340), at=(0, 300, 30), r=0)
trim = plain_copy("Trim", form)
_op(trim, "subdivide.tool.item")
_op(trim, "subdivide.tool.item")
_op(trim, "subdivide.tool.item")
keep_inside(trim, region); grow(trim, 3)
dress(trim, "Polished Steel", "metal", "steel")

# Steel bowl, turned from a thin profile
bowl = turned("Bowl", [(0,0),(72,0),(86,10),(98,50),(104,100),(107,150),(101,150),(99,146),(96,100),(90,50),(78,14),(0,14)], at=(0, 80, 115))
dress(bowl, "Polished Steel", "metal", "steel")

# Bowl handle: a bent tube on the +x side
handle = loft("BowlHandle", [(150, 96, 115, 12, 12), (165, 122, 115, 14, 14), (185, 122, 115, 14, 14), (200, 102, 115, 12, 12)], along="y", square=.5)
dress(handle, "Polished Steel", "metal", "steel")

# Beater: shaft into the head and a flat blade in the bowl
shaft = turned("BeaterShaft", [(0,0),(8,0),(8,150),(0,150)], at=(0, 150, 115))
blade = box("BeaterBlade", (10, 60, 40), at=(0, 130, 115), r=3)
dress([shaft, blade], "Polished Steel", "metal", "steel")

# Speed lever on the right side of the head, with a wooden knob
lever = box("SpeedLever", (12, 14, 50), at=(104, 300, 40), r=3)
knob = turned("SpeedKnob", [(0,0),(9,0),(11,2),(11,18),(9,20),(0,20)], at=(108, 300, 40), axis="x")
dress(lever, "Polished Steel", "metal", "steel")
dress(knob, "Walnut", "wood", (.12, .05, .02))
wood("Walnut", light=(.45, .25, .1), dark=(.2, .09, .03), along="x", ring=5)

# Power light on the front of the base
lamp = turned("PowerLight", [(0,0),(7,0),(7,6),(0,6)], at=(0, 50, 170), axis="z")
glow(lamp, "Amber Light", (1, .45, .12))

# Rubber feet
feet = [turned("Foot%d" % k, [(0,0),(22,0),(24,2),(24,10),(20,14),(0,14)], at=(x, 0, z))
        for k, (x, z) in enumerate([(-80, -110), (80, -110), (-80, 135), (80, 135)])]
dress(feet, "Black Rubber", "rubber", (.02, .02, .02))
grain("Black Rubber", .05, 1)

report()
print("BODY", body, "TRIM", trim, "BOWL", bowl, "FORM", form)
