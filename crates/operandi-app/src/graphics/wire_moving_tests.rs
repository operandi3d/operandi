//! Fade More Wireframe While Navigating (Preferences > Display; Jason,
//! 2026-12-24): while a view's camera changes, Fade Wireframe on Small
//! Polygons reaches larger polygons (gpu.rs `WIRE_FADE_MOVING`), and the
//! full wire is back once the view stands still.
//!
//! `OPERANDI_PICTURES_DIR=<folder>` also writes the pictures compared
//! here as PNG files, to look at.

use crate::*;

/// A box of `m` × `m` quads a side on a wavy floor of `n` × `n`, welded:
/// the box's twelve edges are sharp, everything else smooth.
fn box_on_floor(n: u32, m: u32) -> operandi_core::Mesh {
    let mut mesh = crate::graphics::drawing_equivalence_tests::wavy(n);
    let mut seen = std::collections::HashMap::new();
    let mut corner = |mesh: &mut operandi_core::Mesh, p: DVec3| {
        let key = [p.x, p.y, p.z].map(|v| (v * 1e6).round() as i64);
        *seen.entry(key).or_insert_with(|| {
            mesh.vertices.push(p * 0.3 + DVec3::new(0., 0., 0.3));
            mesh.vertices.len() as u32 - 1
        })
    };
    for axis in 0..3 {
        for side in [-0.5, 0.5] {
            let at = |u: u32, v: u32| {
                let (u, v) = (u as f64 / m as f64 - 0.5, v as f64 / m as f64 - 0.5);
                let mut p = [0.; 3];
                p[axis] = side;
                p[(axis + 1) % 3] = u;
                p[(axis + 2) % 3] = v;
                DVec3::from(p)
            };
            for (u, v) in (0..m).flat_map(|u| (0..m).map(move |v| (u, v))) {
                let mut vertices = vec![
                    corner(&mut mesh, at(u, v)),
                    corner(&mut mesh, at(u + 1, v)),
                    corner(&mut mesh, at(u + 1, v + 1)),
                    corner(&mut mesh, at(u, v + 1)),
                ];
                if side < 0. {
                    vertices.reverse();
                }
                mesh.faces.push(Face {
                    vertices,
                    uv: None,
                    material: Default::default(),
                    smooth: true,
                    part: None,
                    material_label: None,
                });
            }
        }
    }
    mesh
}

/// How the view is when its picture is taken.
#[derive(Clone, Copy, PartialEq)]
enum View {
    /// Its camera changed in every frame, the last included.
    Moving,
    /// It stood still for longer than the hold after moving.
    Stopped,
}

/// The first view's picture of `box_on_floor(n, n / 4)` (48: polygons
/// about 8 points across, inside the moving fade only; 4: far larger than
/// either fade), with the
/// preference on or off.
fn picture(n: u32, more: bool, view: View, name: &str) -> Option<Vec<u8>> {
    let state = crate::performance_tests::headless_gpu()?;
    let ctx = Context::default();
    theme::install(&ctx);
    let mut a = Operandi::empty();
    a.viewport_gpu = Some(gpu::ViewportGpu::new(state));
    a.viewport_preferences.fade_wire_more_moving = more;
    a.run(Command::NewMesh);
    a.editor.scene.active_mut().unwrap().mesh = box_on_floor(n, n / 4).into();
    a.run(Command::Mode(Mode::Polygon));
    a.camera.view = crate::camera::View::Perspective;
    a.frame(false);
    a.camera.yaw += 0.6;
    a.camera.pitch -= 0.25;
    // Nearer, so the mesh fills the picture.
    a.camera.distance *= 0.6;
    let size = vec2(900., 600.);
    // Turned a little each frame, to end at the same camera every time.
    const STEP: f64 = 0.01;
    a.camera.yaw -= STEP * 4.;
    for _ in 0..4 {
        a.camera.yaw += STEP;
        crate::tests::draw(&mut a, &ctx, size, vec![]);
    }
    if view == View::Stopped {
        std::thread::sleep(gpu::MOVING_HOLD + std::time::Duration::from_millis(50));
        crate::tests::draw(&mut a, &ctx, size, vec![]);
    }
    let (_, [w, h], rgba) = a
        .viewport_gpu
        .as_ref()
        .unwrap()
        .read_views()
        .into_iter()
        .next()?;
    if let Some(folder) = std::env::var_os("OPERANDI_PICTURES_DIR") {
        let file = std::path::Path::new(&folder).join(format!("{name}.png"));
        image::save_buffer(file, &rgba, w, h, image::ColorType::Rgba8).expect("picture written");
    }
    Some(rgba)
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| p != q).count()
}

/// A dense mesh loses more of its wire while the view moves, and has all
/// of it again once the view stands still; with the preference off it
/// never changes.
#[test]
fn dense_wire_thins_while_the_view_moves_and_returns() {
    let (Some(moving), Some(moving_off)) = (
        picture(48, true, View::Moving, "dense-moving"),
        picture(48, false, View::Moving, "dense-moving-preference-off"),
    ) else {
        println!("no graphics device");
        return;
    };
    let thinned = differing(&moving, &moving_off);
    assert!(
        thinned > 1000,
        "the moving wire didn't thin ({thinned} pixels)"
    );
    let stopped = picture(48, true, View::Stopped, "dense-stopped").unwrap();
    assert_eq!(
        differing(&stopped, &moving_off),
        0,
        "the wire didn't all come back"
    );
}

/// A coarse mesh, its edges far longer than the moving fade, draws the
/// same moving or not.
#[test]
fn coarse_wire_is_the_same_while_the_view_moves() {
    let (Some(moving), Some(moving_off)) = (
        picture(4, true, View::Moving, "coarse-moving"),
        picture(4, false, View::Moving, "coarse-moving-preference-off"),
    ) else {
        println!("no graphics device");
        return;
    };
    assert_eq!(differing(&moving, &moving_off), 0);
}

/// The preference is one like any other (UIC-165): on by default, set and
/// read with `pref.value`; and it does nothing without the fade itself.
#[test]
fn the_preference_is_on_by_default_scriptable_and_needs_the_fade() {
    let mut a = Operandi::empty();
    assert!(a.viewport_preferences.fade_wire_more_moving);
    a.execute("pref.value display.fade_wire_more_moving false");
    assert!(
        !a.viewport_preferences.fade_wire_more_moving,
        "{}",
        a.status
    );
    a.execute("pref.value display.fade_wire_more_moving ?");
    assert_eq!(a.status, "false");
    assert_eq!(
        gpu::Look {
            wire_thinned: false,
            ..gpu::Look::of(Default::default())
        }
        .wire_fade(),
        [gpu::WIRE_FADE_GONE, gpu::WIRE_FADE_FULL]
    );
    assert_eq!(
        gpu::Look {
            wire_thinned: true,
            ..gpu::Look::of(Default::default())
        }
        .wire_fade(),
        gpu::WIRE_FADE_MOVING
    );
}
