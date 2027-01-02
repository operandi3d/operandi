## What's new

- **Bridge** can follow a **Profile**: pick a groove or one of your own saved profiles and the bridge takes its shape, with **Keep Aspect**, **Inset**, **Reverse Inset** and **Reverse Profile**.

## Build log

- #3276, BRP-01..11 (measured 2027-01-02). `edges/bridge/bridge_profile.rs`; `BridgeParameters` gains `profile` and `inset` and is no longer `Copy`. Also in `tool.attr edge.bridge` (`profile`, `inset`, `aspect`, `reversex`, `reversey`) and the `edge.bridge` bridge request. Refused, not measured: `docs/questions/bridge-profile.md`. Left out: the report's arch idea (a new feature) and the Mesh Stack's Bridge step. Tests: `tests/bridge_profile.rs`. Not hand-checked.
