//! Poly Haul against the measurements of 2027-01-02 (whole-tool spec v7):
//! joining separate solids and several polygons at once, where the sides end,
//! rounded edge bevels, Falloff Mode, and the last splits and removals.
//!
//! Our polygons have no keyhole outlines: a wall with a hole in it is two
//! polygons here where the reference has one.
use PolyHaulMode::{Bevel, Extrude, Offset};
use glam::{DVec3, dvec3};
use operandi_core::*;

/// Half the side of a square on the measured cube.
const S: f64 = 1. / 6.;

fn cube3() -> Mesh {
    segmented_cube(DVec3::ZERO, DVec3::ONE, [3, 3, 3]).unwrap()
}

fn block(from: DVec3, to: DVec3) -> Mesh {
    Mesh::box_mesh((from + to) / 2., to - from, 1).unwrap()
}

/// A small block 0.8 m in front of a wall 0.4 m thick, in one mesh. `low`: the
/// wall reaches only half way up the block.
fn block_and_wall(low: bool) -> Mesh {
    let mut m = block(dvec3(-1.3, -0.2, -0.2), dvec3(-0.8, 0.2, 0.2));
    let down = if low { -0.5 } else { 0. };
    let wall = block(dvec3(0., -0.5 + down, -0.5), dvec3(0.4, 0.5 + down, 0.5));
    let first = m.vertices.len() as u32;
    m.vertices.extend(&wall.vertices);
    let faces = wall.faces.iter().map(|f| Face {
        vertices: f.vertices.iter().map(|v| v + first).collect(),
        ..f.clone()
    });
    m.faces = m
        .faces
        .iter()
        .cloned()
        .chain(faces)
        .collect::<Vec<_>>()
        .into();
    m
}

fn counts(m: &Mesh) -> (usize, usize) {
    (m.vertices.len(), m.faces.len())
}

fn closed(m: &Mesh) -> bool {
    m.edge_counts().values().all(|&n| n == 2)
}

fn has(m: &Mesh, p: DVec3) -> bool {
    m.vertices.iter().any(|q| q.distance(p) < 1e-9)
}

fn volume(m: &Mesh) -> f64 {
    let at = |v: u32| m.vertices[v as usize];
    let cone = |f: &Face| {
        let fan = f.vertices.windows(2);
        fan.map(|s| at(f.vertices[0]).dot(at(s[0]).cross(at(s[1]))))
            .sum::<f64>()
    };
    m.faces.iter().map(cone).sum::<f64>() / 6.
}

fn face_at(m: &Mesh, c: DVec3) -> u32 {
    let at = (0..m.faces.len()).find(|&f| m.center(f).distance(c) < 1e-9);
    at.unwrap_or_else(|| panic!("no polygon at {c}")) as u32
}

fn point_at(m: &Mesh, p: DVec3) -> u32 {
    let at = m.vertices.iter().position(|q| q.distance(p) < 1e-9);
    at.unwrap_or_else(|| panic!("no point at {p}")) as u32
}

fn by(offset: f64) -> HaulAmount {
    HaulAmount {
        offset,
        ..Default::default()
    }
}

/// The polygons with their middles at `places` hauled together.
fn haul_all(m: &Mesh, mode: PolyHaulMode, places: &[DVec3], offset: f64) -> HaulOutcome {
    let faces: Vec<u32> = places.iter().map(|&c| face_at(m, c)).collect();
    let r = poly_haul_mode_geometry(m, &faces, mode, HaulTarget::None, by(offset)).unwrap();
    r.mesh.validate().unwrap();
    r
}

/// A block hauled into a separate wall: the two become one solid, however deep
/// it goes, and right through it comes out on the other side.
#[test]
fn a_block_joins_a_separate_wall() {
    // How far, then counts of Offset and Extrude, and the solid's volume.
    let cases = [
        (false, 0.795, (16, 12), (20, 16), 0.6072),
        (false, 0.8, (16, 12), (20, 16), 0.608),
        (false, 0.84, (16, 12), (20, 16), 0.608),
        (false, 1.015, (16, 12), (20, 16), 0.608),
        (false, 1.35, (24, 18), (28, 22), 0.632),
        (true, 1.015, (20, 12), (24, 16), 0.6252),
    ];
    for (low, far, offset, extrude, solid) in cases {
        let mut m = block_and_wall(low);
        let end = face_at(&m, dvec3(-0.8, 0., 0.));
        m.faces[end as usize].material = "painted".into();
        for (mode, expected) in [(Offset, offset), (Extrude, extrude)] {
            for target in [HaulTarget::Polygon(end), HaulTarget::None] {
                let what = format!("{mode:?} {low} {far} {target:?}");
                let r = poly_haul_mode_geometry(&m, &[end], mode, target, by(far)).unwrap();
                r.mesh.validate().unwrap();
                assert_eq!(counts(&r.mesh), expected, "{what}");
                assert!(closed(&r.mesh), "{what}");
                assert!((volume(&r.mesh) - solid).abs() < 1e-9, "{what}");
                assert!(!r.mesh.attributes.has_typed_data(), "{what}");
                // The end is gone inside the wall, and there past it.
                let shows = far < 0.8 || (far == 1.35 && target == HaulTarget::None);
                let end = r.faces.unwrap();
                let selected = target == HaulTarget::None && shows;
                assert_eq!(end.len(), usize::from(selected), "{what}");
            }
        }
    }
}

/// A block on a floor that isn't joined to it, and hauled along it, only
/// touches: nothing joins.
#[test]
fn a_block_slides_along_a_floor() {
    let mut m = block(dvec3(0., 0., 0.), dvec3(0.2, 0.2, 0.2));
    let floor = block(dvec3(-1., -0.1, -1.), dvec3(1., 0., 1.));
    let first = m.vertices.len() as u32;
    m.vertices.extend(&floor.vertices);
    let faces = floor.faces.iter().map(|f| Face {
        vertices: f.vertices.iter().map(|v| v + first).collect(),
        ..f.clone()
    });
    m.faces = m
        .faces
        .iter()
        .cloned()
        .chain(faces)
        .collect::<Vec<_>>()
        .into();
    let r = haul_all(&m, Offset, &[dvec3(0.2, 0.1, 0.1)], 0.5);
    assert_eq!(counts(&r.mesh), (16, 12));
    assert!(has(&r.mesh, dvec3(0.7, 0., 0.)));
}

/// Rim squares, neighbors and squares apart pushed right through a cube leave
/// clean notches, where the reference leaves open edges.
#[test]
fn pushing_squares_through_leaves_notches() {
    let top = |x: f64, z: f64| dvec3(x, 0.5, z) * dvec3(2. * S, 1., 2. * S);
    let ninths = |n: f64| 1. - n / 9.;
    let cases = [
        (vec![top(1., 0.)], (56, 52), ninths(1.)),
        (vec![top(0., 0.), top(1., 0.)], (56, 52), ninths(2.)),
        (vec![top(-1., -1.), top(1., 1.)], (48, 42), ninths(2.)),
    ];
    for (places, expected, solid) in cases {
        for mode in [Offset, Extrude] {
            let r = haul_all(&cube3(), mode, &places, -1.23);
            assert_eq!(counts(&r.mesh), expected, "{mode:?} {places:?}");
            assert!(closed(&r.mesh), "{mode:?} {places:?}");
            assert!(
                (volume(&r.mesh) - solid).abs() < 1e-9,
                "{mode:?} {places:?}"
            );
            assert_eq!(r.faces, Some(Vec::new()));
        }
    }
    // The same two one after the other.
    let first = haul_all(&cube3(), Offset, &[top(0., 0.)], -1.23).mesh;
    let second = haul_all(&first, Offset, &[top(1., 0.)], -1.23).mesh;
    assert_eq!(counts(&second), (56, 52));
    assert!(closed(&second) && (volume(&second) - ninths(2.)).abs() < 1e-9);
    // A plain box pushed in to its far side is gone.
    let gone = haul_all(&block(-DVec3::ONE, DVec3::ONE), Offset, &[DVec3::Y], -2.);
    assert_eq!(counts(&gone.mesh), (0, 0));
}

/// Where the sides end: known where every side runs along with the polygon.
#[test]
fn sides_end_where_they_all_run_along() {
    let end = |m: &Mesh, at| haul_side_end(m, face_at(m, at));
    let m = block(-DVec3::ONE / 2., DVec3::ONE / 2.);
    assert!((end(&m, dvec3(0., 0.5, 0.)).unwrap() - 1.).abs() < 1e-12);
    let m = cube3();
    for x in [0., 2. * S] {
        assert_eq!(end(&m, dvec3(x, 0.5, 0.)), None);
    }
    let mut taper = block(-DVec3::ONE / 2., DVec3::ONE / 2.);
    for p in taper.vertices.iter_mut().filter(|p| p.y > 0.) {
        *p *= dvec3(0.6, 1., 0.6);
    }
    assert_eq!(end(&taper, dvec3(0., 0.5, 0.)), None);
}

/// Bevel with Segments on a box's edge: the rows lie on an arc that touches
/// both sides, at equal angles. On a flat edge each end is one triangle.
#[test]
fn bevel_rounds_an_edge() {
    let bevel = |m: &Mesh, a: DVec3, b: DVec3, inset, segments| {
        let target = HaulTarget::Edge(point_at(m, a), point_at(m, b));
        let amount = HaulAmount {
            inset,
            ..Default::default()
        };
        let options = HaulOptions {
            segments,
            ..Default::default()
        };
        poly_haul_mode_with(m, &[], Bevel, target, amount, options, None)
            .unwrap()
            .mesh
    };
    let m = block(-DVec3::ONE / 2., DVec3::ONE / 2.);
    let far = 0.1 / 3.;
    for (segments, expected) in [(1, (10, 7)), (2, (12, 8)), (3, (14, 9)), (4, (16, 10))] {
        let ends = [dvec3(-0.5, 0.5, 0.5), dvec3(0.5, 0.5, 0.5)];
        let r = bevel(&m, ends[0], ends[1], far, segments);
        assert_eq!(counts(&r), expected);
        assert!(closed(&r));
        for row in 0..=segments {
            let turn = f64::from(row) / f64::from(segments) * std::f64::consts::FRAC_PI_2;
            let (y, z) = (turn.sin() * far, turn.cos() * far);
            let middle = 0.5 - far;
            assert!(
                has(&r, dvec3(0.5, middle + y, middle + z)),
                "{segments} {row}"
            );
        }
    }
    let ends = [dvec3(-S, 0.5, 0.5), dvec3(S, 0.5, 0.5)];
    let r = bevel(&cube3(), ends[0], ends[1], 0.05 / 3., 1);
    assert_eq!(counts(&r), (60, 57));
    assert!(closed(&r));
}

/// Falloff Mode on two squares of a cube's front, at 75 % and 25 %: each corner
/// by its own share, each square flat, or both flat together.
#[test]
fn falloff_mode_keeps_squares_flat() {
    let m = cube3();
    let joined = [dvec3(0., 2. * S, 0.5), dvec3(0., 0., 0.5)];
    let apart = [dvec3(-2. * S, 2. * S, 0.5), dvec3(2. * S, -2. * S, 0.5)];
    let run = |places: [DVec3; 2], low: f64, mode, falloff| {
        let weights: Vec<f64> = (m.vertices.iter())
            .map(|p| ((p.y - low) / (0.5 - low)).clamp(0., 1.))
            .collect();
        let faces = places.map(|c| face_at(&m, c));
        let options = HaulOptions {
            falloff,
            ..Default::default()
        };
        let target = HaulTarget::None;
        let weights = Some(weights.as_slice());
        let r = poly_haul_mode_with(&m, &faces, mode, target, by(0.12), options, weights).unwrap();
        r.mesh.validate().unwrap();
        assert!(closed(&r.mesh), "{falloff:?}");
        r
    };
    use HaulFalloff::{Group, Polygon, Vertex};
    for (falloff, expected) in [(Vertex, (60, 59)), (Group, (62, 60)), (Polygon, (64, 61))] {
        let r = run(joined, -S, Extrude, falloff);
        assert_eq!(counts(&r.mesh), expected, "{falloff:?}");
        // The caps, highest first.
        let caps: Vec<u32> = r.faces.unwrap();
        let heights = |f: u32| {
            let ring = r.mesh.faces[f as usize].vertices.iter();
            ring.map(|&v| r.mesh.vertices[v as usize].z - 0.5)
                .collect::<Vec<_>>()
        };
        let shares = match falloff {
            Vertex => continue,
            Group => [0.5, 0.5],
            Polygon => [0.75, 0.25],
        };
        for (place, share) in joined.into_iter().zip(shares) {
            let there = |&&f: &&u32| {
                r.mesh
                    .center(f as usize)
                    .truncate()
                    .distance(place.truncate())
                    < 1e-9
            };
            let cap = *caps.iter().find(there).unwrap();
            assert!(heights(cap).iter().all(|h| (h - 0.12 * share).abs() < 1e-9));
        }
    }
    // Squares that aren't joined go by their own middles either way.
    for falloff in [Group, Polygon] {
        let r = run(apart, -0.5, Extrude, falloff).mesh;
        assert_eq!(counts(&r), (64, 62));
        assert!(has(&r, dvec3(-S, S, 0.5 + 0.1)) && has(&r, dvec3(S, -S, 0.5 + 0.02)));
    }
    // One square, and the same haul through Offset.
    let offset = run(joined, -S, Offset, Polygon).mesh;
    assert!(has(&offset, dvec3(S, 0.5, 0.5 + 0.09)) && has(&offset, dvec3(S, S, 0.5 + 0.03)));
}

/// An edge, then a polygon that has it with an odd number of sides: the cut goes
/// to the side half the number of sides on, rounded down, anticlockwise.
#[test]
fn split_from_an_edge_on_five_sides() {
    const N: usize = 5;
    for later in 0..N {
        let corner = |i: usize| {
            let (z, x) = (i as f64 / N as f64 * -std::f64::consts::TAU).sin_cos();
            dvec3(x, 0., z)
        };
        let mut m = Mesh {
            vertices: (0..N).map(corner).collect(),
            ..Mesh::default()
        };
        m.faces = vec![Face {
            vertices: (0..N).map(|i| ((i + later) % N) as u32).collect(),
            ..cube3().faces[0].clone()
        }]
        .into();
        for first in 0..N {
            let side = (first as u32, ((first + 1) % N) as u32);
            for side in [side, (side.1, side.0)] {
                let target = HaulTarget::SideThenPolygon { side, polygon: 0 };
                let split = PolyHaulMode::Split;
                let r = poly_haul_mode_geometry(&m, &[], split, target, Default::default());
                let r = r.unwrap().mesh;
                assert_eq!(counts(&r), (N + 2, 2));
                let middle = |i: usize| (corner(i) + corner(i + 1)) / 2.;
                assert!(has(&r, middle(first)) && has(&r, middle(first + 2)));
            }
        }
    }
}

/// A sheet's outer corner goes and its polygon stays, with the three it has
/// left. A triangle has none to spare and goes.
#[test]
fn remove_takes_a_sheets_corner() {
    let mut m = cube3();
    let top: Vec<Face> = (0..m.faces.len())
        .filter(|&f| m.normal(f).y > 0.5 * m.normal(f).length())
        .map(|f| m.faces[f].clone())
        .collect();
    m.faces = top.into();
    let polygon = face_at(&m, dvec3(2. * S, 0.5, 2. * S));
    let target = HaulTarget::Point {
        point: point_at(&m, dvec3(0.5, 0.5, 0.5)),
        polygon,
    };
    let remove = |m: &Mesh| {
        let none = Default::default();
        let r = poly_haul_mode_geometry(m, &[], PolyHaulMode::Remove, target, none).unwrap();
        r.mesh.validate().unwrap();
        r.mesh
    };
    let r = remove(&m);
    assert_eq!(counts(&r), (m.vertices.len() - 1, 9));
    assert_eq!(r.faces.iter().filter(|f| f.vertices.len() == 3).count(), 1);
    let mut faces = m.faces.to_vec();
    let corner = &mut faces[polygon as usize].vertices;
    let middle = (corner.iter())
        .position(|&v| m.vertices[v as usize].x < 0.4 && m.vertices[v as usize].z < 0.4);
    corner.remove(middle.unwrap());
    m.faces = faces.into();
    assert_eq!(remove(&m).faces.len(), 8);
}
