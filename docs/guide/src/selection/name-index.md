<!-- help-ids: select.itemNameIndex ; template: tool ; since: 0.1.0 -->
# Select by Name Index

**Select > Select by Name Index** adds every item named like a selected one, once the number at the end is taken off. Select "Chair" and you get "Chair 2", "Chair_03" and "Chair (4)" too, but not "Table".

1. Select one item of each name you want.
2. Choose **Select > Select by Name Index**.

The items you had selected stay selected, and the one you picked last stays the active item. It works in any selection mode.

- Hidden items (eye off, or under a parent whose eye hides its children) are left out. The command form `hidden:true` takes them too.
- The command form `pattern:` sets what the shared part of a name is, as a regular expression: its first group, or the whole match when it has none. For example `pattern:^(\w+)_` groups "wall_left" and "wall_right".

## Commands

| Command | What it does |
|---|---|
| `select.itemNameIndex [pattern:regex] [hidden:true]` | **Select by Name Index** |

## Related

- [Propagate and Replace with Instance](../duplicate/propagate.md)
- [Select source and instances](instances.md)
