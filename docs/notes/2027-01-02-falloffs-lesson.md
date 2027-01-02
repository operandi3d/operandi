## What's new

- A second lesson, **Falloffs**: **Move** raises the top of a cube, and a Linear falloff turns it into a slope. It is under **Lessons** in the Tips window and panel.

## Build log

- `assets/lessons/falloffs.json`, UIC-334. The falloff comes after the drag: a new Linear falloff's handles lie over Move's up arrow, and a falloff picked with Move still open changes the drag at once, so the lesson can check each step. It is laid across the selection with `Reset Falloff`, which is one click where dragging both ends is two.
