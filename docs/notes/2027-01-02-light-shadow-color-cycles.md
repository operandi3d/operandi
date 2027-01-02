## What's new

- **Shadow Color** on a light now tints its shadows in Cycles. Not for Cylinder, Dome and Mesh Lights yet.

## Build log

- Measured rules SHC-01..11. `operandi-cycles/src/shadow_color.rs` `split` sends such a light as copies: the light less the Shadow Color with shadows, the Shadow Color without. `OcLight.reach` keeps the copies out of volumes. Cycles ABI 58: rerun `scripts/build-cycles.sh` (no renderer patch, no graphics card program changes).
- A light visible to reflections or refraction stays whole and gets two extra copies that cancel out where it is lit, which is noisier.
- `shadow_color_row` shows for Cycles on the kinds it works for. The status line names lights it can't do.
- Tests: `shadow_color_tests.rs`, `shadow_color_shows_for_a_renderer_that_uses_it`, `tier3_light_rows`.
- Open: [questions/light-shadow-color.md](../questions/light-shadow-color.md). Not tried on a graphics card.
