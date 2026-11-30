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
    theme::install(ctx);
    let mut a = Operandi::empty();
    a.run(Command::NewMesh);
    a.editor.scene.active_mut().unwrap().mesh =
        operandi_core::cube_geometry(DVec3::ZERO, DVec3::ONE)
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
        for step in 1..=4 {
            let p = at + (to - at) * (step as f32 / 4.);
            draw(&mut a, &ctx, SIZE, vec![Event::PointerMoved(p)]);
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
