//! Poly Haul on the element under the pointer (#1932; measured by hand
//! 2026-12-22, MOUSE-RESULTS PH, PH2 and PH3): only that element changes,
//! whatever is selected.
//!
//! * Offset: the polygon moves along its normal, out or in. A side whose
//!   neighbour stands square to it stretches; any other side gets a new wall,
//!   an open border included (whole tool, measured by hand 2027-01-01).
//! * Extrude: the same with a wall on every side.
//! * Bevel: a polygon is inset; an edge is bevelled (`poly_haul_modes.rs`);
//!   a point becomes a polygon, its new points selected.
//! * Scale: a polygon about its centre, an edge about its middle.
//! * Remove: a polygon goes; an edge or point goes and the polygons round it
//!   join. An edge on an open border stays.
//! * Tear: an edge of one polygon comes loose.
//! * Slide: an edge slides on its neighbours' lines, no further than their
//!   far points, and nothing is merged there. The reference moved it only
//!   one way; why isn't known, so it goes both ways here (Q-PH-1932B).
use super::poly_haul_falloff::is_still;
use super::poly_haul_modes::{HaulAmount, HaulOutcome, HaulTarget, PolyHaulMode, keep};
use crate::{Mesh, Result};
use glam::DVec3;
use std::collections::BTreeSet;

/// How far a side may lean from square and still stretch, in degrees: the
/// reference's default Push Angle Limit.
const PUSH_ANGLE_LIMIT: f64 = 1.;

/// A pushed-in corner this near a side (metres), and this far from its ends
/// (share of the side), lies on it.
const ON_SIDE: f64 = 1e-9;

/// The haul of a picked element, or `None` where the mode's older rule in
/// `poly_haul_modes.rs` applies.
pub(super) fn picked_geometry(
    source: &Mesh,
    selected: &[u32],
    mode: PolyHaulMode,
    target: HaulTarget,
    amount: HaulAmount,
    weights: Option<&[f64]>,
) -> Option<Result<HaulOutcome>> {
    use PolyHaulMode as M;
    if let Err(error) = check(source, target) {
        return Some(Err(error));
    }
    Some(match (mode, target) {
        // No inset yet: a ring of polygons without area helps nobody.
        (M::Bevel, target) if target != HaulTarget::None && amount.inset <= 0. => {
            Ok(keep(source.clone()))
        }
        (M::Offset, HaulTarget::Polygon(f)) => offset(source, selected, f, amount.offset, weights),
        (M::Extrude, HaulTarget::Polygon(f)) => {
            extrude(source, f, amount.offset, weights).map(|mesh| hauled(source, selected, f, mesh))
        }
        (M::Bevel, HaulTarget::Polygon(f)) => {
            super::poly_haul_falloff::inset(source, f, amount.inset, weights).map(keep)
        }
        (M::Bevel, HaulTarget::Point { point, .. }) => {
            bevel_point(source, point, amount.inset, weights)
        }
        (M::Scale, HaulTarget::Polygon(f)) => super::poly_haul_modes::poly_haul_mode_geometry(
            source,
            &[f],
            mode,
            HaulTarget::None,
            amount,
        ),
        (M::Scale, HaulTarget::Edge(a, b)) => scale_edge(source, a, b, amount.scale),
        (M::Remove, target) if target != HaulTarget::None => remove(source, selected, target),
        (M::Tear, HaulTarget::Edge(a, b)) => tear_edge(source, a, b, amount.vector),
        (M::Slide, HaulTarget::Edge(a, b)) => slide_edge(source, a, b, amount.vector),
        _ => return None,
    })
}

/// The picked element must still be there.
fn check(source: &Mesh, target: HaulTarget) -> Result<()> {
    let point = |v: u32| (v as usize) < source.vertices.len();
    let ok = match target {
        HaulTarget::None => true,
        HaulTarget::Edge(a, b) | HaulTarget::Points(a, b) => point(a) && point(b),
        HaulTarget::Point { point: v, polygon } => {
            point(v) && (polygon as usize) < source.faces.len()
        }
        HaulTarget::Polygon(f) => (f as usize) < source.faces.len(),
        HaulTarget::SideThenPolygon {
            side: (a, b),
            polygon,
        } => point(a) && point(b) && (polygon as usize) < source.faces.len(),
    };
    if !ok {
        return Err("Poly Haul: that element no longer exists".into());
    }
    match target {
        HaulTarget::Polygon(f) if source.is_polyline(f as usize) => {
            Err("Poly Haul supports surface polygons only".into())
        }
        _ => Ok(()),
    }
}

/// `mesh` after polygon `f` was hauled up: a selected `f` clears the
/// selection, otherwise it stays (PH2 4 and 5).
fn hauled(source: &Mesh, selected: &[u32], f: u32, mesh: Mesh) -> HaulOutcome {
    let faces = if selected.contains(&f) {
        Vec::new()
    } else {
        still_there(source, selected, &mesh)
    };
    HaulOutcome {
        faces: Some(faces),
        ..keep(mesh)
    }
}

/// The `selected` polygons of `source` that are in `after` with the same
/// corners in the same places.
fn still_there(source: &Mesh, selected: &[u32], after: &Mesh) -> Vec<u32> {
    if selected.is_empty() {
        return Vec::new();
    }
    let ring = |mesh: &Mesh, f: usize| -> Vec<[u64; 3]> {
        mesh.faces[f]
            .vertices
            .iter()
            .map(|&v| mesh.vertices[v as usize].to_array().map(f64::to_bits))
            .collect()
    };
    let places: std::collections::HashMap<_, _> = (0..after.faces.len())
        .map(|f| (ring(after, f), f as u32))
        .collect();
    selected
        .iter()
        .filter_map(|&f| places.get(&ring(source, f as usize)).copied())
        .collect()
}

fn normal(source: &Mesh, f: u32) -> Result<DVec3> {
    source
        .normal(f as usize)
        .try_normalize()
        .ok_or_else(|| "Poly Haul: that polygon has no area".into())
}

/// `f` moved along its normal with a wall on every side.
fn extrude(source: &Mesh, f: u32, distance: f64, weights: Option<&[f64]>) -> Result<Mesh> {
    if !distance.is_finite() {
        return Err("Poly Haul Offset must be finite".into());
    }
    if distance == 0. {
        return Ok(source.clone());
    }
    let offset = normal(source, f)? * distance;
    super::poly_haul_falloff::extruded(source, &[f], offset, weights).map(|r| r.mesh)
}

fn offset(
    source: &Mesh,
    selected: &[u32],
    f: u32,
    distance: f64,
    weights: Option<&[f64]>,
) -> Result<HaulOutcome> {
    let up = normal(source, f)?;
    let square = PUSH_ANGLE_LIMIT.to_radians().sin();
    // The sides that stretch. One with no neighbour gets a wall.
    let ring = &source.faces[f as usize].vertices;
    let mut stretch = Vec::new();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let lean = (0..source.faces.len())
            .filter(|&g| g != f as usize && !source.is_polyline(g))
            .find(|&g| has_edge(&source.faces[g].vertices, a, b))
            .map(|g| source.normal(g).normalize_or_zero().dot(up));
        if lean.is_some_and(|d| d.abs() <= square) {
            stretch.push((a, b));
        }
    }
    if stretch.len() == ring.len() {
        let mesh = crate::poly_haul::poly_haul_weighted(source, &[f], distance, weights)?;
        return Ok(HaulOutcome {
            faces: selected.contains(&f).then(Vec::new),
            ..keep(mesh)
        });
    }
    let mut mesh = extrude(source, f, distance, weights)?;
    // A side the falloff doesn't reach got no wall to join to its neighbour.
    stretch.retain(|&(a, b)| !(is_still(weights, a) && is_still(weights, b)));
    if distance != 0. && !stretch.is_empty() {
        // A wall in line with its neighbour is that neighbour, stretched.
        mesh = crate::edge_delete_geometry(&mesh, &stretch)?;
        let corners: Vec<DVec3> = (ring.iter())
            .map(|&v| source.vertices[v as usize])
            .collect();
        mesh = without_spikes(mesh, &corners)?;
    }
    Ok(hauled(source, selected, f, mesh))
}

/// `mesh` after a polygon with its corners at `corners` was pushed in. A
/// stretched neighbour got shorter, but where a wall starts it still runs up
/// to the old corner and back down the same line. Here it stops at the new
/// corner, and the polygon beside it gets that point on its side, so the
/// surface stays closed.
fn without_spikes(mut mesh: Mesh, corners: &[DVec3]) -> Result<Mesh> {
    // A corner has at most two stretched neighbours.
    for _ in 0..corners.len() * 2 {
        let Some(spike) = find_spike(&mesh, corners) else {
            return Ok(mesh);
        };
        mesh = cut_spike(&mesh, &spike)?;
    }
    Ok(mesh)
}

/// Polygon `face` runs from `from` to `tip` and back to `back`, which lies
/// `share` of the way from `from` to `tip`.
struct Spike {
    face: usize,
    from: u32,
    tip: u32,
    back: u32,
    share: f64,
}

fn find_spike(mesh: &Mesh, corners: &[DVec3]) -> Option<Spike> {
    let at = |v: u32| mesh.vertices[v as usize];
    let share = |from: u32, tip: u32, back: u32| {
        let (line, way) = (at(tip) - at(from), at(back) - at(from));
        let share = way.dot(line) / line.length_squared();
        let inside = share > ON_SIDE && share < 1. - ON_SIDE;
        (inside && way.distance(line * share) < ON_SIDE).then_some(share)
    };
    mesh.faces.iter().enumerate().find_map(|(face, f)| {
        let ring = &f.vertices;
        let n = ring.len();
        (0..n)
            .filter(|&i| corners.contains(&at(ring[i])))
            .find_map(|i| {
                let (tip, before, after) = (ring[i], ring[(i + n - 1) % n], ring[(i + 1) % n]);
                [(before, after), (after, before)]
                    .into_iter()
                    .find_map(|(from, back)| {
                        share(from, tip, back).map(|share| Spike {
                            face,
                            from,
                            tip,
                            back,
                            share,
                        })
                    })
            })
    })
}

fn cut_spike(mesh: &Mesh, spike: &Spike) -> Result<Mesh> {
    // A point there on every polygon with that side carries their corner
    // data; `back` then takes its place.
    let (mut cut, added) = crate::add_point(mesh, spike.from, spike.tip, spike.share)?;
    for crease in &mut cut.attributes.creases {
        for end in [&mut crease.a, &mut crease.b] {
            if *end == added {
                *end = spike.back;
            }
        }
        (crease.a, crease.b) = (crease.a.min(crease.b), crease.a.max(crease.b));
    }
    let faces = cut.faces.iter().enumerate().map(|(f, face)| {
        let spiked = f == spike.face;
        let kept = |v: u32| !(spiked && (v == added || v == spike.tip));
        let corners = || (0..face.vertices.len()).filter(|&c| kept(face.vertices[c]));
        let moved = |v: u32| if v == added { spike.back } else { v };
        crate::edge_commands::OutFace {
            template: f,
            vertices: corners().map(|c| moved(face.vertices[c])).collect(),
            donors: corners().map(|c| Some((f, c))).collect(),
            blends: Vec::new(),
        }
    });
    let out = crate::edge_commands::rebuild(
        &cut,
        cut.vertices.clone(),
        faces.collect(),
        &[],
        "Poly Haul",
    )?;
    let used: BTreeSet<u32> = [added].into();
    Ok(crate::mesh_cleanup::remove_unreferenced(&out, Some(&used))?.mesh)
}

fn has_edge(ring: &[u32], a: u32, b: u32) -> bool {
    (0..ring.len()).any(|i| {
        let (x, y) = (ring[i], ring[(i + 1) % ring.len()]);
        (x, y) == (a, b) || (x, y) == (b, a)
    })
}

/// The point's own weight scales the whole bevel; none leaves it (FET-61).
fn bevel_point(
    source: &Mesh,
    point: u32,
    inset: f64,
    weights: Option<&[f64]>,
) -> Result<HaulOutcome> {
    if is_still(weights, point) {
        return Ok(keep(source.clone()));
    }
    let (mesh, points) =
        crate::vertex_commands::vertex_bevel_geometry_weighted(source, &[point], inset, weights)?;
    Ok(HaulOutcome {
        points: Some(points),
        ..keep(mesh)
    })
}

fn scale_edge(source: &Mesh, a: u32, b: u32, scale: f64) -> Result<HaulOutcome> {
    if !scale.is_finite() {
        return Err("Poly Haul Scale must be finite".into());
    }
    let mut out = source.clone();
    let middle = (source.vertices[a as usize] + source.vertices[b as usize]) / 2.;
    for v in [a, b] {
        let p = &mut out.vertices[v as usize];
        *p = middle + (*p - middle) * scale;
    }
    out.validate()?;
    Ok(keep(out))
}

fn remove(source: &Mesh, selected: &[u32], target: HaulTarget) -> Result<HaulOutcome> {
    let mesh = match target {
        HaulTarget::Polygon(f) => {
            let mut out = source.clone();
            out.remove_faces(&[f as usize].into_iter().collect())?;
            out.validate()?;
            out
        }
        // An open border has no second polygon to join.
        HaulTarget::Edge(a, b) if on_border(source, a, b) => source.clone(),
        HaulTarget::Edge(a, b) => crate::edge_delete_geometry(source, &[(a, b)])?,
        HaulTarget::Point { point, .. } => {
            let round: Vec<_> = source
                .edges()
                .into_iter()
                .filter(|&(a, b)| a == point || b == point)
                .collect();
            // On an open border the polygons join and the border closes up.
            let (border, inner): (Vec<_>, Vec<_>) =
                (round.iter()).partition(|&&(a, b)| on_border(source, a, b));
            let joins = if border.is_empty() || inner.is_empty() {
                round
            } else {
                inner
            };
            crate::edge_delete_geometry(source, &joins)?
        }
        HaulTarget::None | HaulTarget::Points(..) | HaulTarget::SideThenPolygon { .. } => {
            return Err("Poly Haul: click what to remove".into());
        }
    };
    let faces = still_there(source, selected, &mesh);
    Ok(HaulOutcome {
        faces: Some(faces),
        ..keep(mesh)
    })
}

/// Whether the side between `a` and `b` is on one polygon only.
fn on_border(source: &Mesh, a: u32, b: u32) -> bool {
    let rings = source.faces.iter().map(|face| &face.vertices);
    rings.filter(|ring| has_edge(ring, a, b)).count() == 1
}

fn tear_edge(source: &Mesh, a: u32, b: u32, vector: DVec3) -> Result<HaulOutcome> {
    let polygon = (0..source.faces.len())
        .filter(|&f| !source.is_polyline(f))
        .find(|&f| {
            let ring = &source.faces[f].vertices;
            (0..ring.len()).any(|i| (ring[i], ring[(i + 1) % ring.len()]) == (a, b))
        })
        .ok_or("Poly Haul: that edge is on no polygon")?;
    let points: BTreeSet<u32> = [a, b].into();
    let points: Vec<u32> = points.into_iter().collect();
    let (mesh, _) = crate::vertex_tear_geometry(source, &points, &[polygon as u32], vector)?;
    Ok(keep(mesh))
}

/// Where a sliding edge goes: the polygon it slides over, and each end with
/// the far end of its side there and how much of that side it takes.
struct Slid {
    face: usize,
    ends: [(u32, u32, f64); 2],
}

/// Both ends keep to their neighbours' lines, over the polygon that best
/// matches the drag, and stop at the far points.
fn slid(source: &Mesh, a: u32, b: u32, vector: DVec3) -> Result<Slid> {
    if !vector.is_finite() {
        return Err("Poly Haul Slide must be finite".into());
    }
    let at = |v: u32| source.vertices[v as usize];
    let reach = |(from, to): (u32, u32)| (at(to) - at(from)).normalize_or_zero().dot(vector);
    let sides = source
        .faces
        .iter()
        .enumerate()
        .filter(|(f, _)| !source.is_polyline(*f))
        .filter_map(|(f, face)| {
            let ring = &face.vertices;
            let n = ring.len();
            let i = (0..n).find(|&i| {
                let (x, y) = (ring[i], ring[(i + 1) % n]);
                (x, y) == (a, b) || (x, y) == (b, a)
            })?;
            let first = (ring[i], ring[(i + n - 1) % n]);
            let second = (ring[(i + 1) % n], ring[(i + 2) % n]);
            Some((f, [first, second]))
        });
    let (face, sides) = sides
        .max_by(|(_, x), (_, y)| {
            let score = |s: &[(u32, u32); 2]| reach(s[0]) + reach(s[1]);
            score(x).total_cmp(&score(y))
        })
        .ok_or("Poly Haul: that edge is on no polygon")?;
    let ends = sides.map(|(from, to)| {
        let length = at(from).distance(at(to));
        let share = if length > 0. {
            (reach((from, to)) / length).clamp(0., 1.)
        } else {
            0.
        };
        (from, to, share)
    });
    Ok(Slid { face, ends })
}

fn slide_edge(source: &Mesh, a: u32, b: u32, vector: DVec3) -> Result<HaulOutcome> {
    let mut out = source.clone();
    for (v, to, share) in slid(source, a, b, vector)?.ends {
        let (from, to) = (source.vertices[v as usize], source.vertices[to as usize]);
        out.vertices[v as usize] = from + (to - from) * share;
    }
    for f in 0..out.faces.len() {
        if !out.is_polyline(f) && out.normal(f) == DVec3::ZERO {
            out.attributes.degenerate_faces.insert(f as u32);
        }
    }
    out.validate()?;
    Ok(keep(out))
}

/// Slide with Duplicate: the edge stays, and a copy of it cuts the polygon it
/// slides over.
pub(super) fn slide_copy(source: &Mesh, a: u32, b: u32, vector: DVec3) -> Result<HaulOutcome> {
    check(source, HaulTarget::Edge(a, b))?;
    let Slid { face, ends } = slid(source, a, b, vector)?;
    super::poly_haul_modes::cut_across(source, face, ends).map(keep)
}
