<!-- help-ids: Timeline, operandi.anim.timeline, operandi.key.autoKey, operandi.key.set, operandi.key.items, operandi.key.transforms, operandi.key.apply, operandi.key.discard, operandi.time.play, operandi.time.range, operandi.marker.add ; template: tutorial ; since: 0.1.0 -->
# Animation basics

Almost anything with a number can be animated: an item's position, a
light's brightness, a material's color. You set a value at one time and
another value at a later time. Operandi fills in everything between.

Each value you set at a time is a **key**. This page takes you from an empty
scene to a moving cube, then shows how to change the timing.

## Move a cube

### Get ready

1. Press **5** for **Items** and select the item you want to move. A new
   scene's **Mesh** is empty, so draw a [Cube](../modeling/cube.md) in it
   first.
2. Click the clock button at the right end of the
   [Mode bar](../interface/window.md). The **timeline** opens under the views.

A new scene runs from frame 0 to frame 120 at 24 frames a second, which is
five seconds.

### Set two keys

1. Check that the orange line is on frame **0**. If not, click there.
2. Press **Shift+W**. That sets a key on the item's position. A red diamond
   shows on the timeline.
3. Click frame **48** on the timeline.
4. Press **W** for **Move** and drag the item somewhere else. The second key
   appears by itself: see [Auto Key](#auto-key).
5. Drag along the timeline. The cube moves with you.

### Play it

Press **/** with the pointer over a 3D view, or click the play button on the
timeline. Press it again to stop. Playback starts over at the end; **End
Behavior** in [Time settings](time-settings.md) changes that.

## Keys to know

These work in **Items** mode with the pointer over a 3D view:

| To | Press |
| --- | --- |
| Play or stop | **/** |
| Go one frame back or forward | **,** or **.** |
| Go to the first or last frame | **Shift+Up Arrow** or **Shift+Down Arrow** |
| Go to the previous or next key | **Control+Left Arrow** or **Control+Right Arrow** |
| Key position, rotation or scale | **Shift+W**, **Shift+E** or **Shift+R** |
| Key all three | **Shift+Y** |
| Key the channels you picked in Properties | **S** |

The tool keys are the same letters without Shift: **W** moves, **E** rotates,
**R** scales.

## Auto Key

**Auto Key**, at the left of the timeline's buttons, decides what happens
when you change something:

| Setting | What happens |
| --- | --- |
| **Off** | Nothing is keyed until you ask. |
| **Animated** | Changing a channel that already has keys sets a key. This is how it starts. |
| **All** | Every change to an item's channel sets a key, animated or not. |

With **Animated**, the first key is always yours to set. That is why the cube
needed **Shift+W** at frame 0 and nothing at frame 48.

With Auto Key **Off**, a change to an animated channel is only a try-out. It is
dropped when you go to another frame. Choose **Animate > Key > Apply Edits** to
key it, or **Discard Edits** to put it back.

## Animate anything else

Most rows in [Properties](../panels/properties.md) have a small circle beside
the label. Click it to set a key for that row at the current frame, and click
it again to remove the key. This is how you animate a light's brightness, a
camera's focal length or a material's color. The circle's color tells you
what is animated: see [Channel status lights](channel-status-lights.md).

## Change the timing

1. Drag the timeline's top edge upward to make it taller. Rows of keys
   appear: a **Summary**, then a row for each selected item.
2. Click a key to select it. Shift-click adds more, and dragging a box selects
   all the keys inside it.
3. Drag a selected key left or right to change when it happens.

| To | Do this |
| --- | --- |
| Copy and paste keys | **Ctrl+C**, go to the new frame, then **Ctrl+V**, with the pointer over the timeline. |
| Delete keys | **Delete**, with the pointer over the timeline. |
| Stretch or squeeze keys | **Shift**+right-drag them, or right-click and choose **Scale…**. |
| Zoom the timeline | Scroll over the frame numbers. |
| See all the selected items' keys | **A**, with the pointer over the timeline. |
| Change the part that plays | Drag an end of the bar under the frame numbers. Double-click the bar for the whole scene. |
| Leave a note at a frame | **M**, with the pointer over the timeline, adds a marker. Right-click it to label it. |

To change how a move speeds up and slows down, rather than when it happens,
open the [Graph Editor](graph-editor.md) with **F7**.

## Show it to someone

- **Animate > Playblast…** records the 3D view as a movie, for a quick look.
  See [Playblast](playblast.md).
- **Animate > Render Frame Range…** renders every frame as a picture. See
  [Rendering basics](../rendering/basics.md#render-an-animation).

## If it doesn't work

- **The key shortcuts do something else.** You are in **Vertices**, **Edges**
  or **Polygons**. Press **5** for **Items**.
- **The item jumps back when you change frame.** The change wasn't keyed. Turn
  **Auto Key** to **Animated**, or press **Shift+W** before you move on.
- **Nothing moves.** Animation belongs to items. Moving points inside a mesh
  changes its shape at every frame.

## Related

- [Time settings](time-settings.md)
- [Channel status lights](channel-status-lights.md)
- [Graph Editor](graph-editor.md)
- [Rigging basics](../rigging/basics.md)
