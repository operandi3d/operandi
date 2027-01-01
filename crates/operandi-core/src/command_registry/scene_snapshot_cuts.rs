//! `cuts` in `operandi.scene.snapshot`: how the viewport and the renders
//! here fill the polygons that outside renderers often fill differently
//! (KIT-2: they read what the renderers read). A renderer that only fans a
//! concave polygon covers its notches and openings.
use crate::{Face, Mesh};
use glam::DVec3;
use serde_json::{Value, json};

/// Corners nearer than this share of the polygon's size are one corner.
const SAME_CORNER_SHARE: f64 = 1e-6;
/// How far a quad's corner may turn inwards, as the sine of the angle,
/// before the quad counts as concave.
const CONCAVE_SINE: f64 = 1e-6;

/// `[[polygon, [corner, corner, corner, ...]], ...]` for each polygon with
/// more than four corners and each concave quad: its triangles, three
/// corners each, counted within the polygon. A polygon without any area is
/// left out.
pub(super) fn cuts(mesh: &Mesh) -> Vec<Value> {
    (0..mesh.faces.len())
        .filter(|&f| needs_cut(mesh, f))
        .filter_map(|f| {
            let corners: Vec<usize> = triangles(mesh, f)?.into_iter().flatten().collect();
            Some(json!([f, corners]))
        })
        .collect()
}

fn needs_cut(mesh: &Mesh, face: usize) -> bool {
    let corners = &mesh.faces[face].vertices;
    match corners.len() {
        0..=3 => false,
        4 => !mesh.is_polyline(face) && concave_quad(&positions(mesh, face)),
        _ => !mesh.is_polyline(face),
    }
}

fn positions(mesh: &Mesh, face: usize) -> Vec<DVec3> {
    (mesh.faces[face].vertices.iter())
        .map(|&v| mesh.vertices.get(v as usize).copied().unwrap_or_default())
        .collect()
}

fn concave_quad(p: &[DVec3]) -> bool {
    let normal = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or_zero();
    (0..4).any(|i| {
        let into = (p[i] - p[(i + 3) % 4]).normalize_or_zero();
        let out = (p[(i + 1) % 4] - p[i]).normalize_or_zero();
        into.cross(out).dot(normal) < -CONCAVE_SINE
    })
}

/// The viewport's own triangles. It refuses a polygon with doubled corners
/// (sides of no length, common in CAD imports), so those are cut without
/// the doubles, at a size where tiny details aren't below its limits.
fn triangles(mesh: &Mesh, face: usize) -> Option<Vec<[usize; 3]>> {
    if let Ok(t) = mesh.surface_triangles(face) {
        return Some(t);
    }
    let (kept, points) = distinct_corners(&positions(mesh, face))?;
    let alone = Mesh {
        vertices: points.clone(),
        faces: vec![Face {
            vertices: (0..points.len() as u32).collect(),
            uv: None,
            material: mesh.faces[face].material,
            smooth: false,
            part: None,
            material_label: None,
        }]
        .into(),
        ..Mesh::default()
    };
    let cut = (alone.surface_triangles(0).ok())
        .or_else(|| crate::slicing::boolean_retry::engine_triangles(&points))?;
    Some(cut.into_iter().map(|t| t.map(|c| kept[c])).collect())
}

/// The corners that lie apart from the one before them, and their places
/// with the polygon scaled to size 1. `None` with fewer than three.
fn distinct_corners(p: &[DVec3]) -> Option<(Vec<usize>, Vec<DVec3>)> {
    let origin = *p.first()?;
    let size = p.iter().map(|q| q.distance(origin)).fold(0., f64::max);
    if size <= 0. {
        return None;
    }
    let p: Vec<DVec3> = p.iter().map(|q| (*q - origin) / size).collect();
    let mut kept: Vec<usize> = Vec::with_capacity(p.len());
    for c in 0..p.len() {
        if (kept.last()).is_none_or(|&last| p[last].distance(p[c]) > SAME_CORNER_SHARE) {
            kept.push(c);
        }
    }
    while kept.len() > 1 && p[kept[0]].distance(p[kept[kept.len() - 1]]) <= SAME_CORNER_SHARE {
        kept.pop();
    }
    let points = kept.iter().map(|&c| p[c]).collect();
    (kept.len() >= 3).then_some((kept, points))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polygon(points: &[[f64; 2]]) -> Mesh {
        Mesh {
            vertices: (points.iter())
                .map(|p| DVec3::new(p[0], 0., -p[1]))
                .collect(),
            faces: vec![Face {
                vertices: (0..points.len() as u32).collect(),
                uv: None,
                material: "Default".into(),
                smooth: false,
                part: None,
                material_label: None,
            }]
            .into(),
            ..Mesh::default()
        }
    }

    /// The summed area of the cut's triangles; each one must face up.
    fn area(points: &[[f64; 2]], cut: &Value) -> f64 {
        let corners: Vec<usize> = serde_json::from_value(cut[1].clone()).expect("corners");
        (corners.chunks(3))
            .map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| points[i]);
                let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                assert!(twice > 0., "{t:?} is turned over");
                twice / 2.
            })
            .sum()
    }

    /// A comb: a plate with slots open to one side.
    const COMB: [[f64; 2]; 12] = [
        [0., 0.],
        [5., 0.],
        [5., 3.],
        [4., 3.],
        [4., 1.],
        [3., 1.],
        [3., 3.],
        [2., 3.],
        [2., 1.],
        [1., 1.],
        [1., 3.],
        [0., 3.],
    ];

    #[test]
    fn a_concave_polygon_leaves_its_slots_open() {
        let cut = cuts(&polygon(&COMB));
        assert_eq!(cut.len(), 1);
        assert_eq!(cut[0][0], json!(0));
        assert!((area(&COMB, &cut[0]) - 11.).abs() < 1e-9);
    }

    #[test]
    fn doubled_corners_and_tiny_sizes_are_cut_too() {
        for scale in [1., 1e-3, 1e-5] {
            let mut p: Vec<[f64; 2]> = COMB.iter().map(|p| p.map(|v| v * scale)).collect();
            p.insert(5, p[4]);
            p.push(p[0]);
            let cut = cuts(&polygon(&p));
            assert_eq!(cut.len(), 1, "scale {scale}");
            let share = area(&p, &cut[0]) / (11. * scale * scale);
            assert!((share - 1.).abs() < 1e-6, "scale {scale}: {share}");
        }
    }

    #[test]
    fn only_concave_quads_are_cut() {
        assert!(cuts(&polygon(&[[0., 0.], [2., 0.], [2., 1.], [0., 1.]])).is_empty());
        let arrow = [[0., 0.], [2., 1.], [0., 2.], [0.5, 1.]];
        let cut = cuts(&polygon(&arrow));
        assert_eq!(cut.len(), 1);
        assert!((area(&arrow, &cut[0]) - 1.5).abs() < 1e-9);
    }

    #[test]
    fn a_polygon_without_area_is_left_out() {
        assert!(cuts(&polygon(&[[1., 1.]; 6])).is_empty());
        let line = [[0., 0.], [1., 0.], [2., 0.], [3., 0.], [1.5, 0.]];
        assert!(cuts(&polygon(&line)).is_empty());
    }
}
