//! Bridge with a profile (#3276) against the measured results: BRP-01..11.
use glam::{DVec2, DVec3};
use operandi_core::*;
use std::sync::Arc;

fn profile(points: &[(f64, f64)]) -> Profile {
    Profile::Custom(Arc::new(CustomProfile {
        name: "test".into(),
        label: String::new(),
        caption: String::new(),
        dimension: ProfileDimension::OneD,
        axis: ProfileAxis::X,
        closed: false,
        points: points.iter().map(|&(x, y)| DVec2::new(x, y)).collect(),
        size: DVec2::ONE,
        source: None,
    }))
}

/// The measured profile P1.
fn p1() -> BridgeParameters {
    BridgeParameters {
        profile: ProfilePick {
            shape: Some(profile(&[(0., 0.), (0.25, 0.3), (0.75, 0.1), (1., 0.)])),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Rectangles facing each other, each `(half x, half y, z)`.
fn sections(rectangles: &[(f64, f64, f64)]) -> Mesh {
    let mut m = Mesh::default();
    for &(x, y, z) in rectangles {
        let a = m.vertices.len() as u32;
        for (sx, sy) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            m.vertices.push(DVec3::new(sx * x, sy * y, z));
        }
        m.faces.push(quad(&[a, a + 1, a + 2, a + 3]));
    }
    m
}

fn quad(vertices: &[u32]) -> Face {
    Face {
        vertices: vertices.to_vec(),
        uv: None,
        material: "Default".into(),
        smooth: false,
        part: None,
        material_label: None,
    }
}

fn bridge(m: &Mesh, selected: &[u32], p: &BridgeParameters) -> Mesh {
    bridge_geometry(m, selected, p.clone()).unwrap().mesh
}

/// The new rings of a bridge along z: `(z, half x, half y)`, in z order.
fn rings(m: &Mesh, first_new: usize) -> Vec<(f64, f64, f64)> {
    let mut out: Vec<(f64, f64, f64)> = Vec::new();
    for v in &m.vertices[first_new..] {
        let ring = (v.z, v.x.abs(), v.y.abs());
        if !out.iter().any(|r| (r.0 - ring.0).abs() < 1e-9) {
            out.push(ring);
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Four points each, all at the same place but for their signs.
    assert_eq!(m.vertices.len() - first_new, out.len() * 4);
    out
}

fn assert_rings(got: &[(f64, f64, f64)], want: &[(f64, f64)], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g.0 - w.0).abs() < 1e-9, "{what}: {got:?}");
        assert!((g.1 - w.1).abs() < 6e-5, "{what}: {got:?} {want:?}");
        assert!((g.2 - w.1).abs() < 6e-5, "{what}: {got:?} {want:?}");
    }
}

fn unit_pair(length: f64) -> Mesh {
    sections(&[(0.5, 0.5, 0.), (0.5, 0.5, length)])
}

#[test]
fn brp_01_02_rings_and_segments() {
    for (segments, polygons, want) in [
        (0, 12, vec![(0.5, 0.0757), (1.5, 0.3586)]),
        (1, 4, vec![]),
        (2, 8, vec![(0.5, 0.0757)]),
        (
            5,
            20,
            vec![(0.25, 0.2879), (0.5, 0.0757), (1., 0.2172), (1.5, 0.3586)],
        ),
    ] {
        let p = BridgeParameters { segments, ..p1() };
        let m = bridge(&unit_pair(2.), &[0, 1], &p);
        assert_eq!(m.faces.len(), polygons, "Segments {segments}");
        assert_rings(&rings(&m, 8), &want, &format!("Segments {segments}"));
    }
}

#[test]
fn brp_06_reverse_direction_and_inset() {
    for (direction, inset, want) in [
        (true, false, [(0.5, 0.3586), (1.5, 0.0757)]),
        (false, true, [(0.5, 0.9243), (1.5, 0.6414)]),
        (true, true, [(0.5, 0.6414), (1.5, 0.9243)]),
    ] {
        let mut p = p1();
        p.profile.reverse_direction = direction;
        p.profile.reverse_inset = inset;
        let m = bridge(&unit_pair(2.), &[0, 1], &p);
        assert_rings(&rings(&m, 8), &want, &format!("{direction} {inset}"));
    }
}

#[test]
fn brp_05_keep_aspect_off_uses_inset_times_length_squared() {
    for (length, inset, want) in [
        (2., 0., [0.5, 0.5]),
        (2., 0.1, [0.4151, 0.4717]),
        (2., 0.2, [0.3303, 0.4434]),
        (2., -0.1, [0.5849, 0.5283]),
        (1., 0.1, [0.4788, 0.4929]),
        (4., 0.1, [0.1606, 0.3869]),
    ] {
        let mut p = p1();
        p.profile.keep_aspect = false;
        p.inset = inset;
        let m = bridge(&unit_pair(length), &[0, 1], &p);
        let want = [(0.25 * length, want[0]), (0.75 * length, want[1])];
        assert_rings(&rings(&m, 8), &want, &format!("{length} {inset}"));
    }
}

#[test]
fn brp_03_04_the_depth_follows_the_length_and_nothing_stops_it() {
    let m = bridge(&unit_pair(1.), &[0, 1], &p1());
    assert_rings(&rings(&m, 8), &[(0.25, 0.2879), (0.75, 0.4293)], "1 long");
    // 4 long: the first ring is inside out.
    let m = bridge(&unit_pair(4.), &[0, 1], &p1());
    assert_rings(&rings(&m, 8), &[(1., 0.3485), (3., 0.2172)], "4 long");
    let corner = m.vertices[8];
    let from = m.vertices[0];
    assert!(corner.x * from.x < 0. && corner.y * from.y < 0., "{corner}");
}

#[test]
fn brp_04_rectangles_move_in_by_the_same_distance_both_ways() {
    for (end, want) in [
        ((0.5, 1., 2.), [(0.0757, 0.5757), (0.3586, 0.8586)]),
        ((0.5, 0.5, 2.), [(0.0627, 0.4377), (0.3542, 0.4792)]),
    ] {
        let m = bridge(&sections(&[(0.5, 1., 0.), end]), &[0, 1], &p1());
        for (got, want) in rings(&m, 8).iter().zip(want) {
            assert!((got.1 - want.0).abs() < 6e-5, "{got:?} {want:?}");
            assert!((got.2 - want.1).abs() < 6e-5, "{got:?} {want:?}");
        }
    }
}

#[test]
fn brp_07_the_profile_starts_at_the_polygon_picked_first() {
    let m = bridge(&unit_pair(2.), &[1, 0], &p1());
    assert_rings(&rings(&m, 8), &[(0.5, 0.3586), (1.5, 0.0757)], "1 then 0");
}

#[test]
fn brp_08_mode_and_tension_have_no_effect() {
    // Squares at a right angle, where the modes differ without a profile.
    let mut m = unit_pair(2.);
    for (v, (x, z)) in [(4, (1., 1.)), (5, (1., 2.)), (6, (1., 2.)), (7, (1., 1.))] {
        m.vertices[v].x = x;
        m.vertices[v].z = z;
    }
    let shape = |mode, tension, profiled: bool| {
        let mut p = BridgeParameters {
            mode,
            tension,
            segments: 3,
            ..p1()
        };
        if !profiled {
            p.profile.shape = None;
        }
        bridge(&m, &[0, 1], &p).vertices
    };
    let linear = shape(BridgeMode::Linear, 1., true);
    assert_eq!(linear, shape(BridgeMode::Curve, 1., true));
    assert_eq!(linear, shape(BridgeMode::Smooth, 2., true));
    assert_ne!(
        shape(BridgeMode::Linear, 1., false),
        shape(BridgeMode::Curve, 1., false)
    );
}

#[test]
fn brp_09_three_sections_repeat_the_whole_profile() {
    let m = sections(&[(0.5, 0.5, 0.), (0.5, 0.5, 2.), (0.5, 0.5, 4.)]);
    let on = bridge(&m, &[0, 1, 2], &p1());
    let want = [(0.5, 0.0757), (1.5, 0.3586), (2.5, 0.0757), (3.5, 0.3586)];
    assert_rings(&rings(&on, 12), &want, "Continuous on");
    let p = BridgeParameters {
        continuous: false,
        ..p1()
    };
    let off = bridge(&m, &[0, 1, 2], &p);
    assert_rings(&rings(&off, 12), &want[..2], "Continuous off");
}

/// Two walls `gap` apart along y, hanging down from the edges to bridge,
/// each `spans` polygons wide.
fn walls(spans: u32, down: f64) -> (Mesh, Vec<(u32, u32)>) {
    let mut m = Mesh::default();
    let mut edges = Vec::new();
    for (y, turned) in [(0., false), (2., true)] {
        let first = m.vertices.len() as u32;
        for x in 0..=spans {
            m.vertices.push(DVec3::new(f64::from(x), y, 0.));
            m.vertices.push(DVec3::new(f64::from(x), y, down));
        }
        for x in 0..spans {
            let a = first + 2 * x;
            let mut corners = [a, a + 1, a + 3, a + 2];
            if turned {
                corners.reverse();
            }
            m.faces.push(quad(&corners));
            edges.push((a, a + 2));
        }
    }
    (m, edges)
}

fn bridge_edges(m: Mesh, edges: &[(u32, u32)], p: BridgeParameters) -> Result<Mesh> {
    let mut e = Editor::default();
    e.dispatch(Command::NewMesh).unwrap();
    e.scene.active_mut().unwrap().mesh = m.into();
    e.dispatch(Command::Mode(Mode::Edge)).unwrap();
    e.scene.selection.edges = edges.to_vec().into();
    e.dispatch(Command::ArmBridge).unwrap();
    e.dispatch(Command::ConfigureBridge(p)).unwrap();
    e.dispatch(Command::Apply)?;
    Ok((*e.scene.active().unwrap().mesh).clone())
}

#[test]
fn brp_10_edge_rows_move_towards_the_polygons() {
    for spans in [1, 2] {
        for down in [-1., 1.] {
            let (m, edges) = walls(spans, down);
            let first_new = m.vertices.len();
            let out = bridge_edges(m, &edges, p1()).unwrap();
            let new = &out.vertices[first_new..];
            assert_eq!(new.len(), 2 * (spans as usize + 1));
            for v in new {
                let want = if (v.y - 0.5).abs() < 1e-9 { 0.6 } else { 0.2 };
                assert!((v.z - want * down).abs() < 1e-9, "{v} {spans} {down}");
            }
        }
    }
}

#[test]
fn what_is_not_measured_is_refused_and_changes_nothing() {
    let refused = |m: &Mesh, p: &BridgeParameters, word: &str| {
        let error = bridge_geometry(m, &[0, 1], p.clone()).err().unwrap();
        assert!(error.contains(word), "{error}");
    };
    let pair = unit_pair(2.);
    let mut uneven = p1();
    uneven.profile.shape = Some(profile(&[(0., 0.), (0.5, 0.4), (1., 0.2)]));
    refused(&pair, &uneven, "different heights");
    refused(&pair, &BridgeParameters { twist: 1, ..p1() }, "Twist");
    let mut triangle = pair.clone();
    triangle.faces[1].vertices.pop();
    refused(&triangle, &p1(), "same number");
    // Flat ground on both sides: no side to push towards.
    let (mut flat, edges) = walls(1, -1.);
    for v in &mut flat.vertices {
        if v.z != 0. {
            v.y += if v.y < 1. { -1. } else { 1. };
            v.z = 0.;
        }
    }
    let error = bridge_edges(flat, &edges, p1()).err().unwrap();
    assert!(error.contains("which way"), "{error}");
}

#[test]
fn brp_11_the_profile_stays_picked_and_undo_takes_the_bridge_back() {
    let mut e = Editor::default();
    e.dispatch(Command::NewMesh).unwrap();
    e.scene.active_mut().unwrap().mesh = unit_pair(2.).into();
    e.dispatch(Command::Mode(Mode::Polygon)).unwrap();
    e.scene.selection.faces = vec![0, 1].into();
    let before = e.scene.clone();
    e.dispatch(Command::ArmBridge).unwrap();
    e.dispatch(Command::ConfigureBridge(p1())).unwrap();
    e.dispatch(Command::Apply).unwrap();
    assert_eq!(e.scene.active().unwrap().mesh.faces.len(), 12);
    // Still live: another value reshapes it in the same undo step.
    let p = BridgeParameters {
        segments: 2,
        ..p1()
    };
    e.dispatch(Command::ConfigureBridge(p.clone())).unwrap();
    assert_eq!(e.scene.active().unwrap().mesh.faces.len(), 8);
    e.dispatch(Command::Drop).unwrap();
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene, before);
    e.dispatch(Command::ArmBridge).unwrap();
    assert_eq!(e.session.bridge.as_ref().unwrap().requested, p);
}

#[test]
fn every_groove_bridges_and_shapes_with_uneven_ends_are_not_offered() {
    for shape in ProfileShape::ALL {
        let usable = BridgeParameters::takes_profile(&shape.into());
        assert_eq!(usable, shape.group() == ProfileGroup::Grooves, "{shape:?}");
        let mut p = p1();
        p.profile.shape = Some(shape.into());
        let made = bridge_geometry(&unit_pair(1.), &[0, 1], p);
        assert_eq!(made.is_ok(), usable, "{shape:?}: {:?}", made.err());
    }
}
