## What's new

- **Add Item**, **Add Operator** and the other Add browsers: after typing a
  search, **Down** and **Up** select a match and **Enter** adds it, so no
  mouse is needed (#3323).

## Build log

- #3323: `presets/add_browser.rs` `arrows_select` / `State::step_selection`
  move the selection through the shown rows (search and folded groups
  applied) and scroll it into view; Enter already added the selection.
  Arrows are taken before the search field draws so its cursor stays put.
  Tab is left alone (it still moves focus as elsewhere). Tests:
  `issue_3323_arrow_keys_pick_a_filtered_row_and_enter_adds_it`,
  `issue_3323_arrows_skip_folded_groups_and_rows_the_search_hides`.
  Not hand-checked in the GUI.
