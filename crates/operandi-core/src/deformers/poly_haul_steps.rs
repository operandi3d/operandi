//! Poly Haul's Falloff Mode (whole tool, section 6): whether a falloff moves
//! each corner by its own share, or keeps the hauled polygons flat.
//!
//! The share at a polygon's or a group's middle is read as the mean of its
//! corners' shares, as Shift does (FOM-05).
use super::poly_haul_falloff::{extruded, is_still};
use super::poly_haul_modes::HaulOutcome;
use crate::geometry::mesh_carry::{OutFace, PointOrigin, rebuilt_blending};
use crate::polygons::falloff_topology::mean_corner_weight;
use crate::{Mesh, Result};
use glam::DVec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What a falloff's share is read for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HaulFalloff {
    /// Each corner by its own.
    #[default]
    Vertex,
    /// Each polygon flat, by the share at its middle.
    Polygon,
    /// Polygons that hang together flat, by the share at their middle.
    Group,
}

impl HaulFalloff {
    pub const ALL: [Self; 3] = [Self::Vertex, Self::Polygon, Self::Group];
    pub fn label(self) -> &'static str {
        match self {
            Self::Vertex => "Vertex",
            Self::Polygon => "Polygon",
            Self::Group => "Group",
        }
    }
}

/// Shares this near each other are one height.
const SAME_SHARE: f64 = 1e-12;

/// The weights that make `piece`, polygons that hang together, go `mode`'s
/// way, one per point. `None` where its polygons go different heights.
pub(super) fn level(
    source: &Mesh,
    piece: &[u32],
    mode: HaulFalloff,
    weights: &[f64],
) -> Option<Vec<f64>> {
    let share = match mode {
        HaulFalloff::Vertex => return Some(weights.to_vec()),
        HaulFalloff::Group => {
            let points = points_of(source, piece);
            points.iter().map(|&v| weights[v as usize]).sum::<f64>() / points.len() as f64
        }
        HaulFalloff::Polygon => {
            let mut shares =
                (piece.iter()).map(|&f| mean_corner_weight(source, f as usize, weights));
            let first = shares.next()?;
            if shares.any(|share| (share - first).abs() > SAME_SHARE) {
                return None;
            }
            first
        }
    };
    let mut level = weights.to_vec();
    for v in points_of(source, piece) {
        level[v as usize] = share;
    }
    Some(level)
}

fn points_of(source: &Mesh, piece: &[u32]) -> BTreeSet<u32> {
    (piece.iter())
        .flat_map(|&f| source.faces[f as usize].vertices.iter().copied())
        .collect()
}

/// A falloff as a haul reads it.
#[derive(Clone, Copy)]
pub(super) struct Shares<'a> {
    /// One per point; `None` without a falloff.
    pub weights: Option<&'a [f64]>,
    pub mode: HaulFalloff,
}

impl Shares<'_> {
    /// `piece` raised by `push` with walls round it: [`extruded`], and with
    /// steps where its polygons go different heights.
    pub(super) fn raised(self, source: &Mesh, piece: &[u32], push: DVec3) -> Result<HaulOutcome> {
        let Some(weights) = self.weights else {
            return extruded(source, piece, push, None);
        };
        match level(source, piece, self.mode, weights) {
            Some(level) => extruded(source, piece, push, Some(&level)),
            None => stepped(source, piece, push, weights),
        }
    }

    /// `piece` moved by `distance` along its normal with no walls. `None` where
    /// it needs some, between its own polygons.
    pub(super) fn slid(self, source: &Mesh, piece: &[u32], distance: f64) -> Option<Result<Mesh>> {
        let level = match self.weights {
            Some(weights) => Some(level(source, piece, self.mode, weights)?),
            None => None,
        };
        let level = level.as_deref();
        Some(crate::poly_haul::poly_haul_weighted(
            source, piece, distance, level,
        ))
    }

    /// Whether the side from `a` to `b` of a polygon of `piece` stays where it
    /// is, so that it gets no wall.
    pub(super) fn leaves(self, source: &Mesh, piece: &[u32], (a, b): (u32, u32)) -> bool {
        let Some(weights) = self.weights else {
            return false;
        };
        if let Some(level) = level(source, piece, self.mode, weights) {
            return is_still(Some(&level), a) && is_still(Some(&level), b);
        }
        (piece.iter())
            .filter(|&&f| sides(source, f).any(|(_, side)| side == (a, b)))
            .all(|&f| mean_corner_weight(source, f as usize, weights).abs() <= SAME_SHARE)
    }
}

fn sides(mesh: &Mesh, f: u32) -> impl Iterator<Item = (usize, (u32, u32))> + '_ {
    let ring = &mesh.faces[f as usize].vertices;
    (0..ring.len()).map(move |i| (i, (ring[i], ring[(i + 1) % ring.len()])))
}

/// The points above one corner, lowest share first. The corner itself is the
/// one at share 0.
type Column = Vec<(f64, u32)>;

fn point_at(column: &Column, share: f64) -> u32 {
    let here = column
        .iter()
        .find(|(at, _)| (at - share).abs() <= SAME_SHARE);
    here.map_or(column[0].1, |&(_, v)| v)
}

/// The points between two shares, in order from the first.
fn between(column: &Column, from: f64, to: f64) -> Vec<u32> {
    let (low, high) = (from.min(to) + SAME_SHARE, from.max(to) - SAME_SHARE);
    let inside = column.iter().filter(|(at, _)| *at > low && *at < high);
    let mut points: Vec<u32> = inside.map(|&(_, v)| v).collect();
    if from > to {
        points.reverse();
    }
    points
}

/// Each polygon of `piece` flat at its own share of `push`.
fn stepped(source: &Mesh, piece: &[u32], push: DVec3, weights: &[f64]) -> Result<HaulOutcome> {
    let shares: HashMap<u32, f64> = (piece.iter())
        .map(|&f| (f, mean_corner_weight(source, f as usize, weights)))
        .collect();
    let mut vertices = source.vertices.clone();
    let mut origins = Vec::new();
    let mut columns: BTreeMap<u32, Column> = BTreeMap::new();
    let mut on: HashMap<(u32, u32), u32> = HashMap::new();
    for &f in piece {
        for (_, (a, b)) in sides(source, f) {
            on.insert((a, b), f);
            let column = columns.entry(a).or_insert_with(|| vec![(0., a)]);
            let share = shares[&f];
            if column.iter().all(|(at, _)| (at - share).abs() > SAME_SHARE) {
                let point = vertices.len() as u32;
                vertices.push(source.vertices[a as usize] + push * share);
                origins.push((point, PointOrigin::Copy(a)));
                column.push((share, point));
            }
        }
    }
    for column in columns.values_mut() {
        column.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    let mut faces: Vec<OutFace> = (source.faces.iter().enumerate())
        .map(|(f, face)| OutFace::copy(source, f, face.vertices.clone()))
        .collect();
    for &f in piece {
        let share = shares[&f];
        for v in &mut faces[f as usize].vertices {
            *v = point_at(&columns[v], share);
        }
        let n = source.faces[f as usize].vertices.len();
        for (i, (a, b)) in sides(source, f) {
            // Down to the neighbor in the piece, or to the old side.
            let foot = on.get(&(b, a)).map_or(0., |g| shares[g]);
            let inner = on.contains_key(&(b, a));
            if (share - foot).abs() <= SAME_SHARE || (inner && share < foot) {
                continue;
            }
            let (left, right) = (&columns[&a], &columns[&b]);
            let mut up = vec![point_at(right, foot)];
            up.extend(between(right, foot, share));
            up.push(point_at(right, share));
            let mut down = vec![point_at(left, share)];
            down.extend(between(left, share, foot));
            down.push(point_at(left, foot));
            let corner = |c: usize, points: &[u32]| vec![Some((f as usize, c)); points.len()];
            let mut donors = corner((i + 1) % n, &up);
            donors.extend(corner(i, &down));
            up.extend(down);
            faces.push(OutFace {
                template: f as usize,
                vertices: up,
                donors,
                blends: Vec::new(),
            });
        }
    }
    let mesh = rebuilt_blending(source, vertices, faces, origins.as_slice(), "Poly Haul")?;
    // A corner in the middle of the piece has no old side left.
    let corners = points_of(source, piece);
    let mesh = crate::mesh_cleanup::remove_unreferenced(&mesh, Some(&corners))?.mesh;
    mesh.validate()?;
    Ok(HaulOutcome {
        mesh,
        faces: Some(piece.to_vec()),
        points: None,
    })
}
