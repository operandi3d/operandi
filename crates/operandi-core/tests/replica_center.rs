//! Instancer copies stay put when their mesh's center moves
//! (duplication/replica_center.rs, REPC-Q01). Acceptance criteria:
//!
//! 1. Center to Bounding Box on a prototype that a Surface Generator's
//!    Instancer copies: the prototype's points and every copy stay where
//!    they are in the world; one undo step, and undo puts it all back.
//! 2. The same with Use Source Transforms on and a turned prototype.
//! 3. Copies Follow Center (the settings command without `center_offsets`) puts the copies on their points by the new center, as
//!    before this change; one undo step.
//! 4. Moving the center there and back leaves no kept matrix behind.
//! 5. Save and reopen keep the matrices, and the file says it needs the
//!    `replica_centers` scene feature.
//! 6. A scene with no kept matrices saves as before.
use glam::{DMat4, DVec3};
use operandi_core::duplication::generator::Generator;
use operandi_core::evaluate::Purpose;
use operandi_core::replicator::{self, Replicator};
use operandi_core::*;

fn face(v: &[u32]) -> Face {
    Face {
        vertices: v.to_vec(),
        uv: None,
        material: "Default".into(),
        smooth: false,
        part: None,
        material_label: None,
    }
}

/// A 4 x 2 m quad on the ground.
fn ground() -> Mesh {
    Mesh {
        vertices: vec![
            DVec3::new(0., 0., 0.),
            DVec3::new(0., 0., 2.),
            DVec3::new(4., 0., 2.),
            DVec3::new(4., 0., 0.),
        ],
        faces: vec![face(&[0, 1, 2, 3])].into(),
        ..Default::default()
    }
}

fn add(e: &mut Editor, kind: item_list::AddItemKind) -> u64 {
    e.dispatch(Command::AddItem(kind)).unwrap();
    e.scene.selection.item.unwrap()
}

/// A 0.2 m box prototype, moved and turned, copied by an Instancer onto
/// the points a Surface Generator spreads over a ground quad.
fn scene(use_source_transforms: bool) -> (Editor, u64, u64) {
    let mut e = Editor::default();
    e.dispatch(Command::NewMesh).unwrap();
    let proto = e.scene.active().unwrap().id;
    let item = e.scene.item_mut(proto).unwrap();
    item.mesh = Mesh::box_mesh(DVec3::ZERO, DVec3::splat(0.2), 0)
        .unwrap()
        .into();
    item.transform.translation = DVec3::new(-3.0, 1.0, 0.5);
    item.transform.rotation = DVec3::new(0.2, 0.7, 0.1);
    e.dispatch(Command::NewMesh).unwrap();
    let ground_id = e.scene.active().unwrap().id;
    e.scene.item_mut(ground_id).unwrap().mesh = ground().into();
    let generator = add(&mut e, item_list::AddItemKind::SurfaceGenerator);
    e.dispatch(Command::SetGenerator {
        item: generator,
        settings: Box::new(Generator {
            source: ground_id,
            spacing: 0.5,
            ..Default::default()
        }),
    })
    .unwrap();
    let rep = add(&mut e, item_list::AddItemKind::Replicator);
    e.dispatch(Command::SetReplicator {
        item: rep,
        settings: Box::new(Replicator {
            point_source: generator,
            prototype: proto,
            use_source_transforms,
            random_rotation: DVec3::new(0.0, 45.0, 0.0),
            ..Default::default()
        }),
    })
    .unwrap();
    e.dispatch(Command::Mode(Mode::Item)).unwrap();
    e.history.undo.clear();
    (e, proto, rep)
}

fn run(e: &mut Editor, line: &str) {
    command_line::run_line(e, line)
        .expect("headless")
        .unwrap_or_else(|err| panic!("{line}: {err}"));
}

/// Every point of every copy (the copies' own points in the world) and of
/// the prototype itself.
fn shown(e: &Editor) -> Vec<DVec3> {
    let s = e.evaluated(Purpose::Final);
    let mut out = Vec::new();
    for i in &s.items {
        if replicator::copy_replicator(i.id).is_none() {
            continue;
        }
        let w = s.world_matrix(i.id).unwrap();
        out.extend(i.mesh.vertices.iter().map(|&p| w.transform_point3(p)));
    }
    assert!(out.len() > 8, "the generator made copies");
    out
}

fn proto_points(e: &Editor, proto: u64) -> Vec<DVec3> {
    let w = e.scene.world_matrix(proto).unwrap();
    let item = e.scene.item(proto).unwrap();
    item.mesh
        .vertices
        .iter()
        .map(|&p| w.transform_point3(p))
        .collect()
}

fn same(a: &[DVec3], b: &[DVec3]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.abs_diff_eq(*q, 1e-7))
}

fn kept(e: &Editor, rep: u64) -> usize {
    let r = e.scene.item(rep).unwrap().replicator.as_deref().unwrap();
    r.center_offsets.len()
}

fn center(e: &Editor, proto: u64) -> DVec3 {
    e.scene.world_matrix(proto).unwrap().w_axis.truncate()
}

fn check_copies_stay(use_source_transforms: bool) {
    let (mut e, proto, rep) = scene(use_source_transforms);
    let (copies, points, was) = (shown(&e), proto_points(&e, proto), center(&e, proto));
    e.dispatch(Command::SelectItem(Some(proto))).unwrap();
    run(&mut e, "operandi.center.toBounds side:bottom");
    assert_eq!(e.history.undo.len(), 1, "one undo step");
    assert!(
        !center(&e, proto).abs_diff_eq(was, 1e-6),
        "the center moved"
    );
    assert!(
        same(&proto_points(&e, proto), &points),
        "the prototype stays"
    );
    assert!(same(&shown(&e), &copies), "every copy stays");
    assert_eq!(kept(&e, rep), 1);
    e.dispatch(Command::Undo).unwrap();
    assert!(center(&e, proto).abs_diff_eq(was, 1e-9));
    assert_eq!(kept(&e, rep), 0);
    assert!(same(&shown(&e), &copies));
}

#[test]
fn a_center_edit_leaves_the_generators_copies_in_place() {
    check_copies_stay(false);
}

#[test]
fn copies_that_take_the_prototypes_turn_stay_in_place_too() {
    check_copies_stay(true);
}

#[test]
fn copies_follow_center_puts_them_on_their_points_by_the_new_center() {
    let (mut e, proto, rep) = scene(false);
    let copies = shown(&e);
    e.dispatch(Command::SelectItem(Some(proto))).unwrap();
    run(&mut e, "operandi.center.toBounds side:bottom");
    let steps = e.history.undo.len();
    // The Properties button's line: the whole settings, matrices left out.
    let mut settings = e
        .scene
        .item(rep)
        .unwrap()
        .replicator
        .as_deref()
        .unwrap()
        .clone();
    settings.center_offsets.clear();
    let json = serde_json::to_string(&settings).unwrap();
    let line = format!("operandi.replicator.set item:{rep} settings:{{{json}}}");
    run(&mut e, &line);
    assert_eq!(e.history.undo.len(), steps + 1);
    assert_eq!(kept(&e, rep), 0);
    let moved = shown(&e);
    assert!(!same(&moved, &copies), "the copies moved");
    e.dispatch(Command::Undo).unwrap();
    assert!(same(&shown(&e), &copies));
}

#[test]
fn moving_the_center_there_and_back_keeps_nothing() {
    let (mut e, proto, rep) = scene(false);
    e.dispatch(Command::SelectItem(Some(proto))).unwrap();
    run(&mut e, "operandi.center.toBounds side:top");
    run(&mut e, "operandi.center.toBounds side:center");
    // A 0.2 m box built around its middle: the middle is where it began.
    assert_eq!(kept(&e, rep), 0);
}

#[test]
fn save_and_reopen_keep_the_copies_in_place() {
    let (mut e, proto, rep) = scene(false);
    let plain = persistence::encode(&e.scene).unwrap();
    let feature = scene_features::version_of("replica_centers").unwrap();
    let version = |bytes: &[u8]| {
        let doc: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        doc["version"].as_u64().unwrap() as u32
    };
    assert!(version(&plain) < feature, "nothing kept: saved as before");
    e.dispatch(Command::SelectItem(Some(proto))).unwrap();
    run(&mut e, "operandi.center.toBounds side:bottom");
    let copies = shown(&e);
    let bytes = persistence::encode(&e.scene).unwrap();
    assert!(version(&bytes) >= feature);
    let opened = Editor {
        scene: persistence::decode(&bytes).unwrap(),
        ..Default::default()
    };
    assert_eq!(kept(&opened, rep), 1);
    assert!(same(&shown(&opened), &copies));
    let r = opened
        .scene
        .item(rep)
        .unwrap()
        .replicator
        .as_deref()
        .unwrap();
    assert!(!r.center_offsets[&proto].abs_diff_eq(DMat4::IDENTITY, 1e-9));
}
