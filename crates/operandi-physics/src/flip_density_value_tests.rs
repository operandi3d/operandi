//! Liquid of more than one density in one domain (flip_density.rs,
//! PHYS-Q66): light liquid under heavy liquid rises through it, every
//! particle at the liquid's own density changes nothing, and the liquid
//! stays in its tank.

use crate::flip_tests::{block_fill, liquid, run, scene, tank};
use crate::rules::{RuleDesc, RuleTarget};
use crate::values::DENSITY;
use crate::*;

const FRAMES: i32 = 36;
/// Where the two layers meet at the start, metres up.
const LAYER: f32 = 0.15;

/// A tank 0.3 m deep in liquid; a rule gives the particles under
/// [`LAYER`] density `light` on the first frame, the rest `heavy`.
fn layers(light: f32, heavy: f32) -> SimSetup {
    let mut desc = tank();
    desc.fills
        .push(block_fill([0.0; 3], [1.0, 2.0 * LAYER, 0.25]));
    let id = desc.id;
    let mut setup = scene(desc, FRAMES);
    setup.rules = vec![RuleDesc {
        every_substep: false,
        name: DENSITY.into(),
        target: RuleTarget::Liquid(id),
        when: format!("@{DENSITY} <= 0"),
        set: DENSITY.into(),
        to: format!("if(@y < {LAYER}, {light}, {heavy})"),
        points: Vec::new(),
        fields: Vec::new(),
    }];
    setup
}

/// The mean height of the particles lighter than `split`, and of the
/// others.
fn heights(l: &FlipFrame, split: f32) -> (f32, f32) {
    let rho = l.values.get(DENSITY).expect("densities");
    let (mut a, mut b) = ((0.0, 0), (0.0, 0));
    for (p, &r) in l.positions.iter().zip(rho) {
        let s = if r < split { &mut a } else { &mut b };
        s.0 += p[1];
        s.1 += 1;
    }
    (a.0 / a.1.max(1) as f32, b.0 / b.1.max(1) as f32)
}

#[test]
fn light_liquid_under_heavy_liquid_rises_through_it() {
    let sim = run(layers(400.0, 1000.0), FRAMES);
    let first = liquid(&sim, 2);
    let (light0, heavy0) = heights(&first, 700.0);
    assert!(light0 < heavy0, "light starts under: {light0} {heavy0}");
    let last = liquid(&sim, FRAMES);
    let (light, heavy) = heights(&last, 700.0);
    assert!(light > light0 + 0.03, "light rises: {light0} to {light}");
    assert!(heavy < heavy0 - 0.03, "heavy sinks: {heavy0} to {heavy}");
    let inside = |p: &[f32; 3]| (0..3).all(|a| p[a] >= -0.01 && p[a] <= [1.0, 0.5, 0.25][a] + 0.01);
    assert!(
        last.positions.iter().all(inside),
        "the liquid stays in its tank"
    );
    assert!(
        (last.len() as f32 - first.len() as f32).abs() < 0.05 * first.len() as f32,
        "keeps its volume: {} to {}",
        first.len(),
        last.len()
    );
}

#[test]
fn the_liquids_own_density_changes_nothing() {
    let own = crate::flip::WATER_DENSITY;
    let marked = run(layers(own, own), 8);
    let mut plain = layers(own, own);
    plain.rules.clear();
    let plain = run(plain, 8);
    assert_eq!(liquid(&marked, 8).positions, liquid(&plain, 8).positions);
}
