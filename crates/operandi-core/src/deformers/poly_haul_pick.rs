//! Poly Haul on the element under the pointer (#1932; measured by hand
//! 2026-12-22, MOUSE-RESULTS PH, PH2 and PH3): only that element changes,
//! whatever is selected.
//!
//! * Offset: the polygon moves along its normal, out or in. A side whose
//!   neighbour stands square to it stretches; any other side gets a new wall,
//!   an open border included (whole tool, measured by hand 2027-01-01).
//! * Extrude: the same with a wall on every side.
//! * Bevel: a polygon is inset or, to the left, outset, and raised by its
//!   handle; an edge is bevelled (`poly_haul_modes.rs`);
//!   a point becomes a polygon, its new points selected.
//! * Scale: a polygon about its centre, an edge about its middle.
//! * Remove: a polygon goes; an edge or point goes and the polygons round it
//!   join. An edge on an open border stays.
//! * Tear: an edge of one polygon comes loose.
//! * Slide: an edge slides on its neighbours' lines, no further than their
//!   far points, and nothing is merged there. The reference moved it only
//!   one way; why isn't known, so it goes both ways here (Q-PH-1932B).
use super::poly_haul_falloff::is_still;
use super::poly_haul_join::{Haul, joined};
use super::poly_haul_modes::{
    HaulAmount, HaulOptions, HaulOutcome, HaulTarget, PolyHaulMode, keep,
};
use super::poly_haul_steps::{HaulFalloff, Shares};
use crate::geometry::mesh_carry::{OutFace, PointOrigin, rebuilt_blending};
use crate::{Mesh, Result};
use glam::DVec3;
use std::collections::{BTreeSet, HashMap, HashSet};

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
    options: HaulOptions,
    weights: Option<&[f64]>,
) -> Option<Result<HaulOutcome>> {
    use PolyHaulMode as M;
    let shares = Shares {
        weights,
        mode: options.falloff,
    };
    if let Err(error) = check(source, target) {
        return Some(Err(error));
    }
    Some(match (mode, target) {
        // No inset yet: a ring of polygons without area helps nobody.
        (M::Bevel, HaulTarget::Polygon(f)) => {
            bevel_polygons(source, &[f], amount, options, weights).map(|r| keep(r.mesh))
        }
        (M::Bevel, HaulTarget::Selection) => {
            bevel_polygons(source, selected, amount, options, weights)
        }
        (M::Bevel, target) if target != HaulTarget::None && amount.inset <= 0. => {
            Ok(keep(source.clone()))
        }
        (M::Offset, HaulTarget::Polygon(f)) => offset(source, selected, f, amount.offset, shares),
        (M::Extrude, HaulTarget::Polygon(f)) => {
            extrude(source, f, amount.offset, shares).map(|mesh| hauled(source, selected, f, mesh))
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
        (M::Remove, target) if !matches!(target, HaulTarget::None | HaulTarget::Selection) => {
            remove(source, selected, target)
        }
        (M::Tear, HaulTarget::Edge(a, b)) => tear_edge(source, a, b, amount.vector),
        (M::Slide, HaulTarget::Edge(a, b)) => slide_edge(source, a, b, amount.vector),
        _ => return None,
    })
}

/// The picked element must still be there.
fn check(source: &Mesh, target: HaulTarget) -> Result<()> {
    let point = |v: u32| (v as usize) < source.vertices.len();
    let ok = match target {
        HaulTarget::None | HaulTarget::Selection => true,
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

/// The polygons `piece` of `source` where the haul took them, those still in
/// `after`.
fn moved(source: &Mesh, piece: &[u32], by: DVec3, after: &Mesh) -> Vec<u32> {
    let there: Vec<Vec<DVec3>> = (piece.iter())
        .map(|&f| {
            let ring = source.faces[f as usize].vertices.iter();
            ring.map(|&v| source.vertices[v as usize] + by).collect()
        })
        .collect();
    let is = |g: &u32| {
        let now = &after.faces[*g as usize].vertices;
        let at = |v: &u32| after.vertices[*v as usize];
        there.iter().any(|there| {
            now.len() == there.len()
                && (now.iter()).all(|v| there.iter().any(|p| p.distance(at(v)) < ON_SIDE))
        })
    };
    (0..after.faces.len() as u32).filter(is).collect()
}

/// The `selected` polygons of `source` that are in `after` with the same
/// corners in the same places.
pub(super) fn still_there(source: &Mesh, selected: &[u32], after: &Mesh) -> Vec<u32> {
    if selected.is_empty() {
        return Vec::new();
    }
    let ring = |mesh: &Mesh, f: usize| -> Vec<Place> {
        mesh.faces[f]
            .vertices
            .iter()
            .map(|&v| place(mesh.vertices[v as usize]))
            .collect()
    };
    let places: HashMap<_, _> = (0..after.faces.len())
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
fn extrude(source: &Mesh, f: u32, distance: f64, shares: Shares<'_>) -> Result<Mesh> {
    if !distance.is_finite() {
        return Err("Poly Haul Offset must be finite".into());
    }
    if distance == 0. {
        return Ok(source.clone());
    }
    let push = normal(source, f)? * distance;
    Ok(extrude_piece(source, &[f], push, shares)?.0)
}

/// `piece`, polygons that hang together, moved by `push` with walls all round,
/// and where they are afterwards.
fn extrude_piece(
    source: &Mesh,
    piece: &[u32],
    push: DVec3,
    shares: Shares<'_>,
) -> Result<(Mesh, Vec<u32>)> {
    let stretched = &[];
    let haul = Haul {
        piece,
        push,
        stretched,
    };
    if let Some(mesh) = joined(source, &haul, shares.weights) {
        let caps = moved(source, piece, push, &mesh);
        return Ok((mesh, caps));
    }
    let raised = shares.raised(source, piece, push)?;
    let caps = raised.faces.unwrap_or_default();
    Ok((
        super::poly_haul_join::meeting_corners(raised.mesh, &caps)?,
        caps,
    ))
}

/// Extrude on the selected polygons, all along their summed normal: together,
/// or piece by piece where one runs into something.
pub(super) fn extrude_selection(
    source: &Mesh,
    selected: &[u32],
    distance: f64,
    shares: Shares<'_>,
) -> Result<HaulOutcome> {
    if selected.is_empty() {
        return Err("Poly Haul requires selected polygons".into());
    }
    if distance == 0. {
        return Ok(keep(source.clone()));
    }
    let push = (selected.iter())
        .map(|&f| source.normal(f as usize))
        .sum::<DVec3>()
        .try_normalize()
        .ok_or("Poly Haul: the selection has no normal")?
        * distance;
    let pieces = pieces(source, selected);
    let stretched = &[];
    let meets = pieces.iter().any(|piece| {
        let haul = Haul {
            piece,
            push,
            stretched,
        };
        super::poly_haul_join::meets(source, &haul, shares.weights)
    });
    let flat = shares.weights.is_some() && shares.mode != HaulFalloff::Vertex;
    if !meets && !flat {
        return super::poly_haul_falloff::extruded(source, selected, push, shares.weights);
    }
    piece_by_piece(source, pieces, shares, |mesh, piece, shares| {
        extrude_piece(mesh, piece, push, shares)
    })
}

/// Bevel on polygons: inset or outset by Inset and raised by Shift.
fn bevel_polygons(
    source: &Mesh,
    faces: &[u32],
    amount: HaulAmount,
    options: HaulOptions,
    weights: Option<&[f64]>,
) -> Result<HaulOutcome> {
    let HaulAmount { inset, shift, .. } = amount;
    // Nothing yet: a ring of polygons without area helps nobody.
    if inset == 0. && shift == 0. {
        return Ok(keep(source.clone()));
    }
    if let [f] = *faces
        && shift == 0.
        && options.segments == 1
        && !options.square_corner
    {
        return super::poly_haul_falloff::inset(source, f, inset, weights).map(keep);
    }
    let bevel = crate::BevelOptions {
        segments: options.segments,
        // Without an inset there is no room for the squares.
        square: options.square_corner && inset != 0.,
        falloff: crate::BevelFalloff::Vertex,
        ..Default::default()
    };
    let r = crate::bevel_geometry(source, faces, shift, inset, options.group, &bevel, weights)?;
    Ok(HaulOutcome {
        faces: Some(r.selected),
        ..keep(r.mesh)
    })
}

fn offset(
    source: &Mesh,
    selected: &[u32],
    f: u32,
    distance: f64,
    shares: Shares<'_>,
) -> Result<HaulOutcome> {
    let (mesh, _) = offset_piece(source, &[f], distance, shares)?;
    if mesh.faces.len() == source.faces.len() {
        // Every side stretched: the same polygons, moved.
        return Ok(HaulOutcome {
            faces: selected.contains(&f).then(Vec::new),
            ..keep(mesh)
        });
    }
    Ok(hauled(source, selected, f, mesh))
}

/// Offset on the selected polygons: each connected piece moves along its own
/// normal, with the walls of a single polygon round its outline and none
/// between neighbors. They stay selected.
pub(super) fn offset_selection(
    source: &Mesh,
    selected: &[u32],
    distance: f64,
    shares: Shares<'_>,
) -> Result<HaulOutcome> {
    let usable = |&f: &u32| (f as usize) < source.faces.len() && !source.is_polyline(f as usize);
    if distance == 0. || selected.is_empty() || !selected.iter().all(usable) {
        // The checks a whole selection needs.
        return crate::poly_haul::poly_haul_weighted(source, selected, distance, shares.weights)
            .map(keep);
    }
    let pieces = pieces(source, selected);
    piece_by_piece(source, pieces, shares, |mesh, piece, shares| {
        offset_piece(mesh, piece, distance, shares)
    })
}

/// `haul` on one of `pieces` after the other. Each gives its mesh and where the
/// piece is in it; they end up selected.
fn piece_by_piece(
    source: &Mesh,
    mut pieces: Vec<Vec<u32>>,
    shares: Shares<'_>,
    haul: impl Fn(&Mesh, &[u32], Shares<'_>) -> Result<(Mesh, Vec<u32>)>,
) -> Result<HaulOutcome> {
    if let [piece] = pieces.as_slice() {
        let (mesh, caps) = haul(source, piece, shares)?;
        return Ok(HaulOutcome {
            faces: Some(caps),
            ..keep(mesh)
        });
    }
    let mut mesh = source.clone();
    let mode = shares.mode;
    let mut weights = shares.weights.map(<[f64]>::to_vec);
    let mut done: Vec<u32> = Vec::new();
    while let Some(piece) = pieces.pop() {
        // One before it cut it away.
        if piece.is_empty() {
            continue;
        }
        let (next, caps) = haul(
            &mesh,
            &piece,
            Shares {
                weights: weights.as_deref(),
                mode,
            },
        )?;
        // The pieces share no points, so the others are where they were.
        for other in &mut pieces {
            *other = still_there(&mesh, other, &next);
        }
        done = still_there(&mesh, &done, &next);
        done.extend(caps);
        weights = weights.map(|w| super::poly_haul_falloff::weights_after(&mesh, &w, &next));
        mesh = next;
    }
    done.sort_unstable();
    Ok(HaulOutcome {
        faces: Some(done),
        ..keep(mesh)
    })
}

/// `faces` in groups that share no points.
fn pieces(source: &Mesh, faces: &[u32]) -> Vec<Vec<u32>> {
    let faces: BTreeSet<u32> = faces.iter().copied().collect();
    let mut users: HashMap<u32, Vec<u32>> = Default::default();
    for &f in &faces {
        for &v in &source.faces[f as usize].vertices {
            users.entry(v).or_default().push(f);
        }
    }
    let mut left = faces;
    let mut out = Vec::new();
    while let Some(first) = left.pop_first() {
        let mut piece = vec![first];
        let mut at = 0;
        while let Some(&f) = piece.get(at) {
            at += 1;
            let near = source.faces[f as usize].vertices.iter();
            for &g in near.flat_map(|v| &users[v]) {
                if left.remove(&g) {
                    piece.push(g);
                }
            }
        }
        piece.sort_unstable();
        out.push(piece);
    }
    out
}

type Sides = Vec<(u32, u32)>;

/// The sides round `piece`, and those of them that stretch when it moves along
/// `up`. One with no neighbour gets a wall.
fn outline_sides(source: &Mesh, piece: &[u32], up: DVec3) -> (Sides, Sides) {
    let square = PUSH_ANGLE_LIMIT.to_radians().sin();
    let sides = |f: u32| {
        let ring = &source.faces[f as usize].vertices;
        (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()]))
    };
    let own: HashSet<(u32, u32)> = piece.iter().flat_map(|&f| sides(f)).collect();
    let inside: BTreeSet<u32> = piece.iter().copied().collect();
    let mut lean: HashMap<(u32, u32), f64> = Default::default();
    for g in (0..source.faces.len() as u32).filter(|g| !inside.contains(g)) {
        if source.is_polyline(g as usize) {
            continue;
        }
        for (a, b) in sides(g) {
            let side = [(b, a), (a, b)].into_iter().find(|s| own.contains(s));
            if let Some(side) = side {
                let to = || source.normal(g as usize).normalize_or_zero().dot(up);
                lean.entry(side).or_insert_with(to);
            }
        }
    }
    let outline: Sides = (piece.iter().flat_map(|&f| sides(f)))
        .filter(|&(a, b)| !own.contains(&(b, a)))
        .collect();
    let stretch: Sides = (outline.iter().copied())
        .filter(|side| lean.get(side).is_some_and(|d| d.abs() <= square))
        .collect();
    (outline, stretch)
}

/// Polygons `piece`, which hang together, moved along their normal, and where
/// they are afterwards.
fn offset_piece(
    source: &Mesh,
    piece: &[u32],
    distance: f64,
    shares: Shares<'_>,
) -> Result<(Mesh, Vec<u32>)> {
    let up = (piece.iter())
        .map(|&f| source.normal(f as usize))
        .sum::<DVec3>()
        .try_normalize()
        .ok_or("Poly Haul: that polygon has no area")?;
    let (outline, mut stretch) = outline_sides(source, piece, up);
    let push = up * distance;
    let haul = Haul {
        piece,
        push,
        stretched: &stretch,
    };
    // First: just touching what it reaches, a plain move has polygons without
    // area.
    if let Some(mesh) = joined(source, &haul, shares.weights) {
        let caps = moved(source, piece, push, &mesh);
        return Ok((mesh, caps));
    }
    if (stretch.len() == outline.len() || distance == 0.)
        && let Some(mesh) = shares.slid(source, piece, distance)
    {
        return Ok((mesh?, piece.to_vec()));
    }
    let raised = shares.raised(source, piece, push)?;
    let caps = raised.faces.unwrap_or_else(|| piece.to_vec());
    // A side the falloff doesn't reach got no wall to join to its neighbour.
    stretch.retain(|&side| !shares.leaves(source, piece, side));
    if stretch.is_empty() {
        let mesh = super::poly_haul_join::meeting_corners(raised.mesh, &caps)?;
        return Ok((mesh, caps));
    }
    // A wall in line with its neighbour is that neighbour, stretched.
    let mesh = crate::edge_delete_geometry(&raised.mesh, &stretch)?;
    let points: BTreeSet<u32> = outline.iter().flat_map(|&(a, b)| [a, b]).collect();
    let corners = (points.iter())
        .map(|&v| place(source.vertices[v as usize]))
        .collect();
    let mesh = without_spikes(mesh, &corners)?;
    let caps = still_there(&raised.mesh, &caps, &mesh);
    let mesh = super::poly_haul_join::meeting_corners(mesh, &caps)?;
    Ok((mesh, caps))
}

/// `mesh` after a polygon with its corners at `corners` was pushed in. A
/// stretched neighbour got shorter, but where a wall starts it still runs up
/// to the old corner and back down the same line. Here it stops at the new
/// corner, and the polygon beside it gets that point on its side, so the
/// surface stays closed.
fn without_spikes(mut mesh: Mesh, corners: &HashSet<Place>) -> Result<Mesh> {
    // A corner has at most two stretched neighbours.
    for _ in 0..corners.len() * 2 {
        let Some(spike) = find_spike(&mesh, corners) else {
            return Ok(mesh);
        };
        mesh = cut_spike(&mesh, &spike)?;
    }
    Ok(mesh)
}

/// A point's exact place.
type Place = [u64; 3];

fn place(p: DVec3) -> Place {
    p.to_array().map(f64::to_bits)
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

fn find_spike(mesh: &Mesh, corners: &HashSet<Place>) -> Option<Spike> {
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
            .filter(|&i| corners.contains(&place(at(ring[i]))))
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
            if let Some(mesh) = without_corner(source, point)? {
                return Ok(removed(source, selected, mesh));
            }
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
        HaulTarget::None
        | HaulTarget::Selection
        | HaulTarget::Points(..)
        | HaulTarget::SideThenPolygon { .. } => {
            return Err("Poly Haul: click what to remove".into());
        }
    };
    Ok(removed(source, selected, mesh))
}

fn removed(source: &Mesh, selected: &[u32], mesh: Mesh) -> HaulOutcome {
    HaulOutcome {
        faces: Some(still_there(source, selected, &mesh)),
        ..keep(mesh)
    }
}

/// `source` without a sheet's outer corner, a `point` that one polygon has: it
/// stays, with the corners it has left. `None` for any other point, and on a
/// triangle, which goes.
fn without_corner(source: &Mesh, point: u32) -> Result<Option<Mesh>> {
    let mut on = source.faces.iter().filter(|f| f.vertices.contains(&point));
    let (Some(only), None) = (on.next(), on.next()) else {
        return Ok(None);
    };
    if only.vertices.len() < 4 {
        return Ok(None);
    }
    let point: BTreeSet<u32> = [point].into();
    let mesh = crate::vertex_commands::remove_from_polygons(source, &point)?;
    let mesh = crate::mesh_cleanup::remove_unreferenced(&mesh, Some(&point))?.mesh;
    Ok(Some(mesh))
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
    mark_flat(&mut out);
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

/// Slide with Duplicate on a point: the point stays, and the polygon the drag
/// heads into becomes one triangle from each of its sides to the copy, wherever
/// that ends up (whole tool, Duplicate). On the line of a side its triangle has
/// no area yet, and opens as the copy leaves the line.
pub(super) fn slide_point_copy(
    source: &Mesh,
    target: HaulTarget,
    vector: DVec3,
) -> Result<HaulOutcome> {
    check(source, target)?;
    let HaulTarget::Point { point, polygon } = target else {
        return Err("Poly Haul: Duplicate copies edges and points; drag one".into());
    };
    if !vector.is_finite() {
        return Err("Poly Haul Slide must be finite".into());
    }
    if vector == DVec3::ZERO {
        return Ok(keep(source.clone()));
    }
    let f = polygon as usize;
    let ring = &source.faces[f].vertices;
    let copy = source.vertices[point as usize] + vector;
    if source.is_polyline(f) || !ring.contains(&point) {
        return Err("Poly Haul: drag the copy towards a polygon at that point".into());
    }
    let sides = ring.len();
    let added = source.vertices.len() as u32;
    let blend = crate::boolean::corner_blend(source, f, copy);
    let triangle = |i: usize| OutFace {
        template: f,
        vertices: vec![ring[i], ring[(i + 1) % sides], added],
        donors: vec![Some((f, i)), Some((f, (i + 1) % sides)), None],
        blends: vec![None, None, Some(blend.clone())],
    };
    // The first takes the polygon's place, so the others keep their numbers.
    let mut faces: Vec<OutFace> = (source.faces.iter().enumerate())
        .map(|(g, face)| OutFace::copy(source, g, face.vertices.clone()))
        .collect();
    faces[f] = triangle(0);
    faces.extend((1..sides).map(triangle));
    let mut vertices = source.vertices.clone();
    vertices.push(copy);
    let origin = [(added, PointOrigin::Copy(point))];
    let mut out = rebuilt_blending(source, vertices, faces, origin.as_slice(), "Poly Haul")?;
    mark_flat(&mut out);
    out.validate()?;
    Ok(keep(out))
}

/// Record the polygons of `mesh` that have no area.
fn mark_flat(mesh: &mut Mesh) {
    for f in 0..mesh.faces.len() {
        if !mesh.is_polyline(f) && mesh.normal(f) == DVec3::ZERO {
            mesh.attributes.degenerate_faces.insert(f as u32);
        }
    }
}

/// How far polygon `f` can be pushed in before the sides it runs along end, or
/// `None` where they don't all run along with it, or end at different depths.
pub fn haul_side_end(source: &Mesh, f: u32) -> Option<f64> {
    let up = normal(source, f).ok()?;
    let (outline, stretch) = outline_sides(source, &[f], up);
    if stretch.len() != outline.len() {
        return None;
    }
    let corners = &source.faces[f as usize].vertices;
    let mut end: Option<f64> = None;
    for face in &source.faces {
        let ring = &face.vertices;
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            for (from, to) in [(a, b), (b, a)] {
                if !corners.contains(&from) {
                    continue;
                }
                let way = source.vertices[to as usize] - source.vertices[from as usize];
                let deep = -way.dot(up);
                if deep <= ON_SIDE || way.reject_from(up).length() > deep * ON_SIDE {
                    continue;
                }
                if end.is_some_and(|end| (end - deep).abs() > ON_SIDE) {
                    return None;
                }
                end = Some(deep);
            }
        }
    }
    end
}
