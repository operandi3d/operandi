<!-- help-ids: light.temperature, light.mesh, environment.light, operandi.environment.loadImage ; template: tutorial ; since: 0.1.0 -->
# Lights and cameras basics

A camera decides what is in the picture. Lights decide how it feels. Every new
scene comes with one **Camera**, one **Directional Light** and an
**Environment**, so you can start by moving those.

Lights and cameras are items. Press **5** for **Items**, click one in the
[Items list](../panels/items-list.md), and move and turn it with **W** and **E**
like anything else.

## Aim the camera

The easy way is to look through it:

1. Open the view's camera menu (it says **Perspective**) and choose **Camera >
   (Render Camera)**.
2. Orbit, pan and zoom until you like the picture. You are moving the camera. The
   frame in the view shows what the picture will hold.
3. Go back to **Perspective** in the same menu to keep modeling.

If you already have a good angle in a **Perspective** view, select the camera and
click **Sync to View** on its **Camera View** tab. The camera jumps to where you
are looking from.

To keep the camera pointed at something, open **Targeting** on the **Camera View**
tab and pick an item from the **Set Target** list. The camera turns to follow it.
**Remove Target** lets it go.

## Choose a lens

**Focal Length**, on the **Camera View** tab, sets how much the camera sees. It
starts at 50 mm. **Lens Preset** has the usual ones.

| Focal Length | What you get |
| --- | --- |
| Short, such as 24 mm | A wide view. Things close by look bigger than they are. |
| 50 mm | A natural view. |
| Long, such as 100 mm | A narrow view that flattens depth. Good for portraits and products. |

Set **Projection Type** to **Orthographic** for a picture with no perspective, like
a technical drawing.

## Blur the background

1. Select the camera and open the **Camera Effects** tab.
2. Under **Depth of Field**, turn on **Enable**.
3. Set **Focus Distance** to how far away the sharp part is.
4. Lower **F-Stop** for more blur.

If the camera has a target, **Set Focus Distance** under **Targeting** keeps the
target sharp for you. The rest of the tab is in
[Camera Effects](../panels/properties.md#camera-effects).

## Use more than one camera

1. Click **Add Item ▾** in the Items list and choose **Camera**.
2. Right-click it and choose **Set as Render Camera** when you want to render
   through it.

The render camera's name is bold in the list. To keep several framings of one
scene, use [Shots](../rendering/shots.md).

## Add a light

Click **Add Item ▾**, open **Lights** and pick one:

| Light | Good for |
| --- | --- |
| **Area Light** | A soft window or studio panel. A bigger one gives softer shadows. |
| **Spot Light** | A cone, like a stage lamp. **Cone Angle** and **Soft Edge** shape it. |
| **Point Light** | A bare bulb that shines every way. |
| **Directional Light** | The sun. Only its direction matters, not where it stands. |
| **Cylinder Light** | A glowing tube. |
| **Mesh Light** | Makes a mesh's shape glow. |
| **Photometric Light** | A real lamp, from the maker's IES file. |
| **Dome Light** | Even light from every side. |
| **Portal** | Gives no light. Put it in a window to help sky light find its way in. |

Then select it and set these in **Properties**:

- **Its strength**, the first number below **Item Transform** and **Targeting**. The label depends on the kind of light:
  **Radiant Exitance**, **Radiant Intensity** or **Radiance**.
- **Color**, under **Light Material**. **Set Temperature (Kelvins)...** picks a
  color by warmth: 3200 for a lamp, 5500 for noon sun.
- **Radius** on a point or spot light, or **Width** and **Height** on an area
  light. Bigger means softer shadows.
- **Spread Angle** on a directional light. It softens the sun's shadows.

A light weakens with distance, so one twice as far away needs four times the
strength. A directional light doesn't.

## Aim a light

Choose **Light** in the view's camera menu and pick the light. You look out of it,
and what is in the middle gets the light. Or pick an item from **Set Target** under
**Targeting**, as for a camera.

## A simple setup

Three area lights suit almost any object:

1. **Key**: in front, to one side and a little above. It is the brightest.
2. **Fill**: in front, on the other side. Set it to about a third of the key, so
   the shadows aren't black.
3. **Rim**: behind and above, pointing back at the object. It draws a bright edge
   around it.

Turn the first **Directional Light** off with its eye while you do this.

## Light with the sky

The **Environment** lights everything from all around and shows behind your
objects. It is in the **Shader Tree** under **Environments**.

- **Stronger or weaker**: click it and set **Intensity** in **Properties**.
- **Another color**: open it and click its **Environment Material**. The sky is a
  blend of four colors, from **Zenith Color** straight up to **Nadir Color**
  straight down.
- **A real sky or a studio**: load an HDR picture, which is a photo that lights
  the scene. Click it, then **Load Image...** in **Properties**.
  [Online libraries](../materials/online-libraries.md) shows where to get free ones.
- **Hide it**: turn off **Visible to Camera**. It still lights the scene.

If a scene has no environment, choose **Item > Create Environment**.

## Related

- [Rendering basics](../rendering/basics.md)
- [Materials basics](../materials/basics.md)
- [Properties](../panels/properties.md)
