//! Liquid of more than one density in one domain (B5a of the node plan):
//! oil on water, milk sinking into coffee, the wax of a lava lamp. Each
//! particle may carry a `density` value (values.rs [`DENSITY`]); one
//! without, or with 0 or less, has the liquid's own Density.
//!
//! The pressure is solved with the liquid's own density folded in
//! (`flip_pressure.rs`). Where the liquid is heavier or lighter, a face's
//! weight in the pressure system and the push its pressure difference
//! gives are both scaled by the liquid's density over the face's
//! ("lightness"), the variable-density Poisson equation of Bridson's
//! "Fluid Simulation for Computer Graphics" (2nd ed., multiphase
//! chapter). Gravity acts the same on every voxel; the pressure then
//! lifts the light liquid through the heavy one. A face's density is the
//! mean of the voxels on its two sides that hold liquid; a voxel's is the
//! mean over its particles (`flip_step_values.rs`).
//!
//! The pressure keeps the liquid's own density folded in, so a body the
//! liquid pushes takes the same impulse from it as before. Viscosity,
//! surface tension and forces in newtons still use the liquid's own
//! density (B5b, B5c). With different densities the pressure is solved
//! on the processor, not the graphics card. *Provisional*, our own
//! design (PHYS-Q66).
//!
//! [`DENSITY`]: crate::values::DENSITY

use crate::flip::FlipFrame;
use crate::flip_grid::Faces;
use crate::flip_step_values::StepValues;
use crate::smoke_advect::Dims;
use crate::values::DENSITY;

/// Per face, the liquid's density over the face's: `None` when every
/// particle has the liquid's own density (nothing changes then).
pub(crate) fn lightness(
    d: &Dims,
    particles: &FlipFrame,
    values: Option<&StepValues>,
    (liquid, own): (&[bool], f32),
) -> Option<Faces> {
    let values = values.filter(|v| v.has(DENSITY))?;
    let own_or = |v: f32| if v > 0.0 && v.is_finite() { v } else { own };
    let cells: Vec<usize> = (0..d.cells()).filter(|&c| liquid[c]).collect();
    let means = values.cell_means(d, particles, &cells, &[DENSITY], own_or);
    let mut rho = vec![0.0f32; d.cells()];
    for (&c, &v) in cells.iter().zip(&means.channels[0].data) {
        rho[c] = own_or(v);
    }
    if rho.iter().all(|&r| r == 0.0 || r == own) {
        return None;
    }
    Some([0, 1, 2].map(|axis| face_lightness(d, &rho, own, axis)))
}

/// One axis's faces: the liquid's density over the mean of the liquid
/// voxels (`rho` above 0) on either side; 1 where neither holds liquid.
fn face_lightness(d: &Dims, rho: &[f32], own: f32, axis: usize) -> Vec<f32> {
    let size = d.face_size(axis);
    let n = d.n;
    let mut out = vec![1.0f32; size.iter().product()];
    for (face, light) in out.iter_mut().enumerate() {
        let ijk = [
            face % size[0],
            (face / size[0]) % size[1],
            face / (size[0] * size[1]),
        ];
        let (mut sum, mut count) = (0.0f32, 0.0f32);
        if ijk[axis] < n[axis] {
            let r = rho[d.cell(ijk[0], ijk[1], ijk[2])];
            if r > 0.0 {
                sum += r;
                count += 1.0;
            }
        }
        if ijk[axis] > 0 {
            let mut lo = ijk;
            lo[axis] -= 1;
            let r = rho[d.cell(lo[0], lo[1], lo[2])];
            if r > 0.0 {
                sum += r;
                count += 1.0;
            }
        }
        if count > 0.0 {
            *light = own / (sum / count);
        }
    }
    out
}
