## What's new

- A kit can show a color gradient among its settings on a light or any other item: a strip with color keys, like the Gradient layer's, and the settings of the key you click under it. It is saved with the scene and can be undone. A renderer can have one among its own settings too.
- **Add User Channel...** has a new type, **Color Gradient**.

## Build log

- `color_gradient` rows in `[[properties.field]]` with `create = true` make a user channel of the new type `colorGradient`: RGBA keys from 0 to 1, the Gradient layer's keys and shapes (core `materials/color_gradient.rs`). `operandi.rig.userChannelSet` takes them as JSON in `text`. Lights send the keys in `user_channels`. Scene feature `color_gradient_channels`. App: `gradient_ui.rs` `color_row`, used by the kit row, the User Channels tab and a renderer's string setting with the hint `color_gradient = true`. Tests: `a_gradient_channel_is_set_saved_and_undone`, `every_kind_makes_a_channel_that_holds_it`, `a_gradient_setting_takes_only_gradients`, `a_gradient_row_edits_its_keys_on_the_strip`, `a_gradient_rows_settings_are_the_chosen_keys`, `a_gradient_channel_shows_without_its_kit`. Not built: presets and Reverse on these rows, keys in time, gradients on Material rows.
