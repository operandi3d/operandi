//! Tension between two parts of one liquid (B6 of the node plan): oil on
//! water, the wax of a lava lamp, a light dye in heavy water. Where
//! particles of different `density` values (flip_density.rs) meet, a
//! liquid's Interface Tension (N/m) pulls the border between them smooth
//! and round, as surface tension does at the liquid's surface with the
//! air: drops of one part merge, fingers of one in the other pull back,
//! and the parts settle with one clean line between them.
//!
//! The border is a level set of its own, made like the liquid's surface
//! (`flip_level.rs`) from the particles of the heavier part, and its
//! curvature is the surface's (`flip_curvature.rs`). The pressure jumps
//! by σκ across it, higher inside a bulge, as Kang, Fedkiw and Liu's
//! ghost fluid method has it ("A Boundary Condition Capturing Method for
//! Multiphase Incompressible Flow", 2000). The jump is known before the
//! pressure is solved, so it goes into the velocity of each face the
//! border cuts, and the projection then solves for the rest of the
//! pressure as before: on the processor or the graphics card alike.
//!
//! The parts are the particles above and below the middle of the
//! lightest and heaviest density; with three or more densities, the
//! tension acts where the heavier half meets the lighter half only.
//! *Provisional*, our own design (PHYS-Q73).

use crate::flip::{FlipDesc, FlipFrame};
use crate::flip_curvature::curvature;
use crate::flip_grid::{Faces, cell_of};
use crate::flip_level::liquid_level_on;
use crate::smoke_advect::Dims;

/// What the border's push needs besides the velocity: the liquid voxels
/// and, where parts differ in density, the faces' lightness
/// (flip_density.rs).
pub(crate) struct Border<'a> {
    pub liquid: &'a [bool],
    pub lightness: Option<&'a Faces>,
    /// The step's length, seconds.
    pub h: f32,
}

/// Pushes the faces the border between the heavier particles and the
/// lighter ones (`rho`, per particle) cuts by the pressure jump the interface tension makes
/// there, in the projection's folded units (pressure × step / the
/// liquid's density).
pub(crate) fn push_border(
    d: &Dims,
    desc: &FlipDesc,
    (particles, rho): (&FlipFrame, &[f32]),
    border: &Border,
    vel: &mut Faces,
) {
    if desc.interface_tension <= 0.0 {
        return;
    }
    let Some(heavy) = heavier(rho) else {
        return;
    };
    let phi = border_level(d, desc, particles, &heavy, border.liquid);
    let kappa = curvature(d, &phi);
    let scale = desc.interface_tension * border.h / desc.density / d.dx;
    for (axis, faces) in vel.iter_mut().enumerate() {
        let size = d.face_size(axis);
        for (face, u) in faces.iter_mut().enumerate() {
            let ijk = [
                face % size[0],
                (face / size[0]) % size[1],
                face / (size[0] * size[1]),
            ];
            if ijk[axis] == 0 || ijk[axis] >= d.n[axis] {
                continue;
            }
            let hi = d.cell(ijk[0], ijk[1], ijk[2]);
            let mut lo = ijk;
            lo[axis] -= 1;
            let lo = d.cell(lo[0], lo[1], lo[2]);
            if !(border.liquid[lo] && border.liquid[hi]) {
                continue;
            }
            let (a, b) = (phi[lo], phi[hi]);
            if (a < 0.0) == (b < 0.0) {
                continue;
            }
            // Where the border crosses the face's line, from `lo`.
            let theta = (a / (a - b)).clamp(0.0, 1.0);
            let k = kappa[lo] * (1.0 - theta) + kappa[hi] * theta;
            let light = border.lightness.map_or(1.0, |l| l[axis][face]);
            // The pressure inside the heavier part is σκ higher. Seen from
            // inside, the pressure past the border is the outside's plus
            // that jump (the ghost fluid), so a face from inside (`lo`)
            // out loses what the jump would push it on by.
            let side = if a < 0.0 { -1.0 } else { 1.0 };
            *u += side * light * k * scale;
        }
    }
}

/// The border's level set (metres, negative in the heavier part), from
/// the heavier particles in the liquid's voxels.
fn border_level(
    d: &Dims,
    desc: &FlipDesc,
    particles: &FlipFrame,
    heavy: &[bool],
    liquid: &[bool],
) -> Vec<f32> {
    let positions: Vec<[f32; 3]> = (particles.positions.iter().zip(heavy))
        .filter(|(_, h)| **h)
        .map(|(p, _)| *p)
        .collect();
    let mut occupied = vec![false; d.cells()];
    for p in &positions {
        let c = cell_of(d, *p);
        occupied[c] = liquid[c];
    }
    liquid_level_on(d, (&positions, None), &occupied, desc.closed_walls, None).phi
}

/// Per particle, whether its density is above the middle of the lightest
/// and heaviest; `None` when they all weigh the same.
fn heavier(rho: &[f32]) -> Option<Vec<bool>> {
    let (lo, hi) = rho
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, h), &r| (l.min(r), h.max(r)));
    (hi > lo).then(|| {
        let middle = 0.5 * (lo + hi);
        rho.iter().map(|&r| r > middle).collect()
    })
}

/// A drift is at most this share of a voxel a step, however light or
/// heavy a particle is.
const MOST_DRIFT: f32 = 0.5;

/// What the particles drift through: the voxels' mean densities
/// (flip_density.rs), the ones they may drift into (liquid, not solid)
/// and gravity.
pub(crate) struct Mix<'a> {
    pub density: &'a [f32],
    pub open: &'a [bool],
    pub gravity: [f32; 3],
    /// The step's length, seconds.
    pub h: f32,
}

/// Moves each particle (`rho`, its density) through the mix around it by
/// the liquid's Separation: τ (ρ − ρ_mix) / ρ_mix g, the slip of a
/// mixture model (Manninen, Taivassalo and Kallio, "On the mixture model
/// for multiphase flow", 1996), with the particle's own voxel as the
/// mix. Its velocity stays the liquid's: the drift is the part's slip
/// through the rest, not a push on the liquid. A drift that would leave
/// the liquid's voxels, or enter a solid one, isn't taken.
pub(crate) fn separate(
    d: &Dims,
    desc: &FlipDesc,
    (particles, rho): (&mut FlipFrame, &[f32]),
    mix: &Mix,
) {
    if desc.separation <= 0.0 || rho.len() != particles.positions.len() {
        return;
    }
    let most = MOST_DRIFT * d.dx;
    for (p, &r) in particles.positions.iter_mut().zip(rho) {
        let around = mix.density[cell_of(d, *p)];
        if around <= 0.0 {
            continue;
        }
        let share = desc.separation * (r - around) / around;
        let mut step = mix.gravity.map(|g| g * share * mix.h);
        let length = (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt();
        if length > most {
            step = step.map(|s| s * most / length);
        }
        let to = [0, 1, 2].map(|a| p[a] + step[a]);
        if inside(d, to) && mix.open[cell_of(d, to)] {
            *p = to;
        }
    }
}

/// Whether `p` lies in the grid's box.
fn inside(d: &Dims, p: [f32; 3]) -> bool {
    (0..3).all(|a| {
        let x = (p[a] - d.origin[a]) / d.dx;
        x >= 0.0 && x < d.n[a] as f32
    })
}
