<!-- help-ids: Rig, operandi.anim.setup, operandi.skel.tool, operandi.pose.tool, operandi.skin.bindDialog, operandi.skin.bind, operandi.skin.unbind, operandi.skin.rebind, operandi.ik.applyTwoBone, operandi.ik.applyChain, operandi.rig.constrain, operandi.rig.unconstrain, operandi.rig.parent, operandi.rig.unparent ; template: tutorial ; since: 0.1.0 -->
# Rigging basics

A rig is the set of strings on the puppet: a few things you can grab that
move everything else. This page builds a small one by hand: three joints that
bend a mesh. For a whole character, start with [Auto Rig](auto-rig.md), which
builds the skeleton for you.

## The pieces

| Piece | What it is for |
| --- | --- |
| **Parenting** | One item follows another, like a wheel on a car. |
| **Locator** | An item with nothing to render, used as a handle. See [Locators](locators.md). |
| **Joint** | A bone in a skeleton. Joints hang from each other. |
| **Bind** | Ties a mesh to joints, so it bends with them. |
| **IK** | Move the hand and the arm follows. Without it you turn each joint yourself, which is called FK. |
| **Constraint** | Makes an item follow another's position, rotation, scale, direction or path. |

Everything here is in the **Setup** tool set: click the bone at the left end
of the [Mode bar](../interface/window.md). Its **Rig** tab has nearly every tool on
this page; the others say where they are. Press **5** for **Items** first.

Many steps here need two or more items picked in order. In the
[Items list](../panels/items-list.md), click the first and **Ctrl**-click the
others. In a 3D view, **Shift**-click them.

## Make one item follow another

1. Select the item that should follow.
2. Add the item to follow, so it is picked last.
3. Press **Control+P**, or click **Parent**.

The first item now moves, turns and scales with the last one.
**Control+Shift+P** lets it go again. You can also drag an item onto another
in the [Items list](../panels/items-list.md).

## Setup mode

A rig has a resting pose: the pose the mesh was tied to its joints in.
**Setup** shows that pose and lets you change it, and ignores keys while you
do. A yellow frame around the view tells you it is on. Turn it on to bind a mesh or add IK, and off again to animate. If a rig
button says that it needs Setup mode, this is the one.

## Bend a mesh with joints

You need a mesh with enough points to bend, such as a tall
[Cube](../modeling/cube.md) with several segments along its height.

### Draw the joints

1. Click **Skeleton** on the **Rig** tab. A small window with its options
   opens.
2. Click at the bottom of the mesh, then in the middle, then at the top. Each
   click adds a joint that hangs from the one before. With **Intersection** on,
   each joint goes halfway through the mesh under the pointer.
3. Drag a joint while the button is still down to place it better.
4. Close the tool's window to put the tool away.

In the tool's window, **Edit** moves joints, **Insert** adds one in a chain and
**Delete** removes one. Shift-click starts a separate chain. Set **Symmetry**
to **X** to draw both arms at once.

### Bind the mesh

1. Click **Setup** to turn it on.
2. Select the mesh, then add the bottom joint, the root of the chain.
3. Click **Bind**, choose a **Bind Type** and click **OK**.
4. Click **Setup** again to turn it off.

| Bind Type | What it does |
| --- | --- |
| **Heat** | Spreads each joint's pull over the surface. The best start for a character. It needs a closed mesh with the joints inside. |
| **Smooth (Distance)** | Shares each point between the nearest joints. Works on any mesh. |
| **Smooth (Visible)** | The same, but only for joints the point can see. |
| **Rigid** | Each point follows one joint, with no blending. For robots and machines. |

If **Heat** can't work on your mesh, the window says why and offers **Use
Smooth (Distance) instead**.

### Try it

1. Select the middle joint and press **E** for **Rotate**.
2. Turn it. The mesh bends.
3. Undo, or key it: joints animate like any other item. See
   [Animation basics](../animation/basics.md).

If a joint pulls on the wrong part of the mesh, select it and use **Paint**,
**Smooth** and **Erase** on the **Weighting** tab. **Mirror Weights** copies
the finished side to the other. See [Skin influences](skin-influences.md).

## Move a hand instead of three joints (IK)

1. Turn **Setup** on.
2. Select the three joints of the arm in order: shoulder, elbow, wrist. The
   elbow must already bend a little, so Operandi knows which way it goes.
3. Click **Two-Bone IK**, on the **Rig** or **Inverse Kinematics** tab. A goal
   appears at the wrist, already selected.
4. Turn **Setup** off and move the goal. The arm follows.

For a tail or a tentacle, select the first and the last joint and click
**Chain IK** instead. **Up Vector** adds a second handle that the elbow points
at. **Switch IK/FK** changes between moving the goal and turning the joints
partway through an animation, without a jump.

To pose without adding anything to the rig, use the **Pose** tool: drag any
joint and the rest of the chain follows.

## Constraints

1. Select the item that should follow.
2. Add the item it should follow.
3. Click a kind on the **Constraints** tab, or choose one from **Animate >
   Constrain**.

| Kind | What it does |
| --- | --- |
| **Position**, **Rotation**, **Scale** | Copies that one part. |
| **Transform** | Copies all three. |
| **Direction** | Turns the item to point at the other. Good for eyes. |
| **Distance** | Holds a distance between the two. |
| **Path** | Moves the item along a curve. |

**Animate > Constrain > Remove** takes one away. The difference from parenting:
a constraint can copy one part and leave the rest free, and you can animate how
strongly it pulls.

## If it doesn't work

- **"Needs Setup mode".** Turn **Setup** on, do the step, turn it off.
- **Turning a joint doesn't move the mesh.** Check that **Setup** is off and
  that the mesh is bound. The bound mesh has a **Skin** row under it in the
  Items list.
- **"The chain is straight".** Bend the middle joint slightly before you add
  IK.
- **Your keys don't show.** **Setup** is still on.

## Related

- [Auto Rig](auto-rig.md)
- [Skin influences](skin-influences.md)
- [Muscles](muscles.md)
- [Schematic](schematic.md): the rig as a diagram
