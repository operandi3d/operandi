//! UV Relax keeps to the selection (URS-01..12, #3325), on the measured
//! layout: an 8x8 and a 4x4 grid as two islands of one distorted UV map.
use glam::{DVec2, DVec3};
use operandi_core::uv_relax::{RelaxBoundary, RelaxMode};
use operandi_core::*;

const MAP: &str = "Texture";
/// Points of the big island (9 x 9); the small one's 25 follow.
const BIG: u32 = 81;

/// Polygon `(x, z)` of the big island.
fn polygon(x: u32, z: u32) -> u32 {
    z * 8 + x
}

fn two_islands() -> Mesh {
    let mut m = Mesh::default();
    let mut uvs = Vec::new();
    for (side, at, size) in [(8u32, 0., 0.5), (4, 0.6, 0.3)] {
        let first = m.vertices.len() as u32;
        for z in 0..=side {
            for x in 0..=side {
                let (u, v) = (
                    f64::from(x) / f64::from(side),
                    f64::from(z) / f64::from(side),
                );
                m.vertices.push(DVec3::new(at * 10. + u * 4., 0., v * 4.));
                // Uneven, so every position has somewhere to go.
                let wave = DVec2::new((v * 7. + u * 3.).sin(), (u * 5. - v * 4.).cos());
                uvs.push(DVec2::new(at + u * size, v * size) + wave * 0.02);
            }
        }
        for z in 0..side {
            for x in 0..side {
                let a = first + z * (side + 1) + x;
                m.faces.push(Face {
                    vertices: vec![a, a + side + 1, a + side + 2, a + 1].into(),
                    uv: None,
                    material: "Default".into(),
                    smooth: false,
                    part: None,
                    material_label: None,
                });
            }
        }
    }
    let rows = m
        .faces
        .iter()
        .map(|f| f.vertices.iter().map(|&v| Some(uvs[v as usize])).collect())
        .collect();
    m.uv_maps.insert(MAP.into(), rows);
    m
}

fn editor(mode: Mode) -> Editor {
    let mut e = Editor::default();
    e.scene.new_mesh().unwrap();
    e.scene.active_mut().unwrap().mesh = two_islands().into();
    e.dispatch(Command::Mode(mode)).unwrap();
    e
}

/// The one UV of each point; panics when polygons disagree at a point, so
/// it also checks that nothing was torn.
fn uvs(e: &Editor) -> Vec<DVec2> {
    let m = &e.scene.active().unwrap().mesh;
    let mut out = vec![None; m.vertices.len()];
    for (face, row) in m.faces.iter().zip(&m.uv_maps[MAP]) {
        for (&v, uv) in face.vertices.iter().zip(row) {
            let uv = uv.unwrap();
            assert_eq!(*out[v as usize].get_or_insert(uv), uv, "point {v} is torn");
        }
    }
    out.into_iter().map(Option::unwrap).collect()
}

/// Runs the tool and returns the points whose UVs moved.
fn relax(e: &mut Editor, edit: impl FnOnce(&mut Parameters)) -> Vec<u32> {
    let before = uvs(e);
    e.dispatch(Command::Activate(Tool::UvRelax)).unwrap();
    let mut p = e.session.live.as_ref().unwrap().params.clone();
    p.uv_relax.iterations = 15;
    edit(&mut p);
    e.dispatch(Command::Preview(p)).unwrap();
    e.dispatch(Command::Drop).unwrap();
    let after = uvs(e);
    (0..before.len() as u32)
        .filter(|&v| before[v as usize] != after[v as usize])
        .collect()
}

/// A 3 x 3 patch in the middle of the big island, and its 16 points.
fn patch() -> (Vec<u32>, Vec<u32>) {
    let cells = |to: u32| (2..to).flat_map(move |z| (2..to).map(move |x| (x, z)));
    (
        cells(5).map(|(x, z)| polygon(x, z)).collect(),
        cells(6).map(|(x, z)| z * 9 + x).collect(),
    )
}

#[test]
fn urs_01_06_07_selected_polygons_relax_alone_in_every_mode() {
    for mode in RelaxMode::ALL {
        let (faces, points) = patch();
        let mut e = editor(Mode::Polygon);
        e.scene.selection.faces = faces.into();
        let moved = relax(&mut e, |p| p.uv_relax.mode = mode);
        assert!(
            moved.iter().all(|v| points.contains(v)),
            "{mode:?} {moved:?}"
        );
        assert!(
            moved.len() >= 14,
            "{mode:?}: the outline moves too: {moved:?}"
        );
        e.dispatch(Command::Undo).unwrap();
    }
}

#[test]
fn urs_06_a_locked_boundary_holds_the_patch_outline() {
    let (faces, _) = patch();
    let mut e = editor(Mode::Polygon);
    e.scene.selection.faces = faces.into();
    let moved = relax(&mut e, |p| p.uv_relax.boundary = RelaxBoundary::Locked);
    assert_eq!(moved, [3 * 9 + 3, 3 * 9 + 4, 4 * 9 + 3, 4 * 9 + 4]);
}

#[test]
fn urs_02_selected_points_relax_alone_in_every_mode() {
    for mode in RelaxMode::ALL {
        // Two neighbours inside, one on the outline, one on the small island.
        let points = [30, 31, 4, BIG + 12];
        let mut e = editor(Mode::Vertex);
        e.scene.selection.vertices = points.to_vec().into();
        let mut moved = relax(&mut e, |p| p.uv_relax.mode = mode);
        let mut expected = points.to_vec();
        moved.sort_unstable();
        expected.sort_unstable();
        assert_eq!(moved, expected, "{mode:?}");
    }
}

#[test]
fn urs_03_04_nothing_or_edges_selected_relaxes_the_whole_map() {
    for mode in [Mode::Polygon, Mode::Vertex, Mode::Edge] {
        let mut e = editor(mode);
        if mode == Mode::Edge {
            e.scene.selection.edges = vec![(30, 31)].into();
        }
        let moved = relax(&mut e, |_| {});
        assert!(moved.iter().filter(|&&v| v < BIG).count() >= 74, "{mode:?}");
        assert!(
            moved.iter().filter(|&&v| v >= BIG).count() >= 20,
            "{mode:?}"
        );
    }
}

#[test]
fn urs_10_a_selection_made_in_another_mode_does_not_count() {
    for mode in [Mode::Item, Mode::Edge, Mode::Vertex] {
        let mut e = editor(Mode::Polygon);
        e.scene.selection.faces = patch().0.into();
        e.scene.selection.mode = mode;
        let moved = relax(&mut e, |_| {});
        assert!(moved.iter().filter(|&&v| v < BIG).count() >= 74, "{mode:?}");
        assert!(
            moved.iter().filter(|&&v| v >= BIG).count() >= 20,
            "{mode:?}"
        );
    }
}

#[test]
fn urs_12_ignore_off_with_no_edge_selected_relaxes_the_whole_map() {
    let mut e = editor(Mode::Edge);
    let moved = relax(&mut e, |p| p.uv_relax.ignore_edge_selection = false);
    assert!(moved.iter().filter(|&&v| v < BIG).count() >= 74);
    assert!(moved.iter().filter(|&&v| v >= BIG).count() >= 20);
}

#[test]
fn urs_08_hidden_and_locked_polygons_follow_only_at_shared_points() {
    let run = |locked: bool| {
        let mut e = editor(Mode::Polygon);
        let elements = &mut e.scene.active_mut().unwrap().elements;
        let set = if locked {
            &mut elements.locked
        } else {
            &mut elements.hidden
        };
        // The small island, and the big island's first two columns.
        set.faces.extend(64..80);
        set.faces
            .extend((0..8).flat_map(|z| (0..2).map(move |x| polygon(x, z))));
        let moved = relax(&mut e, |_| {});
        assert!(moved.iter().all(|&v| v < BIG && v % 9 >= 2), "{moved:?}");
        assert!(moved.iter().any(|&v| v % 9 == 2), "the shared column");
        uvs(&e)
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn the_command_follows_the_selection_and_undoes() {
    let (faces, points) = patch();
    let mut e = editor(Mode::Polygon);
    e.scene.selection.faces = faces.into();
    let before = uvs(&e);
    let options = operandi_core::uv_relax::RelaxOptions {
        iterations: 15,
        ..Default::default()
    };
    e.dispatch(Command::UvRelax(options)).unwrap();
    let after = uvs(&e);
    for v in 0..before.len() {
        assert!(before[v] == after[v] || points.contains(&(v as u32)), "{v}");
    }
    assert_ne!(before, after);
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(uvs(&e), before);
}

#[test]
fn the_handles_move_only_the_relaxed_patch() {
    let (faces, points) = patch();
    let mut e = editor(Mode::Polygon);
    e.scene.selection.faces = faces.into();
    let moved = relax(&mut e, |p| {
        p.relax_session.show_handles = true;
        p.uv_box.offset.x = 0.01;
    });
    assert!(moved.iter().all(|v| points.contains(v)), "{moved:?}");
    assert_eq!(moved.len(), points.len());
}

#[test]
fn a_selection_that_is_all_hidden_is_refused_not_everything() {
    let mut e = editor(Mode::Polygon);
    e.scene.selection.faces = vec![0].into();
    let options = operandi_core::uv_relax::RelaxOptions {
        iterations: 15,
        ..Default::default()
    };
    e.scene
        .active_mut()
        .unwrap()
        .elements
        .hidden
        .faces
        .insert(0);
    let before = uvs(&e);
    assert!(e.dispatch(Command::UvRelax(options)).is_err());
    assert_eq!(uvs(&e), before);
}
