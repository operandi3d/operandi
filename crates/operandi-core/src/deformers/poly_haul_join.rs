//! Poly Haul's Offset and Extrude where the haul reaches something: pushed
//! in, the space it sweeps is cut out of the solid, right through if it goes
//! that far; pulled out, it joins the wall ahead, of the same solid or of
//! another one in the mesh.
//!
//! Under a falloff, and through an open mesh, the polygons stay as they are
//! (docs/questions/poly-haul.md, PHW-21). Two corners raised from one point to
//! one place join too.
use super::poly_haul_pick::still_there;
use crate::boolean::{BooleanOp, Gathered, Input, bbox, boolean_with};
use crate::boolean_smoothing::Kinds;
use crate::geometry::mesh_carry::{NO_NEW_POINTS, OutFace, rebuilt_blending};
use crate::topology::edge_key;
use crate::{Face, Mesh, Result};
use glam::{DMat3, DMat4, DVec3};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Polygons this near the walls (share of the solid's size) only touch them.
const TOUCH_SHARE: f64 = 1e-9;

/// A polygon leaning less than this (sine) from square to a haul, or from
/// facing it, does.
const SQUARE: f64 = 1e-6;

/// Corners this near each other (metres) are in one place.
const SAME_PLACE: f64 = 1e-9;

/// Two polygons raised the same way from one shared corner meet there again at
/// the top: one point, not two in one place. `raised` are the polygons just
/// hauled. Where a whole side meets another nothing joins (PHW-21).
pub(super) fn meeting_corners(mesh: Mesh, raised: &[u32]) -> Result<Mesh> {
    let corners: BTreeSet<u32> = (raised.iter())
        .flat_map(|&f| mesh.faces[f as usize].vertices.iter().copied())
        .collect();
    let at = |v: u32| mesh.vertices[v as usize];
    let mut by_x: Vec<u32> = corners.iter().copied().collect();
    by_x.sort_by(|&a, &b| at(a).x.total_cmp(&at(b).x));
    let mut pairs: BTreeMap<u32, u32> = BTreeMap::new();
    for v in (0..mesh.vertices.len() as u32).filter(|v| !corners.contains(v)) {
        let first = by_x.partition_point(|&c| at(c).x < at(v).x - SAME_PLACE);
        let corner = (by_x[first..].iter())
            .take_while(|&&c| at(c).x <= at(v).x + SAME_PLACE)
            .find(|&&c| at(c).distance(at(v)) < SAME_PLACE);
        if let Some(&corner) = corner {
            pairs.insert(v, corner);
        }
    }
    if pairs.is_empty() {
        return Ok(mesh);
    }
    // The points each one of a pair has a side to, and the polygons it is on.
    let paired: BTreeSet<u32> = pairs.iter().flat_map(|(&a, &b)| [a, b]).collect();
    let mut beside: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    let mut on: BTreeMap<u32, BTreeSet<usize>> = BTreeMap::new();
    for (f, face) in mesh.faces.iter().enumerate() {
        let ring = &face.vertices;
        for (i, &v) in ring.iter().enumerate().filter(|(_, v)| paired.contains(v)) {
            let (next, last) = ((i + 1) % ring.len(), (i + ring.len() - 1) % ring.len());
            beside
                .entry(v)
                .or_default()
                .extend([ring[next], ring[last]]);
            on.entry(v).or_default().insert(f);
        }
    }
    let share =
        |a, b| matches!((beside.get(a), beside.get(b)), (Some(a), Some(b)) if !a.is_disjoint(b));
    let apart = |a, b| matches!((on.get(a), on.get(b)), (Some(a), Some(b)) if a.is_disjoint(b));
    let alone = |a| beside.get(a).is_some_and(|s| s.is_disjoint(&paired));
    let groups: Vec<_> = (pairs.iter())
        .filter(|&(a, b)| share(a, b) && apart(a, b) && alone(a) && alone(b))
        .map(|(&a, &b)| (vec![a, b], at(a)))
        .collect();
    if groups.is_empty() {
        return Ok(mesh);
    }
    // Four walls then share the side below it.
    Ok(crate::edge_commands::weld_copies(&mesh, &groups, "Poly Haul")?.0)
}

/// The haul of polygons that hang together, as the joining looks at it.
pub(super) struct Haul<'a> {
    pub piece: &'a [u32],
    pub push: DVec3,
    /// The outline's sides that Offset stretches instead of giving them a wall.
    pub stretched: &'a [(u32, u32)],
}

/// How a haul joins what it reaches.
struct Plan {
    op: BooleanOp,
    /// The share of the haul that fills or cuts.
    share: f64,
    /// The polygons it joins, its own solid's included.
    solids: Vec<usize>,
}

/// Whether `haul` runs into something, so that [`joined`] has work.
pub(super) fn meets(source: &Mesh, haul: &Haul<'_>, weights: Option<&[f64]>) -> bool {
    plan(source, haul, weights).is_some()
}

/// `None` under a falloff, and where the haul reaches nothing.
fn plan(source: &Mesh, haul: &Haul<'_>, weights: Option<&[f64]>) -> Option<Plan> {
    let &Haul { piece, push, .. } = haul;
    if weights.is_some() || !push.is_finite() || push == DVec3::ZERO {
        return None;
    }
    let up: DVec3 = piece.iter().map(|&f| source.normal(f as usize)).sum();
    let inward = push.dot(up) < 0.;
    let path = Path::of(source, haul);
    let hauled: HashSet<u32> = piece.iter().copied().collect();
    let ahead: Vec<usize> = (0..source.faces.len())
        .filter(|&o| !hauled.contains(&(o as u32)) && !source.is_polyline(o))
        .filter(|&o| path.reaches(source, o))
        .collect();
    let widens = inward && widens_a_gap(source, haul);
    if ahead.is_empty() && !widens {
        return None;
    }
    let own = solids_of(source, piece);
    let is_own: HashSet<usize> = own.iter().copied().collect();
    let (in_own, others): (Vec<usize>, Vec<usize>) =
        (ahead.into_iter()).partition(|o| is_own.contains(o));
    if inward {
        return (widens || !in_own.is_empty()).then_some(Plan {
            op: BooleanOp::Subtract,
            share: 1.,
            solids: own,
        });
    }
    let op = BooleanOp::Union;
    if in_own.is_empty() {
        // Another solid: the two become one, however deep the haul goes.
        let others: Vec<u32> = others.into_iter().map(|o| o as u32).collect();
        let mut solids = own;
        solids.extend(solids_of(source, &others));
        solids.sort_unstable();
        let share = 1.;
        return Some(Plan { op, share, solids });
    }
    // Filled up to the solid's own wall: past it everything is solid. Both at
    // once wasn't measured.
    let alone = others.is_empty() && piece.len() == 1;
    let share = alone.then(|| path.gap(source, &in_own)).flatten()?;
    let solids = own;
    Some(Plan { op, share, solids })
}

/// `source` after `haul`, where it runs into something: pushed in, the space it
/// sweeps is cut out; pulled out, that space is filled. `None` where it meets
/// nothing, and where there's no solid.
pub(super) fn joined(source: &Mesh, haul: &Haul<'_>, weights: Option<&[f64]>) -> Option<Mesh> {
    let Plan { op, share, solids } = plan(source, haul, weights)?;
    let inward = op == BooleanOp::Subtract;
    let gathered = gather(source, solids, haul, share, inward).ok()?;
    let (mut mesh, _) = boolean_with(&gathered, op, "Poly Haul", true, Kinds::Keep, false).ok()?;
    // That's for a Boolean's own edges. Extrude refuses a mesh that has one.
    if crate::slicing::boolean_seam::boolean_seam(source).is_none() {
        crate::slicing::boolean_seam::set_boolean_seam(&mut mesh, BTreeSet::new());
    }
    // A haul that reached nothing leaves every other polygon alone.
    let hauled: HashSet<u32> = haul.piece.iter().copied().collect();
    let others: Vec<u32> = (0..source.faces.len() as u32)
        .filter(|o| !hauled.contains(o))
        .collect();
    if still_there(source, &others, &mesh).len() == others.len() {
        return None;
    }
    if share < 1. {
        mesh = with_overlap(source, haul, mesh, share).ok()?;
    }
    if haul.stretched.is_empty() {
        return Some(mesh);
    }
    unwalled(source, haul, mesh, inward).ok()
}

/// The polygons joined to `from` through shared points, `from` included.
fn solids_of(source: &Mesh, from: &[u32]) -> Vec<usize> {
    let mut at_point = vec![Vec::new(); source.vertices.len()];
    for (i, face) in source.faces.iter().enumerate() {
        for &v in &face.vertices {
            at_point[v as usize].push(i);
        }
    }
    let mut seen = vec![false; source.faces.len()];
    let mut next: Vec<usize> = from.iter().map(|&f| f as usize).collect();
    for &f in &next {
        seen[f] = true;
    }
    while let Some(i) = next.pop() {
        for &v in &source.faces[i].vertices {
            for o in std::mem::take(&mut at_point[v as usize]) {
                if !std::mem::replace(&mut seen[o], true) {
                    next.push(o);
                }
            }
        }
    }
    (0..seen.len()).filter(|&i| seen[i]).collect()
}

/// A polygon beside the hauled ones leads the other way, square to them: a
/// gap's floor, which the haul makes longer. Only where all sides stretch, or
/// none does.
fn widens_a_gap(source: &Mesh, haul: &Haul<'_>) -> bool {
    let way = haul.push.normalize_or_zero();
    let own: HashSet<(u32, u32)> = outline(source, haul.piece).collect();
    if !haul.stretched.is_empty() && haul.stretched.len() != own.len() {
        return false;
    }
    (0..source.faces.len()).any(|g| {
        let up = source.normal(g).normalize_or_zero();
        up.dot(way).abs() < SQUARE
            && sides(source, g).any(|(a, b)| {
                let side = source.vertices[b as usize] - source.vertices[a as usize];
                own.contains(&(b, a)) && up.cross(side).dot(way) < 0.
            })
    })
}

/// The sides round `piece`, each the way its polygon runs.
fn outline<'a>(source: &'a Mesh, piece: &'a [u32]) -> impl Iterator<Item = (u32, u32)> + 'a {
    let own: HashSet<(u32, u32)> = (piece.iter())
        .flat_map(|&f| sides(source, f as usize))
        .collect();
    (piece.iter())
        .flat_map(|&f| sides(source, f as usize))
        .filter(move |&(a, b)| !own.contains(&(b, a)))
}

fn sides(mesh: &Mesh, f: usize) -> impl Iterator<Item = (u32, u32)> {
    let ring = &mesh.faces[f].vertices;
    (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()]))
}

fn corners(mesh: &Mesh, f: usize) -> impl Iterator<Item = DVec3> {
    let ring = mesh.faces[f].vertices.iter();
    ring.map(|&v| mesh.vertices[v as usize])
}

/// What a haul sweeps through, by its box seen along the way it goes.
struct Path {
    /// Turns places so that the haul goes along Z.
    seen: DMat3,
    low: DVec3,
    high: DVec3,
    length: f64,
    /// Polygons this near only touch.
    touch: f64,
}

impl Path {
    fn of(source: &Mesh, haul: &Haul<'_>) -> Self {
        let way = haul.push.normalize_or_zero();
        // The first side goes across.
        let ring = &source.faces[haul.piece[0] as usize].vertices;
        let [a, b] = [ring[0], ring[1]].map(|v| source.vertices[v as usize]);
        let across = (b - a).reject_from(way).normalize_or_zero();
        let seen = DMat3::from_cols(across, way.cross(across), way).transpose();
        let (low, high) = Self::bounds(seen, source, haul.piece.iter().map(|&f| f as usize));
        let length = haul.push.length();
        Self {
            touch: ((high - low).length() + length) * TOUCH_SHARE,
            seen,
            low,
            high,
            length,
        }
    }

    fn bounds(seen: DMat3, mesh: &Mesh, faces: impl Iterator<Item = usize>) -> (DVec3, DVec3) {
        let there: Vec<DVec3> = (faces.flat_map(|f| corners(mesh, f)))
            .map(|p| seen * p)
            .collect();
        bbox(&there)
    }

    /// Whether polygon `o` may lie ahead, no further than the haul goes. One
    /// that is exactly there counts.
    fn reaches(&self, mesh: &Mesh, o: usize) -> bool {
        let (a, b) = Self::bounds(self.seen, mesh, std::iter::once(o));
        let (low, high, touch) = (self.low, self.high, self.touch);
        let beside = a.x > high.x - touch
            || b.x < low.x + touch
            || a.y > high.y - touch
            || b.y < low.y + touch;
        !(beside || b.z < high.z + touch || a.z > high.z + self.length + touch)
    }

    /// How far ahead the wall made of the polygons `ahead` is, as a share of the
    /// haul. `None` where that isn't one flat wall that faces it: what happens
    /// then wasn't measured (PHW-21).
    fn gap(&self, mesh: &Mesh, ahead: &[usize]) -> Option<f64> {
        let mut wall: Option<f64> = None;
        for &o in ahead {
            let (a, b) = Self::bounds(self.seen, mesh, std::iter::once(o));
            let at = a.z - self.high.z;
            let faces = (self.seen * mesh.normal(o)).z < 0.;
            let flat = b.z - a.z <= self.touch && faces;
            if !flat || wall.is_some_and(|wall| (wall - at).abs() > self.touch) {
                return None;
            }
            wall = Some(at);
        }
        let share = wall? / self.length;
        Some(if share > 1. - TOUCH_SHARE { 1. } else { share })
    }
}

/// `mesh`, filled up to the wall, with the rest of the haul drawn on the
/// solid's sides that it runs along: one polygon each, as measured.
fn with_overlap(source: &Mesh, haul: &Haul<'_>, mut mesh: Mesh, gap: f64) -> Result<Mesh> {
    let at = |v: u32| source.vertices[v as usize];
    for (a, b) in outline(source, haul.piece) {
        // Round the overlap the way its wall runs.
        let [a, b] = [at(a), at(b)];
        let round = [
            a + haul.push * gap,
            b + haul.push * gap,
            b + haul.push,
            a + haul.push,
        ];
        let Some([p, q]) = [point_at(&mesh, round[0]), point_at(&mesh, round[1])]
            .into_iter()
            .collect::<Option<Vec<u32>>>()
            .and_then(|ends| <[u32; 2]>::try_from(ends).ok())
        else {
            continue;
        };
        let out = (b - a).cross(haul.push).normalize_or_zero();
        let runs_along = |&f: &usize| {
            let level = mesh.normal(f).normalize_or_zero().dot(out) > 1. - SQUARE;
            level && sides(&mesh, f).any(|side| side == (p, q))
        };
        if let Some(face) = (0..mesh.faces.len()).find(runs_along) {
            mesh = cut_out(mesh, face, round)?;
        }
    }
    Ok(mesh)
}

fn point_at(mesh: &Mesh, place: DVec3) -> Option<u32> {
    let at = (mesh.vertices.iter()).position(|p| p.distance(place) < SAME_PLACE);
    at.map(|v| v as u32)
}

/// The polygon `face` in two: the part inside `round`, which runs the same way
/// round, and the rest.
fn cut_out(mut mesh: Mesh, face: usize, round: [DVec3; 4]) -> Result<Mesh> {
    let mut part = Vec::new();
    for place in round {
        let on = |mesh: &Mesh| {
            sides(mesh, face).find_map(|(a, b)| {
                let (from, to) = (mesh.vertices[a as usize], mesh.vertices[b as usize]);
                let share = (place - from).dot(to - from) / (to - from).length_squared();
                let inside = share > 0. && share < 1.;
                let near = from.lerp(to, share).distance(place) < SAME_PLACE;
                (inside && near).then_some((a, b, share))
            })
        };
        let point = if let Some(point) = point_at(&mesh, place) {
            point
        } else if let Some((a, b, share)) = on(&mesh) {
            let (next, point) = crate::add_point(&mesh, a, b, share)?;
            mesh = next;
            point
        } else {
            mesh.vertices.push(place);
            mesh.vertices.len() as u32 - 1
        };
        part.push(point);
    }
    // The sides of the rest: the polygon's own, and the part's turned round,
    // without those the two share.
    let inner: Vec<(u32, u32)> = (0..4).map(|i| (part[i], part[(i + 1) % 4])).collect();
    let own: Vec<(u32, u32)> = sides(&mesh, face).collect();
    let mut next: BTreeMap<u32, u32> = BTreeMap::new();
    let kept = own.iter().copied().filter(|side| !inner.contains(side));
    let turned = (inner.iter().copied())
        .filter(|side| !own.contains(side))
        .map(|(a, b)| (b, a));
    for (a, b) in kept.chain(turned) {
        if next.insert(a, b).is_some() {
            return Err("Poly Haul: the overlap touches itself".into());
        }
    }
    let mut rest = Vec::new();
    let mut point = next.keys().next().copied();
    while let Some(now) = point.and_then(|v| next.remove_entry(&v)) {
        rest.push(now.0);
        point = Some(now.1);
    }
    if rest.len() < 3 && next.is_empty() {
        return Ok(mesh);
    }
    if !next.is_empty() {
        return Err("Poly Haul: the overlap is in pieces".into());
    }
    two_from(&mesh, face, rest, part)
}

/// `face` replaced by polygons on the points `rest` and `part`, which lie on it.
fn two_from(mesh: &Mesh, face: usize, rest: Vec<u32>, part: Vec<u32>) -> Result<Mesh> {
    let ring = &mesh.faces[face].vertices;
    let triangles = crate::boolean::blend_triangles(mesh, face);
    let piece = |vertices: Vec<u32>| {
        let donors: Vec<_> = (vertices.iter())
            .map(|v| ring.iter().position(|w| w == v).map(|c| (face, c)))
            .collect();
        let blends = (vertices.iter().zip(&donors)).map(|(&v, donor)| {
            let place = mesh.vertices[v as usize];
            let blend = || crate::boolean::corner_blend_in(mesh, face, &triangles, place);
            donor.is_none().then(blend)
        });
        OutFace {
            template: face,
            blends: blends.collect(),
            donors,
            vertices,
        }
    };
    let mut faces: Vec<OutFace> = (mesh.faces.iter().enumerate())
        .map(|(f, old)| OutFace::copy(mesh, f, old.vertices.clone()))
        .collect();
    faces[face] = piece(rest);
    faces.push(piece(part));
    let points = mesh.vertices.clone();
    rebuilt_blending(mesh, points, faces, NO_NEW_POINTS, "Poly Haul")
}

/// `mesh`, the joined result, with the walls taken into the neighbors Offset
/// stretches. Pulled out, the old corners go with them; pushed in, they stay as
/// points on the sides, as measured.
fn unwalled(source: &Mesh, haul: &Haul<'_>, mesh: Mesh, inward: bool) -> Result<Mesh> {
    let mut on: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for f in 0..mesh.faces.len() {
        for (a, b) in sides(&mesh, f) {
            on.entry(edge_key(a, b)).or_default().push(f);
        }
    }
    let now = |v: u32| {
        let p = source.vertices[v as usize];
        (mesh
            .vertices
            .iter()
            .position(|q| q.distance(p) < SAME_PLACE))
        .map(|v| v as u32)
    };
    // A wall and its neighbor can meet round the old corner too, where a gap's
    // floor was. All of that seam goes.
    let pairs: BTreeSet<Vec<usize>> = (haul.stretched.iter())
        .filter_map(|&(a, b)| on.get(&edge_key(now(a)?, now(b)?)).cloned())
        .filter(|faces| faces.len() == 2)
        .collect();
    let seams: Vec<(u32, u32)> = (on.iter())
        .filter(|(_, faces)| pairs.contains(*faces))
        .map(|(&edge, _)| edge)
        .collect();
    if seams.is_empty() {
        return Ok(mesh);
    }
    let out = crate::edge_commands::dissolve(&mesh, &seams)?;
    if inward {
        return Ok(out);
    }
    let used: BTreeSet<u32> = (mesh.faces.iter())
        .flat_map(|f| f.vertices.iter().copied())
        .collect();
    let old = haul.stretched.iter().filter_map(|&(a, _)| now(a));
    let between = old.filter(|&v| lies_between(&out, v)).collect();
    let out = crate::vertex_commands::remove_from_polygons(&out, &between)?;
    Ok(crate::mesh_cleanup::remove_unreferenced(&out, Some(&used))?.mesh)
}

/// Whether `v` only splits a straight side.
fn lies_between(mesh: &Mesh, v: u32) -> bool {
    let beside: BTreeSet<u32> = (0..mesh.faces.len())
        .flat_map(|f| sides(mesh, f))
        .filter_map(|(a, b)| match v {
            _ if a == v => Some(b),
            _ if b == v => Some(a),
            _ => None,
        })
        .collect();
    let to = |w: &u32| (mesh.vertices[*w as usize] - mesh.vertices[v as usize]).normalize_or_zero();
    let ways: Vec<DVec3> = beside.iter().map(to).collect();
    matches!(ways[..], [one, other] if one.distance(-other) < SQUARE)
}

/// The solids, and the space `haul` sweeps through to cut out of them or to
/// fill.
fn gather(
    source: &Mesh,
    solids: Vec<usize>,
    haul: &Haul<'_>,
    share: f64,
    inward: bool,
) -> Result<Gathered> {
    let mut combined = source.clone();
    let point_offset = combined.vertices.len() as u32;
    let first = combined.faces.len();
    let swept = swept(source, haul.piece, haul.push * share, inward);
    crate::append_mesh(&mut combined, swept)?;
    let inside: HashSet<usize> = solids.iter().copied().collect();
    Ok(Gathered {
        target: Input {
            item: 0,
            name: "mesh".into(),
            faces: solids,
            point_offset: 0,
        },
        drivers: vec![Input {
            item: 1,
            name: "haul".into(),
            faces: (first..combined.faces.len()).collect(),
            point_offset,
        }],
        aside: (0..first).filter(|i| !inside.contains(i)).collect(),
        combined,
        to_world: DMat4::IDENTITY,
    })
}

/// The closed shape between `piece` and `piece` moved by `push`, each wall in
/// the material of the polygon it is on.
fn swept(source: &Mesh, piece: &[u32], push: DVec3, inward: bool) -> Mesh {
    let mut place: BTreeMap<u32, u32> = BTreeMap::new();
    let mut near = Vec::new();
    for &v in piece
        .iter()
        .flat_map(|&f| &source.faces[f as usize].vertices)
    {
        place.entry(v).or_insert_with(|| {
            near.push(source.vertices[v as usize]);
            near.len() as u32 - 1
        });
    }
    let moved = near.len() as u32;
    // Facing out, whichever way the sweep goes.
    let polygon = |f: u32, mut vertices: Vec<u32>| {
        if !inward {
            vertices.reverse();
        }
        Face {
            vertices,
            uv: None,
            ..source.faces[f as usize].clone()
        }
    };
    let round: HashSet<(u32, u32)> = outline(source, piece).collect();
    let mut faces = Vec::new();
    for &f in piece {
        let ring: Vec<u32> = (source.faces[f as usize].vertices.iter())
            .map(|v| place[v])
            .collect();
        faces.push(polygon(f, ring.clone()));
        faces.push(polygon(f, ring.iter().rev().map(|v| v + moved).collect()));
        let walls = sides(source, f as usize).filter(|side| round.contains(side));
        faces.extend(walls.map(|(a, b)| {
            let [i, j] = [place[&a], place[&b]];
            polygon(f, vec![j, i, i + moved, j + moved])
        }));
    }
    let far: Vec<DVec3> = near.iter().map(|&p| p + push).collect();
    near.extend(far);
    Mesh {
        vertices: near,
        faces: faces.into(),
        ..Mesh::default()
    }
}
