<!-- help-ids: Render, Render Window, Open Render Window, Preview, Render Selected, Render Item: Frame Tab, operandi.render.frameRange, Image Viewer: Save Image ; template: tutorial ; since: 0.1.0 -->
# Rendering basics

Rendering turns your scene into a finished picture, with real light, shadows
and reflections. Operandi renders with **Cycles**, which is built in.

## Make your first picture

A new scene already has a camera, a light and a sky, so there is little to set up.

1. Make something to look at.
2. Aim the camera: open the view's camera menu (it says **Perspective**) and
   choose **Camera > (Render Camera)**. Now you see what the camera sees.
   Orbit, pan and zoom as usual: you are moving the camera itself.
3. Press **F9**. The Render window opens and the picture appears, grainy at
   first, then cleaner.
4. Click **Save Image...** to save it.

The first render on a graphics card takes longer, while the renderer gets
ready.

If the picture is good enough before it is done, click **Finish** to keep it
as it is. **Cancel** throws it away.

## Look before you render

- **Preview** (**F8**) is a small picture that keeps itself up to date while
  you work. Use it while you set up lights and materials.
- [Cycles in the viewport](cycles-viewport.md) shows the real materials and
  light in the view you model in.

## Set the size

1. Click **Render** at the top of the [Shader Tree](../panels/shader-tree.md).
2. On the **Frame** tab in **Properties**, set **Frame Width** and **Frame
   Height**, in pixels.

**Render Camera**, on the same tab, picks the camera when you have more than
one. A camera can also have a size of its own: if its **Override Render
Resolution** is on, that wins.

## Light the scene

A new scene has one **Directional Light** and an **Environment**, a soft sky that
lights everything from all around.

1. Click **Add Item ▾** in the Items list, open **Lights** and pick one.
2. Select the light. Move and turn it like any item, and set its strength in
   **Properties**.

| Light | Good for |
| --- | --- |
| **Directional Light** | Sunlight. Only its direction matters, not where it stands. |
| **Area Light** | A soft window or studio panel. The bigger it is, the softer the shadows. |
| **Point Light** | A bare bulb. |
| **Spot Light** | A cone of light, like a stage lamp. |
| **Dome Light** | Even light from every side. |

See [Lights and cameras basics](../lights-cameras/basics.md) for the other kinds and
a simple setup. Surfaces get their look from materials: see
[Materials basics](../materials/basics.md).

## Clean up a grainy picture

Click **Render** in the Shader Tree and open the **Settings** tab. Try these in
order:

1. Lower **Noise Threshold**. Each spot renders until it is this clean, so
   smaller is cleaner and slower. It starts at 10%.
2. Raise **Maximum Quality**, the most work any one spot gets. It starts at 64.

**Denoising** smooths out the grain that is left, and it is on from the start.
If it smears fine detail, set it to **None** on the **Final Color Output** in the
Shader Tree and lower **Noise Threshold** instead.

Every other setting is on [Render item: Settings tab](render-settings.md).

## Where pictures go

Each render is kept in the strip in the Render window, so you can compare it
with the last one. It isn't a file until you click **Save Image...**. To save
every render by itself, turn on **Also Save Every Render to Pictures** under
**Rendering** in [Preferences](../panels/preferences.md). They then go to the
project's `renders` folder, or to `Pictures/Operandi Renders` without a project.

## Render an animation

1. Choose **Animate > Render Frame Range…**.
2. Check **First Frame** and **Last Frame**, and pick a **Folder**.
3. Click **OK**. The timeline shows how far it is, with a button to stop.

You get one numbered PNG picture per frame, such as `Render_0001.png`. Any video
editor can turn them into a movie. If one frame goes wrong, you only have to
render that one again.

For a quick movie without waiting, record a
[Playblast](../animation/playblast.md) first.

## Render only part of it

- **Only some items**: select them and press **Shift+F9**. The lights and the
  environment stay.
- **Only part of the picture**: in the Render window, turn on **Region**, drag a
  rectangle on the picture and click **Render Region**.

## If it doesn't work

- **The picture is black.** There is no light, or it points away. Choose **Item >
  Create Environment** to check.
- **The camera points the wrong way.** Look through **(Render Camera)**, as in
  step 2 at the top.
- **"Nothing to render: no Render Output is enabled".** In the Shader Tree, turn
  on the eye beside **Final Color Output**.

## Related

- [Render item: Settings tab](render-settings.md)
- [Render item: Global Illumination tab](global-illumination.md)
- [Image Processing: Bloom and Glare](image-processing.md)
- [Render passes](render-passes.md)
- [Shots](shots.md)
