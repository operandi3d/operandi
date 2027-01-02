## What's new

- **Schematic**: **Fit All** and **Fit Selected** bring the whole frame of
  an unfolded Mesh Stack into view, not just the size of its folded node.

## Build log

- Fit measured an unfolded node at its folded size (#3328, NG-152, branch
  schematic-fit-unfolded-stack). `schematic_fit_bounds` takes the frame's
  own rect, `stack_frames::frame_rect`. Test:
  `ng152_fit_brings_an_unfolded_stacks_whole_frame_into_view`.
