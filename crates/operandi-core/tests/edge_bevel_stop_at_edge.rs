//! Edge Bevel's own Stop At Edge and Edge End (the maintainer, 2027-01-02):
//! it stops where Edge Chamfer's Stop At Edge does (CSE-01..13), and a closed
//! loop, where that has no stop (EBC-Q-CSE1), stops where it closes.
use glam::DVec3;
use operandi_core::*;

type Edges = Vec<(u32, u32)>;

fn face(v: Vec<u32>) -> Face {
    Face {
        vertices: v,
        uv: None,
        material: Default::default(),
        smooth: false,
        part: None,
        material_label: None,
    }
}

/// `outline`, counter-clockwise, as the bottom (points 0..n) and top (n..2n)
/// of a prism of height `h`.
fn prism(outline: &[[f64; 2]], h: f64) -> Mesh {
    let n = outline.len() as u32;
    let at = |y: f64| outline.iter().map(move |p| DVec3::new(p[0], y, -p[1]));
    let mut faces = vec![face((0..n).rev().collect()), face((n..2 * n).collect())];
    faces.extend((0..n).map(|i| face(vec![i, (i + 1) % n, n + (i + 1) % n, n + i])));
    Mesh {
        vertices: at(0.).chain(at(h)).collect(),
        faces: faces.into(),
        ..Default::default()
    }
}

fn cube() -> Mesh {
    prism(&[[0., 0.], [1., 0.], [1., 1.], [0., 1.]], 1.)
}

fn top(n: u32) -> Edges {
    let edge = |i: u32, j: u32| (n + i.min(j), n + i.max(j));
    (0..n).map(|i| edge(i, (i + 1) % n)).collect()
}

/// A flat sheet, four rows deep, with lines across at `xs`.
fn sheet(xs: [f64; 5]) -> Mesh {
    let at = |z: u32| xs.map(|x| DVec3::new(x, 0., z as f64));
    let mut faces = Vec::new();
    for z in 0..4 {
        for x in 0..4 {
            let v = z * 5 + x;
            faces.push(face(vec![v, v + 5, v + 6, v + 1]));
        }
    }
    Mesh {
        vertices: (0..5).flat_map(at).collect(),
        faces: faces.into(),
        ..Default::default()
    }
}

/// Edge Bevel with Stop At Edge and Edge End Profile.
fn bevel(width: f64, rows: u32, mode: EdgeBevelMode) -> EdgeBevelSettings {
    EdgeBevelSettings {
        width,
        rows,
        depth: 100.,
        chamfer: false,
        options: EdgeBevelOptions {
            mode,
            even_width: true,
            hold_at_edge: true,
            keep_end_points: true,
            ..Default::default()
        },
    }
}

/// Edge Chamfer as it starts: Parallel and Stop At Edge on.
fn chamfer(width: f64, rows: u32, mode: EdgeBevelMode) -> EdgeBevelSettings {
    EdgeBevelSettings {
        chamfer: true,
        options: EdgeBevelOptions {
            mode,
            ..Default::default()
        },
        ..bevel(width, rows, mode)
    }
}

fn made(m: &Mesh, edges: &Edges, s: &EdgeBevelSettings) -> Mesh {
    let out = edge_bevel_with(m, edges, s, None).unwrap_or_else(|e| panic!("{edges:?} {s:?}: {e}"));
    out.mesh.validate().unwrap();
    out.mesh
}

fn counts(m: &Mesh) -> (usize, usize) {
    (m.vertices.len(), m.faces.len())
}

#[track_caller]
fn assert_same(a: &Mesh, b: &Mesh, what: &str) {
    assert_eq!(counts(a), counts(b), "{what}");
    for p in a.vertices.iter() {
        let near = b.vertices.iter().any(|q| q.distance(*p) < 1e-5);
        assert!(near, "{what}: {p}");
    }
}

/// Shapes where Edge Chamfer's Stop At Edge has an answer.
fn shapes() -> Vec<(&'static str, Mesh, Edges)> {
    let c = 0.3 / 2f64.sqrt();
    let cut = prism(
        &[[0., 0.], [1., 0.], [1., 1. - c], [1. - c, 1.], [0., 1.]],
        1.,
    );
    // Two uprights, one leaning: their points close in at different speeds.
    let mut lean = prism(&[[0., 0.], [0.5, 0.], [0.5, 1.], [0., 1.]], 1.);
    for v in [5, 6] {
        lean.vertices[v].x += 0.9;
    }
    let short = sheet([0., 1., 2., 2.2, 3.2]);
    vec![
        ("one edge", cube(), vec![(4, 5)]),
        ("two edges", cube(), vec![(4, 5), (6, 7)]),
        ("corner", cube(), vec![(4, 5), (4, 7), (0, 4)]),
        ("chain", cube(), vec![(4, 5), (5, 6)]),
        (
            "reported shape",
            cut,
            vec![(2, 7), (3, 8), (7, 8), (6, 7), (8, 9)],
        ),
        ("leaning", lean, vec![(0, 4), (1, 5)]),
        ("inside a surface", short.clone(), vec![(11, 12)]),
        ("chain inside a surface", short, vec![(11, 12), (12, 13)]),
    ]
}

#[test]
fn it_stops_where_edge_chamfer_does() {
    let mode = EdgeBevelMode::Inset;
    for (name, m, edges) in shapes() {
        for rows in [1, 2, 3, 4] {
            for width in [0.05, 0.1, 0.3, 0.7, 1.2, 40.] {
                let what = format!("{name}, {width}, {rows} segments");
                let a = made(&m, &edges, &bevel(width, rows, mode));
                let b = made(&m, &edges, &chamfer(width, rows, mode));
                // The two round a strip over leaning sides differently, stop
                // or no stop; the strip's own sides agree (1 segment).
                if name == "leaning" && rows > 1 {
                    assert_eq!(counts(&a), counts(&b), "{what}");
                } else {
                    assert_same(&a, &b, &what);
                }
            }
        }
    }
}

/// CSE-10: in Mode Width the thin box doesn't hold the other one back. The
/// same Width makes Edge Bevel twice as wide (EBC-B3-01).
#[test]
fn in_mode_width_each_point_stops_by_itself() {
    let mode = EdgeBevelMode::Width;
    for (name, m, edges) in shapes() {
        for width in [0.05, 0.1, 0.3, 0.7, 1.2] {
            let a = made(&m, &edges, &bevel(width, 1, mode));
            // Where strips turn a corner Edge Chamfer runs on past the
            // polygon's far side; Edge Bevel stops there.
            let turns = ["corner", "chain", "reported shape"].contains(&name);
            if turns && width > 0.05 {
                continue;
            }
            let b = made(&m, &edges, &chamfer(2. * width, 1, mode));
            assert_same(&a, &b, &format!("{name}, {width}"));
        }
    }
    let mut boxes = prism(&[[0., 0.], [1., 0.], [1., 0.1], [0., 0.1]], 1.);
    let other = cube();
    let moved = other.vertices.iter().map(|&p| p + DVec3::X * 5.);
    boxes.vertices.extend(moved.collect::<Vec<_>>());
    for mut f in other.faces.iter().cloned() {
        f.vertices.iter_mut().for_each(|v| *v += 8);
        boxes.faces.push(f);
    }
    let edges = vec![(4, 5), (12, 13)];
    let lowest = |mode| {
        let out = made(&boxes, &edges, &bevel(0.3, 1, mode));
        let side = out.vertices.iter().filter(|p| p.x > 4. && p.y > 0.);
        side.map(|p| p.y).fold(1., f64::min)
    };
    assert!((lowest(mode) - (1. - 0.6 * 0.5f64.sqrt())).abs() < 1e-9);
    // In Mode Inset everything stops together (CSE-04).
    assert!((lowest(EdgeBevelMode::Inset) - 0.9).abs() < 1e-5);
}

/// Edge Chamfer has no stop there: past the middle the top turned inside out.
#[test]
fn a_closed_loop_stops_where_it_closes() {
    let all = cube().edges().to_vec();
    for mode in [EdgeBevelMode::Inset, EdgeBevelMode::Width] {
        for rows in [1, 4] {
            for width in [0.7, 1.2, 40.] {
                let what = format!("{mode:?} {width} {rows}");
                let pyramid = made(&cube(), &top(4), &bevel(width, rows, mode));
                let peak = (pyramid.vertices.iter()).filter(|p| p.y > 1. - 1e-6);
                let peak: Vec<_> = peak.collect();
                assert_eq!(peak.len(), 1, "{what}");
                assert!(peak[0].distance(DVec3::new(0.5, 1., -0.5)) < 1e-5);
                if rows == 1 {
                    assert_eq!(counts(&pyramid), (9, 9), "{what}");
                    let whole = made(&cube(), &all, &bevel(width, rows, mode));
                    assert_eq!(counts(&whole), (6, 8), "{what}");
                }
            }
        }
    }
}

/// With Edge End Triangle Fan (Edge Bevel's own end) the end slides along the
/// edges beyond, so a short one there stops it; Profile keeps the point.
#[test]
fn edge_end_decides_whether_edges_beyond_count() {
    let m = sheet([0., 1., 2., 2.2, 3.2]);
    let reach = |s: &EdgeBevelSettings| {
        let out = made(&m, &vec![(11, 12)], s);
        let on_line = (out.vertices.iter()).filter(|p| (p.x - 1.).abs() < 1e-9 && p.z > 2.);
        on_line.map(|p| p.z - 2.).fold(1., f64::min)
    };
    let keeps = bevel(0.6, 1, EdgeBevelMode::Inset);
    assert!((reach(&keeps) - 0.6).abs() < 1e-9);
    let mut slides = keeps.clone();
    slides.options.keep_end_points = false;
    assert!((reach(&slides) - 0.2).abs() < 1e-5);
    // Without the stop, a slide past the end is refused, as before.
    slides.options.hold_at_edge = false;
    let why = edge_bevel_with(&m, &[(11, 12)], &slides, None).unwrap_err();
    assert!(why.contains("tick Stop At Edge"), "{why}");
}

/// Nothing changes until it is switched on, or before anything meets.
#[test]
fn off_from_the_start_and_idle_below_the_stop() {
    let start = EdgeBevelPreset::default().options;
    assert!(!start.hold_at_edge && !start.keep_end_points);
    for (name, m, edges) in shapes() {
        for mode in [EdgeBevelMode::Inset, EdgeBevelMode::Width] {
            for rows in [1, 3] {
                let mut on = bevel(0.04, rows, mode);
                on.options.keep_end_points = false;
                let mut off = on.clone();
                off.options.hold_at_edge = false;
                let on = edge_bevel_with(&m, &edges, &on, None).unwrap();
                let off = edge_bevel_with(&m, &edges, &off, None).unwrap();
                assert_eq!(on, off, "{name}");
            }
        }
    }
}

/// With Auto Weld on too, Stop At Edge has the say in Mode Inset.
#[test]
fn with_auto_weld_it_still_stops_the_same() {
    for (name, m, edges) in shapes() {
        let stop = bevel(5., 1, EdgeBevelMode::Inset);
        let mut both = stop.clone();
        both.options.auto_weld = true;
        let (a, b) = (made(&m, &edges, &both), made(&m, &edges, &stop));
        assert_same(&a, &b, name);
    }
}

/// Shapes with no right angles and any selection: never refused by the
/// stop, always a valid mesh within the old one's bounds.
#[test]
fn uneven_shapes_stop_cleanly() {
    let mut seed = 88172645463325252u64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..25 {
        let n = 3 + (random() * 5.) as usize;
        let outline: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let a = std::f64::consts::TAU * (i as f64 + 0.6 * random()) / n as f64;
                let d = 0.5 + random();
                [d * a.cos(), d * a.sin()]
            })
            .collect();
        let m = prism(&outline, 0.3 + 2. * random());
        for share in [0.2, 0.5, 1.] {
            let edges: Edges = (m.edges().iter().copied())
                .filter(|_| random() < share)
                .collect();
            if edges.is_empty() {
                continue;
            }
            for mode in [EdgeBevelMode::Inset, EdgeBevelMode::Width] {
                for (width, rows) in [(0.2, 1), (7., 1), (7., 3)] {
                    let out = made(&m, &edges, &bevel(width, rows, mode));
                    let bounds = |m: &Mesh| {
                        let first = (m.vertices[0], m.vertices[0]);
                        let wider = |(l, h): (DVec3, DVec3), p: &DVec3| (l.min(*p), h.max(*p));
                        m.vertices.iter().fold(first, wider)
                    };
                    let ((l, h), (low, high)) = (bounds(&out), bounds(&m));
                    let inside = l.cmpge(low - 1e-6).all() && h.cmple(high + 1e-6).all();
                    // In Mode Width the two ends of a strip can stop at very
                    // different places, and a round across such a strip
                    // leans out a little.
                    let leans = mode == EdgeBevelMode::Width && rows > 1;
                    assert!(inside || leans, "{edges:?} {mode:?} {width} {rows}");
                }
            }
        }
    }
}

#[test]
fn inset_keeps_its_value_and_undo_cancel_and_save_agree() {
    let mut e = Editor::default();
    e.dispatch(Command::NewMesh).unwrap();
    e.scene.active_mut().unwrap().mesh = cube().into();
    e.dispatch(Command::Mode(Mode::Edge)).unwrap();
    e.scene.selection.edges = top(4).into();
    let before = e.scene.clone();
    for keep in [false, true] {
        e.dispatch(Command::Activate(Tool::EdgeBevel)).unwrap();
        let mut p = e.session.live.as_ref().unwrap().params.clone();
        p.chamfer.offset = 0.8;
        p.chamfer.segments = 1;
        p.edge_bevel.hold_at_edge = true;
        e.dispatch(Command::Preview(p)).unwrap();
        let live = e.session.live.as_ref().unwrap();
        assert_eq!(live.params.chamfer.offset, 0.8);
        if keep {
            e.dispatch(Command::Drop).unwrap();
        } else {
            e.dispatch(Command::Cancel).unwrap();
            assert_eq!(e.scene, before);
        }
    }
    let after = e.scene.clone();
    let mesh = &after.active().unwrap().mesh;
    assert_eq!(counts(mesh), (9, 9));
    let reopened = persistence::decode(&persistence::encode(&after).unwrap()).unwrap();
    assert_eq!(reopened.active().unwrap().mesh.faces, mesh.faces);
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene, before);
    e.dispatch(Command::Redo).unwrap();
    assert_eq!(e.scene.active().unwrap().mesh, after.active().unwrap().mesh);
    // The next Edge Bevel starts with it on.
    e.dispatch(Command::Activate(Tool::EdgeBevel)).unwrap();
    let live = e.session.live.as_ref().unwrap();
    assert!(live.params.edge_bevel.hold_at_edge);
}
