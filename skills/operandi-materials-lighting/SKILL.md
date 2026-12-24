---
name: operandi-materials-lighting
description: Give models in Operandi believable materials, studio lighting, a background and an aimed camera, and render them well. Use for any material, texture, shader, light, camera, product shot or "make it look real" request in Operandi, together with operandi-basics.
---

# Materials and lighting in Operandi

Left alone, renders come out as plastic toys on a burned-out floor in front of a hard horizon line. The helper fixes the parts that are easy to get wrong: material values, texture sizes, light strength, background and camera. The choices are still yours.

```python
exec(open("/full/path/to/operandi-materials-lighting/scripts/look.py").read())   # first line of every python_run: nothing is remembered between calls
items()                                                      # names and ids of the parts
dress(["Body", "Lid"], "Blue Enamel", "enamel", (.02, .06, .2))
dress("Hinge", "Brass", "metal", "brass"); worn("Brass")
dress("Window", "Clear Glass", "glass")
glow("Lamp", "Lamp Glow", (1, .45, .12))
dress("Shelf", "Oak", "varnish"); wood("Oak", light=(.45, .25, .1), dark=(.2, .09, .03), along="x", ring=15)
studio("light", turn=25, tilt=12)
check()
```

Then call the `render` tool with a full path, open the picture, and send `judge("/that/path.png")`. Read the comments at the top of the script for the full list. Sizes are millimetres, angles degrees.

## Choosing materials

- Write a list first: part, what it is made of, how shiny, how worn. Parts of one thing share a material; three to six materials are enough for a prop.
- Kinds: `enamel`, `paint`, `plastic`, `rubber`, `wood`, `varnish`, `cloth`, `paper`, `metal`, `satin` (brushed metal), `glass`. Extra values go straight through: `dress(p, "Red", "plastic", (.4, .02, .02), roughness=.5)`.
- Metal colours by name: `brass copper gold steel chrome aluminium iron`.
- **Colours are linear and render much lighter than the numbers look.** A dark green is (.01, .05, .02), walnut (.12, .05, .02), black rubber (.02, .02, .02). Keep every number under .8.
- **Something must break up each large surface**: `wood` or `cloth` for the pattern, `worn` for uneven shine on metal and plastic, `grain` for fine bumps on rubber, leather and cast metal. Keep it faint. You should notice it only when it is missing.
- `wood`: grain runs `along` the longest side of the part; `ring` is the distance between lines, 5 for a small handle, 15-25 for a cabinet. `cloth`: `faces` is the side you look at; make `thread` big enough to see, about 1/60 of the part's width.
- `glow`: pick a much stronger colour than you want to see. Flat lit faces (dials, screens) need `strength` about 1, bulbs and flames 1.3-2.
- Glass needs real thickness, two surfaces. Whatever is behind it must be worth seeing.

## Choosing light

- `studio` styles: `light` (grey, shop page), `warm` (brown), `dark` (metal, glass and anything that glows). It hides other lights and replaces its own when you run it again, so change it by running it again.
- `turn` picks the side you see: 0 the front, 90 from +x. A quarter view, 20-35, shows depth. `tilt` 10-15 for things at eye level, 25-35 for flat things.
- Too bright or flat? Change `key=` and `rim=` first, in steps of a third. `key_side=1` puts the main light on the right. The ground should be clearly lighter or darker than the model: `ground=(r, g, b)`.
- Run `studio` last. If parts are added or moved, run it again.

## Check

1. `check()` finds parts without a material, invisible glass, burned-out glows and textures of the wrong size.
2. `judge(path)` measures burned-out and black areas.
3. Open the picture. Can you name each material without being told? Does the model stand on the ground with a soft shadow? Is a glowing part coloured, not a white hole? Does the wood grain run the right way? Fix the worst fault and render again, twice at least.
4. For the final picture: `samples: 256`.

## If you work by hand

- **`put_items` with `item` and `material` changes nothing** on an existing part, and says it worked. On a plain part, select the item, then `poly.setMaterial`. On a part with a Mesh Stack, add a `pmodel.materialTag.item` step at the top.
- **`primitive_add` adds to the active part.** For a floor, make a new item first.
- **Glass is invisible until `refractive_index` is set** (glass 1.5). It starts at 1.
- **New textures are 1 metre big**, so on a prop you see one flat colour. The size is the scale of the texture's locator, an item: read `locator` with `shader_tree_get {layer}`, then `transform.channel {item, name: "scl.X", value}` and the same for Y and Z.
- Wood grows along the texture's X axis. Weave shows as woven only on faces that look along X; turn its locator for others.
- `bump_amplitude` is in metres and starts at 5 mm: wrinkled leather on a cup. 0.05-0.3 mm suits most props.
- A glowing part needs a black `diffuse_color`, and `luminous_intensity` 1-2. At 5 it is a white hole.
- Area lights shine along their own -Z, like cameras. `intensity` is per area: a light twice as wide is four times as bright. The scene's own Directional Light and Environment already fill the picture to white, so dim them before adding lights.
- A new layer goes on top of the others in its group and hides those with the same effect, unless its blend mode is something like Multiply. The helpers replace a layer with the same effect; to stack two, call `operandi.shader_layer_add` yourself.
- Fine marks such as dial ticks: thin gradient bands come out uneven; one AI fixed it by putting the keys on multiples of 1/63.
