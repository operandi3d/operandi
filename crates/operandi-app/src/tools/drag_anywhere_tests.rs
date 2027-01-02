//! A click-drag anywhere in the viewport drives the live tool, not only a
//! drag on its handle (Jason, 2026-11-04; DRAG-Q01): up/down acts like the
//! move arrow, left/right like the scale widget. Each press-to-release is
//! one undo step and the tool stays active.
use crate::tests::{draw, pointer};
use crate::*;

/// 3×3 quads in z = 0 facing +z; point `r * 4 + c` at (c, r, 0).
pub(crate) fn grid() -> operandi_core::Mesh {
    let mut m = operandi_core::Mesh {
        vertices: (0..16)
            .map(|i| DVec3::new((i % 4) as f64, (i / 4) as f64, 0.))
            .collect(),
        ..Default::default()
    };
    for r in 0..3u32 {
        for c in 0..3u32 {
            let i = r * 4 + c;
            m.faces.push(operandi_core::Face {
                vertices: vec![i, i + 1, i + 5, i + 4],
                uv: None,
                material: "Default".into(),
                smooth: false,
                part: None,
                material_label: None,
            });
        }
    }
    m
}

pub(crate) struct Rig {
    pub(crate) a: Operandi,
    ctx: Context,
    size: Vec2,
}
impl Rig {
    pub(crate) fn new(mode: Mode) -> Self {
        let ctx = Context::default();
        theme::install(&ctx);
        let size = vec2(1440., 900.);
        let mut a = Operandi::empty();
        a.run(Command::NewMesh);
        a.editor.scene.active_mut().unwrap().mesh = grid().into();
        a.camera.view = View::Front;
        a.run(Command::Mode(mode));
        match mode {
            Mode::Polygon => a.editor.scene.selection.faces = vec![4].into(),
            Mode::Edge => a.editor.scene.selection.edges = vec![(5, 6)].into(),
            _ => a.editor.scene.selection.vertices = vec![5].into(),
        }
        a.editor.history.undo.clear();
        let mut rig = Self { a, ctx, size };
        rig.frame(vec![]);
        rig
    }
    pub(crate) fn frame(&mut self, events: Vec<Event>) {
        draw(&mut self.a, &self.ctx, self.size, events);
    }
    /// A corner of the viewport, away from the mesh and every handle.
    pub(crate) fn corner(&self) -> Pos2 {
        self.a.viewport_rect.left_top() + vec2(80., 80.)
    }
    pub(crate) fn activate(&mut self, tool: Tool) {
        self.a.activate(tool);
        assert_eq!(
            self.a.editor.session.live.as_ref().map(|l| l.tool),
            Some(tool),
            "{}",
            self.a.status
        );
        self.frame(vec![]);
    }
    pub(crate) fn drag(&mut self, from: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![pointer(from, true, Modifiers::NONE)]);
        for step in 1..=4 {
            self.frame(vec![Event::PointerMoved(from + by * (step as f32 / 4.))]);
        }
        self.frame(vec![pointer(from + by, false, Modifiers::NONE)]);
    }
    pub(crate) fn params(&self) -> Parameters {
        self.a.editor.session.live.as_ref().unwrap().params.clone()
    }
}

#[test]
fn bevel_up_shifts_and_right_grows_the_cap() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Bevel);
    let corner = rig.corner();
    assert_eq!(rig.a.handle_hit(corner, rig.a.viewport_rect), None);
    let base = rig.params();
    rig.drag(corner, vec2(0., -60.));
    let up = rig.params();
    assert!(up.shift > base.shift, "{}", rig.a.status);
    assert_eq!(up.inset, base.inset);
    rig.drag(corner, vec2(40., 0.));
    let right = rig.params();
    assert_eq!(right.shift, up.shift);
    // DT-02 (measured): right grows the Inset, inward.
    assert!(right.inset > up.inset, "right insets");
    // Each drag is one step; the tool stays.
    rig.a.run(Command::Undo);
    assert_eq!(rig.params().inset, up.inset);
    assert_eq!(
        rig.a.editor.session.live.as_ref().map(|l| l.tool),
        Some(Tool::Bevel)
    );
}

/// Press at `from`, move through each offset, release at the last.
fn drag_path(rig: &mut Rig, from: Pos2, path: &[Vec2]) {
    rig.frame(vec![Event::PointerMoved(from)]);
    rig.frame(vec![pointer(from, true, Modifiers::NONE)]);
    for &by in path {
        rig.frame(vec![Event::PointerMoved(from + by)]);
    }
    let end = from + *path.last().unwrap();
    rig.frame(vec![pointer(end, false, Modifiers::NONE)]);
}

/// DT-Q19 (DT-01 corrected 2026-12-07): 100 px right and 30 px up in
/// one straight line changes Inset and Shift together.
#[test]
fn bevel_slanted_drag_changes_both_values() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Bevel);
    let corner = rig.corner();
    let path: Vec<Vec2> = (1..=10).map(|s| vec2(10., -3.) * s as f32).collect();
    drag_path(&mut rig, corner, &path);
    let p = rig.params();
    let scale = rig.a.camera.distance / (rig.a.viewport_rect.height() as f64 * 0.9);
    let rate = crate::viewport::BEVEL_HAUL_RATE * scale;
    assert!(
        (p.inset - rate * 100.).abs() < 1e-9,
        "{} {}",
        p.inset,
        rig.a.status
    );
    assert!((p.shift - rate * 30.).abs() < 1e-9, "{}", p.shift);
}

/// DT-Q19: 20 px up first, then 100 px right: the Inset still follows
/// the sideways part (no lock to the first direction).
#[test]
fn bevel_drag_follows_both_directions_after_it_starts() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Bevel);
    let corner = rig.corner();
    let mut path: Vec<Vec2> = (1..=4).map(|s| vec2(0., -5. * s as f32)).collect();
    path.extend((1..=10).map(|s| vec2(10. * s as f32, -20.)));
    drag_path(&mut rig, corner, &path);
    let p = rig.params();
    let scale = rig.a.camera.distance / (rig.a.viewport_rect.height() as f64 * 0.9);
    let rate = crate::viewport::BEVEL_HAUL_RATE * scale;
    assert!(
        (p.shift - rate * 20.).abs() < 1e-9,
        "{} {}",
        p.shift,
        rig.a.status
    );
    assert!((p.inset - rate * 100.).abs() < 1e-9, "{}", p.inset);
}

/// DT-02 (measured): a left drag to the right insets (positive Inset);
/// to the left it goes outward (negative).
#[test]
fn dt02_bevel_right_insets_and_left_goes_outward() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Bevel);
    let corner = rig.corner() + vec2(200., 0.);
    rig.drag(corner, vec2(50., 0.));
    assert!(rig.params().inset > 0., "{}", rig.a.status);
    rig.a.run(Command::Undo);
    rig.frame(vec![]);
    rig.drag(corner, vec2(-50., 0.));
    assert!(rig.params().inset < 0., "{}", rig.a.status);
}

#[test]
fn smooth_shift_offsets_right_and_ignores_up() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::SmoothShift);
    let corner = rig.corner();
    // DT-17: up/down drives nothing; sideways drives Shift.
    let base = rig.params();
    rig.drag(corner, vec2(0., -50.));
    assert_eq!(rig.params().smooth_shift, base.smooth_shift);
    rig.drag(corner, vec2(30., 0.));
    assert!(rig.params().smooth_shift.offset > base.smooth_shift.offset);
    assert_eq!(rig.params().smooth_shift.scale, base.smooth_shift.scale);
}

#[test]
fn edge_tools_drag_anywhere() {
    // Extrude: up = Extrude, right = Width, both together (DT-Q19).
    let mut rig = Rig::new(Mode::Edge);
    rig.activate(Tool::EdgeExtrude);
    rig.drag(rig.corner(), vec2(40., -10.));
    assert!(rig.params().inset > 0., "{}", rig.a.status);
    assert!(rig.params().shift > 0., "{}", rig.a.status);

    // One size-like value: left/right.
    for tool in [Tool::EdgeBevel, Tool::EdgeChamfer] {
        let mut rig = Rig::new(Mode::Edge);
        rig.activate(tool);
        rig.drag(rig.corner(), vec2(40., 0.));
        assert!(
            rig.params().chamfer.offset > 0.,
            "{tool:?}: {}",
            rig.a.status
        );
    }
    let mut rig = Rig::new(Mode::Edge);
    rig.activate(Tool::EdgeCrease);
    rig.drag(rig.corner(), vec2(40., 0.));
    assert!(rig.params().shift > 0., "{}", rig.a.status);

    // Slide follows its rail; Extend moves freely.
    let mut rig = Rig::new(Mode::Edge);
    rig.activate(Tool::EdgeSlide);
    let corner = rig.corner();
    rig.drag(corner, vec2(0., -40.));
    rig.drag(corner, vec2(40., 0.));
    assert_ne!(rig.params().shift, 0., "{}", rig.a.status);
    let mut rig = Rig::new(Mode::Edge);
    rig.a.editor.scene.selection.edges = vec![(0, 1)].into();
    rig.activate(Tool::EdgeExtend);
    rig.drag(rig.corner(), vec2(30., -30.));
    assert_ne!(rig.params().delta, DVec3::ZERO, "{}", rig.a.status);
}

#[test]
fn vertex_tools_drag_anywhere() {
    let mut rig = Rig::new(Mode::Vertex);
    rig.activate(Tool::VertexExtrude);
    let corner = rig.corner();
    rig.drag(corner, vec2(40., 0.));
    assert!(rig.params().inset > 0., "{}", rig.a.status);
    rig.drag(corner, vec2(0., -50.));
    assert!(rig.params().shift > 0., "{}", rig.a.status);

    let mut rig = Rig::new(Mode::Vertex);
    rig.activate(Tool::VertexMerge);
    rig.drag(rig.corner(), vec2(40., 0.));
    assert!(rig.params().shift > 0., "{}", rig.a.status);

    let mut rig = Rig::new(Mode::Vertex);
    rig.a.editor.scene.selection.faces = vec![4].into();
    rig.activate(Tool::VertexTear);
    rig.drag(rig.corner(), vec2(30., -30.));
    assert_ne!(rig.params().delta, DVec3::ZERO, "{}", rig.a.status);
}

#[test]
fn poly_haul_hauls_from_anywhere() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::PolyHaul);
    let corner = rig.corner();
    assert_eq!(rig.a.pick_face(corner, rig.a.viewport_rect), None);
    rig.drag(corner, vec2(0., -40.));
    assert!(rig.params().poly_haul_offset > 0., "{}", rig.a.status);
}

#[test]
fn poly_haul_consecutive_drags_keep_previous_edits() {
    use operandi_core::PolyHaulMode;

    for mode in [PolyHaulMode::Tear, PolyHaulMode::Slide] {
        let mut rig = Rig::new(Mode::Polygon);
        rig.a.camera.target = DVec3::new(1.5, 1.5, 0.);
        rig.activate(Tool::PolyHaul);
        let mut params = rig.params();
        params.poly_haul_mode = mode;
        rig.a.run(Command::Preview(params));
        let original = rig.a.editor.scene.clone();
        let project = |rig: &Rig, point: usize| {
            let p = rig.a.editor.scene.active().unwrap().mesh.vertices[point];
            rig.a.camera.project(p, rig.a.viewport_rect).unwrap().0
        };
        let from = project(&rig, 5);
        let by = (project(&rig, 6) - from) * 0.25;
        rig.drag(from, by);
        let first = rig.a.editor.scene.clone();
        assert_ne!(first, original, "{mode:?}: {}", rig.a.status);
        let first_mesh = &first.active().unwrap().mesh;

        let from = project(&rig, 10);
        let by = (project(&rig, 9) - from) * 0.25;
        rig.drag(from, by);
        let second = &rig.a.editor.scene.active().unwrap().mesh;
        assert_ne!(second, first_mesh, "{mode:?}: {}", rig.a.status);
        if mode == PolyHaulMode::Tear {
            assert_eq!(second.vertices.len(), first_mesh.vertices.len() + 1);
            assert_eq!(second.vertices[16], first_mesh.vertices[16]);
        } else {
            assert_eq!(second.vertices[5], first_mesh.vertices[5]);
            assert_ne!(second.vertices[10], first_mesh.vertices[10]);
        }
        rig.a.run(Command::Cancel);
        assert_eq!(rig.a.editor.scene, first);
        rig.a.run(Command::Undo);
        assert_eq!(rig.a.editor.scene, original);
    }
}

/// #1932 (measured by hand): each mode acts on what is under the pointer,
/// with something else or nothing selected, in any selection mode.
#[test]
fn poly_haul_acts_on_what_is_under_the_pointer() {
    use operandi_core::PolyHaulMode as M;
    // Seen from the front the polygons face the viewer, so either way up
    // raises them.
    let (right, up) = (vec2(60., 0.), vec2(0., -60.));
    // Places on the grid: polygon 4's middle, the edge 5-6, the point 5.
    let (polygon, edge, point) = (
        DVec3::new(1.5, 1.5, 0.),
        DVec3::new(1.5, 1., 0.),
        DVec3::new(1., 1., 0.),
    );
    // Mode, place, drag, points and polygons after; None leaves the mesh.
    let cases = [
        (M::Offset, polygon, up, Some((20, 13))),
        (M::Offset, polygon, right, None),
        (M::Extrude, polygon, up, Some((20, 13))),
        (M::Bevel, polygon, right, Some((20, 13))),
        (M::Bevel, polygon, up, None),
        (M::Bevel, point, up, Some((19, 10))),
        (M::Scale, polygon, right, Some((16, 9))),
        (M::Scale, edge, right, Some((16, 9))),
        (M::Scale, point, right, None),
        (M::Remove, polygon, Vec2::ZERO, Some((16, 8))),
        (M::Remove, edge, Vec2::ZERO, Some((16, 8))),
        // Two border points go as well, as with Edge Delete (Q-PH-1932F).
        (M::Remove, point, Vec2::ZERO, Some((13, 6))),
        (M::Tear, edge, up, Some((18, 9))),
        (M::Tear, polygon, up, None),
        (M::Slide, edge, up, Some((16, 9))),
        (M::Slide, polygon, up, None),
        (M::Split, polygon, Vec2::ZERO, Some((18, 10))),
        (M::Split, polygon, up, Some((18, 10))),
        (M::Split, polygon, right, Some((18, 10))),
        (M::Split, edge, Vec2::ZERO, None),
        (M::Split, edge, right, None),
        (M::Split, point, Vec2::ZERO, None),
        (M::AddLoop, edge, Vec2::ZERO, Some((20, 12))),
        (M::AddLoop, edge, right, Some((20, 12))),
        (M::AddLoop, polygon, right, None),
        (M::AddLoop, point, right, None),
    ];
    let mut wrong = Vec::new();
    for kind in [Mode::Vertex, Mode::Edge, Mode::Polygon] {
        for (mode, place, by, expected) in cases {
            let mut rig = Rig::new(kind);
            // Another polygon is selected, or nothing.
            rig.a.editor.scene.selection.vertices = Vec::new().into();
            rig.a.editor.scene.selection.edges = Vec::new().into();
            rig.a.editor.scene.selection.faces = if kind == Mode::Polygon {
                vec![0].into()
            } else {
                Vec::new().into()
            };
            rig.a.camera.target = DVec3::new(1.5, 1.5, 0.);
            rig.activate(Tool::PolyHaul);
            let mut params = rig.params();
            params.poly_haul_mode = mode;
            rig.a.run(Command::Preview(params));
            let before = rig.a.editor.scene.active().unwrap().mesh.clone();
            let from = rig.a.camera.project(place, rig.a.viewport_rect);
            rig.drag(from.unwrap().0, by);
            let mesh = &rig.a.editor.scene.active().unwrap().mesh;
            let made = (*mesh != before).then_some((mesh.vertices.len(), mesh.faces.len()));
            if made != expected {
                let status = &rig.a.status;
                wrong.push(format!(
                    "{kind:?} {mode:?} at {place}: {made:?}, not {expected:?} ({status})"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A rig in `mode`, looking at the grid with nothing selected, and where its
/// middle polygon shows.
fn haul_rig(mode: operandi_core::PolyHaulMode) -> (Rig, Pos2) {
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.editor.scene.selection.faces = Vec::new().into();
    rig.a.camera.target = DVec3::new(1.5, 1.5, 0.);
    rig.activate(Tool::PolyHaul);
    let mut params = rig.params();
    params.poly_haul_mode = mode;
    rig.a.run(Command::Preview(params));
    let middle = DVec3::new(1.5, 1.5, 0.);
    let at = rig.a.camera.project(middle, rig.a.viewport_rect).unwrap().0;
    (rig, at)
}

fn drag_with(rig: &mut Rig, from: Pos2, by: Vec2, button: PointerButton, modifiers: Modifiers) {
    let press = |pos, pressed| Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers,
    };
    rig.frame(vec![Event::PointerMoved(from)]);
    rig.frame(vec![press(from, true)]);
    if by != Vec2::ZERO {
        for step in 1..=4 {
            rig.frame(vec![Event::PointerMoved(from + by * (step as f32 / 4.))]);
        }
    }
    rig.frame(vec![press(from + by, false)]);
}

/// Whole tool, section 2: what the keys and the other buttons do.
#[test]
fn poly_haul_keys_and_buttons() {
    use PointerButton::{Middle, Primary, Secondary};
    use operandi_core::PolyHaulMode as M;
    let (right, up) = (vec2(60., 0.), vec2(0., -60.));
    let none = Modifiers::NONE;
    let ctrl = Modifiers { ctrl: true, ..none };
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..none
    };
    let (walls, cut, same) = ((20, 13), (18, 10), (16, 9));
    let mut cases = vec![
        // Nothing but a drag counts on the right button.
        (M::Offset, Vec2::ZERO, Secondary, none, same),
        (M::Split, Vec2::ZERO, Secondary, none, same),
        (M::Split, right, Middle, none, cut),
    ];
    for (mode, by, made) in [
        (M::Offset, up, walls),
        (M::Extrude, up, walls),
        (M::Bevel, right, walls),
        (M::Scale, right, same),
    ] {
        cases.push((mode, by, Secondary, none, made));
        cases.push((mode, by, Middle, none, cut));
        cases.push((mode, Vec2::ZERO, Middle, none, cut));
        for keys in [Modifiers::SHIFT, ctrl, ctrl_shift] {
            cases.push((mode, by, Primary, keys, made));
        }
    }
    for (mode, by, button, keys, expected) in cases {
        let (mut rig, at) = haul_rig(mode);
        let before = rig.a.editor.scene.active().unwrap().mesh.clone();
        drag_with(&mut rig, at, by, button, keys);
        let mesh = rig.a.editor.scene.active().unwrap().mesh.clone();
        let what = format!("{mode:?} {by:?} {button:?} {keys:?}: {}", rig.a.status);
        assert_eq!((mesh.vertices.len(), mesh.faces.len()), expected, "{what}");
        assert_eq!(
            *mesh != *before,
            by != Vec2::ZERO || button == Middle,
            "{what}"
        );
        assert_eq!(rig.params().poly_haul_mode, mode, "{what}");
        // A middle cut stays in the middle, however far it is dragged.
        if button == Middle && mode != M::Split {
            assert_eq!(rig.params().poly_haul_amount.position, 0.5);
        }
    }
}

/// Whole tool, section 2, on points and edges: keys and the right button
/// change nothing, and middle cuts the polygon in half from a point only.
#[test]
fn poly_haul_keys_and_buttons_on_points_and_edges() {
    use PointerButton::{Middle, Primary, Secondary};
    use operandi_core::PolyHaulMode as M;
    let (point, edge) = (DVec3::new(1., 1., 0.), DVec3::new(1.5, 1., 0.));
    let by = vec2(40., 30.);
    let result = |mode, place: DVec3, button, keys, by| {
        let (mut rig, _) = haul_rig(mode);
        let at = rig.a.camera.project(place, rig.a.viewport_rect).unwrap().0;
        drag_with(&mut rig, at, by, button, keys);
        rig.a.editor.scene.active().unwrap().mesh.clone()
    };
    let none = Modifiers::NONE;
    for mode in [M::Tear, M::Slide, M::Remove] {
        for place in [point, edge] {
            let plain = result(mode, place, Primary, none, by);
            for keys in [Modifiers::SHIFT, Modifiers::CTRL] {
                assert_eq!(result(mode, place, Primary, keys, by), plain, "{mode:?}");
            }
            assert_eq!(result(mode, place, Secondary, none, by), plain, "{mode:?}");
            let middle = result(mode, place, Middle, none, by);
            let cuts = mode != M::Remove && place == point;
            let expected = if cuts { (18, 10) } else { (16, 9) };
            let counts = (middle.vertices.len(), middle.faces.len());
            assert_eq!(counts, expected, "{mode:?} {place}");
        }
        let still = result(mode, point, Secondary, none, Vec2::ZERO);
        assert_eq!((still.vertices.len(), still.faces.len()), (16, 9));
    }
}

/// Shift in Offset adds a step where a plain drag goes on with the walls there
/// are, and each drag undoes on its own.
#[test]
fn poly_haul_shift_extrudes_after_an_offset() {
    use operandi_core::PolyHaulMode as M;
    let (mut rig, at) = haul_rig(M::Offset);
    let up = vec2(0., -40.);
    let faces = |rig: &Rig| rig.a.editor.scene.active().unwrap().mesh.faces.len();
    rig.drag(at, up);
    rig.drag(at, up);
    assert_eq!(faces(&rig), 13);
    drag_with(&mut rig, at, up, PointerButton::Primary, Modifiers::SHIFT);
    assert_eq!(faces(&rig), 17);
    rig.drag(at, up);
    assert_eq!(faces(&rig), 17, "back to Offset");
    // One drag at a time, and the tool stays on.
    for left in [17, 13, 13, 9] {
        rig.a.run(Command::Undo);
        assert_eq!(faces(&rig), left, "{}", rig.a.status);
        assert_eq!(rig.params().poly_haul_mode, M::Offset);
    }
    for back in [13, 13, 17] {
        rig.a.run(Command::Redo);
        assert_eq!(faces(&rig), back, "{}", rig.a.status);
    }
    rig.drag(at, up);
    assert_eq!(faces(&rig), 17);
}

/// Add Loop cuts where the edge is clicked; 30 points right is a tenth of the
/// edge to the right, and up and down do nothing.
#[test]
fn poly_haul_loops_follow_the_pointer() {
    let edges = [DVec3::new(1.25, 1., 0.), DVec3::new(1.25, 2., 0.)];
    for place in edges {
        for (by, moved) in [(0., 0.), (30., 0.1), (60., 0.2)] {
            let (mut rig, _) = haul_rig(operandi_core::PolyHaulMode::AddLoop);
            let from = rig.a.camera.project(place, rig.a.viewport_rect).unwrap().0;
            rig.drag(from, vec2(by, 20.));
            let mesh = &rig.a.editor.scene.active().unwrap().mesh;
            let end = DVec3::new(place.x + moved, 3., 0.);
            let cut = mesh.vertices.iter().any(|p| p.distance(end) < 0.01);
            assert!(cut, "{place} {by}: {}", rig.a.status);
        }
    }
}

/// A rig in `mode` seen at an angle, so a polygon's arrow shows.
fn turned_haul_rig(mode: operandi_core::PolyHaulMode) -> (Rig, Pos2) {
    let (mut rig, _) = haul_rig(mode);
    rig.a.camera.view = View::Perspective;
    (rig.a.camera.yaw, rig.a.camera.pitch) = (0.4, 0.6);
    rig.frame(vec![]);
    let middle = DVec3::new(1.5, 1.5, 0.);
    let at = rig.a.camera.project(middle, rig.a.viewport_rect).unwrap().0;
    (rig, at)
}

/// After an inset the arrow on the polygon sets its height: the same haul, the
/// inset kept. A drag to the left goes outward.
#[test]
fn poly_haul_bevel_has_a_height_arrow() {
    let (mut rig, at) = turned_haul_rig(operandi_core::PolyHaulMode::Bevel);
    let r = rig.a.viewport_rect;
    assert!(rig.a.handles(r).is_empty());
    rig.drag(at, vec2(24., 0.));
    let inset = rig.params().poly_haul_amount.inset;
    assert!(inset > 0. && rig.params().poly_haul_amount.shift == 0.);
    let arrow = rig.a.handles(r);
    let [(_, from, to, _)] = arrow.as_slice() else {
        panic!("{arrow:?}");
    };
    let way = *to - *from;
    rig.drag(*from + way / 2., way);
    let amount = rig.params().poly_haul_amount;
    assert!(
        amount.inset == inset && amount.shift > 0.,
        "{}",
        rig.a.status
    );
    let mesh = &rig.a.editor.scene.active().unwrap().mesh;
    assert_eq!((mesh.vertices.len(), mesh.faces.len()), (20, 13));
    let high = mesh.vertices.iter().filter(|p| p.z == amount.shift).count();
    assert_eq!(high, 4);
    // A press on the polygon itself is a new haul, outward this time.
    let at = rig.a.camera.project(mesh.center(4), r).unwrap().0;
    rig.drag(at, vec2(-24., 0.));
    let amount = rig.params().poly_haul_amount;
    assert!(amount.inset < 0. && amount.shift == 0.);
    assert_eq!(rig.a.editor.scene.active().unwrap().mesh.faces.len(), 17);
}

/// With Select Through on the arrow hauls the selected polygons, and a press
/// on the mesh only selects, in every mode.
#[test]
fn poly_haul_selects_through() {
    use operandi_core::PolyHaulMode as M;
    let counts = |rig: &Rig| {
        let mesh = &rig.a.editor.scene.active().unwrap().mesh;
        (mesh.vertices.len(), mesh.faces.len())
    };
    for (mode, made) in [(M::Offset, 15), (M::Extrude, 15), (M::Bevel, 15)] {
        let (mut rig, _) = turned_haul_rig(mode);
        let r = rig.a.viewport_rect;
        rig.a.selection_preferences.select_through = true;
        assert!(rig.a.handles(r).is_empty(), "nothing selected");
        let on = |rig: &Rig, x: f64| {
            let p = DVec3::new(x, 1.5, 0.);
            rig.a.camera.project(p, r).unwrap().0
        };
        let (first, second) = (on(&rig, 1.5), on(&rig, 2.5));
        rig.drag(first, Vec2::ZERO);
        drag_with(
            &mut rig,
            second,
            Vec2::ZERO,
            PointerButton::Primary,
            Modifiers::SHIFT,
        );
        assert_eq!(counts(&rig), (16, 9), "{mode:?}: {}", rig.a.status);
        assert_eq!(rig.a.editor.scene.selection.faces.len(), 2, "{mode:?}");
        assert_eq!(rig.params().poly_haul_mode, mode);
        let arrow = rig.a.handles(r);
        let [(_, from, to, _)] = arrow.as_slice() else {
            panic!("{mode:?} {arrow:?}");
        };
        rig.drag(from.lerp(*to, 0.5), *to - *from);
        assert_eq!(counts(&rig).1, made, "{mode:?}: {}", rig.a.status);
    }
    for mode in [M::Scale, M::Split, M::AddLoop, M::Remove, M::Tear, M::Slide] {
        let (mut rig, at) = turned_haul_rig(mode);
        rig.a.selection_preferences.select_through = true;
        rig.drag(at, vec2(20., 0.));
        assert_eq!(counts(&rig), (16, 9), "{mode:?}");
        assert!(!rig.a.editor.scene.selection.faces.is_empty(), "{mode:?}");
        assert_eq!(rig.params().poly_haul_mode, mode);
    }
}

/// Only Shift alone extrudes in Offset. The Mac reports its Ctrl key as `ctrl`
/// alone, Windows and Linux as `command` too.
#[test]
fn poly_haul_ctrl_shift_stays_offset() {
    use crate::poly_haul_drag::mode_with_keys;
    use operandi_core::PolyHaulMode as M;
    let mac = Modifiers::CTRL | Modifiers::SHIFT;
    for keys in [mac, mac | Modifiers::COMMAND, Modifiers::CTRL] {
        assert_eq!(mode_with_keys(M::Offset, keys), Some(M::Offset), "{keys:?}");
    }
    assert_eq!(
        mode_with_keys(M::Offset, Modifiers::SHIFT),
        Some(M::Extrude)
    );
}

/// Another mode keeps the last haul and the next drag works on it.
#[test]
fn poly_haul_keeps_the_haul_when_the_mode_changes() {
    use operandi_core::PolyHaulMode as M;
    let (mut rig, at) = haul_rig(M::Offset);
    rig.drag(at, vec2(0., -40.));
    let hauled = rig.a.editor.scene.active().unwrap().mesh.clone();
    rig.a.execute("tool.attr poly.haul poly-haul-mode extrude");
    assert_eq!(rig.params().poly_haul_mode, M::Extrude, "{}", rig.a.status);
    assert_eq!(rig.a.editor.scene.active().unwrap().mesh, hauled);
    rig.drag(at, vec2(0., -40.));
    assert_eq!(
        rig.a.editor.scene.active().unwrap().mesh.faces.len(),
        17,
        "{}",
        rig.a.status
    );
}

/// Split: two clicks on corners of one polygon join them, with no new points.
/// Corners without a polygon in common start a new pair.
#[test]
fn poly_haul_split_joins_two_clicked_corners() {
    let corner = |x: f64, y: f64| DVec3::new(x, y, 0.);
    let cases = [
        (vec![corner(1., 1.), corner(2., 2.)], (16, 10)),
        (vec![corner(1., 1.), corner(2., 1.)], (16, 9)),
        (
            vec![corner(0., 0.), corner(2., 1.), corner(1., 2.)],
            (16, 10),
        ),
    ];
    for (places, expected) in cases {
        let mut rig = Rig::new(Mode::Polygon);
        rig.a.camera.target = DVec3::new(1.5, 1.5, 0.);
        rig.activate(Tool::PolyHaul);
        let mut params = rig.params();
        params.poly_haul_mode = operandi_core::PolyHaulMode::Split;
        rig.a.run(Command::Preview(params));
        for &place in &places {
            let at = rig.a.camera.project(place, rig.a.viewport_rect);
            rig.drag(at.unwrap().0, Vec2::ZERO);
        }
        let mesh = &rig.a.editor.scene.active().unwrap().mesh;
        assert_eq!((mesh.vertices.len(), mesh.faces.len()), expected);
    }
}

/// Split: an edge, then a polygon that has it, cuts across from the clicked
/// place. Edges alone do nothing, and another polygon gets its plain cut.
#[test]
fn poly_haul_split_cuts_from_a_clicked_edge() {
    let at = |x: f64, y: f64| DVec3::new(x, y, 0.);
    let (edge, polygon) = (at(1.25, 1.), at(1.5, 1.5));
    let level = [at(1.25, 1.), at(1.25, 2.)];
    let cases = [
        (vec![edge], (16, 9), None),
        (vec![edge, at(2., 1.5)], (16, 9), None),
        (vec![edge, polygon], (18, 10), Some(level)),
        (vec![at(2., 1.5), edge, polygon], (18, 10), Some(level)),
        (vec![edge, at(1.5, 2.5)], (18, 10), None),
    ];
    for (places, expected, ends) in cases {
        let mut rig = Rig::new(Mode::Polygon);
        rig.a.camera.target = DVec3::new(1.5, 1.5, 0.);
        rig.activate(Tool::PolyHaul);
        let mut params = rig.params();
        params.poly_haul_mode = operandi_core::PolyHaulMode::Split;
        rig.a.run(Command::Preview(params));
        for &place in &places {
            let at = rig.a.camera.project(place, rig.a.viewport_rect);
            rig.drag(at.unwrap().0, Vec2::ZERO);
        }
        let mesh = &rig.a.editor.scene.active().unwrap().mesh;
        let counts = (mesh.vertices.len(), mesh.faces.len());
        assert_eq!(counts, expected, "{places:?}: {}", rig.a.status);
        for end in ends.iter().flatten() {
            let near = |p: &&DVec3| p.distance(*end) < 0.01;
            assert!(mesh.vertices.iter().any(|p| near(&p)), "{places:?} {end}");
        }
    }
}

/// Tear and Slide keep a point under the pointer: on the world's X/Y plane in
/// Perspective, however it is turned, and on the view's own plane elsewhere.
#[test]
fn poly_haul_tears_and_slides_on_the_views_plane() {
    use operandi_core::PolyHaulMode as M;
    let front = |p: DVec3| p;
    let right = |p: DVec3| DVec3::new(0., p.x, p.y);
    let top = |p: DVec3| DVec3::new(p.y, 0., p.x);
    type Turn = fn(DVec3) -> DVec3;
    let views: [(View, f64, Turn, DVec3); 5] = [
        (View::Front, 0., front, DVec3::Z),
        (View::Perspective, 0.5, front, DVec3::Z),
        (View::Perspective, -1., front, DVec3::Z),
        (View::Right, 0., right, DVec3::X),
        (View::Top, 0., top, DVec3::Y),
    ];
    for mode in [M::Tear, M::Slide] {
        for (view, yaw, turned, plane) in views {
            let mut rig = Rig::new(Mode::Polygon);
            let mut mesh = grid();
            for p in mesh.vertices.iter_mut() {
                *p = turned(*p);
            }
            rig.a.editor.scene.active_mut().unwrap().mesh = mesh.into();
            rig.a.camera.view = view;
            (rig.a.camera.yaw, rig.a.camera.pitch) = (yaw, 0.4);
            rig.a.camera.target = turned(DVec3::new(1.5, 1.5, 0.));
            rig.activate(Tool::PolyHaul);
            let mut params = rig.params();
            params.poly_haul_mode = mode;
            rig.a.run(Command::Preview(params));
            let r = rig.a.viewport_rect;
            let from = turned(DVec3::new(1., 1., 0.));
            let from = rig.a.camera.project(from, r).unwrap().0;
            let by = vec2(35., -25.);
            rig.drag(from, by);
            let mesh = &rig.a.editor.scene.active().unwrap().mesh;
            let moved = mesh.vertices[if mode == M::Tear { 16 } else { 5 }];
            let what = format!("{mode:?} {view:?} {yaw}: {moved}");
            assert!(moved.dot(plane).abs() < 1e-9, "{what}");
            let shown = rig.a.camera.project(moved, r).unwrap().0;
            assert!(shown.distance(from + by) < 1., "{what}");
        }
    }
}

/// Tear takes the polygon the drag heads into from the point, whichever one
/// was pressed (whole tool, Tear 1a).
#[test]
fn poly_haul_tears_the_polygon_the_drag_heads_into() {
    let torn = |turn: glam::DQuat, yaw: f64, by: Vec2| {
        let (mut rig, _) = haul_rig(operandi_core::PolyHaulMode::Tear);
        let mut mesh = grid();
        for p in mesh.vertices.iter_mut() {
            *p = turn * *p;
        }
        rig.a.run(Command::Drop);
        rig.a.editor.scene.active_mut().unwrap().mesh = mesh.into();
        rig.activate(Tool::PolyHaul);
        let mut params = rig.params();
        params.poly_haul_mode = operandi_core::PolyHaulMode::Tear;
        rig.a.run(Command::Preview(params));
        if yaw != 0. {
            rig.a.camera.view = View::Perspective;
            (rig.a.camera.yaw, rig.a.camera.pitch) = (yaw, 0.3);
        }
        let point = turn * DVec3::new(1., 1., 0.);
        let from = rig.a.camera.project(point, rig.a.viewport_rect).unwrap().0;
        // Pressed a little inside one polygon or the other.
        let found: Vec<Vec<usize>> = [vec2(2., 2.), vec2(-2., -2.)]
            .into_iter()
            .map(|off| {
                rig.drag(from + off, by);
                let mesh = &rig.a.editor.scene.active().unwrap().mesh;
                assert_eq!(mesh.vertices.len(), 17, "{}", rig.a.status);
                let has = |f: &usize| mesh.faces[*f].vertices.contains(&16);
                let found = (0..mesh.faces.len()).filter(has).collect();
                rig.a.run(Command::Undo);
                found
            })
            .collect();
        assert_eq!(found[0], found[1], "{by}");
        found[0].clone()
    };
    for yaw in [0., 0.4] {
        for (by, polygon) in [
            (vec2(40., -30.), 4),
            (vec2(-40., -30.), 3),
            (vec2(40., 30.), 1),
            (vec2(-40., 30.), 0),
        ] {
            assert_eq!(
                torn(glam::DQuat::IDENTITY, yaw, by),
                [polygon],
                "{yaw} {by}"
            );
        }
    }
    // Seen from behind, left and right trade places.
    let behind = glam::DQuat::from_rotation_y(std::f64::consts::PI);
    assert_eq!(torn(behind, 0., vec2(40., -30.)), [3]);
}

/// Slide with Duplicate on a point cuts the polygon the drag heads into,
/// whichever one was pressed (whole tool, Duplicate).
#[test]
fn poly_haul_duplicates_a_point_over_the_polygon_the_drag_heads_into() {
    let (mut rig, _) = haul_rig(operandi_core::PolyHaulMode::Slide);
    rig.a.run(Command::Drop);
    rig.a.editor.scene.active_mut().unwrap().mesh = grid().into();
    rig.activate(Tool::PolyHaul);
    let mut params = rig.params();
    params.poly_haul_mode = operandi_core::PolyHaulMode::Slide;
    params.poly_haul_options.duplicate = true;
    rig.a.run(Command::Preview(params));
    let point = DVec3::new(1., 1., 0.);
    let from = (rig.a.camera.project(point, rig.a.viewport_rect).unwrap()).0;
    for (by, polygon) in [(vec2(20., -15.), 4), (vec2(-20., 15.), 0)] {
        for off in [vec2(2., 2.), vec2(-2., -2.)] {
            rig.drag(from + off, by);
            let mesh = &rig.a.editor.scene.active().unwrap().mesh;
            let (points, faces) = (mesh.vertices.len(), mesh.faces.len());
            assert_eq!((points, faces), (17, 12), "{by} {}", rig.a.status);
            assert_eq!(mesh.vertices[5], point);
            assert!(mesh.faces[polygon].vertices.contains(&16), "{by}");
            rig.a.run(Command::Undo);
        }
    }
}

/// A rig in `mode` on a 1 m cube, its sides cut `cuts` times, in Perspective
/// turned `yaw` and looking down `pitch` degrees.
fn cube_haul_rig(mode: operandi_core::PolyHaulMode, cuts: u32, (yaw, pitch): (f64, f64)) -> Rig {
    let (mut rig, _) = haul_rig(mode);
    rig.a.run(Command::Drop);
    let cube = operandi_core::segmented_cube(DVec3::ZERO, DVec3::ONE, [cuts; 3]).unwrap();
    rig.a.editor.scene.active_mut().unwrap().mesh = cube.into();
    rig.a.camera.target = DVec3::ZERO;
    rig.a.camera.view = View::Perspective;
    (rig.a.camera.yaw, rig.a.camera.pitch) = (yaw.to_radians(), pitch.to_radians());
    rig.a.camera.distance = 4.;
    rig.activate(Tool::PolyHaul);
    let mut params = rig.params();
    params.poly_haul_mode = mode;
    rig.a.run(Command::Preview(params));
    rig
}

impl Rig {
    /// A drag from the world place `from`, and how far that is in metres.
    fn haul_from(&mut self, from: DVec3, by: Vec2) -> f64 {
        let r = self.a.viewport_rect;
        let at = self.a.camera.project(from, r).unwrap().0;
        self.drag(at, by);
        f64::from(by.length()) * self.a.camera.distance / (f64::from(r.height()) * 0.9)
    }
}

/// On a cube's top the copy moves on a plane that runs along the squares'
/// sides, and still goes to the square the drag heads into: a different one
/// each way (whole tool, Duplicate).
#[test]
fn poly_haul_duplicates_a_point_on_a_cubes_top() {
    let mut rig = cube_haul_rig(operandi_core::PolyHaulMode::Slide, 3, (30., 40.));
    let mut params = rig.params();
    params.poly_haul_options.duplicate = true;
    rig.a.run(Command::Preview(params));
    let sixth = 1. / 6.;
    let corner = DVec3::new(sixth, 0.5, sixth);
    let mut taken = std::collections::BTreeSet::new();
    for way in [vec2(1., 0.), vec2(-1., 0.), vec2(0., -1.), vec2(0., 1.)] {
        for length in [30., 60.] {
            rig.haul_from(corner, way * length);
            let mesh = &rig.a.editor.scene.active().unwrap().mesh;
            let counts = (mesh.vertices.len(), mesh.faces.len());
            assert_eq!(counts, (57, 57), "{way} {length} {}", rig.a.status);
            taken.insert(mesh.faces.iter().position(|f| f.vertices.contains(&56)));
            rig.a.run(Command::Undo);
        }
    }
    assert_eq!(taken.len(), 4);
}

/// How far the measured drags went (metres): 60 points at 0.0022 m each.
const MEASURED_DRAG: f64 = 0.132;

/// On a polygon that leans on screen only the part of the drag along its normal
/// there counts (whole tool, Offset 1). A cube's right side, in four views.
#[test]
fn poly_haul_goes_along_the_normal_on_screen() {
    let mut views = vec![((35., 35.), 0.12, -0.05), ((70., 35.), 0.07, -0.11)];
    views.extend([((50., 10.), 0.13, -0.025), ((50., 60.), 0.09, -0.095)]);
    for (view, right, up) in views {
        for (by, expected) in [(vec2(60., 0.), right), (vec2(0., -60.), up)] {
            let mut rig = cube_haul_rig(operandi_core::PolyHaulMode::Offset, 3, view);
            let drag = rig.haul_from(DVec3::X / 2., by);
            let share = rig.params().poly_haul_offset / drag;
            let expected = expected / MEASURED_DRAG;
            assert!(
                (share - expected).abs() < 0.03,
                "{view:?} {by} {share} {expected}"
            );
        }
    }
}

/// Bevel on an edge or a point: a third of the part of the drag that goes the
/// way the surface there faces on screen, never below 0 (whole tool, Bevel 6a).
#[test]
fn poly_haul_bevels_the_way_an_edge_faces() {
    let (right, up, down) = (vec2(60., 0.), vec2(0., -60.), vec2(0., 60.));
    let (corner, front) = (DVec3::splat(0.5), DVec3::new(0., 0.5, 0.5));
    let cases = [
        (1, corner, right, 0.042),
        (1, corner, down, 0.013),
        (1, corner, up, 0.),
        (1, front, up, 0.017),
        (1, front, right, 0.),
        (3, DVec3::new(0., 0.5, 1. / 6.), up, 0.043),
    ];
    for (cuts, from, by, expected) in cases {
        let mut rig = cube_haul_rig(operandi_core::PolyHaulMode::Bevel, cuts, (30., 40.));
        let drag = rig.haul_from(from, by);
        let share = rig.params().poly_haul_amount.inset / drag;
        let expected = expected / MEASURED_DRAG;
        assert!(
            (share - expected).abs() < 0.02,
            "{from} {by} {share} {expected}"
        );
    }
}

/// Snap at Edge End: a box's top pushed to within 24 points of the bottom, or
/// past it, goes exactly there and the box is gone. Off, it stays where it is.
#[test]
fn poly_haul_snaps_at_the_edges_end() {
    for (short, snaps) in [(30., false), (20., true), (-20., true)] {
        for on in [true, false] {
            let mut rig = cube_haul_rig(operandi_core::PolyHaulMode::Offset, 1, (30., 40.));
            let mut params = rig.params();
            assert!(params.poly_haul_options.snap_at_end, "on by default");
            params.poly_haul_options.snap_at_end = on;
            rig.a.run(Command::Preview(params));
            let metre = f64::from(rig.a.viewport_rect.height()) * 0.9 / rig.a.camera.distance;
            let by = vec2(0., metre as f32 - short);
            let drag = rig.haul_from(DVec3::Y / 2., by);
            let offset = rig.params().poly_haul_offset;
            let what = format!("{short} {on} {offset} {}", rig.a.status);
            if snaps && on {
                assert!((offset + 1.).abs() < 1e-12, "{what}");
                let mesh = &rig.a.editor.scene.active().unwrap().mesh;
                assert!(mesh.faces.is_empty(), "{what}");
                rig.a.run(Command::Undo);
                let mesh = &rig.a.editor.scene.active().unwrap().mesh;
                assert_eq!(mesh.faces.len(), 6);
            } else {
                assert!((offset + drag).abs() < 0.01, "{what}");
            }
        }
    }
}

/// Add Loop on an edge that stands upright on screen: up does nothing, right
/// goes towards the lower end, and a middle drag makes no loop (whole tool, Add
/// Loop 2).
#[test]
fn poly_haul_add_loop_on_an_upright_edge() {
    use PointerButton::{Middle, Primary, Secondary};
    let sixth = 1. / 6.;
    let from = DVec3::new(sixth, 0., 0.5);
    let (right, up) = (vec2(30., 0.), vec2(0., -30.));
    let cases = [
        (Primary, right, Some(-0.1)),
        (Secondary, right, Some(-0.1)),
        (Primary, up, Some(0.)),
        (Middle, right, None),
    ];
    for (button, by, moved) in cases {
        let mut rig = cube_haul_rig(operandi_core::PolyHaulMode::AddLoop, 3, (30., 40.));
        let at = rig.a.camera.project(from, rig.a.viewport_rect).unwrap().0;
        drag_with(&mut rig, at, by, button, Modifiers::NONE);
        let mesh = &rig.a.editor.scene.active().unwrap().mesh;
        let counts = (mesh.vertices.len(), mesh.faces.len());
        let Some(moved) = moved else {
            assert_eq!(counts, (56, 54), "{button:?}");
            continue;
        };
        assert_eq!(counts, (68, 66), "{button:?} {by} {}", rig.a.status);
        let place = moved / 3.;
        let near = |p: &DVec3| (p.y - place).abs() < 0.005;
        assert_eq!(
            mesh.vertices.iter().filter(|p| near(p)).count(),
            12,
            "{button:?} {by}"
        );
    }
}

/// Equal drags haul equally far wherever they start, so two polygons that touch
/// at a corner share one point at the top (whole tool, Offset 3a).
#[test]
fn poly_haul_equal_drags_meet_at_a_shared_corner() {
    use operandi_core::PolyHaulMode as M;
    let (up, down) = (vec2(0., -60.), vec2(0., 60.));
    for (second, by) in [(M::Offset, up), (M::Offset, down), (M::Extrude, down)] {
        // Places on screen that are rounded in different ways.
        for target in (0..16).map(|i| f64::from(i) * 0.123) {
            let (mut rig, _) = haul_rig(M::Offset);
            rig.a.camera.target = DVec3::new(1.5 - target, 1.5 + target, 0.);
            for (mode, middle) in [(M::Offset, 1.5), (second, 0.5)] {
                let mut params = rig.params();
                params.poly_haul_mode = mode;
                rig.a.run(Command::Preview(params));
                let middle = DVec3::new(middle, middle, 0.);
                let at = rig.a.camera.project(middle, rig.a.viewport_rect);
                rig.drag(at.unwrap().0, by);
            }
            let mesh = &rig.a.editor.scene.active().unwrap().mesh;
            let counts = (mesh.vertices.len(), mesh.faces.len());
            assert_eq!(counts, (23, 17), "{second:?} {target}: {}", rig.a.status);
        }
    }
}

#[test]
fn poly_haul_consecutive_extrusions_add_new_caps() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::PolyHaul);
    let mut params = rig.params();
    params.poly_haul_mode = operandi_core::PolyHaulMode::Extrude;
    rig.a.run(Command::Preview(params));
    rig.drag(rig.corner(), vec2(0., -40.));
    let first = rig.a.editor.scene.clone();
    assert_eq!(first.active().unwrap().mesh.faces.len(), 13);
    rig.drag(rig.corner(), vec2(0., -40.));
    let second = &rig.a.editor.scene.active().unwrap().mesh;
    assert_eq!(second.faces.len(), 17);
    rig.a.run(Command::Cancel);
    assert_eq!(rig.a.editor.scene, first);
}

#[test]
fn a_drawn_sphere_resizes_from_anywhere() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.run(Command::Drop);
    rig.a.activate(Tool::Sphere);
    rig.a.camera.view = View::Top;
    rig.frame(vec![]);
    let center = rig.a.viewport_rect.center();
    rig.drag(center, vec2(80., 0.));
    let drawn = rig.params().radial.unwrap().radius;
    assert!(drawn.min_element() > 0., "{}", rig.a.status);
    rig.drag(rig.corner(), vec2(-30., -30.));
    assert_ne!(
        rig.params().radial.unwrap().radius,
        drawn,
        "{}",
        rig.a.status
    );
}

#[test]
fn numeric_sessions_drag_anywhere() {
    // Spike: right lengthens (Jason, 2026-12-14).
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.run(Command::ArmSpike);
    rig.frame(vec![]);
    let before = rig.a.editor.session.spike.as_ref().unwrap().requested;
    rig.drag(rig.corner(), vec2(50., 0.));
    assert!(
        rig.a.editor.session.spike.as_ref().unwrap().requested > before,
        "{}",
        rig.a.status
    );

    // Reduction: the press initializes, left lowers Number. Nothing selected
    // reduces the whole mesh (a partial selection counts only itself).
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.editor.scene.selection.faces.clear();
    rig.a.run(Command::ArmReduction);
    rig.frame(vec![]);
    rig.drag(rig.corner(), vec2(-60., 0.));
    let session = rig.a.editor.session.reduction.as_ref().unwrap();
    let count = session
        .source
        .as_ref()
        .map(|s| s.count)
        .unwrap_or_else(|| panic!("{}", rig.a.status));
    assert!(session.parameters.number < count, "{}", rig.a.status);

    // Torus: drawn from the press like the Cone and Ellipsoid.
    let mut rig = Rig::new(Mode::Polygon);
    rig.a
        .run(Command::ArmShape(operandi_core::ShapeKind::Torus));
    rig.frame(vec![]);
    let center = rig.a.viewport_rect.center();
    rig.drag(center, vec2(120., 0.));
    let ShapeParameters::Torus(t) = &rig.a.editor.session.shape.as_ref().unwrap().requested else {
        panic!("torus")
    };
    assert!(t.ring_radius > 0.5, "{}", rig.a.status);
}

/// Tube: each click adds the next control point; it doesn't restart the
/// tube at the new spot (Jason, 2026-11-04). A drag moves the point it
/// added, and one Undo takes back that whole click.
#[test]
fn tube_clicks_add_control_points() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.run(Command::ArmShape(operandi_core::ShapeKind::Tube));
    rig.frame(vec![]);
    let center = rig.a.viewport_rect.center();
    let points = |rig: &Rig| match &rig.a.editor.session.shape.as_ref().unwrap().requested {
        ShapeParameters::Tube(t) => t.points.clone(),
        _ => panic!("tube"),
    };
    let click = |rig: &mut Rig, at: Pos2| {
        rig.frame(vec![Event::PointerMoved(at)]);
        rig.frame(vec![pointer(at, true, Modifiers::NONE)]);
        rig.frame(vec![pointer(at, false, Modifiers::NONE)]);
    };
    click(&mut rig, center);
    assert_eq!(points(&rig).len(), 1, "{}", rig.a.status);
    assert!(rig.a.editor.session.shape.as_ref().unwrap().error.is_none());
    click(&mut rig, center + vec2(0., -100.));
    click(&mut rig, center + vec2(100., -150.));
    let p = points(&rig);
    assert_eq!(p.len(), 3, "{}", rig.a.status);
    assert!(p[0].distance(p[1]) > 0.1 && p[1].distance(p[2]) > 0.1);
    assert!(
        rig.a
            .editor
            .session
            .shape
            .as_ref()
            .unwrap()
            .preview
            .is_some()
    );

    // A drag adds a point where it starts and moves it to where it ends.
    rig.drag(center + vec2(200., 0.), vec2(0., 100.));
    let p = points(&rig);
    assert_eq!(p.len(), 4, "{}", rig.a.status);
    rig.a.run(Command::Undo);
    assert_eq!(points(&rig).len(), 3, "{}", rig.a.status);
    rig.a.run(Command::Undo);
    assert_eq!(points(&rig).len(), 2, "{}", rig.a.status);
}

/// #3318: Shift-click starts a new tube. The first one goes into the mesh
/// and stays there; the next clicks draw a second tube, not more points on
/// the first, and the tool stays on with its settings.
#[test]
fn tube_shift_click_starts_a_new_tube() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.run(Command::ArmShape(operandi_core::ShapeKind::Tube));
    rig.frame(vec![]);
    let c = rig.a.viewport_rect.center();
    let tube = |rig: &Rig| match &rig.a.editor.session.shape.as_ref().unwrap().requested {
        ShapeParameters::Tube(t) => t.clone(),
        _ => panic!("tube"),
    };
    let click = |rig: &mut Rig, at: Pos2, modifiers: Modifiers| {
        rig.frame(vec![Event::PointerMoved(at)]);
        rig.frame(vec![pointer(at, true, modifiers)]);
        rig.frame(vec![pointer(at, false, modifiers)]);
    };
    let faces = |rig: &Rig| rig.a.editor.scene.active().unwrap().mesh.faces.len();
    let empty = faces(&rig);
    click(&mut rig, c, Modifiers::NONE);
    click(&mut rig, c + vec2(100., 0.), Modifiers::NONE);
    let mut settings = tube(&rig);
    settings.sides = 7;
    rig.a
        .run(Command::ConfigureShape(ShapeParameters::Tube(settings)));
    assert_eq!(tube(&rig).points.len(), 2, "{}", rig.a.status);

    click(&mut rig, c + vec2(0., -120.), Modifiers::SHIFT);
    let first = faces(&rig);
    assert!(first > empty, "the first tube is kept: {}", rig.a.status);
    let next = tube(&rig);
    assert!(next.points.is_empty(), "{:?}", next.points);
    assert_eq!(next.sides, 7, "the settings carry over");

    click(&mut rig, c + vec2(0., -120.), Modifiers::NONE);
    click(&mut rig, c + vec2(100., -120.), Modifiers::NONE);
    assert_eq!(tube(&rig).points.len(), 2, "{}", rig.a.status);
    assert_eq!(faces(&rig), first, "the new tube is still a preview");
    rig.a.run(Command::Drop);
    assert!(faces(&rig) > first, "{}", rig.a.status);
}

#[test]
fn tube_clicks_add_points_and_a_press_on_one_moves_it() {
    // Jason, 2026-11-05: each click adds a point to the path; earlier
    // points stay where they were.
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.run(Command::ArmShape(operandi_core::ShapeKind::Tube));
    rig.frame(vec![]);
    let c = rig.a.viewport_rect.center();
    let points = |rig: &Rig| match &rig.a.editor.session.shape.as_ref().unwrap().requested {
        ShapeParameters::Tube(t) => t.points.clone(),
        _ => panic!("tube"),
    };
    for (i, at) in [c, c + vec2(100., 0.), c + vec2(100., -100.)]
        .into_iter()
        .enumerate()
    {
        rig.drag(at, vec2(0., 0.));
        assert_eq!(points(&rig).len(), i + 1, "{}", rig.a.status);
    }
    let before = points(&rig);
    // A press-drag in empty space adds one point and drags it.
    rig.drag(c + vec2(-150., 0.), vec2(-20., 0.));
    let after = points(&rig);
    assert_eq!(after.len(), 4);
    assert_eq!(&after[..3], &before[..]);
    assert!(after[3].x < before[0].x, "{after:?}");
    // A press on the second point moves it and adds nothing.
    rig.drag(c + vec2(100., 0.), vec2(0., 40.));
    let moved = points(&rig);
    assert_eq!(moved.len(), 4);
    assert_ne!(moved[1], before[1]);
    assert_eq!(moved[0], before[0]);
    assert_eq!(moved[2], before[2]);
}

/// The Bevel handle at `axis` (0 Shift, 1 Inset): where to press and which
/// way it points on screen. The tests use Inset: in the Front view the
/// Shift handle points at the camera.
pub(crate) fn bevel_handle(rig: &Rig, axis: usize) -> (Pos2, Vec2) {
    let (_, start, end, _) = rig
        .a
        .handles(rig.a.viewport_rect)
        .into_iter()
        .find(|h| h.0 == axis)
        .expect("Bevel handles show as soon as the tool is on (TA-01)");
    (start + (end - start) * 0.8, (end - start).normalized())
}

pub(crate) fn counts(rig: &Rig) -> (usize, usize) {
    let m = &rig.a.editor.scene.active().unwrap().mesh;
    (m.vertices.len(), m.faces.len())
}

impl Rig {
    pub(crate) fn drag_with(&mut self, from: Pos2, by: Vec2, modifiers: Modifiers) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![pointer(from, true, modifiers)]);
        for step in 1..=4 {
            self.frame(vec![Event::PointerMoved(from + by * (step as f32 / 4.))]);
        }
        self.frame(vec![pointer(from + by, false, modifiers)]);
    }
    /// Polygon 0's centre on screen: a face away from the handles.
    pub(crate) fn face_0(&self) -> Pos2 {
        self.a
            .camera
            .project(DVec3::new(0.5, 0.5, 0.), self.a.viewport_rect)
            .unwrap()
            .0
    }
    pub(crate) fn tool(&self) -> Option<Tool> {
        self.a.editor.session.live.as_ref().map(|l| l.tool)
    }
}

/// One bevel on the 3×3 grid's middle quad: 16 + 4 points, 9 + 4 polygons.
pub(crate) const ONE: (usize, usize) = (20, 13);
/// A second bevel stacked on its cap.
pub(crate) const TWO: (usize, usize) = (24, 17);

/// Jason, 2026-11-09: a second handle drag keeps adjusting the same bevel.
/// With `bevel_redrag_stacks` on (the old bevel-drag G2) it stacks instead.
#[test]
fn bevel_handle_drag_release_drag_again_is_one_bevel() {
    for stacks in [false, true] {
        let mut rig = Rig::new(Mode::Polygon);
        rig.a.bevel_redrag_stacks = stacks;
        rig.activate(Tool::Bevel);
        let (at, dir) = bevel_handle(&rig, 1);
        rig.drag(at, dir * -20.);
        assert_eq!(counts(&rig), ONE, "{}", rig.a.status);
        let first = rig.params().inset;
        assert_ne!(first, 0.);
        let (at, dir) = bevel_handle(&rig, 1);
        rig.drag(at, dir * -20.);
        if stacks {
            assert_eq!(counts(&rig), TWO, "G2: the re-drag stacks");
        } else {
            assert_eq!(counts(&rig), ONE, "same bevel");
            assert_ne!(rig.params().inset, first, "the second drag adds to it");
        }
    }
}

/// A panel edit after a handle drag adjusts that bevel (TA-02).
#[test]
fn bevel_drag_then_panel_edit_is_one_bevel() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Bevel);
    let (at, dir) = bevel_handle(&rig, 1);
    rig.drag(at, dir * -20.);
    assert_eq!(counts(&rig), ONE);
    let mut p = rig.params();
    p.shift = 0.1;
    rig.a.run(Command::ConfigureBevel(p));
    rig.frame(vec![]);
    assert_eq!(counts(&rig), ONE, "{}", rig.a.status);
    assert_eq!(rig.params().shift, 0.1);
}

/// TA-01 through the app: a panel edit right after switching Bevel on
/// changes the mesh with no viewport click.
#[test]
fn bevel_panel_edit_right_after_activation_is_live() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Bevel);
    assert_eq!(counts(&rig), (16, 9), "switching on changes nothing");
    let mut p = rig.params();
    p.inset = 0.1;
    rig.a.run(Command::ConfigureBevel(p));
    rig.frame(vec![]);
    assert_eq!(counts(&rig), ONE, "{}", rig.a.status);
}

/// Jason, 2026-11-09: Shift+click on a face keeps the bevel and starts a
/// fresh one (values reset); the next drag shapes it, stacked on the first.
/// Undo then steps back one edit at a time with the tool on.
#[test]
fn bevel_shift_click_face_then_drag_stacks_a_second_bevel() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Bevel);
    let (at, dir) = bevel_handle(&rig, 1);
    rig.drag(at, dir * -20.);
    assert_eq!(counts(&rig), ONE);
    let first = rig.params().inset;
    let face = rig.face_0();
    rig.drag_with(face, vec2(0., 0.), Modifiers::SHIFT);
    assert_eq!(counts(&rig), ONE, "the click alone adds nothing");
    assert_eq!((rig.params().inset, rig.params().shift), (0., 0.));
    assert_eq!(rig.a.editor.scene.selection.faces.len(), 1);
    let (at, dir) = bevel_handle(&rig, 1);
    rig.drag(at, dir * -10.);
    assert_eq!(counts(&rig), TWO, "{}", rig.a.status);

    rig.a.run(Command::Undo); // the second drag
    assert_eq!(counts(&rig), ONE, "{}", rig.a.status);
    assert_eq!(rig.params().inset, 0.);
    rig.a.run(Command::Undo); // the Shift+click: the first bevel's values again
    assert_eq!(counts(&rig), ONE, "{}", rig.a.status);
    assert_eq!(rig.params().inset, first);
    rig.a.run(Command::Undo); // the first drag
    assert_eq!(counts(&rig), (16, 9), "{}", rig.a.status);
    assert_eq!(rig.tool(), Some(Tool::Bevel));
}

/// Jason, 2026-11-09: drag, release, Shift+drag = two stacked bevels; a
/// Shift+drag on a handle does the same.
#[test]
fn bevel_shift_drag_stacks_a_second_bevel() {
    for on_handle in [false, true] {
        let mut rig = Rig::new(Mode::Polygon);
        rig.activate(Tool::Bevel);
        let (at, dir) = bevel_handle(&rig, 1);
        rig.drag(at, dir * -20.);
        assert_eq!(counts(&rig), ONE);
        if on_handle {
            let (at, dir) = bevel_handle(&rig, 1);
            rig.drag_with(at, dir * -10., Modifiers::SHIFT);
        } else {
            let corner = rig.corner();
            rig.drag_with(corner, vec2(-30., 0.), Modifiers::SHIFT);
        }
        assert_eq!(counts(&rig), TWO, "on handle {on_handle}: {}", rig.a.status);
        assert_ne!(rig.params().inset, 0.);
    }
}

/// The centre of face 4 (points 5, 6, 10, 9) as the scene shows it now.
fn face_4_center(rig: &Rig) -> DVec3 {
    let mesh = &rig.a.editor.scene.active().unwrap().mesh;
    [5, 6, 10, 9]
        .iter()
        .map(|&v| mesh.vertices[v])
        .sum::<DVec3>()
        / 4.
}

/// C-AUTO (AC-RULES v6, GitHub #39): with no Action Center every press
/// off the handle moves the Move widget to the press, beside the model, on
/// an unselected polygon and on the selected one alike, and the drag that
/// follows moves the selection from there. (It replaces VAC-Q02, where a
/// press on the model left the widget and one on the selection brought it
/// back.) The other Action Centers are in `ac_press_tests.rs`.
#[test]
fn every_press_moves_the_move_widget_to_the_press() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Move);
    let r = rig.a.viewport_rect;
    let at_selection = |rig: &Rig| (rig.a.transform_handle_center() - face_4_center(rig)).length();
    assert!(at_selection(&rig) < 1e-9);
    // Beside the model.
    rig.drag(rig.corner(), vec2(30., 0.));
    assert!(
        at_selection(&rig) > 0.5,
        "the widget stayed on the selection"
    );
    // On an unselected polygon (face 0), then on the selected one.
    for target in [DVec3::new(0.5, 0.5, 0.), face_4_center(&rig)] {
        let at = rig.a.camera.project(target, r).unwrap().0;
        assert_eq!(rig.a.handle_hit(at, r), None);
        rig.drag(at, vec2(0., 0.));
        let widget = rig.a.transform_handle_center();
        // The placed centre is stored on the 5 mm step (RBQ-3, step 7).
        let target = operandi_core::on_placed_step(target);
        assert!((widget - target).length() < 1e-4, "{widget} at {target}");
    }
    // The drag in the same press still moves the selection.
    let moved = face_4_center(&rig);
    let on_face = rig
        .a
        .camera
        .project(moved + DVec3::new(0.3, 0.3, 0.), r)
        .unwrap()
        .0;
    assert_eq!(rig.a.handle_hit(on_face, r), None);
    rig.drag(on_face, vec2(0., -40.));
    assert!(face_4_center(&rig).y > moved.y + 0.01);
}

/// DT-Q10 (measured): a fresh Extrude's first left drag, away from the
/// handles, makes the extrusion and moves it 1:1 with the pointer in the
/// view plane; a click alone changes nothing (UIC-77).
#[test]
fn fresh_extrude_first_left_drag_moves_the_extrusion() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Extrude);
    let corner = rig.corner();
    rig.drag(corner, vec2(100., 0.));
    assert_eq!(counts(&rig), ONE, "{}", rig.a.status);
    let r = rig.a.viewport_rect;
    let per_px = rig.a.camera.distance / (r.height() as f64 * 0.9);
    let x = rig.params().extent.x;
    assert!((x - 100. * per_px).abs() < 1e-6, "{x} vs {}", 100. * per_px);

    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::Extrude);
    let before = counts(&rig);
    rig.drag(corner, vec2(0., 0.));
    assert_eq!(counts(&rig), before, "{}", rig.a.status);
    assert_eq!(rig.params().extent, DVec3::ZERO);
}

#[test]
fn poly_haul_shift_click_keeps_the_extrusion_and_starts_on_its_caps() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.activate(Tool::PolyHaul);
    let mut params = rig.params();
    params.poly_haul_mode = operandi_core::PolyHaulMode::Extrude;
    rig.a.run(Command::Preview(params));
    let before = rig.a.editor.scene.clone();
    let click = |rig: &mut Rig| {
        let corner = rig.corner();
        rig.frame(vec![Event::PointerMoved(corner)]);
        rig.frame(vec![pointer(corner, true, Modifiers::SHIFT)]);
        rig.frame(vec![pointer(corner, false, Modifiers::SHIFT)]);
    };
    click(&mut rig);
    assert!(rig.a.editor.history.undo.is_empty());
    rig.drag(rig.corner(), vec2(0., -40.));
    let first = rig.a.editor.scene.clone();
    let cap = first.selection.faces[0] as usize;
    let first_cap = first.active().unwrap().mesh.center(cap);
    assert!(first_cap.z > 0.);
    assert_eq!(first.active().unwrap().mesh.faces.len(), 13);

    click(&mut rig);

    assert_eq!(rig.a.editor.scene, first);
    assert_eq!(rig.a.editor.history.undo.len(), 1);
    let live = rig.a.editor.session.live.as_ref().unwrap();
    assert_eq!(live.base, first);
    assert_eq!(live.params.poly_haul_offset, 0.);
    assert_eq!(
        live.params.poly_haul_mode,
        operandi_core::PolyHaulMode::Extrude
    );
    rig.drag(rig.corner(), vec2(0., -40.));
    let second = &rig.a.editor.scene.active().unwrap().mesh;
    assert_eq!(second.faces.len(), 17);
    assert!(second.center(cap).z > first_cap.z);
    rig.a.run(Command::Cancel);
    assert_eq!(rig.a.editor.scene, first);
    rig.a.run(Command::Undo);
    assert_eq!(rig.a.editor.scene, before);
}

/// Jason, 2026-12-14: with Spike just picked, a plain left/right drag
/// spikes the selected polygon straight away (no click first), right
/// raises the point and the press is one undo step. Since the mouse-down
/// rule (2026-12-15) the press itself spikes, so an up/down drag spikes
/// too, with the panel's Strength.
#[test]
fn spike_fresh_sideways_drag_spikes_without_a_click() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.run(Command::ArmSpike);
    rig.frame(vec![]);
    let source = rig.a.editor.scene.active().unwrap().mesh.clone();

    // The mouse-down rule (the maintainer, 2026-12-15, #1475): the press
    // spikes at once with the panel's Strength; up/down changes nothing
    // more.
    rig.drag(rig.corner(), vec2(0., -60.));
    let pressed = rig.a.editor.scene.active().unwrap().mesh.clone();
    assert_eq!(
        pressed.faces.len(),
        source.faces.len() + 3,
        "{}",
        rig.a.status
    );
    assert_eq!(rig.a.editor.history.undo.len(), 1, "one press, one step");

    // A right drag reshapes that spike: the point rises, still one step.
    rig.drag(rig.corner(), vec2(60., 0.));
    let mesh = rig.a.editor.scene.active().unwrap().mesh.clone();
    assert_eq!(mesh.faces.len(), source.faces.len() + 3, "{}", rig.a.status);
    assert_eq!(mesh.vertices.len(), source.vertices.len() + 1);
    let apex = *mesh.vertices.last().unwrap();
    assert!(
        apex.z > pressed.vertices.last().unwrap().z,
        "right raises the point: {apex}"
    );
    assert_eq!(rig.a.editor.history.undo.len(), 1);

    // The release wasn't a click: nothing was spiked twice.
    assert_eq!(rig.a.editor.scene.selection.faces.len(), 4);

    // A second drag reshapes the same result, still one step; left lowers.
    rig.drag(rig.corner(), vec2(-30., 0.));
    let mesh = rig.a.editor.scene.active().unwrap().mesh.clone();
    assert_eq!(mesh.faces.len(), source.faces.len() + 3);
    let lower = *mesh.vertices.last().unwrap();
    assert!(lower.z < apex.z, "{lower} vs {apex}");
    assert_eq!(rig.a.editor.history.undo.len(), 1);

    // One undo brings the quad back.
    rig.a.run(Command::Undo);
    assert_eq!(rig.a.editor.scene.active().unwrap().mesh, source);
}

/// DF-01: with Vertical Drag Boost 1.5, the same up drag shifts the bevel
/// 1.5 times as far as with an even feel.
#[test]
fn df01_vertical_boost_scales_the_up_drag() {
    let shift_after_up = |gain: f32| {
        let mut rig = Rig::new(Mode::Polygon);
        rig.a.handle_preferences.vertical_drag_gain = gain;
        rig.activate(Tool::Bevel);
        let corner = rig.corner();
        let base = rig.params().shift;
        rig.drag(corner, vec2(0., -60.));
        rig.params().shift - base
    };
    let (even, boosted) = (shift_after_up(1.), shift_after_up(1.5));
    assert!(even > 0.);
    assert!((boosted / even - 1.5).abs() < 1e-6, "{boosted} vs {even}");
}

/// DF-02: a sideways Bevel drag that wobbles 10 px up stays a pure Inset
/// drag under a 12 px Slip Tolerance; with none, the wobble shifts it.
#[test]
fn df02_slip_tolerance_ignores_a_small_wobble() {
    let shift_after_wobble = |slip: f32| {
        let mut rig = Rig::new(Mode::Polygon);
        rig.a.handle_preferences.drag_slip_px = slip;
        rig.activate(Tool::Bevel);
        let corner = rig.corner();
        let base = rig.params();
        drag_path(
            &mut rig,
            corner,
            &[vec2(20., 0.), vec2(50., -6.), vec2(80., -10.)],
        );
        let after = rig.params();
        assert!(after.inset > base.inset, "the sideways drag insets");
        after.shift - base.shift
    };
    assert_eq!(shift_after_wobble(12.), 0.);
    assert!(shift_after_wobble(0.) > 0.);
}

/// DF-02: past the tolerance the other direction counts from there, so a
/// real diagonal still changes both values.
#[test]
fn df02_a_real_diagonal_still_drives_both_values() {
    let mut rig = Rig::new(Mode::Polygon);
    rig.a.handle_preferences.drag_slip_px = 12.;
    rig.activate(Tool::Bevel);
    let corner = rig.corner();
    let base = rig.params();
    drag_path(&mut rig, corner, &[vec2(20., -2.), vec2(80., -50.)]);
    let after = rig.params();
    assert!(after.inset > base.inset);
    assert!(after.shift > base.shift);
}
