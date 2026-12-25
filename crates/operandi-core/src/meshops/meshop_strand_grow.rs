//! Grow Strands as a Mesh Stack op (`strand.grow`, Operandi's own id):
//! strands grown out of the surface, for hair, fur, grass or cables that
//! a cloth simulates as strands (physics_strands.rs).
//!
//! Roots are scattered over the selected polygons (all of them without a
//! selection) by area, from the seed, so the same settings always give
//! the same strands. Each strand leaves its root along the surface's
//! smooth normal, leans towards −Y by Lean along its length, and winds
//! round its own line by Curl Radius and Curl Turns. Each strand is one
//! open polyline of Segments spans; the root is its first point.
//!
//! Two weight maps come with it: "Strand Roots" (1 on each root, for
//! attaching the roots to a body) and "Strand Along" (0 at the root to 1
//! at the tip). With Pin Roots each root and the point after it are also
//! weighted in the cloth's Pin map, so they ride on the item and hold the
//! strand's direction.
//!
//! Our own design. Names and defaults are provisional (PHYS-Q15).
use crate::curves::CurveKind;
use crate::mesh_stack_builtin::{check, count, distance};
use crate::meshop_curve_common::push_curve;
use crate::meshop_types::{Field, FieldKind, OpContext, OpDef, Typed, TypedOp};
use crate::{Mesh, Result, TypedMap};
use glam::DVec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

pub const ID: &str = "strand.grow";
/// The weight map of the roots.
pub const ROOTS_MAP: &str = "Strand Roots";
/// The weight map of the distance along each strand, 0 to 1.
pub const ALONG_MAP: &str = "Strand Along";
/// The most strands one op grows.
const MOST_STRANDS: u32 = 200_000;
/// The most spans a strand has.
const MOST_SEGMENTS: u32 = 256;
/// Shorter than this a vector has no direction.
const TINY: f64 = 1.0e-12;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct StrandGrowOp {
    /// How many strands.
    pub count: u32,
    /// Each strand's length, metres.
    pub length: f64,
    /// Up to this share shorter, at random.
    pub length_random: f64,
    /// Spans per strand.
    pub segments: u32,
    /// How far each strand turns from the normal towards −Y by its tip,
    /// 0 to 1.
    pub lean: f64,
    /// The radius strands wind round their line by, metres (0: straight).
    pub curl_radius: f64,
    /// How many times a strand winds round over its length.
    pub curl_turns: f64,
    pub seed: u32,
    /// Keep the polygons the strands grow from.
    pub keep_surface: bool,
    /// Weight roots in the Pin map.
    pub pin_roots: bool,
}

impl Default for StrandGrowOp {
    /// Provisional: a sparse short fur.
    fn default() -> Self {
        Self {
            count: 200,
            length: 0.1,
            length_random: 0.2,
            segments: 12,
            lean: 0.0,
            curl_radius: 0.0,
            curl_turns: 3.0,
            seed: 1,
            keep_surface: true,
            pin_roots: false,
        }
    }
}

/// A small deterministic random stream (SplitMix64).
struct Stream(u64);

impl Stream {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A triangle to grow from: its corners and its share of the area so far.
struct Tri {
    corners: [u32; 3],
    upto: f64,
}

impl TypedOp for StrandGrowOp {
    fn run(&self, ctx: &OpContext) -> Result<Mesh> {
        let input = ctx.input;
        let chosen = ctx.chosen()?;
        let faces: Vec<usize> = if chosen.is_empty() {
            (0..input.faces.len()).collect()
        } else {
            chosen.iter().map(|&f| f as usize).collect()
        };
        let tris = triangles(input, &faces);
        let mut out = if self.keep_surface {
            input.clone()
        } else {
            Mesh::default()
        };
        let Some(total) = tris.last().map(|t| t.upto).filter(|a| *a > TINY) else {
            return Ok(out);
        };
        let normals = smooth_normals(input, &faces);
        let count = self.count.min(MOST_STRANDS);
        let segments = self.segments.clamp(1, MOST_SEGMENTS);
        let mut random = Stream(u64::from(self.seed).wrapping_mul(0x2545_F491_4F6C_DD1D));
        let (mut roots, mut pins) = (Vec::new(), Vec::new());
        let mut along = BTreeMap::new();
        for _ in 0..count {
            let pick = random.next() * total;
            let k = tris.partition_point(|t| t.upto < pick).min(tris.len() - 1);
            let (root, normal) = root_on(input, &normals, &tris[k], &mut random);
            let long = self.length * (1.0 - self.length_random.clamp(0.0, 1.0) * random.next());
            let phase = random.next() * std::f64::consts::TAU;
            let points = self.strand(root, normal, (long, phase), segments);
            let first = out.vertices.len() as u32;
            push_curve(&mut out, &points, CurveKind::Line, false, None);
            roots.push(first);
            pins.extend([first, first + 1]);
            for i in 0..=segments {
                along.insert(first + i, vec![f64::from(i) / f64::from(segments)]);
            }
        }
        weight(
            &mut out,
            ROOTS_MAP,
            roots.iter().map(|&r| (r, vec![1.0])).collect(),
        );
        weight(&mut out, ALONG_MAP, along);
        if self.pin_roots {
            crate::physics_cloth::set_weights(&mut out, crate::physics_cloth::PIN_MAP, &pins, true);
        }
        Ok(out)
    }
}

impl StrandGrowOp {
    /// One strand's points from `root` leaving along `normal`, `long`
    /// metres, its curl starting at `phase`.
    fn strand(
        &self,
        root: DVec3,
        normal: DVec3,
        (long, phase): (f64, f64),
        segments: u32,
    ) -> Vec<DVec3> {
        let step = long / f64::from(segments);
        let down = DVec3::NEG_Y;
        let side = normal.any_orthonormal_vector();
        let other = normal.cross(side);
        let lean = self.lean.clamp(0.0, 1.0);
        let mut line = root;
        let mut points = Vec::with_capacity(segments as usize + 1);
        for i in 0..=segments {
            let u = f64::from(i) / f64::from(segments);
            // The curl grows in over the first tenth, so the root leaves
            // the surface along the normal.
            let ramp = (u * 10.0).min(1.0);
            let angle = phase + self.curl_turns * std::f64::consts::TAU * u;
            let curl = (side * angle.cos() + other * angle.sin()) * (self.curl_radius * ramp);
            points.push(line + curl);
            let dir = (normal * (1.0 - lean * u) + down * (lean * u)).normalize_or(normal);
            line += dir * step;
        }
        points
    }
}

/// The selected polygons as triangles (fans), with the area up to each.
fn triangles(mesh: &Mesh, faces: &[usize]) -> Vec<Tri> {
    let mut out = Vec::new();
    let mut upto = 0.0;
    for &f in faces {
        if f >= mesh.faces.len() || mesh.is_polyline(f) {
            continue;
        }
        let v = &mesh.faces[f].vertices;
        if v.len() < 3 {
            continue;
        }
        for pair in v[1..].windows(2) {
            let corners = [v[0], pair[0], pair[1]];
            let [a, b, c] = corners.map(|i| mesh.vertices[i as usize]);
            let area = 0.5 * (b - a).cross(c - a).length();
            if area > TINY {
                upto += area;
                out.push(Tri { corners, upto });
            }
        }
    }
    out
}

/// Each point's normal from the polygons around it, by area.
fn smooth_normals(mesh: &Mesh, faces: &[usize]) -> Vec<DVec3> {
    let mut n = vec![DVec3::ZERO; mesh.vertices.len()];
    for &f in faces {
        if f >= mesh.faces.len() || mesh.is_polyline(f) {
            continue;
        }
        let v = &mesh.faces[f].vertices;
        if v.len() < 3 {
            continue;
        }
        for pair in v[1..].windows(2) {
            let (a, b, c) = (v[0], pair[0], pair[1]);
            let [pa, pb, pc] = [a, b, c].map(|i| mesh.vertices[i as usize]);
            let w = (pb - pa).cross(pc - pa);
            for i in [a, b, c] {
                n[i as usize] += w;
            }
        }
    }
    n
}

/// A random place on `tri` and the smooth normal there.
fn root_on(mesh: &Mesh, normals: &[DVec3], tri: &Tri, random: &mut Stream) -> (DVec3, DVec3) {
    let (mut s, mut t) = (random.next(), random.next());
    if s + t > 1.0 {
        (s, t) = (1.0 - s, 1.0 - t);
    }
    let w = [1.0 - s - t, s, t];
    let [a, b, c] = tri.corners.map(|i| i as usize);
    let p = mesh.vertices[a] * w[0] + mesh.vertices[b] * w[1] + mesh.vertices[c] * w[2];
    let flat = (mesh.vertices[b] - mesh.vertices[a]).cross(mesh.vertices[c] - mesh.vertices[a]);
    let n = normals[a] * w[0] + normals[b] * w[1] + normals[c] * w[2];
    let n = if n.length() > TINY { n } else { flat };
    (p, n.normalize_or(DVec3::Y))
}

/// Sets weight map `name` of `mesh` to `points`.
fn weight(mesh: &mut Mesh, name: &str, points: BTreeMap<u32, Vec<f64>>) {
    if points.is_empty() {
        return;
    }
    mesh.attributes.typed_maps.insert(
        name.into(),
        TypedMap {
            kind: "weight1".into(),
            dimension: 1,
            zero_default: true,
            points,
            corners: Vec::new(),
        },
    );
}

pub(crate) fn entries() -> Vec<Arc<dyn OpDef>> {
    vec![Arc::new(Typed::<StrandGrowOp>::new(
        ID,
        "Grow Strands",
        "Curves",
        true,
        vec![
            count("count", "Strands", 1, MOST_STRANDS),
            distance("length", "Length"),
            Field::new("lengthRandom", "Length Random", FieldKind::Percent),
            count("segments", "Segments", 1, MOST_SEGMENTS),
            Field::new("lean", "Lean", FieldKind::Percent),
            distance("curlRadius", "Curl Radius"),
            Field::new("curlTurns", "Curl Turns", FieldKind::Number),
            count("seed", "Seed", 0, 100_000),
            check("keepSurface", "Keep Surface"),
            check("pinRoots", "Pin Roots"),
        ],
    ))]
}
