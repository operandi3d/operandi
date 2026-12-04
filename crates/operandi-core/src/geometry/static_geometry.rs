//! A mesh nobody edits, held small (huge-scene-memory spec, HS-11).
//!
//! An editable `Mesh` keeps a record per polygon (its own list of points,
//! its material's name, a list per polygon per map): about 310 bytes a
//! triangle on a CAD file with UVs, so 14.6 GB for a 47-million-triangle
//! import (measured 2026-12-04). That layout is what lets a tool change
//! one polygon cheaply. A Static Mesh never changes, so it can hold the
//! same data as a few long lists instead: every corner's point in one
//! list, each distinct material record once with the runs of polygons
//! that use it, and each map's distinct values once with a number per
//! corner. About 45 bytes a triangle plus the maps' values.
//!
//! `StaticGeometry::of` and `StaticGeometry::mesh` are exact inverses:
//! the mesh that comes back equals the one that went in, whatever it
//! held. What doesn't fit the compact lists (a map whose lists don't
//! match its polygons' corners, selection sets, typed maps) is kept as it
//! was (`rest`).
use crate::fxhash::FxHashMap;
use crate::{Face, Mesh, MeshAttributes, Shared};
use glam::{DVec2, DVec3, DVec4};
use std::collections::BTreeMap;

/// A corner without a value in a map (`CornerMap::index`).
const NONE: u32 = u32::MAX;

/// An editable mesh's lists for one map: per polygon, per corner.
type Lists<T> = Vec<Vec<Option<T>>>;

/// What the polygons of one run have in common (`Face` without its
/// points).
#[derive(Clone, Debug, PartialEq)]
struct Surface {
    material: String,
    smooth: bool,
    part: Option<String>,
    material_label: Option<String>,
}

impl Surface {
    fn of(face: &Face) -> Self {
        Self {
            material: face.material.clone(),
            smooth: face.smooth,
            part: face.part.clone(),
            material_label: face.material_label.clone(),
        }
    }

    fn is(&self, face: &Face) -> bool {
        self.smooth == face.smooth
            && self.material == face.material
            && self.part == face.part
            && self.material_label == face.material_label
    }
}

/// A value a map holds per corner, with the bits two equal values share
/// (so each distinct value is stored once, and comes back bit for bit).
trait Value: Copy + PartialEq {
    type Bits: std::hash::Hash + Eq;
    fn bits(&self) -> Self::Bits;
}

impl Value for f64 {
    type Bits = u64;
    fn bits(&self) -> u64 {
        self.to_bits()
    }
}

impl Value for DVec2 {
    type Bits = [u64; 2];
    fn bits(&self) -> [u64; 2] {
        self.to_array().map(f64::to_bits)
    }
}

impl Value for DVec3 {
    type Bits = [u64; 3];
    fn bits(&self) -> [u64; 3] {
        self.to_array().map(f64::to_bits)
    }
}

impl Value for DVec4 {
    type Bits = [u64; 4];
    fn bits(&self) -> [u64; 4] {
        self.to_array().map(f64::to_bits)
    }
}

/// One map over the corners: each distinct value once, and for every
/// corner (in `StaticGeometry::corners` order) the number of its value,
/// or `NONE`.
#[derive(Clone, Debug, PartialEq)]
struct CornerMap<T> {
    values: Vec<T>,
    index: Vec<u32>,
}

impl<T: Value> CornerMap<T> {
    /// `lists` packed, when it has exactly one entry per corner of
    /// `faces`; `None` otherwise (the caller keeps such a map as it is).
    fn of(lists: &Lists<T>, faces: &[Face], corners: usize) -> Option<Self> {
        if lists.len() != faces.len()
            || lists
                .iter()
                .zip(faces)
                .any(|(list, face)| list.len() != face.vertices.len())
        {
            return None;
        }
        let mut seen: FxHashMap<T::Bits, u32> = FxHashMap::default();
        let mut values = Vec::new();
        let mut index = Vec::with_capacity(corners);
        for value in lists.iter().flatten() {
            index.push(match value {
                None => NONE,
                Some(v) => *seen.entry(v.bits()).or_insert_with(|| {
                    values.push(*v);
                    (values.len() - 1) as u32
                }),
            });
        }
        values.shrink_to_fit();
        Some(Self { values, index })
    }

    /// The lists `of` packed, for `polygons` polygons of `count(f)`
    /// corners each.
    fn lists(&self, polygons: usize, count: &dyn Fn(usize) -> usize) -> Lists<T> {
        let mut at = 0;
        (0..polygons)
            .map(|f| {
                let n = count(f);
                let list = self.index[at..at + n]
                    .iter()
                    .map(|&i| (i != NONE).then(|| self.values[i as usize]))
                    .collect();
                at += n;
                list
            })
            .collect()
    }

    fn bytes(&self) -> usize {
        std::mem::size_of_val(&self.values[..]) + std::mem::size_of_val(&self.index[..])
    }
}

/// The maps of one kind, by name: those packed, and (in `rest` or
/// `rest_uv`) those kept as they were.
type Packed<T> = BTreeMap<String, CornerMap<T>>;

/// Packs every map of `maps` that fits, taking it out of `maps`.
fn pack<T: Value>(
    maps: &mut BTreeMap<String, Lists<T>>,
    faces: &[Face],
    corners: usize,
) -> Packed<T> {
    let mut out = Packed::new();
    maps.retain(|name, lists| match CornerMap::of(lists, faces, corners) {
        Some(map) => {
            out.insert(name.clone(), map);
            false
        }
        None => true,
    });
    out
}

/// Puts the packed maps back among `maps`.
fn unpack<T: Value>(
    packed: &Packed<T>,
    maps: &mut BTreeMap<String, Lists<T>>,
    polygons: usize,
    count: &dyn Fn(usize) -> usize,
) {
    for (name, map) in packed {
        maps.insert(name.clone(), map.lists(polygons, count));
    }
}

/// A mesh as a Static Mesh holds it. See the module comment.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticGeometry {
    points: Vec<DVec3>,
    /// Every polygon's points, one polygon after the other.
    corners: Vec<u32>,
    /// Where each polygon's corners start in `corners`, plus the end:
    /// only when some polygon isn't a triangle (a polyline, or a polygon
    /// that couldn't be triangulated). Without it, polygon `f` is
    /// `corners[3f..3f + 3]`.
    starts: Option<Vec<u32>>,
    surfaces: Vec<Surface>,
    /// (first polygon, its `surfaces` entry) of each run of neighbouring
    /// polygons that share one.
    runs: Vec<(u32, u32)>,
    /// `Face::uv`: a polygon without one has `NONE` at all its corners.
    face_uv: Option<CornerMap<DVec2>>,
    uv_maps: Packed<DVec2>,
    normals: Packed<DVec3>,
    weights: Packed<f64>,
    colors: Packed<DVec4>,
    /// UV maps that didn't fit a `CornerMap`, as they were.
    rest_uv: BTreeMap<String, Lists<DVec2>>,
    /// The mesh's other attributes, as they were (without the maps
    /// packed above).
    rest: Shared<MeshAttributes>,
}

impl StaticGeometry {
    /// `mesh`, packed. `None` when it can't be held this way: a polygon
    /// whose own UV list (`Face::uv`) doesn't match its corners, or more
    /// corners than a `u32` counts.
    pub fn of(mesh: &Mesh) -> Option<Self> {
        let faces = &mesh.faces[..];
        let count: usize = faces.iter().map(|f| f.vertices.len()).sum();
        if count >= NONE as usize {
            return None;
        }
        let mut corners = Vec::with_capacity(count);
        let triangles = faces.iter().all(|f| f.vertices.len() == 3);
        let mut starts = (!triangles).then(|| Vec::with_capacity(faces.len() + 1));
        let mut surfaces: Vec<Surface> = Vec::new();
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for (f, face) in faces.iter().enumerate() {
            if let Some(starts) = &mut starts {
                starts.push(corners.len() as u32);
            }
            corners.extend_from_slice(&face.vertices);
            if runs
                .last()
                .is_some_and(|&(_, s)| surfaces[s as usize].is(face))
            {
                continue;
            }
            let surface = surfaces.iter().position(|s| s.is(face)).unwrap_or_else(|| {
                surfaces.push(Surface::of(face));
                surfaces.len() - 1
            });
            runs.push((f as u32, surface as u32));
        }
        if let Some(starts) = &mut starts {
            starts.push(corners.len() as u32);
        }
        let face_uv = if faces.iter().any(|f| f.uv.is_some()) {
            // (A polygon without corners couldn't say whether it had an
            // empty list or none.)
            if faces.iter().any(|f| f.vertices.is_empty()) {
                return None;
            }
            let lists: Option<Lists<DVec2>> = faces
                .iter()
                .map(|f| match &f.uv {
                    None => Some(vec![None; f.vertices.len()]),
                    Some(uv) if uv.len() == f.vertices.len() => {
                        Some(uv.iter().copied().map(Some).collect())
                    }
                    Some(_) => None,
                })
                .collect();
            Some(CornerMap::of(&lists?, faces, count)?)
        } else {
            None
        };
        let mut rest_uv = (*mesh.uv_maps).clone();
        let uv_maps = pack(&mut rest_uv, faces, count);
        let mut rest = (*mesh.attributes).clone();
        let normals = pack(&mut rest.corner_normals, faces, count);
        let weights = pack(&mut rest.corner_weights, faces, count);
        let colors = pack(&mut rest.corner_colors, faces, count);
        Some(Self {
            points: mesh.vertices.clone(),
            corners,
            starts,
            surfaces,
            runs,
            face_uv,
            uv_maps,
            normals,
            weights,
            colors,
            rest_uv,
            rest: Shared::new(rest),
        })
    }

    pub fn polygons(&self) -> usize {
        match &self.starts {
            Some(starts) => starts.len() - 1,
            None => self.corners.len() / 3,
        }
    }

    pub fn points(&self) -> &[DVec3] {
        &self.points
    }

    /// Polygon `f`'s corners in `corners`.
    fn span(&self, f: usize) -> std::ops::Range<usize> {
        match &self.starts {
            Some(starts) => starts[f] as usize..starts[f + 1] as usize,
            None => 3 * f..3 * f + 3,
        }
    }

    /// The editable mesh this was packed from, equal to it in every
    /// field.
    pub fn mesh(&self) -> Mesh {
        let polygons = self.polygons();
        let count = |f: usize| self.span(f).len();
        let face_uv = self.face_uv.as_ref().map(|m| m.lists(polygons, &count));
        let mut faces = Vec::with_capacity(polygons);
        for (r, &(first, surface)) in self.runs.iter().enumerate() {
            let end = self.runs.get(r + 1).map_or(polygons, |n| n.0 as usize);
            let surface = &self.surfaces[surface as usize];
            for f in first as usize..end {
                faces.push(Face {
                    vertices: self.corners[self.span(f)].to_vec(),
                    // A polygon with a UV list has a value at every
                    // corner (`of`); one without has none.
                    uv: face_uv
                        .as_ref()
                        .and_then(|lists| lists[f].iter().copied().collect()),
                    material: surface.material.clone(),
                    smooth: surface.smooth,
                    part: surface.part.clone(),
                    material_label: surface.material_label.clone(),
                });
            }
        }
        let mut uv_maps = self.rest_uv.clone();
        unpack(&self.uv_maps, &mut uv_maps, polygons, &count);
        let mut attributes = (*self.rest).clone();
        unpack(
            &self.normals,
            &mut attributes.corner_normals,
            polygons,
            &count,
        );
        unpack(
            &self.weights,
            &mut attributes.corner_weights,
            polygons,
            &count,
        );
        unpack(
            &self.colors,
            &mut attributes.corner_colors,
            polygons,
            &count,
        );
        Mesh {
            attributes: Shared::new(attributes),
            vertices: self.points.clone(),
            faces: Shared::new(faces),
            uv_maps: Shared::new(uv_maps),
        }
    }

    /// The bytes its long lists take (what grows with the polygon
    /// count; `rest` and the names aren't counted).
    pub fn bytes(&self) -> usize {
        fn maps<T: Value>(maps: &Packed<T>) -> usize {
            maps.values().map(CornerMap::bytes).sum()
        }
        std::mem::size_of_val(&self.points[..])
            + std::mem::size_of_val(&self.corners[..])
            + self.starts.as_ref().map_or(0, |s| s.len() * 4)
            + std::mem::size_of_val(&self.runs[..])
            + self.face_uv.as_ref().map_or(0, CornerMap::bytes)
            + maps(&self.uv_maps)
            + maps(&self.normals)
            + maps(&self.weights)
            + maps(&self.colors)
    }
}
