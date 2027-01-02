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
use crate::{Face, Mesh, Result};
use glam::{DMat4, DVec3};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Polygons this near the walls (share of the solid's size) only touch them.
const TOUCH_SHARE: f64 = 1e-9;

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

/// `source` with the one polygon in `faces` pushed by `push` out through
/// another side. `None` for several polygons, under a falloff, and where it
/// reaches no other polygon or there's no solid to cut.
pub(super) fn hole_through(
    source: &Mesh,
    faces: &[u32],
    push: DVec3,
    weights: Option<&[f64]>,
) -> Option<Mesh> {
    let &[f] = faces else { return None };
    if weights.is_some() || push.dot(source.normal(f as usize)) >= 0. {
        return None;
    }
    let solid = solid_of(source, f);
    if !reaches_others(source, &solid, f, push) {
        return None;
    }
    let gathered = gather(source, solid, f, push).ok()?;
    let (holed, _) = boolean_with(
        &gathered,
        BooleanOp::Subtract,
        "Poly Haul",
        true,
        Kinds::Keep,
        false,
    )
    .ok()?;
    // A pocket that reached nothing leaves every other polygon alone.
    let others: Vec<u32> = (0..source.faces.len() as u32).filter(|&o| o != f).collect();
    (still_there(source, &others, &holed).len() < others.len()).then_some(holed)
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

/// Some other polygon of the solid may lie in the way: a quick look at
/// boxes, so that a pocket doesn't cost a whole cut on every move.
fn reaches_others(source: &Mesh, solid: &[usize], f: u32, push: DVec3) -> bool {
    let corners = |f: usize| -> Vec<DVec3> {
        let ring = source.faces[f].vertices.iter();
        ring.map(|&v| source.vertices[v as usize]).collect()
    };
    let mut swept = corners(f as usize);
    swept.extend(swept.clone().into_iter().map(|p| p + push));
    let (low, high) = bbox(&swept);
    let touch = DVec3::splat((high - low).length() * TOUCH_SHARE);
    solid.iter().filter(|&&o| o != f as usize).any(|&o| {
        let (a, b) = bbox(&corners(o));
        (a + touch).cmplt(high).all() && (b - touch).cmpgt(low).all()
    })
}

/// The solid, and the space `f` sweeps through to cut out of it.
fn gather(source: &Mesh, solid: Vec<usize>, f: u32, push: DVec3) -> Result<Gathered> {
    let mut combined = source.clone();
    let point_offset = combined.vertices.len() as u32;
    let first = combined.faces.len();
    crate::append_mesh(&mut combined, swept(source, f, push))?;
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
fn swept(source: &Mesh, f: u32, push: DVec3) -> Mesh {
    let face = &source.faces[f as usize];
    let sides = face.vertices.len() as u32;
    let near: Vec<DVec3> = (face.vertices.iter())
        .map(|&v| source.vertices[v as usize])
        .collect();
    let far: Vec<DVec3> = near.iter().map(|&p| p + push).collect();
    let polygon = |vertices: Vec<u32>| Face {
        vertices,
        uv: None,
        ..face.clone()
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
