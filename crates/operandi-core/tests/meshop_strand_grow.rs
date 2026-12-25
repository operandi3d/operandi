//! Grow Strands as a Mesh Stack op (`strand.grow`): strands out of the
//! surface as polylines, with their roots and the distance along them in
//! weight maps.
use crate::mesh_stack_tools::{add, cube, ok, with_base};
use operandi_core::meshop_strand_grow::{ALONG_MAP, ROOTS_MAP};
use operandi_core::physics_cloth::{PIN_MAP, weighted_points};
use serde_json::json;

fn grown(values: serde_json::Value) -> operandi_core::Mesh {
    let (mut e, id) = with_base(cube());
    add(&mut e, id, "strand.grow", values);
    ok(&e, id)
}

#[test]
fn strands_grow_out_of_the_surface_as_polylines() {
    let m = grown(json!({ "count": 30, "segments": 6, "length": 0.2, "lengthRandom": 0.0 }));
    // The cube's six quads stay; thirty polylines of seven points follow.
    assert_eq!(m.faces.len(), 6 + 30);
    assert_eq!(m.vertices.len(), 8 + 30 * 7);
    for f in 6..m.faces.len() {
        assert!(m.is_polyline(f), "strand {f} is a polyline");
        let v = &m.faces[f].vertices;
        let (root, tip) = (m.vertices[v[0] as usize], m.vertices[v[6] as usize]);
        // On the unit cube's surface: one coordinate at ±0.5.
        let on_face = root.to_array().iter().any(|c| (c.abs() - 0.5).abs() < 1e-9);
        assert!(on_face, "root {root:?} is on the cube");
        let long = root.distance(tip);
        assert!(
            (long - 0.2).abs() < 1e-6,
            "a straight strand is its length: {long}"
        );
        // It leaves outwards.
        assert!(tip.length() > root.length(), "strand {f} grows out");
    }
}

#[test]
fn the_same_seed_grows_the_same_strands() {
    let a = grown(json!({ "count": 12, "seed": 4 }));
    let b = grown(json!({ "count": 12, "seed": 4 }));
    let c = grown(json!({ "count": 12, "seed": 5 }));
    assert_eq!(a.vertices, b.vertices);
    assert_ne!(a.vertices, c.vertices);
}

#[test]
fn roots_and_the_distance_along_are_weight_maps() {
    let m = grown(json!({
        "count": 5, "segments": 4, "keepSurface": false, "pinRoots": true
    }));
    assert_eq!(m.faces.len(), 5, "only the strands");
    assert_eq!(weighted_points(&m, ROOTS_MAP), vec![0, 5, 10, 15, 20]);
    let pins = weighted_points(&m, PIN_MAP);
    assert_eq!(pins, vec![0, 1, 5, 6, 10, 11, 15, 16, 20, 21]);
    let along = &m.attributes.typed_maps[ALONG_MAP].points;
    assert_eq!(along[&0], vec![0.0]);
    assert_eq!(along[&4], vec![1.0]);
    assert_eq!(along[&2], vec![0.5]);
}

#[test]
fn curls_wind_round_the_line_and_lean_turns_strands_down() {
    let straight = grown(json!({ "count": 8, "lengthRandom": 0.0 }));
    let curly = grown(json!({ "count": 8, "lengthRandom": 0.0, "curlRadius": 0.01 }));
    let leaning = grown(json!({ "count": 8, "lengthRandom": 0.0, "lean": 1.0 }));
    let tips = |m: &operandi_core::Mesh| -> Vec<glam::DVec3> {
        (6..m.faces.len())
            .map(|f| m.vertices[*m.faces[f].vertices.last().unwrap() as usize])
            .collect()
    };
    let moved = (tips(&straight).iter().zip(tips(&curly)))
        .map(|(a, b)| a.distance(b))
        .fold(0.0, f64::max);
    assert!(
        moved > 0.005 && moved < 0.011,
        "the curl moves tips by its radius: {moved}"
    );
    let lower = (tips(&straight).iter().zip(tips(&leaning))).all(|(a, b)| b.y <= a.y + 1e-9);
    assert!(lower, "leaning strands end lower");
}
