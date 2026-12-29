## What's new

- **Playblast** always records a 3D view. It used to record whatever panel was
  active, such as a UV view or a kit's view. With no 3D view open it now says so.

## Build log

- Playblast picks a 3D view the main window shows, or stops
  (branch playblast-needs-3d-view). `anim/playblast_view.rs`. Test:
  `a_playblast_records_a_3d_view_or_says_that_none_is_open`.
