---
name: operandi-hard-surface
description: Model manufactured objects in Operandi (tools, appliances, electronics, vehicles, machines) so they look moulded and assembled, not like stacked primitives, and stay editable. Use for any hard surface prop, together with operandi-basics.
---

# Hard surface modeling in Operandi

Weak hard surface models are primitives pushed into each other. Real products are a few **moulded shells** with **cuts** in them and **separate parts** seated on them. The helper script builds exactly that, as live Mesh Stack steps.

Start every `python_run` script with this line, using this skill's real folder:

```python
exec(open("/full/path/to/operandi-hard-surface/scripts/hs.py").read())
```

It works in **millimetres and degrees**, Y up. Read the script's one-line descriptions once before you start. Keep your build in one file and rerun it on a fresh `scene_new` when you change it: that is easier than patching the scene.

## 1. Measure before you model

Write a table first: every part with its x, y, z range in mm, in the real object's sizes. Then check it:

- Do the ranges add up to the whole size you were asked for?
- Compare neighbours: is this part really wider, or narrower, than the one beside it? Parts in a line along one axis (nozzles, collars, lenses, knobs) usually step **down** in size toward the tip. Wrong ratios are the most visible fault there is.
- Boxy things stay boxy. Housings, packs and bases have flat sides with rounded edges: use `box` with `r`, or `loft` with `square` 0.8-1. Never smooth a plain cube; it turns into a ball.

## 2. Build the shell

1. One `loft` per big form: 4-6 sections each. Change width, depth and centre from section to section. A straight tube never looks like a grip or a housing.
2. Join them: `blend("Form", [a, b, c], width)`. Push each part well inside the next (a third of its thickness). Where two parts meet, make one clearly narrower (20 % or more): surfaces that nearly line up crease. If the fillet is reported as narrowed a lot, the parts are too close in size.
3. Never cut or paint `Form`. Make copies of it:

```python
shell = copy_of("Shell", form)                 # what you see
cut(shell, vents_left, vents_right, seam)      # cutters are ordinary parts, hidden afterwards
paint(shell, "Body", (.75, .77, .8))
core = grow(copy_of("Core", form), -1.5)       # dark inside, so every slot and seam has depth
paint(core, "Inside", (.02, .02, .02))
pad = skin("Rubber", form, region, 1)          # follows the shell inside the region box, 1 mm proud
paint(pad, "Rubber", (.04, .04, .04), .8)
```

- **Vents**: cut them, never stick bars on. `box("Vent", (12, 3, 24), ...)`, then `row(vent, 5, (0, 6, 0))`. One set per side, reaching 5 mm or more into the shell and well out of it.
- **Seam**: a box 1 mm thin, larger than the shell. Cut it last.
- **Rubber, labels, panels, trim bands**: `skin`, whose `region` is a part you make first, usually a rounded `box`. The patch follows the curve. If it says "cut first", look closely at the rim.

## 3. Add the separate parts

- Round parts: `turned`, with the real profile: steps, small chamfers, a lip. Not a plain cylinder.
- **Where a round part meets a squarish housing**, the two cut each other in a ragged, wavy line unless you plan the joint. End the housing round and 2-4 mm narrower than the ring: give its last section a sixth number, 0, as in `(74, 0, 180, 56, 56, 0)`. Start the ring 2 mm before the housing's end face.
- Knurls and ribs: one small `box` beside the axis, `around(rib, 24, axis)`, then `place` the ring.
- Buttons and levers sit **in** something: cut a pocket 0.5-1 mm larger than the button, then put the button in it.
- Every visible edge has a radius: about 0.5 mm on small parts, 1-3 mm on hand-held housings. A razor edge looks fake.
- Add what the real object needs to work or be built: screws, a release catch, a pointer, feet, a lens, a parting seam. Five to ten small true details do more than any finish.
- Two or three colours: the shell, a dark for rubber and grips, one accent.

## 4. Check

While you model, end each run with `report(); camera(35, 18)`, then call the `render` tool and **open the picture**. Viewport pictures hide faults under wireframe. Look from at least three sides: `camera(90, 5)` is from +x, `camera(0, 5)` from +z, `camera(-140, 30)` from behind. Once you dress the model, stop using `camera`: `studio` in operandi-materials-lighting takes over the lights and the view.

`report` must say "No failed steps". Then ask of each picture:

1. Would someone name the object from its outline alone?
2. Is any part too fat, too thin or the wrong shape beside its neighbour? Compare with your table.
3. Does anything float, stick out or look glued on? Is every joint one clean line, not a wavy one?
4. Is there a big empty surface where the real thing has a detail?
5. Does each working part face the way it is used: a spout outward, a grille toward the ear, a dial toward the hand? Does it sit on its surface at the same slope?

Fix the worst fault and render again. Three rounds at least.

## Changing it later

Edit the lofts, not the shell:

```python
stretch(find("GripForm"), "y", 110, 25)        # everything above y = 110 mm moves up 25 mm
fatten(find("BodyForm"), x=1.2, y=1.2)         # 20 % fatter, same length
shift((0, 25, 0), find("BodyForm"), find("Chuck"), find("Trigger"))   # carry along what sat on it, cutters too
fit(find("Form"), 7); report(); camera()
```

The shell, core, pads and cuts follow. Parts and cutters that sat on a fattened side also need moving out with it, and a `skin` region may need a new size. `reshape` gives a loft whole new sections. Render before and after from the same side and compare.

## Example: the shell of a steam iron, nose toward +z

```python
body  = loft("BodyForm", [(-105,0,34,96,40), (-60,0,40,104,56), (0,0,42,92,62), (60,0,34,60,44), (110,0,22,18,20)], along="z", square=.4)
back  = loft("BackPost", [(40,0,-82,60,42), (80,0,-82,30,28), (112,0,-78,28,24)])
front = loft("FrontPost", [(45,0,40,40,44), (75,0,38,28,28), (105,0,34,28,24)])
bar   = loft("HandleForm", [(-98,0,112,42,34), (-40,0,118,38,30), (20,0,112,38,32), (56,0,96,42,36)], along="z")
form  = blend("Form", [body, back, front, bar], 7)
```

Craft advice adapted in part from two MIT-licensed skill sets; see [../THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
