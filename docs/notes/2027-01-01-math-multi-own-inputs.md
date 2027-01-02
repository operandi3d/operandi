## What's new

- **Math Multi inputs can hold a value of their own** (NG-25a). An unwired
  input you give a value, 0 included, counts in the result; one with no
  wire and no value is still left out, so existing rigs work as before.

## Build log

- Own values on Math Multi inputs (NG-25a, NG-24; branch
  math-multi-own-inputs-2). Stored as `own.<letter>` in the piece's values
  (`rig::own_values`); `rig::modifier_value` counts them, so
  `value_nodes.rs` is unchanged; `graph.set` sets them; the Schematic shows
  them as ports in use. A scene holding one is saved at the
  `math_multi_own_values` scene version, so an older Operandi refuses it
  instead of skipping the input. Tests:
  `tests/math_multi_own_values.rs`. The LXO average mapping is a separate
  change.
  Not built: own values on Switch and Expression inputs, and a way to take
  one away other than undo. Not checked by hand.
