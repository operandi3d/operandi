## What's new

- **Burst** works with the automatic Start: an emitter with Burst 1 and
  Rate 0 makes its particle on the frame after the solver's start, where
  before it made none.
- **Keep Apart** no longer throws particles born on one spot metres
  apart, and **Roll** has rolling resistance: rolling particles come to
  rest. A pour from a point emitter stays a small patch.

## Build log

- Burst on the automatic start (branch physics-particle-emit-fixes):
  `physics_particle_adapter.rs` starts an emitter no earlier than the
  frame after the solver's start frame, which is never stepped. Test:
  `physics_emitter_burst.rs`. Found in the app.
- Keep Apart moves no longer become speed (`APART_SPEED` is gone): two
  overlapping particles lose only their closing speed. Roll slows by
  `ROLL_RESIST` (0.2 of the friction impulse) per contact, on the processor
  and the graphics card (`particle_gpu.wgsl`).
  `particle_world.rs`. Tests: `a_pour_on_one_spot_stays_a_small_patch`
  (0.68 m, was 3.9 m), `a_rolling_particle_spins_on_the_ground` now
  checks the slowing; `sticky_particles_ride_the_moving_body_where_they_landed`
  no longer expects loose particles to lag (at rest they ride along).
