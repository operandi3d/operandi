//! A right-click places the transform tools' gizmo, a right-drag carries
//! it, and it snaps when Snapping is on (the tester, 2026-11-30).
use super::tests::draw;
use super::*;
use crate::snapping::{SnappingPreferences, Targets};

const SIZE: Vec2 = vec2(1440., 900.);

fn right(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// A 1 m cube seen from the front, all of it selected, `tool` on.
fn app(ctx: &Context, tool: Tool) -> Operandi {
    app_at(ctx, tool, DVec3::ZERO)
}

/// `app` with the cube's centre at `centre`.
fn app_at(ctx: &Context, tool: Tool, centre: DVec3) -> Operandi {
    theme::install(ctx);
    let mut a = Operandi::empty();
    a.run(Command::NewMesh);
    a.editor.scene.active_mut().unwrap().mesh = operandi_core::cube_geometry(centre, DVec3::ONE)
        .unwrap()
        .into();
    a.camera.view = View::Front;
    a.camera.target = DVec3::ZERO;
    a.camera.distance = 6.;
    a.run(Command::Mode(Mode::Polygon));
    let n = a.editor.scene.active().unwrap().mesh.faces.len() as u32;
    a.editor.scene.selection.faces = (0..n).collect();
    draw(&mut a, ctx, SIZE, vec![]);
    a.activate(tool);
    draw(&mut a, ctx, SIZE, vec![]);
    a
}

fn gizmo_on_screen(a: &Operandi) -> Pos2 {
    a.camera
        .project(a.transform_handle_center(), a.viewport_rect)
        .unwrap()
        .0
}

#[test]
fn right_click_places_and_right_drag_carries_the_gizmo() {
    for tool in [Tool::Move, Tool::Rotate, Tool::Scale, Tool::Transform] {
        let ctx = Context::default();
        let mut a = app(&ctx, tool);
        let before = a.editor.scene.active().unwrap().mesh.vertices.to_vec();
        let c = a.viewport_rect.center();
        let at = c + vec2(150., -80.);
        draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(at)]);
        draw(&mut a, &ctx, SIZE, vec![right(at, true)]);
        assert!(
            gizmo_on_screen(&a).distance(at) < 1.,
            "{tool:?} placed: {}",
            a.status
        );
        // Carried by the drag.
        let to = c + vec2(-120., 60.);
        // Under the cursor all the way, over the cube and off it.
        for step in 1..=8 {
            let p = at + (to - at) * (step as f32 / 8.);
            draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(p)]);
            assert!(gizmo_on_screen(&a).distance(p) < 1., "{tool:?} step {step}");
        }
        draw(&mut a, &ctx, SIZE, vec![right(to, false)]);
        draw(&mut a, &ctx, SIZE, vec![]);
        assert!(
            gizmo_on_screen(&a).distance(to) < 1.,
            "{tool:?} carried: {}",
            a.status
        );
        assert_eq!(
            a.editor.scene.active().unwrap().mesh.vertices.to_vec(),
            before,
            "{tool:?}: placing the gizmo moves nothing"
        );
        assert!(
            a.editor.session.live.is_some(),
            "{tool:?}: the tool stays on"
        );
    }
}

#[test]
fn the_placed_gizmo_snaps_to_a_point() {
    let ctx = Context::default();
    let mut a = app(&ctx, Tool::Move);
    a.snapping = SnappingPreferences {
        enabled: true,
        global: Targets::default(),
        component: Targets {
            vertex: true,
            grid: false,
            ..Targets::NONE
        },
        ..Default::default()
    };
    // Near the cube's top-right corner on screen.
    let corner = DVec3::new(0.5, 0.5, 0.5);
    let near = a.camera.project(corner, a.viewport_rect).unwrap().0 + vec2(4., 3.);
    draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(near)]);
    draw(&mut a, &ctx, SIZE, vec![right(near, true)]);
    draw(&mut a, &ctx, SIZE, vec![right(near, false)]);
    let centre = a.transform_handle_center();
    assert!(
        (centre.x - 0.5).abs() < 1e-6 && (centre.y - 0.5).abs() < 1e-6,
        "on the corner: {centre} ({})",
        a.status
    );
}

/// The tester (2026-11-30): in a perspective view the gizmo, and the snap
/// crosshair, sat beside the mouse cursor. They land right under it, and
/// the crosshair goes when the button is let go.
#[test]
fn in_perspective_the_gizmo_lands_under_the_cursor() {
    let ctx = Context::default();
    // Off every work plane, whichever this view picks.
    let mut a = app_at(&ctx, Tool::Move, DVec3::new(0.8, 1.5, -0.6));
    a.camera.view = View::Perspective;
    a.camera.yaw = 0.7;
    a.camera.pitch = 0.5;
    draw(&mut a, &ctx, SIZE, vec![]);
    a.snapping = SnappingPreferences {
        enabled: true,
        global: Targets::default(),
        component: Targets {
            grid: true,
            ..Targets::NONE
        },
        ..Default::default()
    };
    let at = a.viewport_rect.center() + vec2(140., 90.);
    draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(at)]);
    draw(&mut a, &ctx, SIZE, vec![right(at, true)]);
    let reticle = a.snap_reticle.expect("the snap crosshair");
    let shown = a.camera.project(reticle, a.viewport_rect).unwrap().0;
    assert!(
        shown.distance(at) < 1.,
        "crosshair {shown:?} vs cursor {at:?}"
    );
    draw(&mut a, &ctx, SIZE, vec![right(at, false)]);
    assert!(a.snap_reticle.is_none() && a.snap_marker.is_none());
}

/// The tester (2026-11-30): a left press off the gizmo (with the default
/// Action Center it places the centre there and drags the selection) sat
/// beside the mouse cursor in perspective views too. The gizmo stays under
/// the cursor for the whole drag.
#[test]
fn a_left_press_drag_stays_under_the_cursor_in_perspective() {
    let ctx = Context::default();
    // Off every work plane, whichever this view picks.
    let mut a = app_at(&ctx, Tool::Move, DVec3::new(0.8, 1.5, -0.6));
    a.camera.view = View::Perspective;
    a.camera.yaw = 0.7;
    a.camera.pitch = 0.5;
    draw(&mut a, &ctx, SIZE, vec![]);
    let r = a.viewport_rect;
    let at = r.center() + vec2(220., 120.);
    assert_eq!(a.handle_hit(at, r), None, "off the gizmo");
    let left = |pos: Pos2, pressed: bool| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(at)]);
    draw(&mut a, &ctx, SIZE, vec![left(at, true)]);
    assert!(
        gizmo_on_screen(&a).distance(at) < 1.,
        "placed: {}",
        a.status
    );
    let to = at + vec2(-180., -60.);
    for step in 1..=6 {
        let p = at + (to - at) * (step as f32 / 6.);
        draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(p)]);
        assert!(gizmo_on_screen(&a).distance(p) < 1., "step {step}");
    }
    draw(&mut a, &ctx, SIZE, vec![left(to, false)]);
}

/// The tester (2026-11-30): with Snapping on, the dragged mesh kept
/// jumping to targets and away from the mouse cursor. While the button is
/// held it follows the cursor and the marker shows the target; when it's
/// let go, it lands on that target.
#[test]
fn a_snapping_drag_follows_the_cursor_and_snaps_on_release() {
    let ctx = Context::default();
    let mut a = app_at(&ctx, Tool::Move, DVec3::new(0.8, 1.5, -0.6));
    a.camera.view = View::Perspective;
    a.camera.yaw = 0.7;
    a.camera.pitch = 0.5;
    draw(&mut a, &ctx, SIZE, vec![]);
    a.snapping = SnappingPreferences {
        enabled: true,
        global: Targets::default(),
        component: Targets {
            grid: true,
            ..Targets::NONE
        },
        ..Default::default()
    };
    let r = a.viewport_rect;
    let at = r.center() + vec2(220., 120.);
    let left = |pos: Pos2, pressed: bool| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(at)]);
    draw(&mut a, &ctx, SIZE, vec![left(at, true)]);
    let to = at + vec2(-183., -57.);
    let mut target = None;
    for step in 1..=8 {
        let p = at + (to - at) * (step as f32 / 8.);
        draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(p)]);
        assert!(
            gizmo_on_screen(&a).distance(p) < 1.,
            "step {step}: it follows the cursor"
        );
        target = a.snap_marker.filter(|m| m.1).map(|m| m.0);
    }
    let target = target.expect("a snap target shown at the end of the drag");
    draw(&mut a, &ctx, SIZE, vec![left(to, false)]);
    draw(&mut a, &ctx, SIZE, vec![]);
    // The gizmo, which the drag carried, is on the target, and the mesh
    // moved with it.
    let gizmo = a.transform_handle_center();
    assert!(
        gizmo.distance(target) < 1e-6,
        "on the target: {gizmo} vs {target}"
    );
}

/// The tester (2026-11-30): the mesh being moved stopped a snap onto a
/// point behind it. A big cube in front of a small one, the big one moved
/// in Item mode: the small cube's corner, hidden behind it, is the target.
#[test]
fn the_moving_mesh_doesnt_hide_snap_targets_behind_it() {
    let ctx = Context::default();
    theme::install(&ctx);
    let mut a = Operandi::empty();
    a.run(Command::NewMesh);
    let behind = a.editor.scene.active().unwrap().id;
    a.editor.scene.active_mut().unwrap().mesh =
        operandi_core::cube_geometry(DVec3::new(0.2, 0.2, -3.), DVec3::ONE)
            .unwrap()
            .into();
    a.run(Command::NewMesh);
    let front = a.editor.scene.active().unwrap().id;
    a.editor.scene.active_mut().unwrap().mesh =
        operandi_core::cube_geometry(DVec3::ZERO, DVec3::splat(2.))
            .unwrap()
            .into();
    assert_ne!(behind, front);
    a.camera.view = View::Front;
    a.camera.target = DVec3::ZERO;
    a.camera.distance = 8.;
    a.run(Command::Mode(Mode::Item));
    a.run(Command::SelectItem(Some(front)));
    draw(&mut a, &ctx, SIZE, vec![]);
    a.activate(Tool::Move);
    a.snapping = SnappingPreferences {
        enabled: true,
        global: Targets {
            vertex: true,
            grid: false,
            ..Targets::NONE
        },
        component: Targets {
            vertex: true,
            grid: false,
            ..Targets::NONE
        },
        ..Default::default()
    };
    draw(&mut a, &ctx, SIZE, vec![]);
    // The small cube's front corner: inside the big cube's outline, behind it.
    let corner = DVec3::new(0.7, 0.7, -2.5);
    let r = a.viewport_rect;
    let on = a.camera.project(corner, r).unwrap().0;
    let at = on + vec2(30., 25.);
    let left = |pos: Pos2, pressed: bool| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(at)]);
    draw(&mut a, &ctx, SIZE, vec![left(at, true)]);
    for step in 1..=6 {
        let p = at + (on - at) * (step as f32 / 6.);
        draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(p)]);
    }
    let marker = a.snap_marker;
    draw(&mut a, &ctx, SIZE, vec![left(on, false)]);
    let (point, snapped) = marker.expect("a snap target shown");
    assert!(
        snapped && point.distance(corner) < 1e-6,
        "{point} vs {corner}"
    );
}

/// The tester (2026-11-30): a handle's line was much harder to grab than
/// its arrowhead, and a missed press went to the geometry under it. Along
/// every Move arrow, ring and Scale handle of the four tools, a press
/// grabs a handle (Transform's arrows only grabbed near their tips).
#[test]
fn every_part_of_the_gizmo_grabs() {
    for tool in [Tool::Move, Tool::Rotate, Tool::Scale, Tool::Transform] {
        let ctx = Context::default();
        let mut a = app(&ctx, tool);
        a.camera.view = View::Perspective;
        a.camera.yaw = 0.7;
        a.camera.pitch = 0.4;
        a.camera.distance = 4.;
        draw(&mut a, &ctx, SIZE, vec![]);
        let r = a.viewport_rect;
        for (id, from, to, label) in a.handles(r) {
            let rings = tool == Tool::Rotate || (tool == Tool::Transform && (3..6).contains(&id));
            let samples: Vec<Pos2> = if rings {
                a.rotation_ring(id % 3, r).into_iter().step_by(4).collect()
            } else if id == 11 {
                vec![to]
            } else {
                (1..=10).map(|k| from.lerp(to, k as f32 / 10.)).collect()
            };
            for p in samples {
                // Close to the centre the centre handle wins, as it should.
                if p.distance(from) < 8. && !rings {
                    continue;
                }
                assert!(
                    a.handle_hit(p, r).is_some(),
                    "{tool:?} {label}: nothing grabbed at {p:?}"
                );
            }
        }
    }
}
