//! Select Loop from one edge, and from two edges of a cube (#3319), against
//! the measured results: LOOP-01..07.
use glam::DVec3;
use operandi_core::*;

type Edge = (u32, u32);

fn editor(points: usize, polygons: &[&[u32]]) -> Editor {
    let mut e = Editor::default();
    e.dispatch(Command::NewMesh).unwrap();
    let mesh = &mut e.scene.active_mut().unwrap().mesh;
    // Loops read only how the polygons join; any distinct places do.
    mesh.vertices = (0..points)
        .map(|i| DVec3::new(i as f64, (i * i) as f64, (i * i * i) as f64))
        .collect();
    for p in polygons {
        mesh.faces.push(Face {
            vertices: p.to_vec(),
            uv: None,
            material: "Default".into(),
            smooth: false,
            part: None,
            material_label: None,
        });
    }
    e.scene.selection.mode = Mode::Edge;
    e
}

fn sorted(edges: &[Edge]) -> Vec<Edge> {
    let mut v: Vec<Edge> = edges.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect();
    v.sort_unstable();
    v
}

fn try_loop(e: &mut Editor, seeds: &[Edge]) -> Result<Vec<Edge>> {
    e.scene.selection.edges = sorted_seeds(seeds).into();
    e.dispatch(Command::Selection(SelectionOperation::Loop))?;
    Ok(sorted(&e.scene.selection.edges))
}

/// Each edge low point first, in the order picked.
fn sorted_seeds(seeds: &[Edge]) -> Vec<Edge> {
    seeds.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect()
}

fn select_loop(e: &mut Editor, seeds: &[Edge]) -> Vec<Edge> {
    try_loop(e, seeds).unwrap()
}

fn round(polygon: &[u32]) -> Vec<Edge> {
    let next = polygon.iter().cycle().skip(1);
    sorted(
        &polygon
            .iter()
            .copied()
            .zip(next.copied())
            .collect::<Vec<_>>(),
    )
}

const CUBE: [&[u32]; 6] = [
    &[0, 3, 2, 1],
    &[4, 5, 6, 7],
    &[0, 1, 5, 4],
    &[1, 2, 6, 5],
    &[2, 3, 7, 6],
    &[3, 0, 4, 7],
];

/// A prism: caps in one piece or as triangle fans, `rows` of walls.
fn prism(sides: u32, rows: u32, fans: bool) -> Vec<Vec<u32>> {
    let mut out = Vec::new();
    for r in 0..rows {
        for i in 0..sides {
            let j = (i + 1) % sides;
            let (a, b) = (r * sides, (r + 1) * sides);
            out.push(vec![a + i, b + i, b + j, a + j]);
        }
    }
    let top = rows * sides;
    if fans {
        for i in 0..sides {
            let j = (i + 1) % sides;
            out.push(vec![top + sides, i, j]);
            out.push(vec![top + sides + 1, top + j, top + i]);
        }
    } else {
        out.push((0..sides).collect());
        out.push((0..sides).rev().map(|i| top + i).collect());
    }
    out
}

fn prism_editor(sides: u32, rows: u32, fans: bool) -> Editor {
    let polygons = prism(sides, rows, fans);
    let points = (rows + 1) * sides + if fans { 2 } else { 0 };
    let polygons: Vec<&[u32]> = polygons.iter().map(Vec::as_slice).collect();
    editor(points as usize, &polygons)
}

#[test]
fn loop_03_05_a_cube_edge_goes_round_the_polygon_first_in_the_mesh() {
    let mut reversed = CUBE;
    reversed.reverse();
    for cube in [CUBE, reversed] {
        let mut e = editor(8, &cube);
        let all = e.scene.active().unwrap().mesh.edges();
        assert_eq!(all.len(), 12);
        for edge in all {
            let first = cube.iter().find(|p| round(p).contains(&edge)).unwrap();
            assert_eq!(select_loop(&mut e, &[edge]), round(first), "{edge:?}");
        }
    }
}

#[test]
fn loop_07_a_double_click_does_the_same_and_undoes() {
    let mut e = editor(8, &CUBE);
    let item = e.scene.selection.item.unwrap();
    let before = e.scene.clone();
    e.dispatch(Command::SelectEdgeLoop {
        item,
        a: 0,
        b: 1,
        add: false,
    })
    .unwrap();
    assert_eq!(e.scene.selection.edges[0], (0, 1), "clicked edge first");
    assert_eq!(sorted(&e.scene.selection.edges), round(CUBE[0]));
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene, before);
}

#[test]
fn loop_01_an_open_cube_selects_its_border_or_goes_round_a_polygon() {
    let mut e = editor(8, &CUBE[1..]);
    assert_eq!(select_loop(&mut e, &[(0, 1)]), round(CUBE[0]));
    // Up the side: one end is at the border, the other at three edges.
    assert_eq!(select_loop(&mut e, &[(0, 4)]), round(CUBE[2]));
}

/// The cube with its top (4, 5, 6, 7) inset to 8, 9, 10, 11.
fn inset_cube() -> Vec<&'static [u32]> {
    let mut out: Vec<&[u32]> = vec![CUBE[0]];
    out.extend(&CUBE[2..]);
    out.extend::<[&[u32]; 5]>([
        &[4, 5, 9, 8],
        &[5, 6, 10, 9],
        &[6, 7, 11, 10],
        &[7, 4, 8, 11],
        &[8, 9, 10, 11],
    ]);
    out
}

#[test]
fn loop_02_04_an_inset_cube_goes_straight_on_and_stops_at_the_inner_corner() {
    let mut e = editor(12, &inset_cube());
    // One end goes on, so LOOP-03 doesn't apply at the other.
    assert_eq!(select_loop(&mut e, &[(0, 4)]), [(0, 4), (4, 8)]);
    assert_eq!(select_loop(&mut e, &[(8, 9)]), round(&[4, 5, 9, 8]));
}

#[test]
fn loop_03_more_corners_win_over_the_order() {
    // Triangular prism: the walls (4 corners) beat the caps.
    let mut e = prism_editor(3, 1, false);
    for edge in e.scene.active().unwrap().mesh.edges() {
        assert_eq!(select_loop(&mut e, &[edge]).len(), 4, "{edge:?}");
    }
    // 5 sides: a rim edge goes round the cap, an upright one round a wall.
    let mut e = prism_editor(5, 1, false);
    assert_eq!(select_loop(&mut e, &[(0, 1)]), round(&[0, 1, 2, 3, 4]));
    assert_eq!(select_loop(&mut e, &[(1, 6)]), round(&[0, 5, 6, 1]));
}

#[test]
fn loop_02_up_a_prism_with_fan_caps_reaches_both_centres() {
    for sides in [3, 5, 7] {
        let mut e = prism_editor(sides, 1, true);
        let centres = (2 * sides, 2 * sides + 1);
        assert_eq!(
            select_loop(&mut e, &[(0, sides)]),
            sorted(&[(0, sides), (0, centres.0), (sides, centres.1)]),
            "{sides} sides"
        );
    }
}

#[test]
fn loop_02_crosses_six_edges_and_stops_at_five() {
    // A fan round point 0 whose outer ring is quads and triangles mixed, so
    // the old all-triangles rule didn't cross it.
    for (spokes, crosses) in [(6u32, true), (5, false)] {
        let mut polygons: Vec<Vec<u32>> = Vec::new();
        for i in 0..spokes {
            let (a, b) = (1 + i, 1 + (i + 1) % spokes);
            if i == 0 {
                polygons.push(vec![0, a, 1 + spokes, b]);
            } else {
                polygons.push(vec![0, a, b]);
            }
        }
        let polygons: Vec<&[u32]> = polygons.iter().map(Vec::as_slice).collect();
        let mut e = editor(spokes as usize + 2, &polygons);
        if crosses {
            assert_eq!(select_loop(&mut e, &[(0, 1)]), [(0, 1), (0, 4)]);
        } else {
            // Stuck at both ends: the quad has more corners.
            assert_eq!(select_loop(&mut e, &[(0, 1)]), round(&[0, 1, 6, 2]));
        }
    }
}

#[test]
fn loop_06_two_cube_edges() {
    let mut e = editor(8, &CUBE);
    // (0, 1) gives the bottom, (4, 5) the top: no shared edge.
    let mut both = round(CUBE[0]);
    both.extend(round(CUBE[1]));
    assert_eq!(select_loop(&mut e, &[(0, 1), (4, 5)]), sorted(&both));
    // Two neighbours: 4 or 5 edges, by which was picked first. (0, 1) gives
    // the bottom; (1, 5) the front, which shares (0, 1).
    let mut five = round(CUBE[0]);
    five.push((1, 5));
    assert_eq!(select_loop(&mut e, &[(0, 1), (1, 5)]), sorted(&five));
    assert_eq!(select_loop(&mut e, &[(1, 5), (0, 1)]), round(CUBE[2]));
}

#[test]
fn what_is_not_measured_stays_as_it_was() {
    // Three cube edges, and two upright edges of a prism: nothing to add.
    let mut e = editor(8, &CUBE);
    let before = {
        e.scene.selection.edges = vec![(0, 1), (1, 5), (6, 7)].into();
        e.scene.clone()
    };
    assert!(try_loop(&mut e, &[(0, 1), (1, 5), (6, 7)]).is_err());
    assert_eq!(e.scene, before);
    let mut e = prism_editor(5, 1, false);
    assert!(try_loop(&mut e, &[(0, 5), (1, 6)]).is_err());
    // Loop on two points of a cube edge.
    let mut e = editor(8, &CUBE);
    e.scene.selection.mode = Mode::Vertex;
    e.scene.selection.vertices = vec![0, 1].into();
    assert!(
        e.dispatch(Command::Selection(SelectionOperation::Loop))
            .is_err()
    );
}
