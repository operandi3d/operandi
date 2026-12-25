//! Particles meet cloth (and soft bodies, which are closed cloth): a ball
//! dropped on a sheet lies on it, rain runs off an awning, sticky foam
//! clings to a flag. With Push Bodies on the Particles item, what the
//! particles lose stopping at the cloth goes to the cloth, so a hail of
//! balls dents a trampoline and a heap weighs a hammock down.
//!
//! Particles step before the cloth, so they meet the cloth where the
//! frame before left it, held still (`flip_cloth.rs`'s walls), as sand
//! does (`mpm_cloth.rs`). After each substep's body collisions a particle
//! whose move went through a triangle stops on its own side, one that is
//! closer to a triangle than its radius goes out to it, and one resting
//! on it leans on it, with the system's Friction along it (no bounce).
//! A sticky particle (`cohesion`) within reach is pulled onto it and held
//! (`particle_cohesion.rs`). Each change of momentum goes to the
//! triangle's points, for the cloth to take in the same frame
//! (`cloth_grains.rs`). After the cloth has stepped, a particle that
//! ended the frame on the other side of the cloth from where it started
//! goes back to its side.
//!
//! Own design, provisional (PHYS-Q73). Particles in order, pushes summed
//! in particle order: the same input gives the same bits.

use std::collections::HashMap;

use rapier3d::math::Vector;

use super::ParticleWorld;
use crate::cloth::{ClothDesc, ClothFrame, ClothId};
use crate::flip_cloth::{ClothSheet, ClothWalls, Hit};
use crate::particle_cohesion::{REACH, grip};
use crate::particles::{ParticleFrame, ParticleSystemDesc};
use crate::values::{COHESION, SLEEP, STUCK};

/// A particle closer to a triangle than this many radii, moving into it,
/// leans on it (`ClothWalls::touch`).
const TOUCH_RADII: f32 = 1.05;
/// The walls' buckets, in the largest particle diameter.
const BUCKET_DIAMETERS: f32 = 1.0;
/// The smallest bucket, metres.
const LEAST_BUCKET: f32 = 1.0e-3;
/// Faster into the cloth than this, m/s, a stop counts as a hit (as on
/// bodies).
const HIT_SPEED: f32 = 0.5;

/// The cloths particles meet: those that collide.
pub(super) fn sheets_of(cloths: &[ClothDesc]) -> Vec<ClothSheet> {
    (cloths.iter())
        .filter(|d| d.collide && !d.triangles.is_empty())
        .map(|d| ClothSheet {
            cloth: d.id,
            triangles: d.triangles.clone(),
        })
        .collect()
}

impl ParticleWorld {
    /// Where each cloth was left a frame ago; the stepper hands it over
    /// before each step.
    pub fn see_cloths(&mut self, cloths: &[ClothFrame]) {
        if !self.sheets.is_empty() {
            self.cloths = cloths.to_vec();
        }
    }

    /// Whether `s` meets the cloth.
    pub(super) fn meets(&self, s: &ParticleSystemDesc) -> bool {
        !self.sheets.is_empty() && s.collide
    }

    /// Whether some Particles item meets the cloth.
    pub fn meets_cloth(&self) -> bool {
        self.systems.iter().any(|s| self.meets(s))
    }

    /// The cloth's triangles for `s`'s step, held still where the frame
    /// before left them; `None` when it meets none.
    pub(super) fn cloth_walls(
        &self,
        s: &ParticleSystemDesc,
        p: &ParticleFrame,
    ) -> Option<ClothWalls> {
        if !self.meets(s) || self.cloths.is_empty() {
            return None;
        }
        // Particles made this frame are about the system's radius.
        let largest = p.scales.iter().fold(1.0f32, |a, &b| a.max(b)) * s.radius;
        let dx = (2.0 * BUCKET_DIAMETERS * largest).max(LEAST_BUCKET);
        let walls = ClothWalls::still(&self.sheets, &self.cloths, dx);
        (!walls.is_empty()).then_some(walls)
    }

    /// Keeps every free particle of `s` on its side of the cloth after a
    /// substep of `h` from `from`, holds sticky ones to it, and keeps
    /// what that did to the cloth (with Push Bodies) for
    /// `take_cloth_pushes`.
    pub(super) fn meet_cloth(
        &self,
        s: &ParticleSystemDesc,
        p: &mut ParticleFrame,
        from: &[[f32; 3]],
        (walls, h): (&ClothWalls, f32),
    ) {
        let mut pushes = Vec::new();
        for (i, &start) in from.iter().enumerate().take(p.len()) {
            if p.values.value(SLEEP, i) > 0.5 || p.values.value(STUCK, i) > 0.0 {
                continue;
            }
            let radius = s.radius * p.scales[i];
            let mass = s.mass * p.scales[i].powi(3);
            let a = Vector::from_array(start);
            let mut x = Vector::from_array(p.positions[i]);
            let mut v = Vector::from_array(p.velocities[i]);
            let was = v;
            let crossed = walls.stop_with(a, (&mut x, &mut v), h, s.friction);
            let went_through = crossed.is_some();
            let out = walls.keep_apart(a, &mut x, radius);
            let band = (TOUCH_RADII * radius, s.friction);
            let leaned = walls.touch(a, (&mut x, &mut v), (h, band.0, band.1));
            let mut last = leaned.or(out).or(crossed);
            let cohesion = p.values.value(COHESION, i);
            let sticky = cohesion > 0.0 && cohesion.is_finite() && mass > 0.0;
            let grip = (cohesion, s.friction);
            if sticky && let Some(hit) = cling(walls, (&mut x, &mut v), (radius, mass), grip, h) {
                last = Some(hit);
            }
            p.positions[i] = x.to_array();
            p.velocities[i] = v.to_array();
            let Some(hit) = last else {
                continue;
            };
            if went_through && (v - was).length() > HIT_SPEED {
                p.hits.push(p.positions[i]);
            }
            if s.push_bodies {
                // What the particle lost the cloth gains.
                let push = -(v - was) * mass;
                for (q, w) in hit.points.iter().zip(hit.weights) {
                    pushes.push((hit.sheet, *q, push * w));
                }
            }
        }
        if !pushes.is_empty() {
            let mut kept = self.cloth_pushes.lock().unwrap_or_else(|e| e.into_inner());
            kept.extend(pushes);
        }
    }

    /// What the particles did to each cloth this frame: per cloth, point
    /// and impulse (N·s), in the order taken.
    pub fn take_cloth_pushes(&self) -> Vec<(ClothId, u32, [f32; 3])> {
        let all = std::mem::take(&mut *self.cloth_pushes.lock().unwrap_or_else(|e| e.into_inner()));
        (all.into_iter())
            .filter_map(|(s, q, v)| Some((self.sheets.get(s as usize)?.cloth, q, v.to_array())))
            .collect()
    }

    /// The cloth has stepped through the frame from `was` to `now`, after
    /// the particles, which met it where `was` has it: each particle that
    /// ended up on the other side of the cloth from where it was at the
    /// frame's start (in `start`, by id) goes back to its side.
    pub fn resettle(
        &self,
        state: &mut [ParticleFrame],
        start: &[ParticleFrame],
        (was, now): (&[ClothFrame], &[ClothFrame]),
    ) {
        for ((s, p), first) in self.systems.iter().zip(state.iter_mut()).zip(start) {
            if !self.meets(s) || p.is_empty() {
                continue;
            }
            let Some(walls) = self.cloth_walls(s, p) else {
                continue;
            };
            let dx = walls.dx();
            let before = ClothWalls::new(&self.sheets, was, 0.0, dx);
            let after = ClothWalls::new(&self.sheets, now, 0.0, dx);
            let at: HashMap<u64, [f32; 3]> = (first.ids.iter().copied())
                .zip(first.positions.iter().copied())
                .collect();
            let ids = p.ids.clone();
            before.resettle(
                &after,
                |i| ids.get(i).and_then(|id| at.get(id)).copied(),
                (&mut p.positions, &mut p.velocities),
            );
        }
    }
}

/// Pulls a sticky particle within reach of the cloth onto it and holds it
/// there against sliding, as on a body (`particle_cohesion.rs`); the
/// triangle it held on, if any.
fn cling(
    walls: &ClothWalls,
    (x, v): (&mut Vector, &mut Vector),
    (radius, mass): (f32, f32),
    (cohesion, friction): (f32, f32),
    h: f32,
) -> Option<Hit> {
    let (point, side, hit) = walls.nearest_hit(*x, radius * (1.0 + REACH))?;
    let d = (*x - point).dot(side);
    if d <= 0.0 {
        return None;
    }
    // Towards the cloth; the cloth is held still for the step.
    let normal = -side;
    let pull = cohesion * std::f32::consts::PI * radius * radius * h;
    let relative = (-*v).to_array();
    let (along, hold, _) = grip(
        relative,
        normal.to_array(),
        (radius - d) / h,
        mass,
        (pull, friction),
    );
    let change = (normal * along + Vector::from_array(hold)) / mass;
    *v += change;
    *x += change * h;
    Some(hit)
}
