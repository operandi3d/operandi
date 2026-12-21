<!-- help-ids: item.propagate, item.propagateChildren, item.replaceWithInstance ; template: tool ; since: 0.1.0 -->
# Propagate and Replace with Instance

**Item > Propagate** places copies of one item at many others in one step. Use it to dress a scene: put a bolt at every hole marker, a lamp at every light stand, or swap a dozen hand-made copies for instances of one mesh.

In every entry below, the item you pick **last** is the source, the active item. Select the targets first, then add the source to the selection.

## Propagate Item

Puts a Mesh Instance of the source at every other selected item.

1. Select the items that mark the places.
2. Pick the source last.
3. Choose **Item > Propagate > Propagate Item**.

Each instance takes the target's position and rotation, keeps the source's own scale, and goes under the target's parent, right after the target in the **Items** list. The new instances end up selected. It is one undo step.

- A source that isn't a mesh (a locator, a light) is copied instead, because only meshes can be instanced.
- The targets stay where they are. Delete them afterwards if they were only markers.

## Propagate Item then Group

The same as **Propagate Item**, then the new instances go under one **Group Locator** named after the source ("Bolt instances"), next to the source. The group is selected, so you can hide or move them all at once.

## Propagate Clone

The same as **Propagate Item**, but each copy is a full copy of the source and everything under it, not an instance. Use it when the copies must be edited one by one.

## Propagate Children

Copies the children of the last-picked item (with everything under them) under every other selected item. Each child keeps its position relative to its parent, so every target gets the same parts in the same places. Mesh children become instances.

- It is refused when the last-picked item has no children.
- A target inside the last-picked item's own children is skipped.

## Replace with Instance

Swaps every other selected item for an instance of the last-picked mesh.

Each new instance takes the old item's name, place in the **Items** list, parent, children and its whole placement: position, rotation and scale. The old item is deleted. The children keep their place in the world. It is one undo step.

- The last-picked item must be a mesh. If it is an instance, its source is used.
- Group Locators in the selection are left alone, and so are the source's own instances and anything the source sits under.

To find copies that are really the same shape at different places, use **Convert to Instancer** instead: it fits each copy to the source itself.

## Commands

| Command | What it does |
|---|---|
| `item.propagate [item:id] [mode:instance\|copy] [group:true]` | **Propagate Item**; `mode:copy` is **Propagate Clone**, `group:true` is **Propagate Item then Group** |
| `item.propagateChildren [item:id]` | **Propagate Children** |
| `item.replaceWithInstance [item:id]` | **Replace with Instance** |

`item` names the source; by default it is the last-picked item.

## Related

- [Select source and instances](../selection/instances.md)
- [Select by Name Index](../selection/name-index.md): select all the "Bolt 1", "Bolt 2" … first
- [Duplicate and Duplicate Hierarchy](duplicate-item.md)
