//! Poly Haul drags per mode (spec poly-haul-modes-2026-11-06; by hand
//! 2026-12-22, MOUSE-RESULTS PH to PH4, #1932). Every mode acts on the
//! element under the pointer when the drag starts, whatever is selected. Up
//! drives Offset, Extrude and Bevel of an edge or point, up being the way the
//! surface faces on screen; right drives Scale
//! and Bevel of a polygon. Drag gains are provisional.
use crate::*;
use operandi_core::{HaulTarget, PolyHaulMode};

/// Right presses that moved less than this (points) are clicks.
const CLICK_SLOP: f32 = 3.;

/// What a Poly Haul drag started on.
#[derive(Clone)]
pub(crate) struct HaulDrag {
    pub mode: PolyHaulMode,
    pub start_offset: f64,
    pub target: HaulTarget,
    /// The picked element's place (world), for Tear's and Slide's drag plane.
    pub through: DVec3,
    /// Offset, Extrude, the handle, and Bevel on an edge or point: the way on
    /// screen that raises the surface there (x right, y up), 1 long.
    pub raise: glam::DVec2,
    /// Offset and Extrude: how deep the sides end, where the haul stops.
    pub end: Option<f64>,
    /// Bevel by the handle on the polygon: its Shift at the press.
    pub raises: Option<f64>,
    /// Add Loop: where the edge was clicked, 0..1 along it.
    pub clicked: f64,
    /// Add Loop: 1 when dragging right goes along the edge, else -1.
    pub along: f64,
    pub camera: Camera,
    /// A right press: nothing happens until it moves.
    pub waits: bool,
}

impl HaulDrag {
    /// Add Loop's place after a drag that far right, as a share of the edge.
    fn loop_at(&self, right: f64) -> operandi_core::HaulAmount {
        operandi_core::HaulAmount {
            position: (self.clicked + right * self.along).clamp(0., 1.),
            ..Default::default()
        }
    }
}

/// What a left drag in `mode` does with these keys held: Shift alone turns
/// Offset into Extrude, and no other key changes anything. `None` with a key
/// that isn't Poly Haul's.
pub(crate) fn mode_with_keys(mode: PolyHaulMode, keys: Modifiers) -> Option<PolyHaulMode> {
    if keys.alt || keys.mac_cmd {
        return None;
    }
    // Not `shift_only()`: on the Mac that lets the Ctrl key through.
    let extrudes = mode == PolyHaulMode::Offset && keys.shift && !keys.ctrl && !keys.command;
    Some(if extrudes {
        PolyHaulMode::Extrude
    } else {
        mode
    })
}

/// How far along its normal a polygon is looked at to see which way it
/// faces on screen.
const NORMAL_STEP: f64 = 1e-3;
/// Bevel's height, and its amount on an edge or point, grow this much slower
/// than the pointer moves.
const SMALL_BEVEL: f64 = 1. / 3.;

/// How much Scale grows, and how much of the way across a polygon Split's cut
/// and along an edge Add Loop's loop move, for each point the pointer goes sideways: 20 % for 60, at any zoom.
const SIDEWAYS_GAIN: f64 = 1. / 300.;

/// The normal of the plane Tear and Slide follow the pointer on: the world's
/// X/Y plane, however the Perspective view is turned, and the view's own plane
/// in the others. So both follow the pointer in Top and Right too, a deliberate
/// difference from the reference (the maintainer, 2027-01-02).
fn haul_plane(camera: &Camera) -> DVec3 {
    match camera.view {
        View::Perspective | View::Front | View::Back => DVec3::Z,
        _ => camera.basis().3,
    }
}

/// A surface's direction shorter than this on screen (of 1) points at the view
/// or away from it: no way on screen raises it.
const FACES_VIEW: f64 = 1e-3;

/// The way on screen that the world direction `normal` points (x right, y up),
/// 1 long.
pub(crate) fn raises_on_screen(camera: &Camera, normal: DVec3) -> Option<glam::DVec2> {
    let (_, right, up, _) = camera.basis();
    let shown = glam::dvec2(normal.dot(right), normal.dot(up));
    (shown.length() > FACES_VIEW * normal.length()).then(|| shown.normalize())
}

/// Snap at Edge End holds a haul this near the end of the sides, in points of
/// drag. Measured between 23 and 25 in one view (whole tool, Offset 5).
const SNAP_AT_END: f64 = 24.;

/// Add Loop: an edge whose ends are this much nearer side by side than one
/// above the other stands upright on screen.
const UPRIGHT: f32 = 0.1;

/// Which side of a polygon shows on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Facing {
    Front,
    Back,
}

/// A drag this near a polygon's side (radians) runs along it.
const ALONG_SIDE: f64 = 1e-3;

/// Whether going `by` from `corner` of the polygon drawn at `shown` leads into
/// it, and if so which side of it shows.
fn heads_into(shown: &[Pos2], corner: usize, by: Vec2) -> Option<Facing> {
    use std::f64::consts::TAU;
    let n = shown.len();
    let area: f32 = (0..n)
        .map(|i| {
            let (p, q) = (shown[i] - shown[corner], shown[(i + 1) % n] - shown[corner]);
            p.x * q.y - q.x * p.y
        })
        .sum();
    // Screen y runs down, so a polygon seen from the front turns negative.
    let (turn, facing) = if area < 0. {
        (-1., Facing::Front)
    } else {
        (1., Facing::Back)
    };
    let angle = |v: Vec2| f64::from(v.y).atan2(f64::from(v.x));
    let first = angle(shown[(corner + 1) % n] - shown[corner]);
    // From the side after the corner round through the polygon to the other.
    let round = |v: Vec2| ((angle(v) - first) * turn).rem_euclid(TAU);
    let inside = round(shown[(corner + n - 1) % n] - shown[corner]);
    let way = round(by);
    let leads = way <= inside + ALONG_SIDE || way >= TAU - ALONG_SIDE;
    (area != 0. && by != Vec2::ZERO && leads).then_some(facing)
}

/// Steps in a point that a drag's length is told apart by, finer than any
/// screen's pixels.
const STEPS_IN_A_POINT: f64 = 256.;

/// How far the pointer went from `a` to `b` (points). Places on screen are
/// rounded, a little differently from one to the next. Without the steps, two
/// equal drags in different places would haul by amounts that differ a hair.
fn travel(a: f32, b: f32) -> f64 {
    ((f64::from(b) - f64::from(a)) * STEPS_IN_A_POINT).round() / STEPS_IN_A_POINT
}

/// What a mode's drag starts on, for its message.
fn takes(mode: PolyHaulMode) -> &'static str {
    match mode {
        PolyHaulMode::Offset | PolyHaulMode::Extrude => "a polygon",
        PolyHaulMode::Scale => "a polygon or an edge",
        PolyHaulMode::AddLoop => "an edge",
        PolyHaulMode::Split => "a polygon, one of its edges or one of its corners",
        PolyHaulMode::Tear | PolyHaulMode::Slide => "a point or an edge",
        PolyHaulMode::Bevel | PolyHaulMode::Remove => "a point, an edge or a polygon",
    }
}

/// The panel's line on where to drag.
pub(crate) fn hint(mode: PolyHaulMode) -> &'static str {
    use PolyHaulMode as M;
    match mode {
        M::Offset | M::Extrude => {
            "Drag a polygon the way it faces, or back in. Off the mesh: hauls the selected polygons."
        }
        M::Scale => {
            "Drag a polygon or an edge left or right. Off the mesh: scales the selected polygons."
        }
        M::Bevel => {
            "Drag a polygon right to inset it or left to outset it, then the arrow on it for its height. Drag an edge or point the way it faces."
        }
        M::Split => {
            "Click a polygon, or drag left or right on it. Or click two of its corners, or an edge and then the polygon."
        }
        M::AddLoop => "Click an edge, or drag left or right on it.",
        M::Remove => "Click a point, an edge or a polygon.",
        M::Tear | M::Slide => "Drag a point or an edge.",
    }
}

impl Operandi {
    /// A right or middle press with Poly Haul: right drags as left does, and
    /// middle cuts the polygon there in half. `None` where middle does nothing:
    /// in Remove, and in Tear and Slide away from a point.
    pub(crate) fn poly_haul_button_press(
        &mut self,
        button: PointerButton,
        pos: Pos2,
        r: Rect,
    ) -> Option<input::GestureKind> {
        use PolyHaulMode as M;
        let live = self.editor.session.live.clone();
        let l = live.filter(|l| l.tool == Tool::PolyHaul)?;
        let mode = l.params.poly_haul_mode;
        if button == PointerButton::Middle && mode != M::Split {
            let cuts = match mode {
                M::Remove | M::AddLoop => false,
                M::Tear | M::Slide => self.pick_vertex(pos, r).is_some(),
                _ => true,
            };
            return cuts.then(|| self.poly_haul_cut(&l, pos, r));
        }
        let waits = button == PointerButton::Secondary;
        Some(self.begin_poly_haul(&l, mode, pos, r, waits))
    }

    /// The polygon at `pos` cut in half, however far the press is dragged.
    fn poly_haul_cut(&mut self, l: &Live, pos: Pos2, r: Rect) -> input::GestureKind {
        if !self.keep_last_haul(l) {
            return input::GestureKind::Blocked;
        }
        // As Offset: the polygon, even at its edges and corners.
        match self.haul_target(PolyHaulMode::Offset, pos, r) {
            Some((target, through)) => {
                let drag = HaulDrag {
                    mode: PolyHaulMode::Split,
                    start_offset: 0.,
                    target,
                    through,
                    raise: glam::DVec2::Y,
                    end: None,
                    raises: None,
                    clicked: 0.5,
                    along: 1.,
                    camera: self.camera.clone(),
                    waits: false,
                };
                self.preview_haul(&drag, Default::default());
            }
            None => self.status = "Poly Haul: middle-click a polygon to cut it in half".into(),
        }
        input::GestureKind::Blocked
    }

    /// Each new press works on the last haul's result (UIC-78, #1932). Until
    /// then that one stays editable. False when it can't be kept.
    pub(crate) fn keep_last_haul(&mut self, l: &Live) -> bool {
        !l.applied || l.base == self.editor.scene || self.run_ok(Command::Continue)
    }

    /// A press that hauls as `mode`. With `waits` nothing happens before the
    /// pointer moves.
    pub(crate) fn begin_poly_haul(
        &mut self,
        l: &Live,
        mode: PolyHaulMode,
        pos: Pos2,
        r: Rect,
        waits: bool,
    ) -> input::GestureKind {
        if !self.keep_last_haul(l) {
            return input::GestureKind::Blocked;
        }
        let Some(l) = self.editor.session.live.as_ref() else {
            return input::GestureKind::Blocked;
        };
        // Split: a corner or edge already clicked waits for the second click.
        let first = (
            l.params.poly_haul_target,
            l.params.poly_haul_amount.position,
        );
        let under = self.haul_target(mode, pos, r);
        let off_mesh = under.is_none();
        let (target, through) = under.unwrap_or_default();
        let mut drag = HaulDrag {
            mode,
            // A typed Offset is replaced, as every amount is.
            start_offset: 0.,
            target,
            through,
            raise: glam::DVec2::Y,
            end: None,
            raises: None,
            clicked: 0.5,
            along: 1.,
            camera: self.camera.clone(),
            waits,
        };
        // A drag that starts off the mesh hauls the selection (DRAG-Q01);
        // the reference does nothing there (PH3 4).
        let selected = !l.base.selection.faces.is_empty();
        let hauls_selection = off_mesh && mode.uses_selection() && selected;
        if target == HaulTarget::None && !hauls_selection {
            self.status = format!("Poly Haul: start the drag on {}", takes(mode));
            return input::GestureKind::Blocked;
        }
        match (mode, target) {
            (PolyHaulMode::Remove, _) if !waits => {
                self.preview_haul(&drag, Default::default());
                return input::GestureKind::Blocked;
            }
            (PolyHaulMode::AddLoop, HaulTarget::Edge(a, b)) => {
                if let Some((x, _, along)) = self.pick_edge_parameter(pos, r) {
                    drag.clicked = if x == a { along } else { 1. - along };
                }
                drag.along = self.edge_runs(a, b, r);
                if !waits {
                    self.preview_haul(&drag, drag.loop_at(0.));
                }
            }
            (PolyHaulMode::Split, _) => {
                if !self.split_press(&mut drag, first, pos, r) {
                    return input::GestureKind::Blocked;
                }
            }
            (PolyHaulMode::Offset | PolyHaulMode::Extrude, HaulTarget::Polygon(f)) => {
                drag.raise = self.haul_raise(f, r);
                drag.end = (self.editor.scene.active())
                    .and_then(|item| operandi_core::haul_side_end(&item.mesh, f));
            }
            (PolyHaulMode::Bevel, HaulTarget::Edge(..) | HaulTarget::Point { .. }) => {
                let normal = self.haul_normal(target);
                let way = normal.and_then(|n| raises_on_screen(&self.camera, n));
                drag.raise = way.unwrap_or(glam::DVec2::Y);
            }
            _ => {}
        }
        input::GestureKind::PolyHaul(Box::new(drag))
    }

    /// A press in Split, after one on `first` at `position` along it. True when
    /// a drag goes on moving the cut.
    fn split_press(
        &mut self,
        drag: &mut HaulDrag,
        (first, position): (HaulTarget, f64),
        pos: Pos2,
        r: Rect,
    ) -> bool {
        let mesh = self.editor.scene.active().map(|item| &item.mesh);
        let at = |position| operandi_core::HaulAmount {
            position,
            ..Default::default()
        };
        match (first, drag.target) {
            (_, HaulTarget::Point { point, .. }) => {
                let first = match first {
                    HaulTarget::Point { point, .. } => Some(point),
                    _ => None,
                };
                self.split_corner_press(drag, first, point);
                false
            }
            (_, HaulTarget::Edge(..)) => {
                if let Some((a, b, along)) = self.pick_edge_parameter(pos, r) {
                    drag.target = HaulTarget::Edge(a, b);
                    self.preview_haul(drag, at(along));
                }
                self.status =
                    "Poly Haul: now click a polygon beside that edge to cut it from there".into();
                false
            }
            (HaulTarget::Edge(a, b), HaulTarget::Polygon(polygon))
                if mesh.is_some_and(|m| {
                    operandi_core::side_to_split(m, polygon, (a, b)).is_some()
                }) =>
            {
                let side = (a, b);
                drag.target = HaulTarget::SideThenPolygon { side, polygon };
                self.preview_haul(drag, at(position));
                false
            }
            // A press alone cuts halfway (PH).
            _ => {
                if !drag.waits {
                    self.preview_haul(drag, Default::default());
                }
                true
            }
        }
    }

    /// A press on a corner in Split: the second of two corners of one polygon
    /// joins them; any other is the first of a new pair.
    fn split_corner_press(&mut self, drag: &mut HaulDrag, first: Option<u32>, point: u32) {
        let mesh = self.editor.scene.active().map(|item| &item.mesh);
        let joins = |first: &u32| {
            mesh.is_some_and(|m| operandi_core::polygon_between(m, *first, point).is_some())
        };
        let pair = first.filter(joins);
        if let Some(first) = pair {
            drag.target = HaulTarget::Points(first, point);
        }
        self.preview_haul(drag, Default::default());
        if pair.is_none() {
            self.status =
                "Poly Haul: now click another corner of the same polygon to join them".into();
        }
    }

    /// Which way dragging right goes on the edge from `a` to `b`: 1 towards `b`,
    /// -1 towards `a`. On an upright edge, towards its lower end.
    fn edge_runs(&self, a: u32, b: u32, r: Rect) -> f64 {
        let shown = || {
            let item = self.editor.scene.active()?;
            let world = self.editor.scene.world_matrix(item.id).ok()?;
            let at = |v: u32| {
                let p = world.transform_point3(item.mesh.vertices[v as usize]);
                Some(self.camera.project(p, r)?.0)
            };
            let way = at(b)? - at(a)?;
            let upright = way.x.abs() < way.y.abs() * UPRIGHT;
            Some(if upright { way.y < 0. } else { way.x < 0. })
        };
        if shown() == Some(true) { -1. } else { 1. }
    }

    /// The direction of the surface at `target`, in the world: the mean of the
    /// polygons' that meet there.
    fn haul_normal(&self, target: HaulTarget) -> Option<DVec3> {
        let item = self.editor.scene.active()?;
        let mesh = &item.mesh;
        let meets = |f: usize| {
            let ring = &mesh.faces[f].vertices;
            match target {
                HaulTarget::Polygon(g) => g as usize == f,
                HaulTarget::Edge(a, b) => ring.contains(&a) && ring.contains(&b),
                HaulTarget::Point { point, .. } => ring.contains(&point),
                _ => false,
            }
        };
        let normal = (0..mesh.faces.len())
            .filter(|&f| !mesh.is_polyline(f) && meets(f))
            .map(|f| mesh.normal(f).normalize_or_zero())
            .sum::<DVec3>();
        let world = self.editor.scene.world_matrix(item.id).ok()?;
        let turn = glam::DMat3::from_mat4(world).inverse().transpose();
        (turn * normal).try_normalize()
    }

    /// The way on screen that raises polygon `f`, so that it follows the drag.
    /// Up or down where it faces the view (PH3 1).
    fn haul_raise(&self, f: u32, r: Rect) -> glam::DVec2 {
        let normal = self.haul_normal(HaulTarget::Polygon(f));
        if let Some(way) = normal.and_then(|n| raises_on_screen(&self.camera, n)) {
            return way;
        }
        let shown = || {
            let item = self.editor.scene.active()?;
            let world = self.editor.scene.world_matrix(item.id).ok()?;
            let centre = item.mesh.center(f as usize);
            let step = item.mesh.normal(f as usize).normalize_or_zero() * NORMAL_STEP;
            let at = |p| self.camera.project(world.transform_point3(p), r);
            Some(at(centre + step)?.0.y - at(centre)?.0.y)
        };
        if shown().is_some_and(|down| down > 0.) {
            glam::DVec2::NEG_Y
        } else {
            glam::DVec2::Y
        }
    }

    /// The element under the pointer that `mode` hauls, and where it is in
    /// the world. The selection and the selection mode make no difference
    /// (PH2 1 and 6); a point wins over an edge, and an edge over a polygon.
    /// `None` off the mesh; no target where `mode` does nothing with what is
    /// there.
    fn haul_target(&self, mode: PolyHaulMode, pos: Pos2, r: Rect) -> Option<(HaulTarget, DVec3)> {
        use PolyHaulMode as M;
        let nothing = Some((HaulTarget::None, DVec3::ZERO));
        let item = self.editor.scene.active()?;
        let world = self.editor.scene.world_matrix(item.id).ok()?;
        let mesh = &item.mesh;
        let at = |v: u32| world.transform_point3(mesh.vertices[v as usize]);
        let face = self
            .pick_surface()
            .pick_in(
                &self.camera,
                pos,
                r,
                crate::picking::limit(&self.pick_only()),
            )
            .filter(|h| h.0 == item.id)
            .map(|h| h.1);
        let polygon = |f: u32| {
            (
                HaulTarget::Polygon(f),
                world.transform_point3(mesh.center(f as usize)),
            )
        };
        // Offset and Extrude always take the polygon there, even right at
        // an edge or point (PH).
        if matches!(mode, M::Offset | M::Extrude) {
            return face.map(polygon);
        }
        if let Some(point) = self.pick_vertex(pos, r) {
            // The one under the pointer when it has the point, else the
            // first that does. Tear's then goes by the way of the drag.
            let has = |f: &u32| mesh.faces[*f as usize].vertices.contains(&point);
            let first = || (0..mesh.faces.len() as u32).find(has);
            return match face.filter(has).or_else(first) {
                // Scale does nothing on a point (PH), and Add Loop takes edges.
                Some(polygon) if !matches!(mode, M::Scale | M::AddLoop) => {
                    Some((HaulTarget::Point { point, polygon }, at(point)))
                }
                _ => nothing,
            };
        }
        if let Some((a, b, _)) = self.pick_edge_parameter(pos, r) {
            let middle = (at(a) + at(b)) / 2.;
            // Tear loosens the polygon that runs a→b: the one under the
            // pointer.
            let backwards = mode == M::Tear
                && face.is_some_and(|f| {
                    let ring = &mesh.faces[f as usize].vertices;
                    (0..ring.len()).any(|i| (ring[i], ring[(i + 1) % ring.len()]) == (b, a))
                });
            let (a, b) = if backwards { (b, a) } else { (a, b) };
            return Some((HaulTarget::Edge(a, b), middle));
        }
        match face? {
            // Tear and Slide do nothing on a polygon (PH2 4).
            f if matches!(mode, M::Bevel | M::Scale | M::Remove | M::Split) => Some(polygon(f)),
            _ => nothing,
        }
    }

    /// One frame of a Poly Haul drag.
    pub(crate) fn poly_haul_drag(&mut self, drag: &HaulDrag, start: Pos2, pos: Pos2, r: Rect) {
        let started = |l: &Live| match (l.params.poly_haul_target, drag.target) {
            // The polygon changes with the way the drag goes.
            (HaulTarget::Point { point: a, .. }, HaulTarget::Point { point: b, .. }) => a == b,
            (now, pressed) => now == pressed,
        };
        if drag.waits
            && start.distance(pos) < CLICK_SLOP
            && !self.editor.session.live.as_ref().is_some_and(started)
        {
            return;
        }
        let gain = self.camera.distance / (r.height() as f64 * 0.9);
        let mut amount = self
            .editor
            .session
            .live
            .as_ref()
            .map(|l| l.params.poly_haul_amount)
            .unwrap_or_default();
        let mut offset = drag.start_offset;
        let (right, up) = (travel(start.x, pos.x), travel(pos.y, start.y));
        let raised = glam::dvec2(right, up).dot(drag.raise);
        match drag.mode {
            // The way its normal points on screen pulls out, the other pushes
            // in, and sideways does nothing.
            PolyHaulMode::Offset | PolyHaulMode::Extrude => {
                offset += raised * gain;
                let snaps = |l: &Live| l.params.poly_haul_options.snap_at_end;
                let snaps = self.editor.session.live.as_ref().is_some_and(snaps);
                if let Some(end) = drag.end.filter(|_| snaps)
                    && offset < 0.
                    && -offset > end - SNAP_AT_END * gain
                {
                    offset = -end;
                }
            }
            PolyHaulMode::Bevel => {
                if let Some(shift) = drag.raises {
                    // The inset stays.
                    amount.shift = shift + raised * SMALL_BEVEL * gain;
                } else if matches!(drag.target, HaulTarget::Polygon(_)) {
                    // Right goes in, left goes out.
                    (amount.inset, amount.shift) = (right * gain, 0.);
                } else {
                    amount.inset = (raised * SMALL_BEVEL * gain).max(0.);
                }
            }
            // Right grows, left shrinks.
            PolyHaulMode::Scale => amount.scale = (1. + right * SIDEWAYS_GAIN).max(0.),
            PolyHaulMode::Split => {
                // Only sideways moves the cut (PH4).
                let half = operandi_core::HaulAmount::default().position;
                let moved = right * SIDEWAYS_GAIN;
                amount.position = (half + moved).clamp(0., 1.);
            }
            PolyHaulMode::AddLoop => {
                amount = drag.loop_at(right * SIDEWAYS_GAIN);
            }
            PolyHaulMode::Tear | PolyHaulMode::Slide => {
                let normal = haul_plane(&drag.camera);
                let at = |p| Self::sketch_plane_point(&drag.camera, r, p, drag.through, normal);
                if let (Some(a), Some(b)) = (at(start), at(pos)) {
                    amount.vector = b - a;
                }
            }
            // A left press removed it already; a right one does when it moves.
            PolyHaulMode::Remove if !drag.waits => return,
            PolyHaulMode::Remove => {}
        }
        let mut drag = drag.clone();
        drag.start_offset = offset;
        let duplicates = || {
            let live = self.editor.session.live.as_ref();
            live.is_some_and(|l| l.params.poly_haul_options.duplicate)
        };
        // Tear loosens the polygon the drag heads into, and a duplicated point
        // cuts it.
        let takes_one = match drag.mode {
            PolyHaulMode::Tear => true,
            PolyHaulMode::Slide => duplicates(),
            _ => false,
        };
        if let (true, HaulTarget::Point { point, polygon }) = (takes_one, drag.target) {
            let way = self.polygon_towards(&drag.camera, (point, polygon), pos - start, r);
            let polygon = way.unwrap_or(polygon);
            drag.target = HaulTarget::Point { point, polygon };
        }
        self.preview_haul(&drag, amount);
    }

    /// The polygon round `point` that a drag `by` heads into, as seen on screen
    /// (whole tool, Tear 1a). `pressed`, the one under the press, where the drag
    /// runs along its side, and `None` where no polygon lies that way.
    fn polygon_towards(
        &self,
        camera: &Camera,
        (point, pressed): (u32, u32),
        by: Vec2,
        r: Rect,
    ) -> Option<u32> {
        // The mesh before this drag: the one on screen is torn already.
        let base = &self.editor.session.live.as_ref()?.base;
        let item = base.active()?;
        let world = base.world_matrix(item.id).ok()?;
        let round = (0..item.mesh.faces.len() as u32).filter(|&f| {
            let ring = &item.mesh.faces[f as usize].vertices;
            !item.mesh.is_polyline(f as usize) && ring.contains(&point)
        });
        let (mut front, mut back) = (Vec::new(), Vec::new());
        for f in round {
            let ring = &item.mesh.faces[f as usize].vertices;
            let shown = ring.iter().map(|&v| {
                let p = world.transform_point3(item.mesh.vertices[v as usize]);
                camera.project(p, r).map(|(at, _)| at)
            });
            // A polygon partly behind the camera isn't looked at.
            let Some(shown) = shown.collect::<Option<Vec<Pos2>>>() else {
                continue;
            };
            let corner = ring.iter().position(|&v| v == point)?;
            match heads_into(&shown, corner, by) {
                Some(Facing::Front) => front.push(f),
                Some(Facing::Back) => back.push(f),
                None => {}
            }
        }
        // At the mesh's silhouette one behind can lie the same way.
        let there = if front.is_empty() { back } else { front };
        let keeps = there.contains(&pressed).then_some(pressed);
        keeps.or(there.first().copied())
    }

    fn preview_haul(&mut self, drag: &HaulDrag, amount: operandi_core::HaulAmount) {
        let Some(live) = self
            .editor
            .session
            .live
            .as_ref()
            .filter(|l| l.tool == Tool::PolyHaul)
        else {
            return;
        };
        let mut params = live.params.clone();
        params.poly_haul_offset = drag.start_offset;
        params.poly_haul_once = (drag.mode != params.poly_haul_mode).then_some(drag.mode);
        params.poly_haul_target = drag.target;
        params.poly_haul_amount = amount;
        if params != live.params {
            self.run(Command::Preview(params));
            self.clear_fields();
        }
    }
}
