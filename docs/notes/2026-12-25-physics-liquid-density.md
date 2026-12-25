## What's new

- A liquid can hold parts of different weight: a rule that sets a liquid particle's `density` (kg/m³) makes that part lighter or heavier than the rest, so oil rises through water and milk sinks in coffee, in one liquid.

## Build log

- Variable-density pressure solve (`operandi-physics` `flip_density.rs`, PHYS-Q66): per voxel the mean `density` of its particles (`flip_step_values.rs`), per face the liquid's density over the mean of the liquid voxels beside it, multiplied into the face weights and the pressure push (`flip_pressure.rs` `open_share`, `subtract_gradient`). Without a `density` value nothing changes (bit for bit). With one the pressure is solved on the processor. Viscosity, surface tension and forces in newtons still use the liquid's own density. Tests: `flip_density_value_tests` (400 under 1000 kg/m³ turns over in 1.5 s). Not hand-checked in the app.
