//! Cloth that lands with a swing comes to rest on the ground: friction
//! holds while it slides, not only while it stands.

use crate::cloth_tests::{CLOTH, cloth, grid, run, scene};
use crate::*;

/// A 1 m sheet of 25 × 25 points standing upright 10 cm over the ground,
/// which falls over onto it.
fn toppling(solver: ClothSolver) -> ClothDesc {
    let (points, triangles) = grid(25, 1.0, [0.0, 0.6, 0.0], true);
    let mut desc = ClothDesc::new(ClothId(CLOTH), points, triangles);
    desc.solver = solver;
    desc
}

fn mean_speed(c: &ClothFrame) -> f32 {
    let sum: f32 = (c.velocities.iter())
        .map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
        .sum();
    sum / c.velocities.len() as f32
}

fn check(solver: ClothSolver) {
    check_with(solver, false);
}

fn check_with(solver: ClothSolver, self_collide: bool) {
    let mut desc = toppling(solver);
    desc.self_collide = self_collide;
    let sim = run(scene(desc, 72), 72);
    let c = cloth(&sim, 72);
    let speed = mean_speed(&c);
    assert!(speed < 0.05, "{solver:?}: still sliding at {speed} m/s");
    let height = c.positions.iter().map(|p| p[1]).sum::<f32>() / c.positions.len() as f32;
    assert!(
        height < 0.1,
        "{solver:?}: not lying on the ground, mean height {height}"
    );
}

#[test]
fn a_toppled_sheet_comes_to_rest_with_xpbd() {
    check(ClothSolver::Xpbd);
}

#[test]
fn a_toppled_sheet_comes_to_rest_with_xpbd_and_self_collision() {
    check_with(ClothSolver::Xpbd, true);
}

#[test]
fn a_toppled_sheet_comes_to_rest_with_vbd() {
    check(ClothSolver::VBD);
}

#[test]
fn a_toppled_sheet_comes_to_rest_with_vbd_and_self_collision() {
    check_with(ClothSolver::VBD, true);
}

/// The toppling sheet, leaning back `degrees` from upright.
fn leaning(solver: ClothSolver, degrees: f32) -> ClothDesc {
    let mut desc = toppling(solver);
    let lean = degrees.to_radians().tan();
    for p in &mut desc.points {
        p[2] = lean * (p[1] - 0.1);
    }
    desc
}

#[test]
fn a_leaning_sheet_falls_flat_and_stays_down() {
    // Leaning 5°, the sheet's bottom edge slid as it fell, and a triangle
    // lying flat on the ground was then taken for 19 cm deep in it: the
    // push threw the cloth 20 m up.
    for self_collide in [false, true] {
        let mut desc = leaning(ClothSolver::VBD, 5.0);
        desc.self_collide = self_collide;
        let sim = run(scene(desc, 48), 48);
        for f in 12..=48 {
            let c = cloth(&sim, f);
            let height = c.positions.iter().map(|p| p[1]).sum::<f32>() / c.positions.len() as f32;
            assert!(
                height < 0.1,
                "self collision {self_collide}, frame {f}: mean height {height}"
            );
        }
        let speed = mean_speed(&cloth(&sim, 48));
        assert!(
            speed < 0.05,
            "self collision {self_collide}: still moving at {speed} m/s"
        );
    }
}

fn fastest(c: &ClothFrame) -> f32 {
    (c.velocities.iter())
        .map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
        .fold(0.0, f32::max)
}

#[test]
fn a_heap_comes_to_rest_at_any_substep_count() {
    // A sheet leaning 5° falls into a heap. With the layers held apart
    // only after the springs' solve, the two pulled them back and forth
    // every substep: at 4 times the substeps the heap kept trembling
    // (its fastest point at 0.4 m/s), and how it did hung on the heap's
    // shape. VBD holds them apart inside its solve now.
    let frames = 144;
    for self_collide in [false, true] {
        for times in [1, 2, 4] {
            let mut desc = leaning(ClothSolver::VBD, 5.0);
            desc.self_collide = self_collide;
            desc.substeps *= times;
            let sim = run(scene(desc, frames), frames);
            let most = (frames - 16..=frames)
                .map(|f| fastest(&cloth(&sim, f)))
                .fold(0.0, f32::max);
            assert!(
                most < 0.1,
                "self collision {self_collide}, substeps x{times}: a point still moves at {most} m/s"
            );
        }
    }
}
