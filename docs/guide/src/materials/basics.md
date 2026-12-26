<!-- help-ids: ; template: tutorial ; since: 0.1.0 -->
# Materials basics

A material says what a surface is made of: its color, how shiny it is, whether
light goes through it. You give a material to polygons by name, then shape its
look in the **Shader Tree**. This page makes a shiny red material, then puts a
picture on it.

## Give polygons a material

1. Press **3** for **Polygons** and select the polygons. With nothing selected,
   the whole mesh gets the material.
2. Press **M**. The **Set Material** window opens.
3. Type a name, such as `Red paint`, and pick a **Color**.
4. Click **OK**.

One mesh can have as many materials as you like. Give different polygons
different names. Use a name again to give more polygons the same material.

To see the result while you work, click **Performance** in the view header and
choose **Quality**: see [Lux viewport shading](../interface/viewport-shading.md).

## Change how it looks

1. Open the **Shader Tree** tab at the top right. Your material has a group with
   its name.
2. Open the group and click the material inside it, such as **Red paint
   Material**. Its settings show in **Properties**.
3. Change these first:

| Setting | What it does |
| --- | --- |
| **Diffuse Color** | The main color. |
| **Roughness** | How blurred reflections are. Low is polished, high is dull. |
| **Metallic** | Turns the surface into metal. Use all or nothing for most things. |
| **Specular Amount** | How strongly a surface that isn't metal reflects. |
| **Luminous Intensity** | Makes the surface glow. **Luminous Color** sets the color. |
| **Transparent Amount** | Lets light through. It is on the **Transparency** tab, with **Refractive Index** for glass or water. |

Some places to start:

| For | Set |
| --- | --- |
| Plastic | A color, and medium **Roughness**. |
| Metal | **Metallic** at full, and the metal's color as **Diffuse Color**. |
| Glass | **Transparent Amount** at full, low **Roughness**, **Refractive Index** 1.5. |
| A lamp | **Luminous Intensity** above zero. |

Polygons without a material of their own use the **Base Material** at the bottom
of the tree.

## Put a picture on it

1. Drag a picture from your file browser over the material in the **Shader Tree**
   and drop it. It becomes an **Image Map** layer in the same group.
2. Check its **Effect** column. It says what the picture changes: **Diffuse
   Color**, **Roughness**, **Normal** and so on. Click it to choose another.

A picture lands where the mesh's UVs say. If yours has no UVs, select the layer,
open its **Texture Locator** tab and set **Projection Type** to **Cubic**, or make
UVs with [Project](../uv/project.md).

You can drop a whole set of pictures at once. Names such as `brick_roughness.png`
get the right Effect by themselves: see
[Image layer names and Effects](../panels/shader-tree.md#image-layer-names-and-effects).

## Add a pattern without a picture

Select the material, click **Add Layer ▾** and open **Textures**. **Noise**,
**Checker**, **Wood** and the others are worked out as you render, so they need no
UVs and stay sharp up close. Set the **Effect** to **Roughness** or **Bump** to
break up a surface that looks too clean.

## How layers stack

The tree works like layers in a picture editor. A layer higher up covers the ones
below it.

- A layer inside a material's group changes only that material.
- **%** sets how strongly a layer covers what is below.
- **B** sets how it mixes: multiply, add and so on.
- The eye turns a layer off, so you can compare.

## Ready-made materials

The Preset Browser (**F6**) can show free materials from the web. You turn them on
once: see [Online libraries](online-libraries.md). Drag one onto a mesh to put it
on those polygons.

## If it doesn't work

- **The material doesn't show.** The view may use a shading style that ignores
  materials. Choose **Quality**
  in the view header.
- **Changing the material changes nothing.** You may have the **Base Material**
  selected, or a layer above covers it. Turn off the eye on the layers above.
- **The picture is smeared.** The mesh has no good UVs there. Set **Projection
  Type** to **Cubic**.

## Related

- [Shader Tree](../panels/shader-tree.md)
- [Set Part and Set Material](../polygon/part-material.md)
- [How materials are saved](how-materials-are-saved.md)
- [Lights and cameras basics](../lights-cameras/basics.md)
