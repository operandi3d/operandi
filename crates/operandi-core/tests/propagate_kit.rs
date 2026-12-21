//! The Propagate kit port (h3d_propagate_tools, MIT; DEPENDENCIES.md):
//! Propagate Item (and its group and copy forms), Propagate Children,
//! Replace with Instance, Select by Name Index and Set Item Center.
//! Acceptance criteria (provisional, SPECIFICATION_QUESTIONS.md PKT):
//!
//! 1. Propagate Item puts a Mesh Instance of the last-picked mesh at every
//!    other selected item: that item's position and rotation, the source's
//!    scale, the item's parent; the copies end up selected; one undo step.
//! 2. `group:true` gathers the copies under "<source> instances"; `mode:copy`
//!    copies the source with its children instead of instancing.
//! 3. Propagate Children copies the host's children under every target,
//!    keeping their local transforms; mesh children become instances.
//! 4. Replace with Instance swaps items for instances that take their name,
//!    parent, children and world transform; Group Locators are left alone.
//! 5. Select by Name Index adds the items named alike, hidden ones only on
//!    request, with the kit's pattern or a custom one.
//! 6. Set Item Center moves the center onto the selection, an item, the
//!    world or a bounding box side; the geometry and the mesh's instances
//!    stay where they are in the world.
//! 7. Refusals (nothing to do, bad arguments, a center already there) leave
//!    the scene and the undo history alone.
use glam::{DMat4, DVec3};
use operandi_core::item_list::AddItemKind;
use operandi_core::*;

const EPS: f64 = 1e-9;

fn mesh(e: &mut Editor, name: &str, at: DVec3) -> u64 {
    e.dispatch(Command::NewMesh).unwrap();
    let id = e.scene.selection.item.unwrap();
    let item = e.scene.item_mut(id).unwrap();
    item.mesh = Mesh::box_mesh(DVec3::ZERO, DVec3::ONE, 0).unwrap().into();
    item.transform.translation = at;
    item.name = name.into();
    id
}

fn locator(e: &mut Editor, kind: AddItemKind) -> u64 {
    e.dispatch(Command::AddItem(kind)).unwrap();
    e.scene.selection.item.unwrap()
}

/// Picks `ids` in that order (the last is the primary item).
fn select(e: &mut Editor, ids: &[u64]) {
    let mut order = ids.to_vec();
    order.rotate_right(1);
    e.dispatch(Command::SelectItems(order)).unwrap();
}

fn run(e: &mut Editor, line: &str) -> Result<()> {
    command_line::run_line(e, line)
        .expect("headless")
        .map(|_| ())
}

fn world(e: &Editor, id: u64) -> DMat4 {
    e.scene.world_matrix(id).unwrap()
}

/// Where item `id` shows its mesh's points in the world.
fn world_points(e: &Editor, id: u64) -> Vec<DVec3> {
    let w = world(e, id);
    let item = e.scene.item(id).unwrap();
    item.mesh
        .vertices
        .iter()
        .map(|&p| w.transform_point3(p))
        .collect()
}

fn same_points(a: &[DVec3], b: &[DVec3]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.abs_diff_eq(*q, 1e-7))
}

fn new_ids(before: &Scene, e: &Editor) -> Vec<u64> {
    e.scene
        .items
        .iter()
        .map(|i| i.id)
        .filter(|id| before.item(*id).is_none())
        .collect()
}

/// A source box scaled by 2 and two targets, one turned 90° about Y and
/// parented under a locator.
struct Fixture {
    e: Editor,
    source: u64,
    t1: u64,
    t2: u64,
    parent: u64,
}

fn fixture() -> Fixture {
    let mut e = Editor::default();
    e.dispatch(Command::Mode(Mode::Item)).unwrap();
    let source = mesh(&mut e, "Bolt", DVec3::ZERO);
    e.scene.item_mut(source).unwrap().transform.scale = DVec3::splat(2.0);
    let parent = locator(&mut e, AddItemKind::Locator);
    e.scene.item_mut(parent).unwrap().transform.translation = DVec3::new(0.0, 5.0, 0.0);
    let t1 = mesh(&mut e, "Spot", DVec3::new(3.0, 0.0, 0.0));
    let t2 = mesh(&mut e, "Spot", DVec3::new(0.0, 0.0, 4.0));
    e.scene.item_mut(t2).unwrap().transform.rotation =
        DVec3::new(0.0, std::f64::consts::FRAC_PI_2, 0.0);
    e.scene.set_parent(t2, Some(parent), false).unwrap();
    Fixture {
        e,
        source,
        t1,
        t2,
        parent,
    }
}

// ------------------------------------------------------- Propagate Item

#[test]
fn propagate_puts_an_instance_at_every_target() {
    let mut f = fixture();
    select(&mut f.e, &[f.t1, f.t2, f.source]);
    let before = f.e.scene.clone();
    let steps = f.e.history.undo.len();
    run(&mut f.e, "item.propagate").unwrap();
    assert_eq!(f.e.history.undo.len(), steps + 1, "one undo step");
    let made = new_ids(&before, &f.e);
    assert_eq!(made.len(), 2);
    for (&copy, target) in made.iter().zip([f.t1, f.t2]) {
        let item = f.e.scene.item(copy).unwrap();
        assert_eq!(f.e.scene.instance_source(copy), Some(f.source));
        assert_eq!(item.parent, f.e.scene.item(target).unwrap().parent);
        let (w, t) = (world(&f.e, copy), world(&f.e, target));
        assert!(w.w_axis.abs_diff_eq(t.w_axis, EPS), "target's position");
        let axes = |m: DMat4| m.x_axis.truncate().normalize();
        assert!(axes(w).abs_diff_eq(axes(t), EPS), "target's rotation");
        assert!(
            (w.x_axis.truncate().length() - 2.0).abs() < EPS,
            "own scale"
        );
        let at = f.e.scene.item_index(target).unwrap();
        assert_eq!(
            f.e.scene.item_index(copy),
            Some(at + 1),
            "right after the target"
        );
    }
    let mut picked = f.e.scene.selected_items();
    picked.sort_unstable();
    assert_eq!(picked, made, "the copies are selected");
    f.e.dispatch(Command::Undo).unwrap();
    assert!(new_ids(&before, &f.e).is_empty());
}

#[test]
fn propagate_then_group_gathers_the_copies() {
    let mut f = fixture();
    select(&mut f.e, &[f.t1, f.t2, f.source]);
    let before = f.e.scene.clone();
    run(&mut f.e, "item.propagate group:true").unwrap();
    let group = f.e.scene.selection.item.unwrap();
    let g = f.e.scene.item(group).unwrap();
    assert!(g.is_group_locator());
    assert_eq!(g.name, "Bolt instances");
    let copies: Vec<u64> = new_ids(&before, &f.e)
        .into_iter()
        .filter(|&id| id != group)
        .collect();
    assert_eq!(copies.len(), 2);
    for (&copy, target) in copies.iter().zip([f.t1, f.t2]) {
        assert_eq!(f.e.scene.item(copy).unwrap().parent, Some(group));
        assert!(
            world(&f.e, copy)
                .w_axis
                .abs_diff_eq(world(&f.e, target).w_axis, EPS)
        );
    }
}

#[test]
fn propagate_copy_brings_the_children() {
    let mut f = fixture();
    let child = mesh(&mut f.e, "Nut", DVec3::new(0.0, 1.0, 0.0));
    f.e.scene.set_parent(child, Some(f.source), false).unwrap();
    select(&mut f.e, &[f.t1, f.source]);
    let before = f.e.scene.clone();
    run(&mut f.e, "item.propagate mode:copy").unwrap();
    let made = new_ids(&before, &f.e);
    assert_eq!(made.len(), 2, "the copy and its child");
    let root = f.e.scene.selection.item.unwrap();
    assert_eq!(
        f.e.scene.item(root).unwrap().instance_of,
        None,
        "a real copy"
    );
    let copied = made.iter().find(|&&id| id != root).unwrap();
    assert_eq!(f.e.scene.item(*copied).unwrap().parent, Some(root));
}

#[test]
fn propagate_needs_a_target() {
    let mut f = fixture();
    select(&mut f.e, &[f.source]);
    let steps = f.e.history.undo.len();
    let items = f.e.scene.items.len();
    assert!(run(&mut f.e, "item.propagate").is_err());
    assert!(run(&mut f.e, "item.propagate mode:sideways").is_err());
    assert_eq!(
        (f.e.history.undo.len(), f.e.scene.items.len()),
        (steps, items)
    );
}

// --------------------------------------------------- Propagate Children

#[test]
fn propagate_children_copies_the_parts_under_every_target() {
    let mut f = fixture();
    let host = locator(&mut f.e, AddItemKind::Locator);
    let part = mesh(&mut f.e, "Leg", DVec3::new(0.5, -1.0, 0.0));
    f.e.scene.set_parent(part, Some(host), false).unwrap();
    let local = f.e.scene.item(part).unwrap().transform.clone();
    select(&mut f.e, &[f.t1, f.t2, host]);
    run(&mut f.e, "item.propagateChildren").unwrap();
    for target in [f.t1, f.t2] {
        let under: Vec<_> =
            f.e.scene
                .items
                .iter()
                .filter(|i| i.parent == Some(target))
                .collect();
        assert_eq!(under.len(), 1);
        assert_eq!(under[0].transform, local, "same local transform");
        assert_eq!(f.e.scene.instance_source(under[0].id), Some(part));
    }
}

#[test]
fn propagate_children_needs_children() {
    let mut f = fixture();
    select(&mut f.e, &[f.t1, f.source]);
    let steps = f.e.history.undo.len();
    assert!(run(&mut f.e, "item.propagateChildren").is_err());
    assert_eq!(f.e.history.undo.len(), steps);
}

// ------------------------------------------------ Replace with Instance

#[test]
fn replace_takes_name_parent_children_and_transform() {
    let mut f = fixture();
    f.e.scene.item_mut(f.t2).unwrap().transform.scale = DVec3::new(1.0, 3.0, 1.0);
    let child = mesh(&mut f.e, "Cap", DVec3::new(0.0, 2.0, 0.0));
    f.e.scene.set_parent(child, Some(f.t2), true).unwrap();
    let child_world = world(&f.e, child);
    let target_world = world(&f.e, f.t2);
    let at = f.e.scene.item_index(f.t2).unwrap();
    select(&mut f.e, &[f.t2, f.source]);
    run(&mut f.e, "item.replaceWithInstance").unwrap();
    assert!(f.e.scene.item(f.t2).is_none(), "the item is gone");
    let new = f.e.scene.selection.item.unwrap();
    let item = f.e.scene.item(new).unwrap();
    assert_eq!(item.name, "Spot");
    assert_eq!(item.parent, Some(f.parent));
    assert_eq!(f.e.scene.instance_source(new), Some(f.source));
    assert_eq!(
        f.e.scene.item_index(new),
        Some(at),
        "same place in the list"
    );
    assert!(world(&f.e, new).abs_diff_eq(target_world, 1e-9));
    assert_eq!(f.e.scene.item(child).unwrap().parent, Some(new));
    assert!(world(&f.e, child).abs_diff_eq(child_world, 1e-9));
}

#[test]
fn replace_leaves_group_locators_alone() {
    let mut f = fixture();
    let group = locator(&mut f.e, AddItemKind::GroupLocator);
    select(&mut f.e, &[group, f.source]);
    assert!(run(&mut f.e, "item.replaceWithInstance").is_err());
    select(&mut f.e, &[group, f.t1, f.source]);
    run(&mut f.e, "item.replaceWithInstance").unwrap();
    assert!(f.e.scene.item(group).is_some());
    assert!(f.e.scene.item(f.t1).is_none());
}

// ------------------------------------------------ Select by Name Index

#[test]
fn select_by_name_index_adds_the_items_named_alike() {
    let mut e = Editor::default();
    e.dispatch(Command::Mode(Mode::Item)).unwrap();
    let ids: Vec<u64> = [
        "Chair",
        "Chair 2",
        "Chair_03",
        "Chair (4)",
        "Table",
        "Chair 5",
    ]
    .iter()
    .map(|n| mesh(&mut e, n, DVec3::ZERO))
    .collect();
    e.scene.item_mut(ids[5]).unwrap().visible = false;
    select(&mut e, &[ids[1]]);
    run(&mut e, "select.itemNameIndex").unwrap();
    let mut got = e.scene.selected_items();
    assert_eq!(got[0], ids[1], "the picked item stays primary");
    got.sort_unstable();
    assert_eq!(got, ids[..4].to_vec());
    select(&mut e, &[ids[1]]);
    run(&mut e, "select.itemNameIndex hidden:true").unwrap();
    assert_eq!(e.scene.selected_items().len(), 5);
    // A custom pattern: the first letter is the shared part.
    select(&mut e, &[ids[4]]);
    run(&mut e, "select.itemNameIndex pattern:^(.)").unwrap();
    assert_eq!(e.scene.selected_items(), vec![ids[4]]);
    assert!(run(&mut e, "select.itemNameIndex pattern:(").is_err());
}

// --------------------------------------------------- Set Item Center

/// The fixture's source with an instance turned and moved elsewhere.
fn centered() -> (Fixture, u64) {
    let mut f = fixture();
    let s = f.e.scene.item_mut(f.source).unwrap();
    s.transform.translation = DVec3::new(1.0, 2.0, 3.0);
    s.transform.rotation = DVec3::new(0.3, 0.2, 0.1);
    f.e.dispatch(Command::NewMesh).unwrap();
    let inst = f.e.scene.selection.item.unwrap();
    let item = f.e.scene.item_mut(inst).unwrap();
    item.instance_of = Some(f.source);
    item.transform.translation = DVec3::new(-4.0, 0.0, 1.0);
    item.transform.rotation = DVec3::new(0.0, 1.0, 0.0);
    f.e.scene.sync_instances(None);
    (f, inst)
}

#[test]
fn center_to_world_keeps_geometry_and_instances() {
    let (mut f, inst) = centered();
    let (mesh_was, inst_was) = (world_points(&f.e, f.source), world_points(&f.e, inst));
    select(&mut f.e, &[f.source]);
    let steps = f.e.history.undo.len();
    run(&mut f.e, "item.centerTo to:world").unwrap();
    assert_eq!(f.e.history.undo.len(), steps + 1);
    let w = world(&f.e, f.source);
    assert!(w.w_axis.truncate().abs_diff_eq(DVec3::ZERO, 1e-9));
    assert!(
        run(&mut f.e, "item.centerTo to:world").is_err(),
        "already there: no empty undo step"
    );
    assert_eq!(f.e.history.undo.len(), steps + 1);
    assert!(same_points(&world_points(&f.e, f.source), &mesh_was));
    assert!(
        same_points(&world_points(&f.e, inst), &inst_was),
        "instance stays"
    );
    f.e.dispatch(Command::Undo).unwrap();
    assert!(same_points(&world_points(&f.e, inst), &inst_was));
}

#[test]
fn center_refuses_instanced_meshes_without_keep_instances() {
    let (mut f, _) = centered();
    select(&mut f.e, &[f.source]);
    let steps = f.e.history.undo.len();
    assert!(run(&mut f.e, "item.centerTo to:world keepInstances:false").is_err());
    assert!(
        run(
            &mut f.e,
            "item.centerTo to:world position:false rotation:false"
        )
        .is_err()
    );
    assert_eq!(f.e.history.undo.len(), steps);
}

#[test]
fn center_to_bounding_box_top_moves_only_the_position() {
    let mut f = fixture();
    let was = world(&f.e, f.t1);
    let points = world_points(&f.e, f.t1);
    select(&mut f.e, &[f.t1]);
    run(&mut f.e, "item.centerTo to:top").unwrap();
    let top = points.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    let w = world(&f.e, f.t1);
    assert!((w.w_axis.y - top).abs() < 1e-9);
    assert!(w.x_axis.abs_diff_eq(was.x_axis, 1e-9), "rotation kept");
    assert!(same_points(&world_points(&f.e, f.t1), &points));
}

#[test]
fn center_to_item_takes_the_last_picked_items_place() {
    let mut f = fixture();
    let points = world_points(&f.e, f.t1);
    select(&mut f.e, &[f.t1, f.t2]);
    run(&mut f.e, "item.centerTo to:item rotation:false").unwrap();
    let (w, t) = (world(&f.e, f.t1), world(&f.e, f.t2));
    assert!(w.w_axis.abs_diff_eq(t.w_axis, 1e-9));
    assert!(
        w.x_axis.abs_diff_eq(DVec3::X.extend(0.0), 1e-9),
        "not turned"
    );
    assert!(same_points(&world_points(&f.e, f.t1), &points));
}

#[test]
fn center_to_selection_sits_on_the_selected_polygon() {
    let mut f = fixture();
    let points = world_points(&f.e, f.t1);
    select(&mut f.e, &[f.t1]);
    let top = {
        let m = &f.e.scene.item(f.t1).unwrap().mesh;
        (0..m.faces.len())
            .max_by(|&a, &b| m.normal(a).y.total_cmp(&m.normal(b).y))
            .unwrap() as u32
    };
    f.e.dispatch(Command::Mode(Mode::Polygon)).unwrap();
    f.e.scene.selection.faces = vec![top].into();
    run(&mut f.e, "item.centerTo").unwrap();
    let w = world(&f.e, f.t1);
    assert!(
        w.w_axis
            .truncate()
            .abs_diff_eq(DVec3::new(3.0, 0.5, 0.0), 1e-9)
    );
    assert!(
        w.y_axis.truncate().normalize().abs_diff_eq(DVec3::Y, 1e-9),
        "Y on the normal"
    );
    assert!(same_points(&world_points(&f.e, f.t1), &points));
}
