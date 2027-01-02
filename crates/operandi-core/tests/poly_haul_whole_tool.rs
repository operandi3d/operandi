//! Poly Haul against the whole-tool measurements of 2027-01-01 (spec
//! `poly-haul-whole-tool`): counts and places after one haul.
use glam::{DVec3, Vec3Swizzles, dvec3};
use operandi_core::*;

/// Half the side of a square on the measured cube and sheet.
const S: f64 = 1. / 6.;

/// A 1 m cube with its faces cut 3x3.
fn cube3() -> Mesh {
    segmented_cube(DVec3::ZERO, DVec3::ONE, [3, 3, 3]).unwrap()
}

/// A flat 3x3 sheet facing up, 1 m wide.
fn sheet() -> Mesh {
    let mut m = Mesh::default();
    for z in 0..4 {
        for x in 0..4 {
            let at = |i: i32| f64::from(i) / 3. - 0.5;
            m.vertices.push(dvec3(at(x), 0., at(z)));
        }
    }
    let quads = (0..3).flat_map(|z| (0..3).map(move |x| z * 4 + x));
    m.faces = quads
        .map(|a| Face {
            vertices: vec![a, a + 4, a + 5, a + 1],
            uv: None,
            material: Default::default(),
            part: None,
            material_label: None,
            smooth: false,
        })
        .collect::<Vec<_>>()
        .into();
    m
}

/// A box whose top is smaller, so its sides lean 11.3 degrees.
fn taper() -> Mesh {
    let mut m = Mesh::box_mesh(DVec3::ZERO, DVec3::ONE, 1).unwrap();
    for p in m.vertices.iter_mut().filter(|p| p.y > 0.) {
        *p *= dvec3(0.6, 1., 0.6);
    }
    m
}

fn counts(m: &Mesh) -> (usize, usize) {
    (m.vertices.len(), m.faces.len())
}

fn has(m: &Mesh, p: DVec3) -> bool {
    m.vertices.iter().any(|q| q.distance(p) < 1e-9)
}

fn face_at(m: &Mesh, c: DVec3) -> u32 {
    let at = (0..m.faces.len()).find(|&f| m.center(f).distance(c) < 1e-9);
    at.unwrap_or_else(|| panic!("no polygon at {c}")) as u32
}

fn haul(m: &Mesh, mode: PolyHaulMode, target: HaulTarget, amount: HaulAmount) -> Mesh {
    let r = poly_haul_mode_geometry(m, &[], mode, target, amount).unwrap();
    r.mesh.validate().unwrap();
    assert!(r.mesh.attributes.degenerate_faces.is_empty());
    r.mesh
}

fn offset(m: &Mesh, at: DVec3, offset: f64) -> Mesh {
    let amount = HaulAmount {
        offset,
        ..Default::default()
    };
    let target = HaulTarget::Polygon(face_at(m, at));
    haul(m, PolyHaulMode::Offset, target, amount)
}

/// Every edge has two sides: no gaps and no doubled walls.
fn closed(m: &Mesh) -> bool {
    m.edge_counts().values().all(|&n| n == 2)
}

/// A square on the rim gets four walls, along the open rim too, as the one in
/// the middle does.
#[test]
fn offset_walls_an_open_rim() {
    let m = sheet();
    for x in [0., 2. * S] {
        for by in [0.13, -0.13] {
            let r = offset(&m, dvec3(x, 0., 0.), by);
            assert_eq!(counts(&r), (20, 13), "{x} {by}");
            assert!(has(&r, dvec3(x + S, by, S)) && has(&r, dvec3(x + S, 0., S)));
        }
    }
}

/// A corner square pushed in gets walls on its two inner sides, and the
/// cube's own sides get shorter.
#[test]
fn offset_walls_a_corner_pushed_in() {
    let mut m = cube3();
    let edge = {
        let point = |p: DVec3| {
            m.vertices
                .iter()
                .position(|q| q.distance(p) < 1e-9)
                .unwrap()
        };
        (
            point(dvec3(S, S, 0.5)) as u32,
            point(dvec3(S, 0.5, 0.5)) as u32,
        )
    };
    m.attributes.creases = vec![MeshCrease {
        a: edge.0.min(edge.1),
        b: edge.0.max(edge.1),
        weight: 0.5,
    }];
    let r = offset(&m, dvec3(2. * S, 0.5, 2. * S), -0.13);
    assert_eq!(counts(&r), (59, 56));
    for (x, z) in [(S, S), (S, 0.5), (0.5, S), (0.5, 0.5)] {
        assert!(has(&r, dvec3(x, 0.37, z)));
    }
    assert!(!has(&r, dvec3(0.5, 0.5, 0.5)) && has(&r, dvec3(S, 0.5, 0.5)));
    assert!(closed(&r), "no gaps");
    // The side below the corner is a plain, shorter quad.
    let side = face_at(&r, dvec3(2. * S, (S + 0.37) / 2., 0.5));
    assert_eq!(r.faces[side as usize].vertices.len(), 4);
    // The crease on the side that was cut is on both parts.
    assert_eq!(r.attributes.creases.len(), 2);
    assert!(r.attributes.creases.iter().all(|c| c.weight == 0.5));
}

/// Past the next row of points the surface still has no gaps (the reference
/// leaves some there).
#[test]
fn offset_pushed_past_the_next_row_stays_closed() {
    let r = offset(&cube3(), dvec3(2. * S, 0.5, 2. * S), -0.42);
    assert!(closed(&r));
}

/// Sides that lean more than 1 degree get walls, less than that they stretch.
#[test]
fn offset_stretches_sides_within_one_degree() {
    let top = dvec3(0., 0.5, 0.);
    assert_eq!(counts(&offset(&taper(), top, 0.13)), (12, 10));
    let mut nearly = Mesh::box_mesh(DVec3::ZERO, DVec3::ONE, 1).unwrap();
    for p in nearly.vertices.iter_mut().filter(|p| p.y > 0.) {
        // 0.9 degrees over the cube's height.
        p.x -= p.x.signum() * 0.9_f64.to_radians().tan();
    }
    assert_eq!(counts(&offset(&nearly, top, 0.13)), (8, 6));
}

/// A six-sided prism, 1 m across its corners and 1 m high.
fn hex() -> Mesh {
    let mut m = Mesh::default();
    for y in [-0.5, 0.5] {
        for i in 0..6 {
            let (z, x) = f64::from(i * 60 + 30).to_radians().sin_cos();
            m.vertices.push(dvec3(x / 2., y, z / 2.));
        }
    }
    let mut rings: Vec<Vec<u32>> = vec![(0..6).collect(), (6..12).rev().collect()];
    rings.extend((0..6).map(|i| vec![i, i + 6, (i + 1) % 6 + 6, (i + 1) % 6]));
    let template = sheet().faces[0].clone();
    m.faces = (rings.into_iter())
        .map(|vertices| Face {
            vertices,
            ..template.clone()
        })
        .collect::<Vec<_>>()
        .into();
    m.validate().unwrap();
    m
}

/// Flat polygon with `n` sides, its first corner `later` places on.
fn flat(n: usize, later: usize) -> Mesh {
    let mut m = Mesh::default();
    for i in 0..n {
        let (z, x) = (i as f64 / n as f64 * -std::f64::consts::TAU).sin_cos();
        m.vertices.push(dvec3(x, 0., z));
    }
    m.faces = vec![Face {
        vertices: (0..n).map(|i| ((i + later) % n) as u32).collect(),
        ..sheet().faces[0].clone()
    }]
    .into();
    m.validate().unwrap();
    m
}

/// The cut joins the middles of the first side and side number 1 + half the
/// number of sides, rounded down, whatever corner comes first.
#[test]
fn split_follows_the_corner_order_on_any_polygon() {
    for (n, other) in [(3, 2), (4, 3), (5, 3), (6, 4), (7, 4)] {
        for later in 0..n {
            let m = flat(n, later);
            let ring = &m.faces[0].vertices;
            let middle = |side: usize| {
                let at = |i: usize| m.vertices[ring[i % n] as usize];
                (at(side - 1) + at(side)) / 2.
            };
            let split = PolyHaulMode::Split;
            let r = haul(&m, split, HaulTarget::Polygon(0), Default::default());
            assert_eq!(counts(&r), (n + 2, 2), "{n} {later}");
            assert!(has(&r, middle(1)) && has(&r, middle(other)), "{n} {later}");
        }
    }
    let m = hex();
    let top = HaulTarget::Polygon(face_at(&m, dvec3(0., 0.5, 0.)));
    let r = haul(&m, PolyHaulMode::Split, top, Default::default());
    assert_eq!(counts(&r), (14, 9));
    assert!(closed(&r));
}

/// An edge clicked before its polygon: the cut runs from the clicked place to
/// the same place on the side opposite, on four and six sides.
#[test]
fn split_runs_from_a_clicked_edge() {
    for n in [4, 6] {
        for first in 0..n {
            let m = flat(n, 1);
            let at = |i: usize| m.vertices[i % n];
            let (a, b) = (first, (first + 1) % n);
            for (side, position) in [((a, b), 0.77), ((b, a), 0.23)] {
                let target = HaulTarget::SideThenPolygon {
                    side: (side.0 as u32, side.1 as u32),
                    polygon: 0,
                };
                let amount = HaulAmount {
                    position,
                    ..Default::default()
                };
                let r = haul(&m, PolyHaulMode::Split, target, amount);
                assert_eq!(counts(&r), (n + 2, 2));
                let half = n / 2;
                assert!(has(&r, at(a).lerp(at(b), 0.77)), "{n} {first}");
                let opposite = at(b + half).lerp(at(a + half), 0.77);
                assert!(has(&r, opposite), "{n} {first}");
            }
        }
    }
    assert_eq!(side_to_split(&flat(5, 0), 0, (0, 1)), None);
    assert_eq!(side_to_split(&flat(6, 0), 0, (0, 2)), None);
}

/// Two corners of one polygon get an edge between them and no new points;
/// neighbors on an edge, or corners of different polygons, change nothing.
#[test]
fn split_joins_two_corners() {
    let m = cube3();
    let at = |x: f64, z: f64| {
        let p = dvec3(x, 0.5, z);
        m.vertices
            .iter()
            .position(|q| q.distance(p) < 1e-9)
            .unwrap() as u32
    };
    let split = |a, b| {
        let target = HaulTarget::Points(a, b);
        haul(&m, PolyHaulMode::Split, target, Default::default())
    };
    let r = split(at(-S, -S), at(S, S));
    assert_eq!(counts(&r), (56, 55));
    assert!(closed(&r));
    assert_eq!(split(at(-S, -S), at(S, -S)), m);
    assert_eq!(split(at(-S, -S), at(0.5, 0.5)), m);
}

/// With Symmetry on, both cuts have their mirror; dropping the tool with only
/// one corner picked leaves no undo step.
#[test]
fn split_is_mirrored_and_one_corner_is_no_edit() {
    let m = cube3();
    let at = |x: f64, z: f64| {
        let p = dvec3(x, 0.5, z);
        m.vertices
            .iter()
            .position(|q| q.distance(p) < 1e-9)
            .unwrap() as u32
    };
    let square = face_at(&m, dvec3(2. * S, 0.5, 0.));
    let (a, b) = (at(S, -S), at(0.5, S));
    let targets = [
        (HaulTarget::Polygon(square), (60, 56)),
        (HaulTarget::Points(a, b), (56, 56)),
        (
            HaulTarget::SideThenPolygon {
                side: (at(S, -S), at(S, S)),
                polygon: square,
            },
            (60, 56),
        ),
        (HaulTarget::Edge(at(S, -S), at(S, S)), (56, 54)),
        (
            HaulTarget::Point {
                point: a,
                polygon: square,
            },
            (56, 54),
        ),
    ];
    for (target, expected) in targets {
        let mut e = Editor::default();
        e.scene.new_mesh().unwrap();
        e.scene.active_mut().unwrap().mesh = m.clone().into();
        e.scene.selection.mode = Mode::Polygon;
        e.synchronize_identities().unwrap();
        let symmetry = Symmetry {
            axis: Some(0),
            ..Default::default()
        };
        e.dispatch(Command::Symmetry(symmetry)).unwrap();
        e.dispatch(Command::Activate(Tool::PolyHaul)).unwrap();
        let steps = e.history.undo.len();
        let mut p = e.session.live.as_ref().unwrap().params.clone();
        p.poly_haul_mode = PolyHaulMode::Split;
        p.poly_haul_target = target;
        e.dispatch(Command::Preview(p)).unwrap();
        assert_eq!(counts(&e.scene.active().unwrap().mesh), expected);
        e.dispatch(Command::Drop).unwrap();
        let edits = usize::from(expected != (56, 54));
        assert_eq!(e.history.undo.len(), steps + edits, "{target:?}");
    }
}

/// A sliding point goes where it is dragged, off its edges and past the next
/// point too.
#[test]
fn slide_moves_a_point_freely() {
    let m = cube3();
    let p = dvec3(S, 0.5, S);
    let point = m.vertices.iter().position(|q| q.distance(p) < 1e-9);
    let target = HaulTarget::Point {
        point: point.unwrap() as u32,
        polygon: face_at(&m, dvec3(0., 0.5, 0.)),
    };
    for vector in [dvec3(0.083, 0.03, 0.), dvec3(0.553, 0.205, 0.)] {
        let amount = HaulAmount {
            vector,
            ..Default::default()
        };
        let r = haul(&m, PolyHaulMode::Slide, target, amount);
        assert_eq!(counts(&r), (56, 54));
        assert!(has(&r, p + vector) && !has(&r, p));
    }
}

/// On an open border an edge can't be removed; a point can, and its polygons
/// join. Away from the border nothing changed.
#[test]
fn remove_on_an_open_border() {
    let m = sheet();
    let at = |x: f64, z: f64| {
        let p = dvec3(x, 0., z);
        (m.vertices.iter().position(|q| q.distance(p) < 1e-9)).unwrap() as u32
    };
    let remove = |target| haul(&m, PolyHaulMode::Remove, target, Default::default());
    assert_eq!(remove(HaulTarget::Edge(at(0.5, -S), at(0.5, S))), m);
    let rim = HaulTarget::Point {
        point: at(S, 0.5),
        polygon: face_at(&m, dvec3(0., 0., 2. * S)),
    };
    let r = remove(rim);
    assert_eq!(counts(&r), (15, 8));
    assert!(!has(&r, dvec3(S, 0., 0.5)) && has(&r, dvec3(S, 0., S)));
    let inner = HaulTarget::Edge(at(S, -S), at(S, S));
    assert_eq!(counts(&remove(inner)), (16, 8));
}

/// Tear has its mirror, also where the torn polygon lies across the plane.
#[test]
fn tear_is_mirrored() {
    let m = cube3();
    let p = dvec3(S, 0.5, S);
    let point = (m.vertices.iter().position(|q| q.distance(p) < 1e-9)).unwrap() as u32;
    for centre in [0., 2. * S] {
        let mut e = Editor::default();
        e.scene.new_mesh().unwrap();
        e.scene.active_mut().unwrap().mesh = m.clone().into();
        e.scene.selection.mode = Mode::Polygon;
        e.synchronize_identities().unwrap();
        let symmetry = Symmetry {
            axis: Some(0),
            ..Default::default()
        };
        e.dispatch(Command::Symmetry(symmetry)).unwrap();
        e.dispatch(Command::Activate(Tool::PolyHaul)).unwrap();
        let mut params = e.session.live.as_ref().unwrap().params.clone();
        params.poly_haul_mode = PolyHaulMode::Tear;
        params.poly_haul_target = HaulTarget::Point {
            point,
            polygon: face_at(&m, dvec3(centre, 0.5, 0.)),
        };
        params.poly_haul_amount.vector = dvec3(0., 0.18, 0.);
        e.dispatch(Command::Preview(params)).unwrap();
        let r = &e.scene.active().unwrap().mesh;
        assert_eq!(counts(r), (58, 54), "{centre}");
        assert!(has(r, dvec3(S, 0.68, S)) && has(r, dvec3(-S, 0.68, S)));
    }
}

fn with_options(
    m: &Mesh,
    mode: PolyHaulMode,
    target: HaulTarget,
    amount: HaulAmount,
    options: HaulOptions,
) -> Mesh {
    let r = poly_haul_mode_with(m, &[], mode, target, amount, options, None).unwrap();
    r.mesh.validate().unwrap();
    r.mesh
}

/// The edge of `m` with its ends at `a` and `b`.
fn edge_at(m: &Mesh, a: DVec3, b: DVec3) -> HaulTarget {
    let at = |p: DVec3| {
        m.vertices
            .iter()
            .position(|q| q.distance(p) < 1e-9)
            .unwrap() as u32
    };
    HaulTarget::Edge(at(a), at(b))
}

/// Add Loop goes all the way round at the clicked place. Both Sides adds its
/// mirror, and Split at the Middle keeps it halfway.
#[test]
fn add_loop_goes_round() {
    let loops = |m: &Mesh, target, position, options| {
        let amount = HaulAmount {
            position,
            ..Default::default()
        };
        with_options(m, PolyHaulMode::AddLoop, target, amount, options)
    };
    let plain = HaulOptions::default();
    let m = cube3();
    let edge = edge_at(&m, dvec3(-S, 0.5, S), dvec3(S, 0.5, S));
    let x = S * 2. * 0.1;
    let r = loops(&m, edge, 0.6, plain);
    assert_eq!(counts(&r), (68, 66));
    assert!(closed(&r) && has(&r, dvec3(x, 0.5, S)) && has(&r, dvec3(x, -0.5, -0.5)));
    let both_sides = HaulOptions {
        both_sides: true,
        ..plain
    };
    let r = loops(&m, edge, 0.6, both_sides);
    assert_eq!(counts(&r), (80, 78));
    assert!(has(&r, dvec3(x, 0.5, S)) && has(&r, dvec3(-x, 0.5, S)));
    let at_middle = HaulOptions {
        at_middle: true,
        ..plain
    };
    let middle = loops(&m, edge, 0.6, at_middle);
    assert_eq!(counts(&middle), (68, 66));
    assert!(has(&middle, dvec3(0., 0.5, S)));
    // Another click adds another loop, across the first.
    let across = edge_at(&middle, dvec3(S, 0.5, -S), dvec3(S, 0.5, S));
    assert_eq!(counts(&loops(&middle, across, 0.5, plain)), (82, 80));
    let b = Mesh::box_mesh(DVec3::ZERO, DVec3::ONE, 1).unwrap();
    let edge = edge_at(&b, dvec3(-0.5, 0.5, 0.5), dvec3(0.5, 0.5, 0.5));
    assert_eq!(counts(&loops(&b, edge, 0.5, plain)), (12, 10));
}

/// Spin starts Split's cut one side further on each time.
#[test]
fn split_spin_turns_the_cut() {
    for spin in 0..6 {
        let m = flat(4, 1);
        let options = HaulOptions {
            spin,
            ..Default::default()
        };
        let amount = HaulAmount {
            position: 0.6,
            ..Default::default()
        };
        let polygon = HaulTarget::Polygon(0);
        let r = with_options(&m, PolyHaulMode::Split, polygon, amount, options);
        let at = |i: u32| m.vertices[m.faces[0].vertices[(i % 4) as usize] as usize];
        assert_eq!(counts(&r), (6, 2));
        assert!(has(&r, at(spin + 1).lerp(at(spin), 0.6)), "{spin}");
        assert!(has(&r, at(spin + 2).lerp(at(spin + 3), 0.6)), "{spin}");
    }
}

/// Slide with Duplicate leaves the edge and puts a copy where it slid to.
#[test]
fn slide_duplicates_an_edge() {
    let m = cube3();
    let edge = edge_at(&m, dvec3(S, 0.5, -S), dvec3(S, 0.5, S));
    let options = HaulOptions {
        duplicate: true,
        ..Default::default()
    };
    for (x, expected) in [(0.083, (58, 55)), (-0.083, (58, 55)), (0., (56, 54))] {
        let amount = HaulAmount {
            vector: dvec3(x, 0.03, 0.),
            ..Default::default()
        };
        let r = with_options(&m, PolyHaulMode::Slide, edge, amount, options);
        assert_eq!(counts(&r), expected, "{x}");
        assert!(closed(&r) && has(&r, dvec3(S, 0.5, S)) && has(&r, dvec3(S + x, 0.5, S)));
    }
}

/// Slide with Duplicate on a point: the point stays and the square the drag
/// heads into becomes four triangles that meet at the copy.
#[test]
fn slide_duplicates_a_point() {
    let mut m = cube3();
    let corner = dvec3(S, 0.5, S);
    let point = m.vertices.iter().position(|p| p.distance(corner) < 1e-9);
    let point = point.unwrap() as u32;
    let polygon = face_at(&m, dvec3(2. * S, 0.5, 0.));
    let uvs = (m.faces.iter())
        .map(|f| (f.vertices.iter()).map(|&v| Some(m.vertices[v as usize].xz())))
        .map(Iterator::collect)
        .collect();
    m.uv_maps.insert("Texture".into(), uvs);
    let options = HaulOptions {
        duplicate: true,
        ..Default::default()
    };
    let run = |vector| {
        let amount = HaulAmount {
            vector,
            ..Default::default()
        };
        let target = HaulTarget::Point { point, polygon };
        let mode = PolyHaulMode::Slide;
        poly_haul_mode_with(&m, &[], mode, target, amount, options, None).map(|r| r.mesh)
    };
    let by = dvec3(0.25 - S, 0.03, 0.165 - S);
    let r = run(by).unwrap();
    r.validate().unwrap();
    assert_eq!(counts(&r), (57, 57));
    assert!(closed(&r) && has(&r, corner) && has(&r, corner + by));
    let copy = r.vertices.len() as u32 - 1;
    let uvs = &r.uv_maps["Texture"];
    let mut round = 0;
    for (f, face) in r.faces.iter().enumerate() {
        let Some(c) = face.vertices.iter().position(|&v| v == copy) else {
            continue;
        };
        round += 1;
        assert_eq!(face.vertices.len(), 3);
        assert!(r.normal(f).y > 0.);
        assert!(uvs[f][c].unwrap().distance((corner + by).xz()) < 1e-9);
    }
    assert_eq!(round, 4);
    assert_eq!(counts(&run(DVec3::ZERO).unwrap()), (56, 54));
    // Wherever the copy ends up: above or below the corner, past the square, or
    // on the line of its side, where one triangle has no area yet.
    let ways = [
        [0., 0.09, 0.],
        [0., -0.09, 0.],
        [0.5, 0., -0.1],
        [0.1, 0., 0.],
    ];
    for by in ways.map(DVec3::from) {
        let r = run(by).unwrap();
        r.validate().unwrap();
        assert_eq!(counts(&r), (57, 57), "{by}");
        assert!(
            closed(&r) && has(&r, corner) && has(&r, corner + by),
            "{by}"
        );
    }
}

/// Duplicate takes a polygon with any number of sides.
#[test]
fn slide_duplicates_a_point_on_six_sides() {
    let m = hex();
    let top = face_at(&m, dvec3(0., 0.5, 0.));
    let target = HaulTarget::Point {
        point: m.faces[top as usize].vertices[0],
        polygon: top,
    };
    let options = HaulOptions {
        duplicate: true,
        ..Default::default()
    };
    let amount = HaulAmount {
        vector: dvec3(-0.08, -0.03, 0.01),
        ..Default::default()
    };
    let r = with_options(&m, PolyHaulMode::Slide, target, amount, options);
    assert_eq!(counts(&r), (13, 13));
    assert!(closed(&r));
}

/// Bevel on a polygon: left goes out, past the middle it turns inside out,
/// and the height keeps the inset.
#[test]
fn bevel_insets_outsets_and_raises() {
    let m = cube3();
    let top = face_at(&m, dvec3(0., 0.5, 0.));
    let plain = HaulOptions::default();
    let three = HaulOptions {
        segments: 3,
        ..plain
    };
    let square = HaulOptions {
        square_corner: true,
        ..plain
    };
    let cases = [
        (0.15, 0., plain, (60, 58)),
        (-0.2, 0., plain, (60, 58)),
        (0.4, 0., plain, (60, 58)),
        (0.09, 0.0367, plain, (60, 58)),
        (0., 0.0367, plain, (60, 58)),
        (0.15, 0., three, (68, 66)),
        (0., 0.0367, three, (68, 66)),
        (0.15, 0., square, (68, 62)),
        (0., 0.0367, square, (60, 58)),
        (0., 0., three, (56, 54)),
    ];
    for (inset, shift, options, expected) in cases {
        let amount = HaulAmount {
            inset,
            shift,
            ..Default::default()
        };
        let what = format!("{inset} {shift} {options:?}");
        let polygon = HaulTarget::Polygon(top);
        let r = with_options(&m, PolyHaulMode::Bevel, polygon, amount, options);
        assert_eq!(counts(&r), expected, "{what}");
        let (x, y) = (S - inset, 0.5 + shift);
        assert!(
            has(&r, dvec3(x, y, x)) && has(&r, dvec3(-x, y, x)),
            "{what}"
        );
        if options.segments == 3 {
            let (x, y) = (S - inset / 3., 0.5 + shift / 3.);
            assert!(has(&r, dvec3(x, y, x)), "{what}");
        }
    }
    let edge = edge_at(&m, dvec3(-S, 0.5, S), dvec3(S, 0.5, S));
    let amount = HaulAmount {
        inset: 0.0433,
        ..Default::default()
    };
    let r = with_options(&m, PolyHaulMode::Bevel, edge, amount, three);
    // The reference's 65 count eight polygons without area at the two ends.
    assert_eq!(counts(&r), (64, 57));
    // Evenly spaced on a flat surface.
    for row in [-1., -1. / 3., 1. / 3., 1.] {
        for x in [-S, S] {
            assert!(has(&r, dvec3(x, 0.5, S + row * amount.inset)), "{row} {x}");
        }
    }
}

/// The handle on two neighbors: one outline, and no wall between them.
#[test]
fn a_selection_hauls_together() {
    let m = cube3();
    let two = [
        face_at(&m, dvec3(0., 0.5, 0.)),
        face_at(&m, dvec3(2. * S, 0.5, 0.)),
    ];
    let apart = HaulOptions {
        group: false,
        ..Default::default()
    };
    let plain = HaulOptions::default();
    for (mode, options, expected) in [
        (PolyHaulMode::Offset, plain, (62, 59)),
        (PolyHaulMode::Extrude, plain, (62, 60)),
        (PolyHaulMode::Bevel, plain, (62, 60)),
        (PolyHaulMode::Bevel, apart, (64, 62)),
    ] {
        let amount = HaulAmount {
            offset: 0.1,
            shift: 0.1,
            ..Default::default()
        };
        let target = HaulTarget::Selection;
        let r = poly_haul_mode_with(&m, &two, mode, target, amount, options, None).unwrap();
        r.mesh.validate().unwrap();
        assert_eq!(counts(&r.mesh), expected, "{mode:?}");
        assert!(
            closed(&r.mesh) && has(&r.mesh, dvec3(0.5, 0.6, S)),
            "{mode:?}"
        );
        let caps = r.faces.expect("the raised polygons stay selected");
        let raised = |&f: &u32| (r.mesh.center(f as usize).y - 0.6).abs() < 1e-9;
        assert!(caps.len() == 2 && caps.iter().all(raised), "{mode:?}");
    }
    // Two squares apart on different sides each go their own way.
    let sides = [two[0], face_at(&m, dvec3(0., 0., 0.5))];
    let amount = HaulAmount {
        offset: 0.1,
        ..Default::default()
    };
    let target = HaulTarget::Selection;
    let r = poly_haul_mode_geometry(&m, &sides, PolyHaulMode::Offset, target, amount).unwrap();
    assert_eq!(counts(&r.mesh), (64, 62));
    assert!(has(&r.mesh, dvec3(S, 0.6, S)) && has(&r.mesh, dvec3(S, S, 0.6)));
    assert_eq!(r.faces.map(|f| f.len()), Some(2));
}

/// Pushed out through the far side of a solid, a polygon leaves a clean hole;
/// stopped inside, a pocket.
#[test]
fn pushing_through_leaves_a_hole() {
    let mut m = cube3();
    let top = face_at(&m, dvec3(0., 0.5, 0.));
    m.faces[top as usize].material = "painted".into();
    let amount = |offset| HaulAmount {
        offset,
        ..Default::default()
    };
    for mode in [PolyHaulMode::Offset, PolyHaulMode::Extrude] {
        for target in [HaulTarget::Polygon(top), HaulTarget::Selection] {
            let run = |by| {
                let r = poly_haul_mode_geometry(&m, &[top], mode, target, amount(by)).unwrap();
                r.mesh.validate().unwrap();
                r
            };
            let r = run(-1.23);
            assert_eq!(counts(&r.mesh), (56, 56), "{mode:?} {target:?}");
            assert!(closed(&r.mesh));
            assert!(r.mesh.vertices.iter().all(|p| p.y.abs() < 0.5 + 1e-9));
            let walls = r
                .mesh
                .faces
                .iter()
                .filter(|f| f.material == m.faces[top as usize].material);
            assert_eq!(walls.count(), 4);
            assert_eq!(r.faces, Some(vec![]));
            // No Boolean seam stays on the mesh, so the next haul works too.
            assert!(!r.mesh.attributes.has_typed_data());
            let front = HaulTarget::Polygon(face_at(&r.mesh, dvec3(0., 0., 0.5)));
            let next = haul(&r.mesh, PolyHaulMode::Extrude, front, amount(0.1));
            assert_eq!(counts(&next), (60, 60));
            assert_eq!(counts(&run(-0.5).mesh), (60, 58), "{mode:?} {target:?}");
        }
    }
}

/// Without a solid to cut, the polygons stay as they are (PHW-21).
#[test]
fn pushing_through_an_open_mesh_joins_nothing() {
    let mut m = cube3();
    let side = face_at(&m, dvec3(0.5, 0., 0.)) as usize;
    let mut faces = m.faces.to_vec();
    faces.remove(side);
    m.faces = faces.into();
    let r = offset(&m, dvec3(0., 0.5, 0.), -1.23);
    assert_eq!(counts(&r), (60, 57));
}

/// Squares that touch at a corner, raised one after the other by the same
/// amount, share one point there at the top. At another height they don't, and
/// squares side by side are left as they were.
#[test]
fn raised_squares_share_the_corner_they_meet_at() {
    let m = cube3();
    let middle = dvec3(0., 0.5, 0.);
    let corner = dvec3(-2. * S, 0.5, -2. * S);
    let raise = |m: &Mesh, mode, at, offset| {
        let amount = HaulAmount {
            offset,
            ..Default::default()
        };
        haul(m, mode, HaulTarget::Polygon(face_at(m, at)), amount)
    };
    let pairs = |m: &Mesh| {
        let p = &m.vertices;
        let same = |i: usize| (0..i).filter(|&j| p[i].distance(p[j]) < 1e-9).count();
        (0..p.len()).map(same).sum::<usize>()
    };
    use PolyHaulMode::{Extrude, Offset};
    for (mode, joined, apart) in [(Offset, (62, 60), (63, 60)), (Extrude, (63, 62), (64, 62))] {
        for order in [[middle, corner], [corner, middle]] {
            let first = raise(&m, mode, order[0], 0.13);
            let r = raise(&first, mode, order[1], 0.13);
            assert_eq!(counts(&r), joined, "{mode:?}");
            assert_eq!(pairs(&r), 0);
            assert!(r.edge_counts().values().all(|&n| n % 2 == 0));
            let r = raise(&first, mode, order[1], 0.1);
            assert_eq!(counts(&r), apart, "{mode:?}");
        }
    }
    let first = raise(&m, Extrude, middle, 0.13);
    let r = raise(&first, Extrude, middle + DVec3::X * 2. * S, 0.13);
    assert_eq!(counts(&r), (64, 62));
}

/// A 3 m block with a 1 m wide, 1 m deep channel cut along its top: two walls
/// that face each other.
fn channel() -> Mesh {
    let outline = [
        (-1.5, -1.),
        (1.5, -1.),
        (1.5, 1.),
        (0.5, 1.),
        (0.5, 0.),
        (-0.5, 0.),
        (-0.5, 1.),
        (-1.5, 1.),
    ];
    let n = outline.len() as u32;
    let mut m = Mesh::default();
    for z in [-0.5, 0.5] {
        (m.vertices).extend(outline.map(|(x, y)| dvec3(x, y, z)));
    }
    let walls = (0..n).map(|i| vec![i, (i + 1) % n, (i + 1) % n + n, i + n]);
    let rings = [(0..n).rev().collect(), (n..2 * n).collect()];
    m.faces = (rings.into_iter().chain(walls))
        .map(|vertices| Face {
            vertices,
            uv: None,
            material: Default::default(),
            part: None,
            material_label: None,
            smooth: false,
        })
        .collect::<Vec<_>>()
        .into();
    m
}

fn volume(m: &Mesh) -> f64 {
    let at = |v: u32| m.vertices[v as usize];
    let cone = |f: usize| {
        let ring = &m.faces[f].vertices;
        let area: DVec3 = (0..ring.len())
            .map(|i| at(ring[i]).cross(at(ring[(i + 1) % ring.len()])))
            .sum();
        area.dot(at(ring[0])) / 6.
    };
    (0..m.faces.len()).map(cone).sum()
}

/// The outlines of the polygons in the plane z = 0.5, as (x, y) in millimetres,
/// each from its smallest corner on.
fn front(m: &Mesh) -> Vec<Vec<(i32, i32)>> {
    let mm = |v: f64| (v * 1000.).round() as i32;
    let mut out: Vec<Vec<(i32, i32)>> = (0..m.faces.len())
        .filter(|&f| m.normal(f).normalize().z > 0.999)
        .map(|f| {
            let ring = m.faces[f].vertices.iter().map(|&v| m.vertices[v as usize]);
            let mut ring: Vec<_> = ring.map(|p| (mm(p.x), mm(p.y))).collect();
            let first = (0..ring.len()).min_by_key(|&i| ring[i]).unwrap();
            ring.rotate_left(first);
            ring
        })
        .collect();
    out.sort();
    out
}

/// One wall of a gap hauled into the other, or back into its own block, joins
/// what it meets (whole tool, Joining).
#[test]
fn a_wall_hauled_into_the_other_joins_it() {
    use PolyHaulMode::{Extrude, Offset};
    let outer = [(-1500, -1000), (1500, -1000), (1500, 1000)];
    let ring = |rest: &[(i32, i32)]| [&outer[..], rest].concat();
    let cut = vec![(500, 0), (805, 0), (805, 1000), (500, 1000)];
    let pulled = [(805, 1000), (805, 0), (500, 0)];
    let pushed = ring(&[
        (500, 1000),
        (500, 0),
        (-500, 0),
        (-1200, 0),
        (-1200, 1000),
        (-1500, 1000),
    ]);
    let cases = [
        // The reference leaves two loose points here (12/7).
        (
            Offset,
            1.,
            (10, 7),
            6.,
            0,
            vec![ring(&[(500, 1000), (-1500, 1000)])],
        ),
        (
            Offset,
            1.305,
            (16, 10),
            6.,
            0,
            vec![
                ring(&[&pulled[..], &[(500, 1000), (-1500, 1000)]].concat()),
                cut.clone(),
            ],
        ),
        (
            Extrude,
            1.305,
            (20, 13),
            6.,
            3,
            vec![
                ring(&[&pulled[..], &[(-500, 0), (-500, 1000), (-1500, 1000)]].concat()),
                vec![(-500, 0), (500, 0), (500, 1000), (-500, 1000)],
                cut,
            ],
        ),
        (Offset, -0.7, (18, 10), 4.3, 1, vec![pushed.clone()]),
        (Extrude, -0.7, (18, 11), 4.3, 2, vec![pushed]),
    ];
    let mut m = channel();
    let wall = face_at(&m, dvec3(-0.5, 0.5, 0.));
    m.faces[wall as usize].material = "painted".into();
    for (mode, by, expected, solid, own, outlines) in cases {
        for target in [HaulTarget::Polygon(wall), HaulTarget::Selection] {
            let amount = HaulAmount {
                offset: by,
                ..Default::default()
            };
            let r = poly_haul_mode_geometry(&m, &[wall], mode, target, amount).unwrap();
            let what = format!("{mode:?} {by} {target:?}");
            r.mesh.validate().unwrap();
            assert_eq!(front(&r.mesh), outlines, "{what}");
            assert_eq!(counts(&r.mesh), expected, "{what}");
            assert!(closed(&r.mesh), "{what}");
            assert!((volume(&r.mesh) - solid).abs() < 1e-9, "{what}");
            let painted = |f: &&Face| f.material == m.faces[wall as usize].material;
            let painted = r.mesh.faces.iter().filter(painted).count();
            assert_eq!(painted, own, "{what}");
            let taken = r.faces.map(|f| f.len());
            let stays = usize::from(by < 0. && target == HaulTarget::Selection);
            assert_eq!(taken, Some(stays), "{what}");
        }
    }
    let pulled = |m: &Mesh, offset| {
        let amount = HaulAmount {
            offset,
            ..Default::default()
        };
        haul(m, Offset, HaulTarget::Polygon(wall), amount)
    };
    // Short of the other wall nothing joins.
    let r = pulled(&m, 0.9);
    assert_eq!(counts(&r), (16, 10));
    assert!((volume(&r) - 5.9).abs() < 1e-9);
    // Nor with one that leans: that wasn't measured (PHW-21).
    for p in m
        .vertices
        .iter_mut()
        .filter(|p| **p == p.with_x(0.5) && p.y > 0.)
    {
        p.x = 0.6;
    }
    let r = pulled(&m, 1.305);
    assert_eq!(counts(&r), (16, 10));
    assert!(has(&r, dvec3(0.805, 0., 0.5)) && has(&r, dvec3(0.6, 1., 0.5)));
}
