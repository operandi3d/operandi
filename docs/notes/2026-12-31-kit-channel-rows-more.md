## What's new

- The settings a kit adds to an item have a status light, so you can key them right there, and they change on every selected item at once.
- A kit can show a light setting only for the kinds of light that use it.

## Build log

- Kit Properties rows with `create = true` have the status light (UIC-112/119): a key on a channel the item doesn't have adds it first, in the same undo step. They edit every selected item the row is for, and are grey while something drives the channel. Plain `channel` rows have the light too. `kits/kit_channel_row_ui.rs`, `kits/kit_property_ui.rs`.
- `light_kinds` on `[[properties.field]]` (target `item:light`) shows a row only for those kinds of light; a section left empty hides. `kits/kit_properties.rs`.
- A row that compares with its default keeps the light of its key or link (`form::rows::status`), so kit rows show red like Operandi's own.
- A white or grey `color` default is the channel's own default, so Reset goes back to it. `kits/kit_channel_rows.rs`.
- Meshes and cameras hand their user channels to renderers as lights do: `item_channels` in the render snapshot, `user_channels` in `operandi.scene.snapshot`. A change refreshes the live view and the preview. Tests: `a_grey_colour_is_the_channels_own_default`, `meshes_and_cameras_hand_on_their_channels`, `the_status_light_keys_a_channel_that_isnt_there_yet`, `a_row_shows_for_its_kinds_of_light_and_edits_all_selected`, `a_keyed_channels_light_outlasts_the_rows_own`. Tried in a Linux build with a renderer kit: keys by the light, scrubbing, two lights at once, save and reopen.
