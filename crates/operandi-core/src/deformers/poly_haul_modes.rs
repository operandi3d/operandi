//! Poly Haul's modes (spec `poly-haul-modes-2026-11-06`; by hand
//! 2026-12-22, MOUSE-RESULTS PH and PH2). Each acts on the element under the
//! pointer when the drag starts, whatever is selected (`poly_haul_pick.rs`).
//! With no target (a typed value, or a drag that starts off the mesh),
//! Offset, Extrude and Scale act on the selected polygons as below.
//!
//! * Offset: the selection moves along its normal (`offset_selection`).
//! * Extrude: the same move with new side walls (C2).
//! * Bevel: the edge under the pointer is chamfered by Inset (C3).
//! * Scale: each selected polygon scales in its own plane about its centre
//!   (C4).
//! * Split: the polygon under the pointer is cut between two opposite sides,
//!   at Position along them, between two of its corners picked one after
//!   the other, or from the place clicked on one of its sides to the side
//!   opposite. An edge alone does nothing (whole tool, by hand 2027-01-02).
//! * Remove: the clicked polygon goes; its points stay while used (C7).
//! * Tear: the picked corner of the picked polygon gets its own point,
//!   moved by the drag (C8).
//! * Slide: the picked point moves by the drag, not held to an edge nor
//!   stopped at the next point (whole tool, by hand 2027-01-02).
//!
//! * Add Loop: a loop goes round through the edges opposite the picked one
//!   (`edge_insert.rs`), at the place clicked on it (whole tool).
use crate::{Mesh, Result, Symmetry};
use glam::DVec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolyHaulMode {
    #[default]
    Offset,
    Extrude,
    Bevel,
    Scale,
    Split,
    AddLoop,
    Remove,
    Tear,
    Slide,
}

impl PolyHaulMode {
    pub const ALL: [Self; 9] = [
        Self::Offset,
        Self::Extrude,
        Self::Bevel,
        Self::Scale,
        Self::Split,
        Self::AddLoop,
        Self::Remove,
        Self::Tear,
        Self::Slide,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Offset => "Offset",
            Self::Extrude => "Extrude",
            Self::Bevel => "Bevel",
            Self::Scale => "Scale",
            Self::Split => "Split",
            Self::AddLoop => "Add Loop",
            Self::Remove => "Remove",
            Self::Tear => "Tear",
            Self::Slide => "Slide",
        }
    }
    /// Whether the mode acts on the selection when nothing was picked.
    pub fn uses_selection(self) -> bool {
        matches!(self, Self::Offset | Self::Extrude | Self::Scale)
    }
}

/// The element under the pointer when the drag started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum HaulTarget {
    #[default]
    None,
    /// An edge, `a`→`b` as picked. Tear loosens the polygon that runs
    /// `a`→`b` (a neighbour runs the other way).
    Edge(u32, u32),
    /// A point, with the polygon it was picked on.
    Point {
        point: u32,
        polygon: u32,
    },
    Polygon(u32),
    /// The selected polygons, by the handle on them.
    Selection,
    /// Two points picked one after the other (Split).
    Points(u32, u32),
    /// A side of `polygon` and then the polygon itself (Split). Position runs
    /// from the side's first point.
    SideThenPolygon {
        side: (u32, u32),
        polygon: u32,
    },
}

/// The drag's amounts; each mode reads its own.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HaulAmount {
    /// Offset and Extrude distance along the normal.
    pub offset: f64,
    /// Bevel inset; below zero a polygon goes outward.
    pub inset: f64,
    /// Bevel height of a polygon, along its normal.
    pub shift: f64,
    /// Scale factor in the polygon's plane.
    pub scale: f64,
    /// Split position across the polygon, and Add Loop's along the picked
    /// edge, 0..1.
    pub position: f64,
    /// Tear and Slide movement, in the mesh's space.
    pub vector: DVec3,
}

impl Default for HaulAmount {
    /// Settings after Reset (PH-D0): Offset 0, Scale 100 %, Position 50 %.
    fn default() -> Self {
        Self {
            offset: 0.,
            inset: 0.,
            shift: 0.,
            scale: 1.,
            position: 0.5,
            vector: DVec3::ZERO,
        }
    }
}

/// Settings that stay from one haul to the next; each mode reads its own
/// (whole tool, section 7).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HaulOptions {
    /// Bevel: rows of new polygons on each side of a polygon, and across an
    /// edge.
    pub segments: u32,
    /// Bevel: selected neighbors go together, with one outline.
    pub group: bool,
    /// Bevel: a polygon's inset leaves a square at each corner.
    pub square_corner: bool,
    /// Split: the side the cut starts on, counted on from the first.
    pub spin: u32,
    /// Add Loop: a second loop mirrored about the edge's middle.
    pub both_sides: bool,
    /// Add Loop: the loop stays halfway, wherever it is clicked or dragged.
    pub at_middle: bool,
    /// Slide: the edge stays and a copy of it moves. On a point the result's
    /// polygons aren't known (PHW-19).
    pub duplicate: bool,
}

impl Default for HaulOptions {
    fn default() -> Self {
        Self {
            segments: 1,
            group: true,
            square_corner: false,
            spin: 0,
            both_sides: false,
            at_middle: false,
            duplicate: false,
        }
    }
}

impl crate::Parameters {
    /// What the Poly Haul in hand does.
    pub fn haul_mode(&self) -> PolyHaulMode {
        self.poly_haul_once.unwrap_or(self.poly_haul_mode)
    }

    /// The amounts of the next haul: every drag starts from the defaults.
    pub(crate) fn start_next_haul(&mut self) {
        self.poly_haul_offset = 0.;
        self.poly_haul_amount = Default::default();
        self.poly_haul_target = HaulTarget::None;
        self.poly_haul_once = None;
    }
}

/// The result and the polygon selection afterwards (`None`: unchanged).
pub struct HaulOutcome {
    pub mesh: Mesh,
    pub faces: Option<Vec<u32>>,
    /// Points to select, with the sides of the polygons they make (`None`:
    /// unchanged).
    pub points: Option<Vec<u32>>,
}

pub(crate) fn keep(mesh: Mesh) -> HaulOutcome {
    HaulOutcome {
        mesh,
        faces: None,
        points: None,
    }
}

/// One Poly Haul result from `source`. Pure.
pub fn poly_haul_mode_geometry(
    source: &Mesh,
    selected: &[u32],
    mode: PolyHaulMode,
    target: HaulTarget,
    amount: HaulAmount,
) -> Result<HaulOutcome> {
    poly_haul_mode_weighted(source, selected, mode, target, amount, None)
}

/// [`poly_haul_mode_geometry`] under a falloff, one weight per point. Extrude,
/// Offset and Bevel follow it (`poly_haul_falloff.rs`), the other modes don't.
pub fn poly_haul_mode_weighted(
    source: &Mesh,
    selected: &[u32],
    mode: PolyHaulMode,
    target: HaulTarget,
    amount: HaulAmount,
    weights: Option<&[f64]>,
) -> Result<HaulOutcome> {
    let options = HaulOptions::default();
    poly_haul_mode_with(source, selected, mode, target, amount, options, weights)
}

/// [`poly_haul_mode_weighted`] with the mode's settings.
pub fn poly_haul_mode_with(
    source: &Mesh,
    selected: &[u32],
    mode: PolyHaulMode,
    target: HaulTarget,
    amount: HaulAmount,
    options: HaulOptions,
    weights: Option<&[f64]>,
) -> Result<HaulOutcome> {
    source.validate()?;
    if mode == PolyHaulMode::AddLoop {
        return add_loop(source, target, amount.position, options);
    }
    if mode == PolyHaulMode::Slide && options.duplicate {
        let HaulTarget::Edge(a, b) = target else {
            return Err("Poly Haul: Duplicate copies edges; drag an edge".into());
        };
        return super::poly_haul_pick::slide_copy(source, a, b, amount.vector);
    }
    if let Some(result) = super::poly_haul_pick::picked_geometry(
        source, selected, mode, target, amount, options, weights,
    ) {
        return result;
    }
    let need_target = || "Poly Haul: start the drag on an element for this mode".to_string();
    match mode {
        PolyHaulMode::Offset => {
            super::poly_haul_pick::offset_selection(source, selected, amount.offset, weights)
        }
        PolyHaulMode::Extrude => {
            if selected.is_empty() {
                return Err("Poly Haul requires selected polygons".into());
            }
            if amount.offset == 0. {
                return Ok(keep(source.clone()));
            }
            // Along the selection's summed normal, like Offset.
            let normal: DVec3 = selected
                .iter()
                .map(|&f| source.normal(f as usize))
                .sum::<DVec3>()
                .try_normalize()
                .ok_or("Poly Haul: the selection has no normal")?;
            let offset = normal * amount.offset;
            if let &[f] = selected {
                let haul = super::poly_haul_join::Haul {
                    f,
                    push: offset,
                    stretched: &[],
                };
                if let Some(mesh) = super::poly_haul_join::joined(source, &haul, weights) {
                    return Ok(HaulOutcome {
                        faces: Some(super::poly_haul_pick::moved(
                            source,
                            f,
                            amount.offset,
                            &mesh,
                        )),
                        ..keep(mesh)
                    });
                }
            }
            super::poly_haul_falloff::extruded(source, selected, offset, weights)
        }
        PolyHaulMode::Scale => {
            if selected.is_empty() {
                return Err("Poly Haul requires selected polygons".into());
            }
            if !amount.scale.is_finite() {
                return Err("Poly Haul Scale must be finite".into());
            }
            let mut out = source.clone();
            let mut moved = vec![false; source.vertices.len()];
            for &f in selected {
                let f = f as usize;
                if f >= source.faces.len() || source.is_polyline(f) {
                    return Err("Poly Haul supports surface polygons only".into());
                }
                let centre = source.center(f);
                let normal = source.normal(f).normalize_or_zero();
                for &v in &source.faces[f].vertices {
                    if moved[v as usize] {
                        continue;
                    }
                    moved[v as usize] = true;
                    let d = source.vertices[v as usize] - centre;
                    let along = normal * d.dot(normal);
                    out.vertices[v as usize] = centre + along + (d - along) * amount.scale;
                }
            }
            out.validate()?;
            Ok(keep(out))
        }
        PolyHaulMode::Bevel => {
            let HaulTarget::Edge(a, b) = target else {
                return Err(need_target());
            };
            let segments = options.segments;
            super::poly_haul_falloff::bevel_edge(source, a, b, amount.inset, segments, weights)
                .map(keep)
        }
        PolyHaulMode::Split => split(source, target, amount.position, options.spin),
        PolyHaulMode::AddLoop => Err(need_target()),
        // Every target it takes is a picked one.
        PolyHaulMode::Remove => Err(need_target()),
        PolyHaulMode::Tear => {
            let HaulTarget::Point { point, polygon } = target else {
                return Err(need_target());
            };
            let (mesh, _) =
                crate::vertex_tear_geometry(source, &[point], &[polygon], amount.vector)?;
            Ok(keep(mesh))
        }
        PolyHaulMode::Slide => {
            let point = match target {
                HaulTarget::Point { point, .. } => point,
                _ => return Err(need_target()),
            };
            if !amount.vector.is_finite() {
                return Err("Poly Haul Slide must be finite".into());
            }
            let mut out = source.clone();
            *out.vertices
                .get_mut(point as usize)
                .ok_or("Poly Haul: that point no longer exists")? += amount.vector;
            for f in 0..out.faces.len() {
                if !out.is_polyline(f) && out.normal(f) == DVec3::ZERO {
                    out.attributes.degenerate_faces.insert(f as u32);
                }
            }
            out.validate()?;
            Ok(keep(out))
        }
    }
}

/// A loop round the mesh through the picked edge, `position` of the way along
/// it. Where no loop can go (nothing with four sides beside the edge) nothing
/// changes.
fn add_loop(
    source: &Mesh,
    target: HaulTarget,
    position: f64,
    options: HaulOptions,
) -> Result<HaulOutcome> {
    let HaulTarget::Edge(a, b) = target else {
        return Err("Poly Haul: click an edge to add a loop through it".into());
    };
    let place = if options.at_middle { 0.5 } else { position };
    let place = crate::edge_insert::clamp_t(place);
    let loops = crate::EdgeInsertOptions {
        both_sides: options.both_sides,
        ..Default::default()
    };
    let (mesh, _) = crate::edge_insert::add_loop_placed(source, a, b, place, &loops, None)?;
    Ok(cut_outcome(mesh))
}

fn split(source: &Mesh, target: HaulTarget, position: f64, spin: u32) -> Result<HaulOutcome> {
    match target {
        HaulTarget::Polygon(f) => {
            split_picked_polygon(source, f, None, position, spin, Symmetry::OFF)
        }
        HaulTarget::SideThenPolygon { side, polygon } => {
            split_picked_polygon(source, polygon, Some(side), position, spin, Symmetry::OFF)
        }
        HaulTarget::Points(a, b) => join_corners(source, a, b),
        // The first of two clicks: nothing to cut yet.
        HaulTarget::Point { .. } | HaulTarget::Edge(..) => Ok(keep(source.clone())),
        _ => Err("Poly Haul: click a polygon, or two of its corners, to split it".into()),
    }
}

/// A new edge between two corners of one polygon. Corners with no polygon in
/// common, or already joined by an edge, change nothing.
fn join_corners(source: &Mesh, a: u32, b: u32) -> Result<HaulOutcome> {
    match polygon_between(source, a, b) {
        Some((face, p, q)) => crate::polygon_split::cut_face(source, face, p, q).map(cut_outcome),
        None => Ok(keep(source.clone())),
    }
}

/// The polygon two points are corners of, and where they are in its ring;
/// `None` when it has an edge between them, or there is no such polygon.
pub fn polygon_between(source: &Mesh, a: u32, b: u32) -> Option<(usize, usize, usize)> {
    (0..source.faces.len()).find_map(|f| {
        let ring = &source.faces[f].vertices;
        let place = |v: u32| ring.iter().position(|&w| w == v);
        let (p, q) = (place(a)?, place(b)?);
        let apart = p.abs_diff(q);
        let neighbours = apart <= 1 || apart == ring.len() - 1;
        (!neighbours && !source.is_polyline(f)).then_some((f, p, q))
    })
}

/// Split's result: the selection is cleared.
fn cut_outcome(mesh: Mesh) -> HaulOutcome {
    HaulOutcome {
        mesh,
        faces: Some(Vec::new()),
        points: None,
    }
}

/// The place in polygon `f` of its side between `a` and `b`, when a cut can
/// start there: the side opposite is known for an even number of sides only
/// (PHW-16).
pub fn side_to_split(source: &Mesh, f: u32, (a, b): (u32, u32)) -> Option<usize> {
    let ring = &source.faces.get(f as usize)?.vertices;
    let n = ring.len();
    let even = n >= 4 && n.is_multiple_of(2);
    (0..n).find(|&i| {
        let ends = (ring[i], ring[(i + 1) % n]);
        even && (ends == (a, b) || ends == (b, a))
    })
}

/// Split started on polygon `f` (#1932, measured by hand 2026-12-22,
/// MOUSE-RESULTS PH4 and PH5; any number of sides 2027-01-02). The corner
/// order decides the cut: it joins the first side and side number
/// 1 + half the number of sides, rounded down, `position` of the way from the
/// second corner to the first. Each `spin` starts one side further on (1 and
/// 2 measured on four sides). With `from`, a side clicked before, it starts
/// on that side instead, `position` of the way along it. With `symmetry` the
/// mirror polygon gets the mirrored cut, whatever its own corner order.
pub(crate) fn split_picked_polygon(
    source: &Mesh,
    f: u32,
    from: Option<(u32, u32)>,
    position: f64,
    spin: u32,
    symmetry: Symmetry,
) -> Result<HaulOutcome> {
    let face = source
        .faces
        .get(f as usize)
        .ok_or("Poly Haul: that polygon no longer exists")?;
    let ring = &face.vertices;
    let n = ring.len();
    if source.is_polyline(f as usize) || n < 3 {
        return Err("Poly Haul supports surface polygons only".into());
    }
    let (first, position) = match from {
        None => (spin as usize % n, position),
        Some(side) => {
            let first = side_to_split(source, f, side)
                .ok_or("Poly Haul: that polygon can't be split from that edge")?;
            let backwards = ring[first] == side.0;
            (first, if backwards { 1. - position } else { position })
        }
    };
    let sides = |ring: &[u32]| {
        let at = |i: usize| ring[(first + i) % n];
        [
            (at(1), at(0), position),
            (at(n / 2), at(n / 2 + 1), position),
        ]
    };
    let mut mesh = cut_across(source, f as usize, sides(ring))?;
    if let Some((partner, twins)) = crate::symmetry_sides::mirrored_polygon(source, f, symmetry) {
        // The first cut kept the numbers of the points and polygons.
        mesh = cut_across(&mesh, partner as usize, sides(&twins))?;
    }
    Ok(cut_outcome(mesh))
}

/// Cut polygon `face` between two of its sides, each `(from, to, share)` of
/// the way. A side a cut on the other side of it already went through takes
/// that point.
pub(super) fn cut_across(source: &Mesh, face: usize, sides: [(u32, u32, f64); 2]) -> Result<Mesh> {
    if !sides.iter().all(|s| s.2 > 0. && s.2 < 1.) {
        // At an end the cut would run along an existing edge: nothing.
        return Ok(source.clone());
    }
    let mut mesh = source.clone();
    let mut ends = [0; 2];
    for ((a, b, position), end) in sides.into_iter().zip(&mut ends) {
        *end = match point_between(&mesh.faces[face].vertices, a, b) {
            Some(point) => point,
            None => {
                let (next, point) = crate::add_point(&mesh, a, b, position)?;
                mesh = next;
                point
            }
        };
    }
    let place = |v: u32| {
        let ring = &mesh.faces[face].vertices;
        ring.iter().position(|&w| w == v)
    };
    let [p, q] = ends.map(place);
    let (p, q) = p.zip(q).ok_or("Split lost its cut point")?;
    crate::polygon_split::cut_face(&mesh, face, p, q)
}

/// The one point of `ring` between `a` and `b`, if they have one. On a
/// triangle the third corner isn't: they have their side between them.
fn point_between(ring: &[u32], a: u32, b: u32) -> Option<u32> {
    let n = ring.len();
    let side = |i: usize| (ring[i], ring[(i + 1) % n]);
    if (0..n).any(|i| side(i) == (a, b) || side(i) == (b, a)) {
        return None;
    }
    (0..n).find_map(|i| {
        let (before, after) = (ring[(i + n - 1) % n], ring[(i + 1) % n]);
        ((before, after) == (a, b) || (before, after) == (b, a)).then_some(ring[i])
    })
}
