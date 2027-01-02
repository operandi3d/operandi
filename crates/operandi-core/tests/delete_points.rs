//! Delete with points selected (issue #3306, DEL-01..06): only the points
//! go; their polygons keep the other corners. The cases are the measured
//! table, and DEL-07 for subdivision polygons.
#![allow(clippy::field_reassign_with_default)] // meshes built field by field
use glam::DVec3;
use operandi_core::*;
use serde_json::Map;

/// Points and polygons (as point lists).
type Shape = (Vec<[f64; 2]>, Vec<Vec<u32>>);

fn flat(points: &[[f64; 2]], faces: &[&[u32]]) -> Shape {
    (points.to_vec(), faces.iter().map(|f| f.to_vec()).collect())
}

fn build(points: Vec<DVec3>, faces: Vec<Vec<u32>>) -> Mesh {
    let mut m = Mesh::default();
    m.vertices = points;
    m.attributes.representations = vec![PolygonRepresentation::Face; faces.len()];
    m.faces = faces
        .into_iter()
        .map(|vertices| Face {
            vertices,
            uv: None,
            material: "Default".into(),
            smooth: false,
            part: None,
            material_label: None,
        })
        .collect::<Vec<_>>()
        .into();
    m
}

fn mesh_of((points, faces): Shape) -> Mesh {
    let points = points.iter().map(|p| DVec3::new(p[0], p[1], 0.)).collect();
    build(points, faces)
}

/// A 3x3 grid: point `x + 4y`, quad `x + 3y`.
fn grid() -> Mesh {
    let points = (0..16).map(|i| [(i % 4) as f64, (i / 4) as f64]).collect();
    let quad = |f: u32| {
        let p = f % 3 + 4 * (f / 3);
        vec![p, p + 1, p + 5, p + 4]
    };
    mesh_of((points, (0..9).map(quad).collect()))
}

fn editor(mesh: Mesh, points: &[u32]) -> Editor {
    let mut e = Editor::default();
    e.scene.new_mesh().unwrap();
    e.scene.active_mut().unwrap().mesh = mesh.into();
    e.synchronize_identities().unwrap();
    e.scene.selection.mode = Mode::Vertex;
    e.scene.selection.vertices = points.to_vec().into();
    e
}

fn run(mesh: &Mesh, points: &[u32], command: &str) -> Mesh {
    let mut e = editor(mesh.clone(), points);
    let start = e.scene.clone();
    command_exec::run(&mut e, command, &Map::new()).unwrap();
    assert_eq!(e.history.undo.len(), 1, "one undo step");
    let after = e.scene.clone();
    after.active().unwrap().mesh.validate().unwrap();
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene, start);
    e.dispatch(Command::Redo).unwrap();
    assert_eq!(e.scene, after);
    let saved = persistence::encode(&after).unwrap();
    let opened = persistence::decode(&saved).unwrap();
    let out: Mesh = (*after.active().unwrap().mesh).clone();
    assert_eq!(*opened.active().unwrap().mesh, out, "saved and reopened");
    out
}

/// Each polygon as its points' positions, so renumbering doesn't matter.
fn polygons(m: &Mesh) -> Vec<Vec<DVec3>> {
    let at = |&v: &u32| m.vertices[v as usize];
    m.faces
        .iter()
        .map(|f| f.vertices.iter().map(at).collect())
        .collect()
}

/// Delete `points`: the polygons are the old ones without those corners, in
/// order, and the counts are the measured ones.
fn check(name: &str, mesh: &Mesh, points: &[u32], corners: &[usize], loose: usize) {
    let out = run(mesh, points, "delete");
    let want: Vec<Vec<DVec3>> = mesh
        .faces
        .iter()
        .map(|f| f.vertices.iter().filter(|v| !points.contains(v)))
        .map(|f| f.map(|&v| mesh.vertices[v as usize]).collect::<Vec<_>>())
        .filter(|f| f.len() >= 3)
        .collect();
    assert_eq!(polygons(&out), want, "{name}");
    let counts: Vec<usize> = out.faces.iter().map(|f| f.vertices.len()).collect();
    assert_eq!(counts, corners, "{name}");
    assert_eq!(out.vertices.len(), mesh.vertices.len() - points.len());
    let unused = out.used_points().iter().filter(|u| !**u).count();
    assert_eq!(unused, loose, "{name}: loose points");
    assert_eq!(run(mesh, points, "vert.remove"), out, "{name}: as Remove");
}

#[test]
fn the_measured_cases() {
    let g = grid();
    check("inner", &g, &[5], &[3, 3, 4, 3, 3, 4, 4, 4, 4], 0);
    check("border", &g, &[1], &[3, 3, 4, 4, 4, 4, 4, 4, 4], 0);
    check("corner", &g, &[0], &[3, 4, 4, 4, 4, 4, 4, 4, 4], 0);
    check("two inner", &g, &[5, 6], &[3, 3, 3, 3, 4, 4, 4], 0);
    check("middle quad", &g, &[5, 6, 9, 10], &[3, 3, 3, 3], 0);

    let side = flat(
        &[[0., 0.], [1., 0.], [2., 0.], [2., 2.], [0., 2.]],
        &[&[0, 1, 2, 3, 4]],
    );
    check("halfway along a side", &mesh_of(side), &[1], &[4], 0);
    let shared = flat(
        &[
            [0., 0.],
            [2., 0.],
            [2., 2.],
            [0., 2.],
            [4., 0.],
            [4., 2.],
            [2., 1.],
        ],
        &[&[0, 1, 6, 2, 3], &[1, 4, 5, 2, 6]],
    );
    check("on a shared side", &mesh_of(shared), &[6], &[4, 4], 0);

    let square = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let quad = mesh_of(flat(&square, &[&[0, 1, 2, 3]]));
    check("quad", &quad, &[0], &[3], 0);
    check("quad, two neighbours", &quad, &[0, 1], &[], 2);
    let triangle = mesh_of(flat(&square[..3], &[&[0, 1, 2]]));
    check("triangle", &triangle, &[0], &[], 2);
    let beside = flat(
        &[[0., 0.], [1., 0.], [1., 1.], [0., 1.], [2., 0.5]],
        &[&[0, 1, 2, 3], &[1, 4, 2]],
    );
    check("quad and triangle", &mesh_of(beside), &[1], &[3], 1);

    let ring = (0..8).map(|i| f64::from(i) * std::f64::consts::FRAC_PI_4);
    let octagon = (
        ring.map(|a| [a.cos(), a.sin()]).collect(),
        vec![(0..8).collect()],
    );
    check("octagon", &mesh_of(octagon), &[3], &[7], 0);

    let cube = Mesh::box_mesh(DVec3::ZERO, DVec3::ONE, 0).unwrap();
    let out = run(&cube, &[0], "delete");
    let mut corners: Vec<usize> = out.faces.iter().map(|f| f.vertices.len()).collect();
    corners.sort_unstable();
    assert_eq!((out.vertices.len(), corners), (7, vec![3, 3, 3, 4, 4, 4]));
}

/// DEL-01 even when what's left has no area: the corners stay in a line.
#[test]
fn a_polygon_left_flat_stays() {
    let shape = flat(&[[0., 0.], [1., 0.], [2., 0.], [1., 2.]], &[&[0, 1, 2, 3]]);
    check("left flat", &mesh_of(shape), &[3], &[3], 0);
}

/// Taking a point out may put a third polygon on an edge.
#[test]
fn an_edge_left_with_three_polygons_stays() {
    let points = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 0., 1.],
        [0., 0., 1.],
        [0.5, 1., 0.],
        [0.5, -1., 0.],
        [0.5, 0.2, 0.],
    ];
    let m = build(
        points.map(DVec3::from).to_vec(),
        vec![vec![0, 1, 2, 3], vec![1, 0, 4], vec![0, 6, 1, 5]],
    );
    check("third polygon", &m, &[6], &[4, 3, 3], 0);
}

const SUBDIVISION: [PolygonRepresentation; 2] = [
    PolygonRepresentation::Subdivs,
    PolygonRepresentation::CatmullClark,
];

/// DEL-07: subdivision polygons follow the same rules and keep their kind.
#[test]
fn subdivision_polygons_follow_the_same_rules() {
    let square = [[0., 0.], [1., 0.], [1., 1.], [0., 1.], [2., 0.5]];
    let triangle = mesh_of(flat(&square[..3], &[&[0, 1, 2]]));
    let beside = mesh_of(flat(&square, &[&[0, 1, 2, 3], &[1, 4, 2]]));
    let cube = Mesh::box_mesh(DVec3::ZERO, DVec3::ONE, 0).unwrap();
    for kind in SUBDIVISION {
        for (plain, point) in [(&grid(), 5), (&cube, 0), (&triangle, 0), (&beside, 1)] {
            let want = run(plain, &[point], "delete");
            let mut m = plain.clone();
            m.attributes.representations = vec![kind; m.faces.len()];
            let out = run(&m, &[point], "delete");
            assert_eq!(polygons(&out), polygons(&want), "{kind:?}");
            assert_eq!(out.vertices, want.vertices, "{kind:?}: loose points stay");
            assert_eq!(out.attributes.representations, vec![kind; out.faces.len()]);
        }
    }
}

/// Not measured, so as before (DEL-Q01): a patch goes with its point.
#[test]
fn a_patch_still_goes_with_its_point() {
    let mut m = grid();
    m.attributes.representations[0] = PolygonRepresentation::Patch;
    let out = run(&m, &[5], "delete");
    assert_eq!((out.vertices.len(), out.faces.len()), (14, 8));
}
