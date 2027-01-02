## What's new

- **Formulas from LXO scenes give the results they had.** A remainder
  (`mod`) of a negative number had the wrong sign, and `log` was read as base
  10 instead of the natural logarithm.

## Build log

- Expression import (branch lxo-expression-remainder).
  `lxo/expression_text.rs` writes the file's `mod` as `fmod` and `log` as
  `ln`; Operandi's own functions don't change. Tests:
  `lxo_expression_text`, on a file the test writes itself. Not checked by
  hand. A remainder by 0 stays not-a-number, as in the file; what it drives
  gets 0, which is Operandi's rule (RNB-23).
