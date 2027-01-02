//! Poly Haul's Offset and Extrude pushed right through a solid: the walls
//! join what they reach and the inside goes, which leaves a clean hole.
//!
//! Only a polygon of a closed solid pushed inward joins. Pulled into another
//! part of the mesh, or pushed through an open one, the polygons stay as they
//! are (docs/questions/poly-haul.md, PHW-21). Two corners raised from one point
//! to one place join too.
use super::poly_haul_pick::still_there;
use crate::boolean::{BooleanOp, Gathered, Input, bbox, boolean_with};
use crate::boolean_smoothing::Kinds;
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

/// One polygon's haul, as the joining looks at it.
pub(super) struct Haul<'a> {
    pub f: u32,
    pub push: DVec3,
    /// Its sides that Offset stretches instead of giving them a wall.
    pub stretched: &'a [(u32, u32)],
}

/// `source` after `haul`, where it runs into the rest of its own solid: pushed
/// in, the space it sweeps is cut out; pulled out, that space is filled. `None`
/// under a falloff, and where it reaches nothing or there's no solid.
pub(super) fn joined(source: &Mesh, haul: &Haul<'_>, weights: Option<&[f64]>) -> Option<Mesh> {
    let &Haul { f, push, .. } = haul;
    if weights.is_some() || push == DVec3::ZERO {
        return None;
    }
    let inward = push.dot(source.normal(f as usize)) < 0.;
    let solid = solid_of(source, f);
    let meets = if inward {
        meets_inside(source, &solid, haul)
    } else {
        meets_head_on(source, &solid, f, push)
    };
    if !meets {
        return None;
    }
    let gathered = gather(source, solid, f, push, inward).ok()?;
    let op = if inward {
        BooleanOp::Subtract
    } else {
        BooleanOp::Union
    };
    let (mesh, _) =
        boolean_with(&gathered, op, "Poly Haul", true, Kinds::Keep, false).map_err(|e| eprintln!("DBG {e}")).ok()?;
    // A haul that reached nothing leaves every other polygon alone.
    let others: Vec<u32> = (0..source.faces.len() as u32).filter(|&o| o != f).collect();
    if still_there(source, &others, &mesh).len() == others.len() {
        return None;
    }
    if haul.stretched.is_empty() {
        return Some(mesh);
    }
    let r = unwalled(source, haul, mesh, inward);
    eprintln!("DBG {:?}", r.as_ref().err());
    r.ok()
}

/// The polygons joined to `f` through shared points.
fn solid_of(source: &Mesh, f: u32) -> Vec<usize> {
    let mut at_point = vec![Vec::new(); source.vertices.len()];
    for (i, face) in source.faces.iter().enumerate() {
        for &v in &face.vertices {
            at_point[v as usize].push(i);
        }
    }
    let mut seen = vec![false; source.faces.len()];
    seen[f as usize] = true;
    let mut next = vec![f as usize];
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

/// Pushed in, `haul` may meet another polygon of the solid: a quick look, so
/// that a pocket doesn't cost a whole cut on every move.
fn meets_inside(source: &Mesh, solid: &[usize], haul: &Haul<'_>) -> bool {
    let walled = haul.stretched.is_empty();
    let stretches = haul.stretched.len() == source.faces[haul.f as usize].vertices.len();
    (walled && reaches_others(source, solid, haul.f, haul.push))
        || ((walled || stretches) && widens_a_gap(source, solid, haul))
}

/// A polygon beside the hauled one leads the other way, square to it: a gap's
/// floor, which the haul makes longer.
fn widens_a_gap(source: &Mesh, solid: &[usize], haul: &Haul<'_>) -> bool {
    let way = haul.push.normalize_or_zero();
    let own: HashSet<(u32, u32)> = sides(source, haul.f as usize).collect();
    solid.iter().any(|&g| {
        let up = source.normal(g).normalize_or_zero();
        up.dot(way).abs() < SQUARE
            && sides(source, g).any(|(a, b)| {
                let side = source.vertices[b as usize] - source.vertices[a as usize];
                own.contains(&(b, a)) && up.cross(side).dot(way) < 0.
            })
    })
}

fn sides(mesh: &Mesh, f: usize) -> impl Iterator<Item = (u32, u32)> {
    let ring = &mesh.faces[f].vertices;
    (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()]))
}

fn corners(mesh: &Mesh, f: usize) -> impl Iterator<Item = DVec3> {
    let ring = mesh.faces[f].vertices.iter();
    ring.map(|&v| mesh.vertices[v as usize])
}

/// Some other polygon of the solid may lie in the way, by their boxes.
fn reaches_others(source: &Mesh, solid: &[usize], f: u32, push: DVec3) -> bool {
    let mut swept: Vec<DVec3> = corners(source, f as usize).collect();
    swept.extend(swept.clone().into_iter().map(|p| p + push));
    let (low, high) = bbox(&swept);
    let touch = DVec3::splat((high - low).length() * TOUCH_SHARE);
    solid.iter().filter(|&&o| o != f as usize).any(|&o| {
        let (a, b) = bbox(&corners(source, o).collect::<Vec<_>>());
        (a + touch).cmplt(high).all() && (b - touch).cmpgt(low).all()
    })
}

/// Pulled out, `f` runs into or just touches a polygon that faces it, and
/// nothing that leans is in the way: what becomes of a leaning one wasn't
/// measured (PHW-21).
fn meets_head_on(source: &Mesh, solid: &[usize], f: u32, push: DVec3) -> bool {
    let way = push.normalize_or_zero();
    // Seen along the haul, with the polygon's first side across.
    let ring: Vec<DVec3> = corners(source, f as usize).collect();
    let across = (ring[1] - ring[0]).reject_from(way).normalize_or_zero();
    let seen = DMat3::from_cols(across, way.cross(across), way).transpose();
    let (low, high) = bbox(&ring.iter().map(|&p| seen * p).collect::<Vec<_>>());
    let length = push.length();
    let touch = ((high - low).length() + length) * TOUCH_SHARE;
    let mut met = false;
    for &o in solid.iter().filter(|&&o| o != f as usize) {
        let there: Vec<DVec3> = corners(source, o).map(|p| seen * p).collect();
        let (a, b) = bbox(&there);
        let beside = a.x > high.x - touch
            || b.x < low.x + touch
            || a.y > high.y - touch
            || b.y < low.y + touch;
        if beside || b.z < high.z + touch || a.z > high.z + length + touch {
            continue;
        }
        let turn = source.normal(o).normalize_or_zero().dot(way);
        if turn.abs() > SQUARE && turn.abs() < 1. - SQUARE {
            return false;
        }
        met |= turn < 0.;
    }
    met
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
        (mesh.vertices.iter().position(|q| q.distance(p) < SAME_PLACE)).map(|v| v as u32)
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
    if inward {
        crate::edge_commands::dissolve(&mesh, &seams)
    } else {
        crate::edge_delete_geometry(&mesh, &seams)
    }
}

/// The solid, and the space `f` sweeps through to cut out of it.
fn gather(
    source: &Mesh,
    solid: Vec<usize>,
    f: u32,
    push: DVec3,
    inward: bool,
) -> Result<Gathered> {
    let mut combined = source.clone();
    let point_offset = combined.vertices.len() as u32;
    let first = combined.faces.len();
    crate::append_mesh(&mut combined, swept(source, f, push, inward))?;
    let inside: HashSet<usize> = solid.iter().copied().collect();
    Ok(Gathered {
        target: Input {
            item: 0,
            name: "mesh".into(),
            faces: solid,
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

/// The closed shape between `f` and `f` moved by `push`, in `f`'s material.
fn swept(source: &Mesh, f: u32, push: DVec3, inward: bool) -> Mesh {
    let face = &source.faces[f as usize];
    let sides = face.vertices.len() as u32;
    let near: Vec<DVec3> = (face.vertices.iter())
        .map(|&v| source.vertices[v as usize])
        .collect();
    let far: Vec<DVec3> = near.iter().map(|&p| p + push).collect();
    // Facing out, whichever way the sweep goes.
    let polygon = |mut vertices: Vec<u32>| {
        if !inward {
            vertices.reverse();
        }
        Face {
            vertices,
            uv: None,
            ..face.clone()
        }
    };
    let walls = (0..sides).map(|i| {
        let j = (i + 1) % sides;
        polygon(vec![j, i, i + sides, j + sides])
    });
    let ends = [
        polygon((0..sides).collect()),
        polygon((sides..2 * sides).rev().collect()),
    ];
    Mesh {
        vertices: near.into_iter().chain(far).collect(),
        faces: ends.into_iter().chain(walls).collect::<Vec<_>>().into(),
        ..Mesh::default()
    }
}
