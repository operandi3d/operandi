//! Import Repeated Meshes as Instances (OBJ import option, off by
//! default; the maintainer asked for it 2026-12-06).
//!
//! OBJ has no instancing: a model with 400 identical bolts writes 400
//! copies of the bolt, each moved into place. With this option on, a mesh
//! that is an exact moved, turned or scaled copy of an earlier one comes
//! in as a Mesh Instance of it (duplication/mesh_instance.rs): the item
//! keeps its own name and place, but shares the first mesh's storage on
//! the CPU and the graphics card. Editing any one of them edits them all,
//! which is why the option is off unless asked for.
//!
//! How a copy is found: meshes with the same point and polygon counts and
//! the same polygon lists (point numbers, materials, smoothing, UVs) are
//! candidates. Four well-spread points of the first mesh give the matrix
//! that carries it onto the candidate; the candidate is a copy only when
//! that matrix puts every point within [`REPEAT_TOLERANCE`] of its size,
//! and the file's own normals (if any) agree too. Mirrored copies don't
//! count (their winding would turn inside out).
//!
//! The approach (signature buckets, a four-point frame, then checking
//! every point) is adapted from Forma's `deduplicate_scene_nodes`
//! (https://github.com/wrong-nebula/forma, `crates/forma-core/src/instancing.rs`
//! at 20fd619dc243f4e904d3c71c2d15c256ec667dbd, GPL-3.0), rewritten for
//! Operandi's import types. Forma's flat-mesh fallback is only a
//! translation; this one also turns and scales flat parts (washers,
//! decals) by standing in their plane's normal for the missing fourth
//! point. Recorded in docs/DEPENDENCIES.md.
use super::{IoOptions, RawMesh};
use crate::{Result, Scene, Transform};
use glam::{DMat3, DMat4, DVec3};
use rayon::prelude::*;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// How far (as a share of the mesh's size, its bounding box diagonal) a
/// copy's point may sit from where the matrix puts it. OBJ files print
/// coordinates to about six figures, so a turned copy never lands
/// exactly; one part in 10,000 (0.05 mm on a 50 cm part) is far below
/// what a viewport shows. Provisional (same figure as Forma's).
pub(crate) const REPEAT_TOLERANCE: f64 = 1e-4;

/// How closely a copy's file normal must point along the source's turned
/// normal (cosine): about half a degree.
const NORMAL_TOLERANCE: f64 = 1e-4;

/// Earlier meshes of the same shape tried before a mesh counts as new.
/// Keeps a file of thousands of same-topology, differently bent tubes
/// from comparing every pair.
const MOST_SOURCES_TRIED: usize = 16;

/// Below this share of the mesh's size cubed, the fourth frame point
/// adds no depth: the mesh is flat (a washer, a decal).
const FLAT_SHARE: f64 = 1e-9;

/// `meshes` with their repeats marked (`RawMesh::copy_of`) when `ext` is
/// OBJ and `options` ask for it; otherwise as they came. A note says how
/// many came in as instances.
pub(crate) fn when_asked(
    ext: &str,
    options: &IoOptions,
    mut meshes: Vec<RawMesh>,
    notes: &mut Vec<String>,
) -> Vec<RawMesh> {
    // Static Mesh items aren't instanced (HS-15 keeps them packed alone).
    if ext != "obj" || !options.obj_instances || options.obj_static_mesh {
        return meshes;
    }
    let found = mark_repeats(&mut meshes);
    if found > 0 {
        notes.push(format!(
            "{found} repeated mesh{} came in as instances",
            if found == 1 { "" } else { "es" }
        ));
    }
    meshes
}

/// Marks each mesh that repeats an earlier one with that mesh's index and
/// the matrix that carries it there. Returns how many were marked.
pub(crate) fn mark_repeats(meshes: &mut [RawMesh]) -> usize {
    let signatures: Vec<Option<u64>> = meshes.par_iter().map(signature).collect();
    let mut buckets: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut frames: HashMap<usize, Option<Frame>> = HashMap::new();
    let mut found = 0;
    for (index, sig) in signatures.into_iter().enumerate() {
        let Some(sig) = sig else { continue };
        let sources = buckets.entry(sig).or_default();
        let mut matched = None;
        for &source in sources.iter().take(MOST_SOURCES_TRIED) {
            let frame = frames
                .entry(source)
                .or_insert_with(|| Frame::of(&meshes[source].points));
            if let Some(matrix) = copy_matrix(&meshes[source], frame.as_ref(), &meshes[index]) {
                matched = Some((source, matrix));
                break;
            }
        }
        match matched {
            Some(copy) => {
                meshes[index].copy_of = Some(copy);
                found += 1;
            }
            None => sources.push(index),
        }
    }
    found
}

/// A new item showing `raw` as an instance of the item already built for
/// the mesh it repeats (`ids` holds the item built for each earlier mesh).
/// `None` when it isn't a repeat or its source wasn't built (left out for
/// its size, say): it is then built as an ordinary mesh.
pub(crate) fn instance_item(
    scene: &mut Scene,
    ids: &[Option<u64>],
    raw: &RawMesh,
) -> Result<Option<u64>> {
    let Some((source, matrix)) = raw.copy_of else {
        return Ok(None);
    };
    let Some(&Some(source_id)) = ids.get(source) else {
        return Ok(None);
    };
    let Some(transform) = transform_for(matrix) else {
        return Ok(None);
    };
    let Some(slot) = scene.item(source_id).map(|i| i.mesh.clone()) else {
        return Ok(None);
    };
    let name = (!raw.name.trim().is_empty()).then(|| raw.name.clone());
    scene.new_mesh_named(name)?;
    let item = scene
        .items
        .last_mut()
        .expect("new_mesh_named added an item");
    item.mesh = slot;
    item.instance_of = Some(source_id);
    item.transform = transform;
    Ok(Some(item.id))
}

/// `matrix` as item channels, when they make it (they always should for
/// a turn, scale and lean with no mirror).
fn transform_for(matrix: DMat4) -> Option<Transform> {
    let transform = crate::item_shear::from_matrix(matrix, &Transform::default())?;
    let scale = matrix
        .abs()
        .to_cols_array()
        .iter()
        .fold(1f64, |a, &b| a.max(b));
    transform
        .matrix()
        .abs_diff_eq(matrix, 1e-9 * scale)
        .then_some(transform)
}

/// A hash of everything a copy must share with its source except point
/// positions: counts, polygon lists, materials, smoothing, UVs and which
/// corners carry normals. `None` for meshes that can't be instanced:
/// too few points to place, or carrying their own material settings.
fn signature(mesh: &RawMesh) -> Option<u64> {
    if mesh.points.len() < 3 || !mesh.materials.is_empty() || mesh.faces.is_empty() {
        return None;
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    mesh.points.len().hash(&mut h);
    mesh.faces.len().hash(&mut h);
    for face in &mesh.faces {
        face.vertices.hash(&mut h);
        face.material.hash(&mut h);
        face.smooth.hash(&mut h);
        match &face.uv {
            None => 0u8.hash(&mut h),
            Some(uv) => {
                for c in uv {
                    c.x.to_bits().hash(&mut h);
                    c.y.to_bits().hash(&mut h);
                }
            }
        }
    }
    mesh.corner_normals.len().hash(&mut h);
    for n in &mesh.corner_normals {
        n.is_some().hash(&mut h);
    }
    Some(h.finish())
}

/// Four well-spread points of a mesh (the first, the farthest from it,
/// the farthest from that line, the farthest from that plane) and the
/// inverse of the matrix their offsets make. For a flat mesh the fourth
/// offset is the plane's normal, scaled to a length.
#[derive(Clone, Copy, Debug)]
struct Frame {
    at: [usize; 4],
    inverse: DMat3,
    size: f64,
    flat: bool,
}

impl Frame {
    fn of(points: &[DVec3]) -> Option<Self> {
        let p0 = *points.first()?;
        let farthest = |score: &dyn Fn(DVec3) -> f64| {
            let mut best = (0, 0.);
            for (i, &p) in points.iter().enumerate() {
                let s = score(p - p0);
                if s > best.1 {
                    best = (i, s);
                }
            }
            best
        };
        let (min, max) = bounds(points);
        let size = (max - min).length();
        if size <= f64::EPSILON {
            return None;
        }
        let (i1, d1) = farthest(&|d| d.length_squared());
        let e1 = points[i1] - p0;
        let (i2, a2) = farthest(&|d| e1.cross(d).length_squared());
        if d1 <= 0. || a2 <= FLAT_SHARE * size.powi(4) {
            return None; // all on one line: nothing fixes the turn
        }
        let e2 = points[i2] - p0;
        let normal = e1.cross(e2);
        let (i3, v3) = farthest(&|d| normal.dot(d).abs());
        let flat = v3 <= FLAT_SHARE * size.powi(3);
        let e3 = if flat { depth(e1, e2) } else { points[i3] - p0 };
        let a = DMat3::from_cols(e1, e2, e3);
        if a.determinant().abs() <= f64::EPSILON * size.powi(3) {
            return None;
        }
        Some(Self {
            at: [0, i1, i2, i3],
            inverse: a.inverse(),
            size,
            flat,
        })
    }
}

/// The third offset for a flat frame: the normal of `e1` and `e2`,
/// scaled to the square root of their area so that turning and scaling
/// carry it the way they carry a real point offset.
fn depth(e1: DVec3, e2: DVec3) -> DVec3 {
    let n = e1.cross(e2);
    n / n.length().sqrt()
}

fn bounds(points: &[DVec3]) -> (DVec3, DVec3) {
    points.iter().fold(
        (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY)),
        |(lo, hi), &p| (lo.min(p), hi.max(p)),
    )
}

/// The matrix carrying `source` onto `copy`, when `copy` is a moved,
/// turned or scaled (not mirrored) copy of it.
fn copy_matrix(source: &RawMesh, frame: Option<&Frame>, copy: &RawMesh) -> Option<DMat4> {
    let frame = frame?;
    if !same_lists(source, copy) {
        return None;
    }
    let [i0, i1, i2, i3] = frame.at;
    let q0 = copy.points[i0];
    let f1 = copy.points[i1] - q0;
    let f2 = copy.points[i2] - q0;
    let f3 = if frame.flat {
        depth(f1, f2)
    } else {
        copy.points[i3] - q0
    };
    let linear = DMat3::from_cols(f1, f2, f3) * frame.inverse;
    let det = linear.determinant();
    if !det.is_finite() || det <= 0. {
        return None;
    }
    let shift = q0 - linear * source.points[i0];
    let tolerance = REPEAT_TOLERANCE * frame.size * det.cbrt();
    let limit = tolerance * tolerance;
    let lands = source
        .points
        .par_iter()
        .zip(&copy.points)
        .all(|(&p, &q)| (linear * p + shift - q).length_squared() <= limit);
    if !lands || !normals_agree(source, copy, linear) {
        return None;
    }
    Some(DMat4::from_mat3_translation(linear, shift))
}

/// Polygon lists equal (the hash can collide).
fn same_lists(a: &RawMesh, b: &RawMesh) -> bool {
    a.points.len() == b.points.len()
        && a.faces.len() == b.faces.len()
        && a.corner_normals.len() == b.corner_normals.len()
        && a.faces.iter().zip(&b.faces).all(|(x, y)| {
            x.vertices == y.vertices
                && x.material == y.material
                && x.smooth == y.smooth
                && x.uv == y.uv
        })
}

/// The file's own normals of `copy` point where `linear` turns
/// `source`'s (normals turn by the inverse transpose).
fn normals_agree(source: &RawMesh, copy: &RawMesh, linear: DMat3) -> bool {
    if source.corner_normals.is_empty() {
        return true;
    }
    let turn = linear.inverse().transpose();
    source
        .corner_normals
        .par_iter()
        .zip(&copy.corner_normals)
        .all(|(a, b)| match (a.get(), b.get()) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                let (a, b) = ((turn * a).normalize_or_zero(), b.normalize_or_zero());
                a == b || a.dot(b) >= 1. - NORMAL_TOLERANCE
            }
            _ => false,
        })
}
