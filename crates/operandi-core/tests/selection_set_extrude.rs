//! Extrude and Spike on meshes with selection sets and vertex maps. The
//! numbers are the measured ones (EXS-01 to EXS-25): a flat 3x3 grid, points
//! 0 to 15 row by row, squares 0 to 8.
use glam::DVec3;
use operandi_core::*;
use std::collections::BTreeSet;

fn mesh(vertices: Vec<DVec3>, faces: Vec<Vec<u32>>) -> Mesh {
    let face = |vertices| Face {
        vertices,
        uv: None,
        material: "Default".into(),
        smooth: false,
        part: None,
        material_label: None,
    };
    let m = Mesh {
        vertices,
        faces: faces.into_iter().map(face).collect(),
        ..Default::default()
    };
    m.validate().unwrap();
    m
}

fn grid() -> Mesh {
    let at = |i: u32| DVec3::new((i % 4) as f64, (i / 4) as f64, 0.);
    let square = |q: u32| {
        let v = q / 3 * 4 + q % 3;
        vec![v, v + 1, v + 5, v + 4]
    };
    let faces = (0..9).map(square).collect();
    mesh((0..16).map(at).collect(), faces)
}

fn extrude_by(m: &Mesh, faces: &[u32], sides: u32, mode: ExtrudeMode) -> Mesh {
    let (up, none) = (DVec3::Z * 0.5, ExtrudeUvs::None);
    let out = extrude_geometry(m, faces, up, sides, mode, none, None, None).unwrap();
    out.mesh.validate().unwrap();
    out.mesh
}

fn extrude(m: &Mesh, faces: &[u32]) -> Mesh {
    extrude_by(m, faces, 1, ExtrudeMode::Shift)
}

fn spike(m: &Mesh) -> Mesh {
    let out = spike_geometry(m, &[4], 1.).unwrap().mesh;
    out.validate().unwrap();
    out
}

/// The point over grid point `v` at height `z`.
fn over(m: &Mesh, v: u32, z: f64) -> u32 {
    let at = DVec3::new((v % 4) as f64, (v / 4) as f64, z);
    let same = |p: &DVec3| p.distance(at) < 1e-9;
    m.vertices.iter().position(same).unwrap() as u32
}

/// The wall standing on grid edge `a`-`b`.
fn wall(m: &Mesh, a: u32, b: u32) -> u32 {
    let up = [over(m, a, 0.5), over(m, b, 0.5)];
    let on = |f: &Face| [a, b, up[0], up[1]].iter().all(|v| f.vertices.contains(v));
    m.faces.iter().position(on).unwrap() as u32
}

/// The polygon on top of square 4's four raised points.
fn cap(m: &Mesh) -> u32 {
    let up = [5, 6, 9, 10].map(|v| over(m, v, 0.5));
    let on = |f: &Face| up.iter().all(|v| f.vertices.contains(v));
    m.faces.iter().position(on).unwrap() as u32
}

fn points(members: &[u32]) -> Mesh {
    let mut m = grid();
    let set = members.iter().copied().collect();
    m.attributes.vertex_sets.insert("Set".into(), set);
    m
}

fn polygons(members: &[u32]) -> Mesh {
    let mut m = grid();
    let set = members.iter().copied().collect();
    m.attributes.polygon_sets.insert("Set".into(), set);
    m
}

fn edges(members: &[(u32, u32)]) -> Mesh {
    let mut m = grid();
    let set = members.iter().copied().collect();
    m.attributes.edge_sets.insert("Set".into(), set);
    m
}

fn typed(m: &mut Mesh, name: &str, kind: &str, dimension: u8, values: &[(u32, Vec<f64>)]) {
    let map = TypedMap {
        kind: kind.into(),
        dimension,
        zero_default: kind == "weight1",
        points: values.iter().cloned().collect(),
        corners: m
            .faces
            .iter()
            .map(|f| vec![None; f.vertices.len()])
            .collect(),
    };
    m.attributes.typed_maps.insert(name.into(), map);
}

/// EXS-01, EXS-02: in every ring.
#[test]
fn a_raised_point_joins_its_base_points_sets() {
    for (set, raised) in [(vec![5, 6], vec![5, 6]), (vec![6, 7, 10], vec![6, 10])] {
        let m = points(&set);
        for sides in [1, 2] {
            let out = extrude_by(&m, &[4], sides, ExtrudeMode::Shift);
            let mut want: BTreeSet<u32> = set.iter().copied().collect();
            for ring in 1..=sides {
                let z = 0.5 * ring as f64 / sides as f64;
                want.extend(raised.iter().map(|&v| over(&out, v, z)));
            }
            assert_eq!(out.attributes.vertex_sets["Set"], want);
        }
    }
}

/// EXS-03, 04, 07.
#[test]
fn a_wall_is_in_the_sets_of_the_square_next_to_it() {
    let walls = [((5, 6), 1), ((6, 10), 5), ((9, 10), 7), ((5, 9), 3)];
    let out = extrude(&polygons(&[4]), &[4]);
    assert_eq!(out.attributes.polygon_sets["Set"], [cap(&out)].into());
    for ((a, b), next) in walls {
        let out = extrude(&polygons(&[next]), &[4]);
        let want = [next, wall(&out, a, b)].into();
        assert_eq!(out.attributes.polygon_sets["Set"], want);
    }
    let all_but: Vec<u32> = (0..9).filter(|&q| q != 4).collect();
    let out = extrude(&polygons(&all_but), &[4]);
    let mut want: BTreeSet<u32> = all_but.into_iter().collect();
    want.extend(walls.map(|((a, b), _)| wall(&out, a, b)));
    assert_eq!(out.attributes.polygon_sets["Set"], want);
}

/// EXS-05, EXS-06.
#[test]
fn a_lone_squares_new_polygons_are_in_its_sets() {
    let square = [0, 1, 5, 4].map(|v| grid().vertices[v]).to_vec();
    let mut m = mesh(square, vec![vec![0, 1, 2, 3]]);
    m.attributes.polygon_sets.insert("Set".into(), [0].into());
    for (mode, count) in [(ExtrudeMode::Shift, 5), (ExtrudeMode::Thick, 6)] {
        let out = extrude_by(&m, &[0], 1, mode);
        assert_eq!(out.faces.len(), count);
        let want = (0..count as u32).collect();
        assert_eq!(out.attributes.polygon_sets["Set"], want);
    }
}

/// EXS-08, EXS-09.
#[test]
fn old_edges_stay_and_in_between_rings_join() {
    let set = [(5, 6), (6, 10)];
    let m = edges(&set);
    let out = extrude(&m, &[4]);
    assert_eq!(out.attributes.edge_sets["Set"], set.into());
    let out = extrude_by(&m, &[4], 2, ExtrudeMode::Shift);
    let ring = |a, b| topology::edge_key(over(&out, a, 0.25), over(&out, b, 0.25));
    let want = [(5, 6), (6, 10), ring(5, 6), ring(6, 10)].into();
    assert_eq!(out.attributes.edge_sets["Set"], want);
}

#[test]
fn two_squares_extruded_together() {
    let out = extrude(&polygons(&[5]), &[4, 5]);
    let set = &out.attributes.polygon_sets["Set"];
    assert!(set.contains(&wall(&out, 7, 11)));
    assert_eq!(set.len(), 2);
    let out = extrude(&polygons(&[2]), &[4, 5]);
    let want = [2, wall(&out, 6, 7)].into();
    assert_eq!(out.attributes.polygon_sets["Set"], want);
    let out = extrude(&edges(&[(6, 10)]), &[4, 5]);
    assert!(out.attributes.edge_sets["Set"].is_empty());
}

/// EXS-11, EXS-12.
#[test]
fn a_raised_point_has_its_base_points_map_values() {
    let mut m = grid();
    let (half, full) = (vec![(5, vec![0.3]), (0, vec![1.])], [1., 0.5, 0.25]);
    typed(&mut m, "Weight", "weight1", 1, &half);
    typed(&mut m, "Morph", "relative_morph3", 3, &[(6, full.to_vec())]);
    typed(&mut m, "Color", "rgb3", 3, &[(10, full.to_vec())]);
    let out = extrude_by(&m, &[4], 2, ExtrudeMode::Shift);
    for (name, v) in [("Weight", 5), ("Morph", 6), ("Color", 10)] {
        let before = &m.attributes.typed_maps[name].points;
        let mut want = before.clone();
        for z in [0.25, 0.5] {
            want.insert(over(&out, v, z), before[&v].clone());
        }
        assert_eq!(out.attributes.typed_maps[name].points, want, "{name}");
    }
}

/// EXS-20, EXS-21, EXS-22.
#[test]
fn spikes_tip_and_triangles_join_the_sets() {
    let out = spike(&points(&[5, 6, 9, 10]));
    let want = [5, 6, 9, 10, 16].into();
    assert_eq!(out.attributes.vertex_sets["Set"], want);
    let out = spike(&points(&[5, 6]));
    assert_eq!(out.attributes.vertex_sets["Set"], [5, 6].into());
    let r = spike_geometry(&polygons(&[4]), &[4], 1.).unwrap();
    let triangles: BTreeSet<u32> = r.descendants[4].iter().copied().collect();
    assert_eq!(triangles.len(), 4);
    assert_eq!(r.mesh.attributes.polygon_sets["Set"], triangles);
    let r = spike_geometry(&polygons(&[3, 8]), &[4], 1.).unwrap();
    let kept = [r.descendants[3][0], r.descendants[8][0]].into();
    assert_eq!(r.mesh.attributes.polygon_sets["Set"], kept);
    let out = spike(&edges(&[(5, 6)]));
    assert_eq!(out.attributes.edge_sets["Set"], [(5, 6)].into());
}

/// Corner weights by point, and the tip's.
type WeightCase = (&'static [(u32, f64)], Option<f64>);

/// EXS-23, EXS-24: both ways a mesh can hold a weight map.
#[test]
fn spikes_tip_has_the_average_weight() {
    let cases: [WeightCase; 4] = [
        (&[(5, 0.3), (6, 0.35), (9, 0.55), (10, 0.5)], Some(0.425)),
        (&[(5, 0.2), (6, 0.8)], Some(0.25)),
        (&[(6, 0.8)], Some(0.2)),
        (&[(0, 1.)], None),
    ];
    for (values, want) in cases {
        let mut m = grid();
        let typed_values: Vec<_> = values.iter().map(|&(v, w)| (v, vec![w])).collect();
        typed(&mut m, "Typed", "weight1", 1, &typed_values);
        let weights = values.iter().copied().collect();
        m.attributes.point_weights.insert("Plain".into(), weights);
        let a = spike(&m).attributes;
        let got = [
            a.point_weights["Plain"].get(&16).copied(),
            a.typed_maps["Typed"].points.get(&16).map(|v| v[0]),
        ];
        for got in got {
            assert_eq!(got.is_some(), want.is_some());
            assert!((got.unwrap_or(0.) - want.unwrap_or(0.)).abs() < 1e-12);
        }
    }
}

/// EXS-25.
#[test]
fn spikes_tip_has_no_value_in_a_morph() {
    let mut m = grid();
    let values = [(5, vec![0., 0., 1.]), (6, vec![0., 0., 1.])];
    typed(&mut m, "Morph", "relative_morph3", 3, &values);
    let out = spike(&m);
    let points = |m: &Mesh| m.attributes.typed_maps["Morph"].points.clone();
    assert_eq!(points(&out), points(&m));
}

/// Extrude gives a weighted mesh corner values; Spike then has to cope.
#[test]
fn spike_works_after_extruding_a_weighted_mesh() {
    let mut m = grid();
    let weights = (0..16).map(|v| (v, 0.5)).collect();
    m.attributes.point_weights.insert("Weight".into(), weights);
    let up = extrude(&m, &[4]);
    let out = spike_geometry(&up, &[cap(&up)], 1.).unwrap().mesh;
    out.validate().unwrap();
    let tip = out.vertices.len() as u32 - 1;
    assert_eq!(out.attributes.point_weights["Weight"][&tip], 0.5);
    // A value on one corner only: what the tip should get isn't measured.
    let mut up = up;
    let top = cap(&up);
    let rows = up.attributes.corner_weights.get_mut("Weight").unwrap();
    rows[top as usize][0] = Some(1.);
    assert!(spike_geometry(&up, &[top], 1.).is_err());
}

/// The whole tool, with undo and save.
#[test]
fn extrude_in_the_editor_keeps_sets_through_undo_and_save() {
    let mut e = Editor::default();
    e.dispatch(Command::NewMesh).unwrap();
    let mut m = polygons(&[3, 4]);
    m.attributes.vertex_sets.insert("Points".into(), [5].into());
    e.scene.active_mut().unwrap().mesh = m.clone().into();
    e.scene.selection.mode = Mode::Polygon;
    e.scene.selection.faces = vec![4].into();
    e.synchronize_identities().unwrap();
    let start = e.scene.clone();
    e.dispatch(Command::Activate(Tool::Extrude)).unwrap();
    for z in [0.2, 0.5] {
        let extent = DVec3::Z * z;
        let p = Parameters {
            extent,
            ..Default::default()
        };
        e.dispatch(Command::Preview(p)).unwrap();
    }
    e.dispatch(Command::Drop).unwrap();
    let out = e.scene.active().unwrap().mesh.to_owned_value();
    let want = [3, cap(&out), wall(&out, 5, 9)].into();
    assert_eq!(out.attributes.polygon_sets["Set"], want);
    let want = [5, over(&out, 5, 0.5)].into();
    assert_eq!(out.attributes.vertex_sets["Points"], want);
    let saved = persistence::encode(&e.scene).unwrap();
    let opened = persistence::decode(&saved).unwrap();
    assert_eq!(opened.active().unwrap().mesh.to_owned_value(), out);
    while e.scene != start {
        e.dispatch(Command::Undo).unwrap();
    }
}

/// Spike as a tool.
#[test]
fn spike_in_the_editor_keeps_sets_through_undo() {
    let mut e = Editor::default();
    e.dispatch(Command::NewMesh).unwrap();
    e.scene.active_mut().unwrap().mesh = polygons(&[4]).into();
    e.scene.selection.mode = Mode::Polygon;
    e.scene.selection.faces = vec![4].into();
    e.synchronize_identities().unwrap();
    let start = e.scene.clone();
    e.dispatch(Command::ArmSpike).unwrap();
    e.dispatch(Command::Apply).unwrap();
    let out = e.scene.active().unwrap().mesh.to_owned_value();
    assert_eq!(out.faces.len(), 12);
    assert_eq!(out.attributes.polygon_sets["Set"].len(), 4);
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene, start);
}

/// Not measured, so they still say no and leave the mesh alone.
#[test]
fn unmeasured_maps_still_refuse() {
    let mut m = grid();
    typed(&mut m, "Aim", "vector3", 3, &[(5, vec![0., 0., 1.])]);
    let (up, none) = (DVec3::Z, ExtrudeUvs::None);
    let shift = ExtrudeMode::Shift;
    assert!(extrude_geometry(&m, &[4], up, 1, shift, none, None, None).is_err());
    assert!(spike_geometry(&m, &[4], 1.).is_err());
    let mut m = grid();
    typed(&mut m, "Color", "rgb3", 3, &[(5, vec![1.; 3])]);
    assert!(spike_geometry(&m, &[4], 1.).is_err());
}
