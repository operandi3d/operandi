//! Poly Haul's arrow (whole tool, Bevel 2 and section 5): on a polygon Bevel
//! just inset it sets the height, and with Select Through on it stands on the
//! selected polygons and hauls them all. Select Through also lets a press on
//! the mesh pick something else without leaving the tool.
use super::pointer_press::Press;
use super::*;
use crate::poly_haul_drag::HaulDrag;
use operandi_core::{HaulTarget, PolyHaulMode};

/// The arrow's length on screen, and where it starts: a press nearer to the
/// polygon's middle than that is a press on the polygon.
const ARROW: f32 = 84.;
const START: f32 = 16. / ARROW;

/// Where the arrow stands.
struct Stand {
    target: HaulTarget,
    center: DVec3,
    normal: DVec3,
}

impl Operandi {
    /// What the arrow hauls and where it stands, in the world.
    fn poly_haul_stand(&self) -> Option<Stand> {
        let live = self.editor.session.live.as_ref()?;
        if live.tool != Tool::PolyHaul {
            return None;
        }
        let p = &live.params;
        let scene = &self.editor.scene;
        let selected = || scene.selection.faces.to_vec();
        let hauled = live.applied && live.base != *scene;
        let beveled = match p.poly_haul_target {
            HaulTarget::Polygon(f) => vec![f],
            HaulTarget::Selection => selected(),
            _ => Vec::new(),
        };
        let bevels = p.haul_mode() == PolyHaulMode::Bevel && hauled && !beveled.is_empty();
        let (target, faces) = if bevels {
            (p.poly_haul_target, beveled)
        } else if self.selection_preferences.select_through
            && matches!(
                p.poly_haul_mode,
                PolyHaulMode::Offset | PolyHaulMode::Extrude | PolyHaulMode::Bevel
            )
        {
            (HaulTarget::Selection, selected())
        } else {
            return None;
        };
        let item = scene.active()?;
        let mesh = &item.mesh;
        if faces.is_empty() || faces.iter().any(|&f| f as usize >= mesh.faces.len()) {
            return None;
        }
        let normal = (faces.iter().map(|&f| mesh.normal(f as usize))).sum::<DVec3>();
        let center = (faces.iter().map(|&f| mesh.center(f as usize))).sum::<DVec3>();
        let world = scene.world_matrix(item.id).ok()?;
        let turn = glam::DMat3::from_mat4(world).inverse().transpose();
        Some(Stand {
            target,
            center: world.transform_point3(center / faces.len() as f64),
            normal: (turn * normal).try_normalize()?,
        })
    }

    /// The arrow, as the tools' handles are listed.
    pub(super) fn poly_haul_handles(&self, r: Rect) -> Vec<(usize, Pos2, Pos2, String)> {
        let arrow = self.poly_haul_stand().and_then(|stand| {
            let size = ARROW * self.note_handle_scale(stand.center);
            let (from, arrow) = self.handle_arrow(stand.center, stand.normal, size, r)?;
            self.handle_origin.set(Some(stand.center));
            let bevels = self.editor.session.live.as_ref()?.params.poly_haul_mode;
            let label = if bevels == PolyHaulMode::Bevel {
                "Height"
            } else {
                "Offset"
            };
            Some((1, from + arrow * START, from + arrow, label.to_owned()))
        });
        arrow.into_iter().collect()
    }

    /// A left press with Poly Haul. `None` leaves it to the other tools.
    pub(super) fn poly_haul_press(
        &mut self,
        l: &operandi_core::Live,
        press: Press,
    ) -> Option<input::GestureKind> {
        let (pos, r, keys) = (press.pos, press.r, press.modifiers);
        let mode = crate::poly_haul_drag::mode_with_keys(l.params.poly_haul_mode, keys)?;
        if self.handle_hit(pos, r).is_some()
            && let Some(stand) = self.poly_haul_stand()
        {
            return Some(self.begin_poly_haul_arrow(l, mode, stand, r));
        }
        let single_key = keys.shift != keys.ctrl;
        if self.selection_preferences.select_through
            && (keys.is_none() || single_key)
            && let Some(&(item, _)) = self.click_hits(pos, r).first()
            && self.editor.scene.shown_active_meshes().contains(&item)
        {
            return Some(self.select_through_paint(SelectThroughTool::Live(l.tool), press));
        }
        // Selection modes: a drag anywhere (Jason, 2026-11-04; DRAG-Q01).
        // Element modes: the element under the pointer. Shift extrudes in
        // Offset.
        Some(self.begin_poly_haul(l, mode, pos, r, false))
    }

    /// A press on the arrow: Bevel goes on with the haul it stands on, the
    /// other modes start a new one.
    fn begin_poly_haul_arrow(
        &mut self,
        l: &operandi_core::Live,
        mode: PolyHaulMode,
        stand: Stand,
        r: Rect,
    ) -> input::GestureKind {
        let bevels = mode == PolyHaulMode::Bevel;
        let goes_on = bevels
            && l.params.haul_mode() == PolyHaulMode::Bevel
            && l.params.poly_haul_target == stand.target;
        if !goes_on && !self.keep_last_haul(l) {
            return input::GestureKind::Blocked;
        }
        let shift = if goes_on {
            l.params.poly_haul_amount.shift
        } else {
            0.
        };
        let raise = crate::poly_haul_drag::raises_on_screen(&self.camera, stand.normal);
        // Facing the view, the way the arrow is drawn.
        let down = self
            .handle_arrow(stand.center, stand.normal, ARROW, r)
            .is_some_and(|(_, arrow)| arrow.y > 0.);
        let drawn = if down {
            glam::DVec2::NEG_Y
        } else {
            glam::DVec2::Y
        };
        input::GestureKind::PolyHaul(Box::new(HaulDrag {
            mode,
            start_offset: 0.,
            target: stand.target,
            through: stand.center,
            raise: raise.unwrap_or(drawn),
            end: None,
            raises: bevels.then_some(shift),
            clicked: 0.5,
            along: 1.,
            camera: self.camera.clone(),
            waits: false,
        }))
    }
}
