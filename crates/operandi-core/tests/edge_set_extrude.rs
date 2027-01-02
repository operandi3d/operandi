//! Extrude, Sketch Extrude and Spike on a mesh that carries edge sets: the
//! user's own, a UV seam map, hard edges, or the seam a Boolean leaves.
use glam::DVec3;
use operandi_core::slicing::boolean_seam::boolean_seam;
use operandi_core::*;
use std::collections::BTreeSet;

type Edges = BTreeSet<(u32, u32)>;

/// Cube -1..1 less cube 0..2, with the seam of that cut.
fn cut_cube() -> Editor {
    let mut e = Editor::default();
    let mut first = None;
    for centre in [0., 1.] {
        e.dispatch(Command::NewMesh).unwrap();
        let item = e.scene.active_mut().unwrap();
        let cube = Mesh::box_mesh(DVec3::splat(centre), DVec3::splat(2.), 0).unwrap();
        item.mesh = cube.into();
        first.get_or_insert(item.id);
    }
    e.dispatch(Command::SelectItem(first)).unwrap();
    e.synchronize_identities().unwrap();
    e.dispatch(Command::Boolean(BooleanOptions {
        op: BooleanOp::Subtract,
        ..Default::default()
    }))
    .unwrap();
    assert!(boolean_seam(mesh(&e)).is_some());
    e
}

fn mesh(e: &Editor) -> &Mesh {
    &e.scene.active().unwrap().mesh
}

fn cube() -> Mesh {
    Mesh::box_mesh(DVec3::ZERO, DVec3::splat(2.), 0).unwrap()
}

fn pick(e: &mut Editor, faces: &[u32]) {
    e.scene.selection.mode = Mode::Polygon;
    e.scene.selection.faces = faces.to_vec().into();
}

fn rim(m: &Mesh, f: u32) -> Edges {
    let v = &m.faces[f as usize].vertices;
    (0..v.len())
        .map(|i| topology::edge_key(v[i], v[(i + 1) % v.len()]))
        .collect()
}

fn extrude(m: &Mesh, faces: &[u32], sides: u32, mode: ExtrudeMode) -> Mesh {
    let extent = m.normal(faces[0] as usize) * 0.5;
    let none = ExtrudeUvs::None;
    let r = extrude_geometry(m, faces, extent, sides, mode, none, None, None).unwrap();
    r.mesh.validate().unwrap();
    r.mesh
}

/// The same result with no edge set on the source, apart from the sets.
fn same_shape(with: &Mesh, without: &Mesh) {
    let mut bare = with.clone();
    bare.attributes.edge_sets.clear();
    assert_eq!(&bare, without);
}

#[test]
fn extrude_works_after_a_boolean_and_undoes() {
    let mut e = cut_cube();
    let before = mesh(&e).clone();
    for f in 0..before.faces.len() as u32 {
        pick(&mut e, &[f]);
        let start = e.scene.clone();
        e.dispatch(Command::Activate(Tool::Extrude)).unwrap();
        e.dispatch(Command::Preview(Parameters {
            extent: before.normal(f as usize) * 0.25,
            ..Default::default()
        }))
        .unwrap();
        e.dispatch(Command::Drop).unwrap();
        let after = mesh(&e).clone();
        assert!(after.faces.len() > before.faces.len(), "polygon {f}");
        assert_eq!(boolean_seam(&after), boolean_seam(&before), "polygon {f}");
        let saved = persistence::encode(&e.scene).unwrap();
        let opened = persistence::decode(&saved).unwrap();
        assert_eq!(opened.active().unwrap().mesh.to_owned_value(), after);
        while e.scene != start {
            e.dispatch(Command::Undo).unwrap();
        }
    }
}

/// Every kind of edge set, on every way to extrude one polygon.
#[test]
fn a_set_keeps_its_edges_and_takes_no_new_ones() {
    let bare = cube();
    let mut m = bare.clone();
    let marked = rim(&m, 0);
    for name in ["Mine", "#uvseam:UV Seam", "#hardedge", "#booleanseam"] {
        m.attributes.edge_sets.insert(name.into(), marked.clone());
    }
    for mode in [ExtrudeMode::Shift, ExtrudeMode::Thick, ExtrudeMode::Auto] {
        for sides in [1, 3] {
            let out = extrude(&m, &[0], sides, mode);
            assert_eq!(out.attributes.edge_sets, m.attributes.edge_sets);
            same_shape(&out, &extrude(&bare, &[0], sides, mode));
        }
    }
}

/// The edge between two polygons extruded together moves with them, and
/// stays marked.
#[test]
fn an_edge_that_moves_with_its_polygons_stays_in_its_set() {
    let mut m = cube();
    let (a, b, shared) = (1..6)
        .find_map(|b| {
            let shared: Vec<_> = rim(&m, 0).intersection(&rim(&m, b)).copied().collect();
            (!shared.is_empty()).then(|| (0, b, shared[0]))
        })
        .unwrap();
    m.attributes
        .edge_sets
        .insert("Mine".into(), [shared].into());
    let out = extrude(&m, &[a, b], 1, ExtrudeMode::Shift);
    let moved: Edges = rim(&out, a).intersection(&rim(&out, b)).copied().collect();
    assert_ne!(moved, [shared].into());
    assert_eq!(out.attributes.edge_sets["Mine"], moved);
}

#[test]
fn sketch_extrude_works_on_a_mesh_with_an_edge_set() {
    let bare = cube();
    let mut m = bare.clone();
    let marked = rim(&m, 0);
    m.attributes.edge_sets.insert("Mine".into(), marked);
    let n = m.normal(0);
    let start = m.center(0);
    let path = [start, start + n * 0.5, start + n];
    let (out, _) = sketch_extrude_geometry(&m, &[0], &path).unwrap();
    same_shape(
        &out,
        &sketch_extrude_geometry(&bare, &[0], &path).unwrap().0,
    );
    assert_eq!(out.attributes.edge_sets, m.attributes.edge_sets);
}

#[test]
fn spike_works_after_a_boolean_and_keeps_edge_sets() {
    let mut m = mesh(&cut_cube()).clone();
    let marked = rim(&m, 0);
    m.attributes.edge_sets.insert("Mine".into(), marked);
    let mut bare = m.clone();
    bare.attributes.edge_sets.clear();
    let out = spike_geometry(&m, &[], 1.).unwrap().mesh;
    assert_eq!(out.attributes.edge_sets, m.attributes.edge_sets);
    same_shape(&out, &spike_geometry(&bare, &[], 1.).unwrap().mesh);
}

/// What the other kinds of set and map do on new geometry isn't measured
/// (SET-Q07), so those still refuse, with an edge set or without.
#[test]
fn other_sets_still_refuse() {
    let mut m = cube();
    let marked = rim(&m, 0);
    m.attributes.edge_sets.insert("Mine".into(), marked);
    m.attributes.vertex_sets.insert("Points".into(), [0].into());
    let extent = m.normal(0);
    let (mode, none) = (ExtrudeMode::Shift, ExtrudeUvs::None);
    assert!(extrude_geometry(&m, &[0], extent, 1, mode, none, None, None).is_err());
    assert!(spike_geometry(&m, &[0], 1.).is_err());
}
