//! LXO import of a Mesh Operation on several meshes: each mesh gets its
//! own step, and keys on the operation reach every copy. The files are
//! written here from the format's layout.
use super::lxo_textures::File;
use operandi_core::animation::{self, ChannelKey};
use operandi_core::evaluate::Purpose;
use operandi_core::lxo::Candidate;
use operandi_core::mesh_stack::MeshOp;
use operandi_core::{Command, Editor, Scene, persistence};

const SHARED: &str = "Mesh Operations shared by several meshes (each mesh has its own copy of \
                      the step, which keys and links drive; editing one copy doesn't change \
                      the others)";

/// A box operation on two meshes, "Left" (10) and "Right" (11).
fn shared_box() -> File {
    let mut f = File::with_paint();
    f.item("mesh", "Left", 10, &[], &[]);
    f.item("mesh", "Right", 11, &[], &[]);
    let on = [("deformers", 10, 0), ("deformers", 11, 0)];
    f.item("prim.cube.item", "Step", 20, &on, &[]);
    f
}

fn mesh(s: &Scene, name: &str) -> u64 {
    s.items.iter().find(|i| i.name == name).expect(name).id
}

fn steps<'a>(s: &'a Scene, name: &str) -> &'a [MeshOp] {
    let item = s.item(mesh(s, name)).unwrap();
    item.mesh_stack.as_ref().map_or(&[], |st| &st.ops)
}

/// The size channel of the only step on `name`.
fn size(s: &Scene, name: &str) -> ChannelKey {
    let [step] = steps(s, name) else {
        panic!("one step on {name}");
    };
    ChannelKey::new(mesh(s, name), &format!("op{}.sizeX", step.id))
}

/// The X width of mesh `name` as shown.
fn width(s: &Scene, name: &str) -> f64 {
    let e = Editor {
        scene: s.clone(),
        ..Default::default()
    };
    let shown = e.evaluated(Purpose::Final);
    let item = shown.items.iter().find(|i| i.name == name).unwrap();
    let xs: Vec<f64> = item.mesh.vertices.iter().map(|v| v.x).collect();
    let high = xs.iter().copied().fold(f64::MIN, f64::max);
    high - xs.iter().copied().fold(f64::MAX, f64::min)
}

fn reopen(s: &Scene) -> Scene {
    persistence::decode(&persistence::encode(s).unwrap()).unwrap()
}

#[test]
fn an_operation_on_two_meshes_makes_a_step_on_each() {
    let c: Candidate = shared_box().import();
    for name in ["Left", "Right"] {
        assert_eq!(
            steps(&c.scene, name).len(),
            1,
            "{name}: {:?}",
            c.report.omissions
        );
        assert!((width(&c.scene, name) - 1.).abs() < 1e-6, "{name}");
    }
    assert_eq!(
        c.report.omissions.get(SHARED),
        Some(&1),
        "{:?}",
        c.report.omissions
    );
    let lost = |k: &String| k.contains("aren't on an imported mesh");
    assert!(!c.report.omissions.keys().any(lost));
}

#[test]
fn keys_on_a_shared_operation_reach_every_copy() {
    let mut f = shared_box();
    f.envelope(1, &[(0., 1.), (1., 3.)]);
    let mut record = f.channel("sizeX").to_be_bytes().to_vec();
    record.extend(0x12u16.to_be_bytes());
    record.extend(1u16.to_be_bytes());
    record.extend(1f32.to_be_bytes());
    f.action("scene", 81, 20, &[(*b"CHAN", record)]);
    let c = f.import();
    for name in ["Left", "Right"] {
        let keys = c.scene.animation.channels.get(&size(&c.scene, name));
        assert_eq!(keys.expect(name).curve.keys.len(), 2, "{name}");
    }
}

#[test]
fn the_copies_are_editable_and_survive_save_and_reopen() {
    let mut s = shared_box().import().scene;
    let k = size(&s, "Right");
    animation::write(&mut s, &k, 2.5).unwrap();
    let s = reopen(&s);
    assert!(
        (width(&s, "Left") - 1.).abs() < 1e-6,
        "the other copy keeps its own"
    );
    assert!((width(&s, "Right") - 2.5).abs() < 1e-6);
}

#[test]
fn two_imports_of_a_shared_operation_stay_independent() {
    let scene = shared_box().import().scene;
    let mut e = Editor::default();
    for _ in 0..2 {
        let scene = Box::new(scene.clone());
        e.dispatch(Command::ImportScene { scene }).unwrap();
    }
    let rights: Vec<u64> = e
        .scene
        .items
        .iter()
        .filter(|i| i.name.starts_with("Right"))
        .map(|i| i.id)
        .collect();
    assert_eq!(rights.len(), 2);
    let step = |id: u64| e.scene.item(id).unwrap().mesh_stack.as_ref().unwrap().ops[0].id;
    let key = ChannelKey::new(rights[1], &format!("op{}.sizeX", step(rights[1])));
    animation::write(&mut e.scene, &key, 4.).unwrap();
    let s = reopen(&e.scene);
    let e = Editor {
        scene: s,
        ..Default::default()
    };
    let shown = e.evaluated(Purpose::Final);
    let mut widths: Vec<f64> = shown
        .items
        .iter()
        .filter(|i| i.is_mesh())
        .map(|i| {
            let xs: Vec<f64> = i.mesh.vertices.iter().map(|v| v.x).collect();
            xs.iter().copied().fold(f64::MIN, f64::max)
                - xs.iter().copied().fold(f64::MAX, f64::min)
        })
        .collect();
    widths.sort_by(f64::total_cmp);
    assert_eq!(widths.len(), 4);
    assert!(
        (widths[2] - 1.).abs() < 1e-6 && (widths[3] - 4.).abs() < 1e-6,
        "{widths:?}"
    );
}

/// Whether the only step on `name` is switched on when posed at `second`.
fn on_at(s: &mut Scene, name: &str, second: f64) -> bool {
    let at = operandi_core::time_tick::Tick::from_seconds(second);
    animation::pose(s, at);
    steps(s, name)[0].enabled
}

#[test]
fn keys_on_a_shared_operations_switch_reach_every_copy() {
    // A two-key on/off envelope: off at 0 s, on at 1 s, on both meshes.
    let mut f = shared_box();
    f.envelope(1, &[(0., 0.), (1., 1.)]);
    let mut record = f.channel("enable").to_be_bytes().to_vec();
    record.extend(0x12u16.to_be_bytes());
    record.extend(1u16.to_be_bytes());
    record.extend(1f32.to_be_bytes());
    f.action("scene", 81, 20, &[(*b"CHAN", record)]);
    let mut s = reopen(&f.import().scene);
    for name in ["Left", "Right"] {
        let [step] = steps(&s, name) else {
            panic!("one step on {name}");
        };
        let key = ChannelKey::new(mesh(&s, name), &format!("op{}.enabled", step.id));
        let keys = s.animation.channels.get(&key).map(|k| k.curve.keys.len());
        assert_eq!(keys, Some(2), "{name}");
    }
    for (second, on) in [(0., false), (1., true), (0., false)] {
        for name in ["Left", "Right"] {
            assert_eq!(on_at(&mut s, name, second), on, "{name} at {second} s");
        }
    }
}

#[test]
fn an_unordered_second_mesh_is_found_through_a_shared_operation() {
    // "Right" holds the shared step second and its own step first, and the
    // file has no list: its order is missing although "Left" has one step.
    let mut f = File::with_paint();
    f.item("mesh", "Left", 10, &[], &[]);
    f.item("mesh", "Right", 11, &[], &[]);
    let on = [("deformers", 10, 0), ("deformers", 11, 1)];
    f.item("prim.cube.item", "Step", 20, &on, &[]);
    f.item("prim.cube.item", "Own", 21, &[("deformers", 11, 0)], &[]);
    let c = f.import();
    let order = "the order of a mesh's operations, which this file doesn't hold (they run in \
                 the order they were made)";
    assert_eq!(
        c.report.omissions.get(order),
        Some(&1),
        "{:?}",
        c.report.omissions
    );
    assert_eq!(steps(&c.scene, "Left").len(), 1);
    // Without the list they run in the order they were put on the mesh.
    let names: Vec<Option<&str>> = steps(&c.scene, "Right")
        .iter()
        .map(|op| op.name.as_deref())
        .collect();
    assert_eq!(names, [Some("Own"), Some("Step")]);
}
