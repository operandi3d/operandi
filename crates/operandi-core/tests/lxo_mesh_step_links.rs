//! LXO import: a channel link into a Mesh Operation's setting drives the
//! setting of the Mesh Stack step it became, so a control in the file
//! still resizes the procedural mesh. Every file here is written by the
//! test from the format's layout; none comes from a user's scene.
use operandi_core::animation::{self, ChannelKey};
use operandi_core::evaluate::Purpose;
use operandi_core::{Command, Editor, Scene, lxo, persistence};

type Record = ([u8; 4], Vec<u8>);

fn text(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
    out.push(0);
    if !(s.len() + 1).is_multiple_of(2) {
        out.push(0);
    }
}
fn u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn f32(out: &mut Vec<u8>, v: f64) {
    out.extend_from_slice(&(v as f32).to_be_bytes());
}
fn chunk(out: &mut Vec<u8>, id: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(id);
    u32(out, data.len() as u32);
    out.extend_from_slice(data);
    if !data.len().is_multiple_of(2) {
        out.push(0);
    }
}
fn record(id: &[u8; 4], fill: impl FnOnce(&mut Vec<u8>)) -> Record {
    let mut d = Vec::new();
    fill(&mut d);
    (*id, d)
}

/// Channel names, in CHNM order; `CHAN` records point at them by index.
const NAMES: &[&str] = &[
    "enable",
    "On",
    "sizeX",
    "sizeY",
    "sizeZ",
    "cenX",
    "cenY",
    "cenZ",
    "minX",
    "minY",
    "minZ",
    "maxX",
    "maxY",
    "maxZ",
    "segmentsX",
    "segmentsY",
    "segmentsZ",
    "useWorldXfrm",
    "Tall",
    "Wide",
    "Deep",
    "maxAngle",
    "Plain",
    "Turn",
    "rot.X",
    "mode",
    "inset",
    "level",
    "Width",
    "Level",
    "cone",
];

fn number(name: &str, v: f64) -> Record {
    let index = NAMES.iter().position(|n| *n == name).expect("listed") as u16;
    record(b"CHAN", |d| {
        u16(d, index);
        u16(d, 2);
        f32(d, v);
    })
}
fn link(graph: &str, target: u32, place: u32) -> Record {
    record(b"LINK", |d| {
        text(d, graph);
        u32(d, target);
        u32(d, place);
    })
}
/// A user channel (`UCHN`): one distance, no hints.
fn user(name: &str) -> Record {
    record(b"UCHN", |d| {
        text(d, name);
        text(d, "distance");
        u32(d, 0);
        u32(d, 0);
        u32(d, 0);
        f32(d, 0.);
        u16(d, 0);
    })
}
/// A user channel of type `ty`.
fn typed(name: &str, ty: &str) -> Record {
    record(b"UCHN", |d| {
        text(d, name);
        text(d, ty);
        u32(d, 0);
        u32(d, 0);
        u32(d, 0);
        f32(d, 0.);
        u16(d, 0);
    })
}
/// A string channel (`CHNS`), such as a transform item's `type`.
fn words(name: &str, value: &str) -> Record {
    record(b"CHNS", |d| {
        text(d, name);
        text(d, value);
    })
}
/// A channel link from this item's `channel` into `to`'s `input`.
fn wire(channel: &str, to: u32, input: &str) -> Record {
    record(b"CLNK", |d| {
        text(d, "chanLinks");
        text(d, channel);
        u32(d, to);
        text(d, input);
        u32(d, 0);
        u32(d, 0);
    })
}

struct File(Vec<u8>);

impl File {
    fn new() -> File {
        let mut f = File(Vec::new());
        f.add(b"VRSN", |d| {
            u32(d, 16);
            u32(d, 0);
            text(d, "Test writer");
        });
        f.add(b"ENCO", |d| u32(d, 2));
        f.add(b"IASS", |_| ());
        f.add(b"TAGS", |d| text(d, "Default"));
        f.add(b"CHNM", |d| {
            u32(d, NAMES.len() as u32);
            for n in NAMES {
                text(d, n);
            }
        });
        f
    }
    fn add(&mut self, id: &[u8; 4], fill: impl FnOnce(&mut Vec<u8>)) {
        let mut d = Vec::new();
        fill(&mut d);
        chunk(&mut self.0, id, &d);
    }
    fn item(&mut self, kind: &str, id: u32, name: &str, records: &[Record]) {
        self.add(b"ITEM", |d| {
            text(d, kind);
            text(d, name);
            u32(d, id);
            for (rid, data) in records {
                d.extend_from_slice(rid);
                u16(d, data.len() as u16);
                d.extend_from_slice(data);
                if !data.len().is_multiple_of(2) {
                    d.push(0);
                }
            }
        });
    }
    fn import(mut self) -> lxo::Candidate {
        self.add(b"ACTN", |d| {
            text(d, "setup");
            text(d, "setup");
            u32(d, 2);
        });
        let mut out = b"FORM".to_vec();
        u32(&mut out, self.0.len() as u32 + 4);
        out.extend_from_slice(b"LXOB");
        out.extend_from_slice(&self.0);
        let mut go = |_: &str| true;
        lxo::parse(&out, &mut lxo::Control::new(&mut go)).expect("imports")
    }
}

const MESH: u32 = 2;
const BOX: u32 = 30;

/// A box operation record with its own saved size and centre Y, and Min
/// and Max at their defaults (so size and centre place every side).
fn box_record(size: [f64; 3], cen_y: f64, extra: &[Record]) -> Vec<Record> {
    let mut r = vec![
        number("enable", 1.),
        number("sizeX", size[0]),
        number("sizeY", size[1]),
        number("sizeZ", size[2]),
        number("cenX", 0.),
        number("cenY", cen_y),
        number("cenZ", 0.),
        number("segmentsX", 1.),
        number("segmentsY", 1.),
        number("segmentsZ", 1.),
    ];
    for a in ["X", "Y", "Z"] {
        r.push(number(&format!("min{a}"), -0.5));
        r.push(number(&format!("max{a}"), 0.5));
    }
    // On the mesh (LMO-01).
    r.push(link("deformers", MESH, 0));
    r.extend_from_slice(extra);
    r
}

/// An empty mesh whose stack lists `ops` in that order.
fn mesh_with(f: &mut File) {
    f.item("mesh", MESH, "Shape", &[]);
}

fn reopen(s: &Scene) -> Scene {
    persistence::decode(&persistence::encode(s).unwrap()).unwrap()
}

/// Points, faces and bounds (x min/max, y min/max, z min/max) of the
/// evaluated mesh.
fn shape(s: &Scene) -> (usize, usize, [f64; 6]) {
    let e = Editor {
        scene: s.clone(),
        ..Default::default()
    };
    let t = e.evaluated(Purpose::Final);
    let m = &t.items.iter().find(|i| i.is_mesh()).expect("a mesh").mesh;
    let mut b = [f64::MAX, f64::MIN, f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    for v in m.vertices.iter() {
        for (a, x) in [v.x, v.y, v.z].into_iter().enumerate() {
            b[2 * a] = b[2 * a].min(x);
            b[2 * a + 1] = b[2 * a + 1].max(x);
        }
    }
    (m.vertices.len(), m.faces.len(), b)
}

fn close(a: [f64; 6], b: [f64; 6]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
}

// --- links into a step's values -------------------------------------------

const CONTROLS: u32 = 1;
const TALL: f64 = 1.5;
const WIDE: f64 = 0.8;
const DEEP: f64 = 0.4;

/// Three controls on a locator wired into the box's sizes; the box keeps
/// its own saved size of 1 underneath, as a file does.
fn wired_box() -> File {
    wired_box_with(&[])
}

/// [`wired_box`] with `extra` records on the box operation.
fn wired_box_with(extra: &[Record]) -> File {
    let mut f = File::new();
    f.item(
        "locator",
        CONTROLS,
        "Controls",
        &[
            user("Tall"),
            number("Tall", TALL),
            user("Wide"),
            number("Wide", WIDE),
            user("Deep"),
            number("Deep", DEEP),
            wire("Tall", BOX, "sizeY"),
            wire("Wide", BOX, "sizeX"),
            wire("Deep", BOX, "sizeZ"),
        ],
    );
    mesh_with(&mut f);
    f.item(
        "prim.cube.item",
        BOX,
        "",
        &box_record([1., 1., 1.], 0., extra),
    );
    f
}

fn control(s: &Scene, name: &str) -> ChannelKey {
    let u = s
        .animation
        .rig
        .user
        .iter()
        .find(|u| u.name == name)
        .unwrap();
    ChannelKey::new(u.item, name)
}

/// Bounds a box of `w`, `h`, `d` centred on the origin has.
fn centred(w: f64, h: f64, d: f64) -> [f64; 6] {
    [-w / 2., w / 2., -h / 2., h / 2., -d / 2., d / 2.]
}

#[test]
fn controls_wired_into_the_box_set_its_size() {
    let c = wired_box().import();
    let (points, faces, b) = shape(&c.scene);
    assert_eq!((points, faces), (8, 6));
    // The links win over the step's own size of 1.
    assert!(close(b, centred(WIDE, TALL, DEEP)), "{b:?}");
    let lost = "channel links between channels Operandi doesn't have not imported";
    assert_eq!(c.report.omissions.get(lost), None);
}

#[test]
fn each_control_changes_only_its_own_dimension() {
    let base = wired_box().import().scene;
    for (name, v, want) in [
        ("Tall", 2.5, centred(WIDE, 2.5, DEEP)),
        ("Wide", 0.1, centred(0.1, TALL, DEEP)),
        ("Deep", 3., centred(WIDE, TALL, 3.)),
    ] {
        let mut s = base.clone();
        let k = control(&s, name);
        animation::write(&mut s, &k, v).unwrap();
        let (points, faces, b) = shape(&s);
        assert_eq!((points, faces), (8, 6), "{name}");
        assert!(close(b, want), "{name}: {b:?}");
    }
}

#[test]
fn the_wired_box_still_works_after_save_and_reopen() {
    let mut s = wired_box().import().scene;
    let k = control(&s, "Tall");
    animation::write(&mut s, &k, 1.7).unwrap();
    let mut s = reopen(&s);
    assert!(close(shape(&s).2, centred(WIDE, 1.7, DEEP)));
    let k = control(&s, "Wide");
    animation::write(&mut s, &k, 3.1).unwrap();
    let s = reopen(&s);
    assert!(close(shape(&s).2, centred(3.1, 1.7, DEEP)));
}

#[test]
fn two_imports_of_the_wired_box_are_independent() {
    let scene = wired_box().import().scene;
    let mut e = Editor::default();
    for _ in 0..2 {
        e.dispatch(Command::ImportScene {
            scene: Box::new(scene.clone()),
        })
        .unwrap();
    }
    let tall: Vec<ChannelKey> = e
        .scene
        .animation
        .rig
        .user
        .iter()
        .filter(|u| u.name == "Tall")
        .map(|u| ChannelKey::new(u.item, "Tall"))
        .collect();
    assert_eq!(tall.len(), 2);
    animation::write(&mut e.scene, &tall[1], 3.).unwrap();
    let s = reopen(&e.scene);
    let e = Editor {
        scene: s,
        ..Default::default()
    };
    let shown = e.evaluated(Purpose::Final);
    let mut heights: Vec<f64> = shown
        .items
        .iter()
        .filter(|i| i.is_mesh())
        .map(|i| {
            let ys: Vec<f64> = i.mesh.vertices.iter().map(|v| v.y).collect();
            ys.iter().copied().fold(f64::MIN, f64::max)
                - ys.iter().copied().fold(f64::MAX, f64::min)
        })
        .collect();
    heights.sort_by(f64::total_cmp);
    assert_eq!(heights.len(), 2);
    assert!(
        (heights[0] - TALL).abs() < 1e-5 && (heights[1] - 3.).abs() < 1e-5,
        "{heights:?}"
    );
}

#[test]
fn a_link_into_a_setting_the_step_lacks_is_reported() {
    let mut f = File::new();
    f.item(
        "locator",
        CONTROLS,
        "Controls",
        &[
            user("Tall"),
            number("Tall", 1.),
            wire("Tall", BOX, "useWorldXfrm"),
        ],
    );
    mesh_with(&mut f);
    f.item(
        "prim.cube.item",
        BOX,
        "",
        &box_record([1., 1., 1.], 0., &[]),
    );
    let c = f.import();
    let lost = "channel links between channels Operandi doesn't have not imported";
    assert_eq!(c.report.omissions.get(lost), Some(&1));
}

#[test]
fn a_step_value_can_drive_another_channel() {
    // The other direction: the box's height, set by a control, drives a
    // second control (a chain the centre calculation will use).
    let s = wired_box_with(&[wire("sizeY", CONTROLS, "Wide")])
        .import()
        .scene;
    let e = Editor {
        scene: s.clone(),
        ..Default::default()
    };
    let shown = e.evaluated(Purpose::Final);
    assert_eq!(animation::read(&shown, &control(&s, "Wide")), Some(TALL));
}

#[test]
fn a_rig_node_reading_a_step_setting_is_reported() {
    // A Math reading the box's height: the modifier import can't read a
    // step setting yet, so the Math keeps its own input (0) and the wire
    // is reported once, never silently dropped.
    let mut f = wired_box_with(&[wire("sizeY", 40, "input1")]);
    f.item("cmMathBasic", 40, "", &[wire("output", CONTROLS, "Deep")]);
    let c = f.import();
    let rig = "wires between a Mesh Operation setting and a rig node not imported (the rig node uses its own value)";
    assert_eq!(
        c.report.omissions.get(rig),
        Some(&1),
        "{:?}",
        c.report.omissions
    );
    let lost = "channel links between channels Operandi doesn't have not imported";
    assert_eq!(
        c.report.omissions.get(lost),
        None,
        "{:?}",
        c.report.omissions
    );
    let e = Editor {
        scene: c.scene.clone(),
        ..Default::default()
    };
    let shown = e.evaluated(Purpose::Final);
    assert_eq!(
        animation::read(&shown, &control(&c.scene, "Deep")),
        Some(0.)
    );
}

// --- angle settings (PL-C4: links carry degrees) ----------------------------

const DETRI: u32 = 31;
const ANGLES: u32 = 5;
/// 30 degrees, as the file stores an angle.
const THIRTY: f64 = std::f64::consts::PI / 6.;

/// A mesh with a Detriangulate step (its Max Angle `saved`), and a locator
/// with a plain number `Plain` (30) and an angle `Turn` (30 degrees).
fn angles(wires: &[Record], saved: f64) -> Scene {
    let mut f = File::new();
    let mut on = vec![
        typed("Plain", "float"),
        number("Plain", 30.),
        typed("Turn", "angle"),
        number("Turn", THIRTY),
    ];
    on.extend_from_slice(wires);
    f.item("locator", ANGLES, "Angles", &on);
    mesh_with(&mut f);
    let step = [
        number("enable", 1.),
        number("maxAngle", saved),
        link("deformers", MESH, 0),
    ];
    f.item("detriangulate.meshop.item", DETRI, "", &step);
    f.import().scene
}

/// Channel `name` as shown, on item `item` (by name).
fn shown(s: &Scene, item: &str, name: &str) -> f64 {
    let e = Editor {
        scene: s.clone(),
        ..Default::default()
    };
    let shown = e.evaluated(Purpose::Final);
    let id = shown.items.iter().find(|i| i.name == item).expect(item).id;
    animation::read(&shown, &ChannelKey::new(id, name)).expect(name)
}

fn max_angle(s: &Scene) -> f64 {
    let item = s.items.iter().find(|i| i.name == "Shape").unwrap();
    let op = item.mesh_stack.as_ref().unwrap().ops[0].id;
    shown(s, "Shape", &format!("op{op}.maxAngle"))
}

const SPOT: u32 = 7;

#[test]
fn a_lights_cone_angle_into_an_angle_setting_passes_unchanged() {
    // A light's angles are angles too, as on the modifier side.
    let mut f = File::new();
    let cone = [number("cone", THIRTY), wire("cone", DETRI, "maxAngle")];
    f.item("spotLight", SPOT, "Spot", &cone);
    mesh_with(&mut f);
    let step = [
        number("enable", 1.),
        number("maxAngle", 0.),
        link("deformers", MESH, 0),
    ];
    f.item("detriangulate.meshop.item", DETRI, "", &step);
    let s = f.import().scene;
    assert!((max_angle(&s) - THIRTY).abs() < 1e-6, "{}", max_angle(&s));
    let s = reopen(&s);
    assert!((max_angle(&s) - THIRTY).abs() < 1e-6, "after reopening");
}

#[test]
fn a_plain_number_into_an_angle_setting_is_degrees() {
    let s = angles(&[wire("Plain", DETRI, "maxAngle")], 0.);
    assert!((max_angle(&s) - THIRTY).abs() < 1e-9, "{}", max_angle(&s));
    let s = reopen(&s);
    assert!((max_angle(&s) - THIRTY).abs() < 1e-9);
}

#[test]
fn an_angle_into_an_angle_setting_passes_unchanged() {
    let s = angles(&[wire("Turn", DETRI, "maxAngle")], 0.);
    assert!((max_angle(&s) - THIRTY).abs() < 1e-6, "{}", max_angle(&s));
}

#[test]
fn an_angle_setting_into_a_plain_number_arrives_as_degrees() {
    let mut f = File::new();
    f.item("locator", ANGLES, "Angles", &[typed("Plain", "float")]);
    mesh_with(&mut f);
    let step = [
        number("enable", 1.),
        number("maxAngle", THIRTY),
        link("deformers", MESH, 0),
        wire("maxAngle", ANGLES, "Plain"),
    ];
    f.item("detriangulate.meshop.item", DETRI, "", &step);
    let s = f.import().scene;
    assert!((shown(&s, "Angles", "Plain") - 30.).abs() < 1e-5);
}

const TURN: u32 = 6;
const TURN_BACK: u32 = 7;
/// A quarter turn, as the file stores an angle.
const QUARTER: f64 = std::f64::consts::FRAC_PI_2;

/// The Angles locator with a pivot rotation (a `sys` rotation with its
/// inverse, which `anim_import::target` maps onto `pivot.rot.X`) holding
/// `rot_x`, and a Detriangulate step whose Max Angle is `saved`.
/// `pivot_wires` go on the pivot, `step_wires` on the step.
fn pivot_angles(rot_x: f64, saved: f64, pivot_wires: &[Record], step_wires: &[Record]) -> Scene {
    let mut f = File::new();
    f.item("locator", ANGLES, "Angles", &[]);
    let mut turn = vec![
        words("type", "sys"),
        link("xfrmCore", ANGLES, 0),
        link("xfrmLocal", TURN_BACK, 0),
        number("rot.X", rot_x),
    ];
    turn.extend_from_slice(pivot_wires);
    f.item("rotation", TURN, "", &turn);
    let back = [words("type", "inv"), link("xfrmCore", ANGLES, 0)];
    f.item("rotation", TURN_BACK, "", &back);
    mesh_with(&mut f);
    let mut step = vec![
        number("enable", 1.),
        number("maxAngle", saved),
        link("deformers", MESH, 0),
    ];
    step.extend_from_slice(step_wires);
    f.item("detriangulate.meshop.item", DETRI, "", &step);
    f.import().scene
}

#[test]
fn a_pivot_rotation_into_an_angle_setting_passes_unchanged() {
    let s = pivot_angles(QUARTER, 0., &[wire("rot.X", DETRI, "maxAngle")], &[]);
    assert!((max_angle(&s) - QUARTER).abs() < 1e-6, "{}", max_angle(&s));
    let s = reopen(&s);
    assert!((max_angle(&s) - QUARTER).abs() < 1e-6, "{}", max_angle(&s));
}

#[test]
fn an_angle_setting_into_a_pivot_rotation_passes_unchanged() {
    let s = pivot_angles(0., THIRTY, &[], &[wire("maxAngle", TURN, "rot.X")]);
    let turned = shown(&s, "Angles", "pivot.rot.X");
    assert!((turned - THIRTY).abs() < 1e-6, "{turned}");
    let turned = shown(&reopen(&s), "Angles", "pivot.rot.X");
    assert!((turned - THIRTY).abs() < 1e-6, "{turned}");
}

// --- a step's on/off switch (Jason's op<id>.enabled) ------------------------

const SECOND: u32 = 32;

/// Control `On` (`on`) wired into the on/off of a box step, and of a
/// second box on the same mesh when `both`.
fn switched(on: f64, both: bool) -> Scene {
    let mut f = File::new();
    let mut c = vec![user("On"), number("On", on), wire("On", BOX, "enable")];
    if both {
        c.push(wire("On", SECOND, "enable"));
    }
    f.item("locator", CONTROLS, "Controls", &c);
    mesh_with(&mut f);
    f.item(
        "prim.cube.item",
        BOX,
        "",
        &box_record([1., 1., 1.], 0., &[]),
    );
    if both {
        f.item(
            "prim.cube.item",
            SECOND,
            "",
            &box_record([1., 1., 1.], 2., &[]),
        );
    }
    f.import().scene
}

fn points(s: &Scene) -> usize {
    shape(s).0
}

#[test]
fn a_control_linked_to_a_steps_on_off_drives_its_switch() {
    let s = switched(1., false);
    let mesh = s.items.iter().find(|i| i.name == "Shape").unwrap();
    let op = mesh.mesh_stack.as_ref().unwrap().ops[0].id;
    let driven = operandi_core::rig::driven_by(&s, mesh.id, &format!("op{op}.enabled"));
    assert!(driven.is_some(), "the link drives the switch channel");
    assert_eq!(points(&s), 8);
    assert_eq!(points(&switched(0., false)), 0, "0 is off");
    assert_eq!(points(&switched(0.0001, false)), 8, "above 0 is on");
}

#[test]
fn a_negative_number_from_a_control_turns_a_step_off() {
    // Jason's rule straight from a channel (RNB-30); PL-C4 section 3 has
    // anything but 0 as on for on/off controls in general.
    assert_eq!(points(&switched(-1., false)), 0);
}

#[test]
fn a_driven_switch_survives_save_and_reopen() {
    for (on, want) in [(1., 8), (0., 0)] {
        let s = reopen(&switched(on, false));
        assert_eq!(points(&s), want, "{on}");
    }
}

#[test]
fn one_control_switches_several_steps() {
    assert_eq!(points(&switched(1., true)), 16);
    assert_eq!(points(&switched(0., true)), 0);
    assert_eq!(points(&reopen(&switched(0., true))), 0);
}

#[test]
fn importing_switched_steps_undoes_and_redoes() {
    let mut e = Editor::default();
    let before = e.scene.items.len();
    let scene = Box::new(switched(1., true));
    e.dispatch(Command::ImportScene { scene }).unwrap();
    assert_eq!(points(&e.scene), 16);
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene.items.len(), before);
    e.dispatch(Command::Redo).unwrap();
    assert_eq!(points(&reopen(&e.scene)), 16);
}

// --- a Round Level driven by a control --------------------------------------

const BEVEL: u32 = 31;
/// Made-up control values, not from any user's scene.
const WIDTH: f64 = 0.1;
const LEVEL: f64 = 2.;

/// A 1 m box with an Edge Bevel after it whose own width and Round Level
/// are 0, as a file saves them when controls supply both: a Width and a
/// Level control wired into the bevel's `inset` and `level`.
fn driven_bevel() -> Scene {
    driven_bevel_by(&[
        // A plain number, so a fraction reaches the link.
        typed("Level", "float"),
        number("Level", LEVEL),
        wire("Level", BEVEL, "level"),
    ])
}

/// [`driven_bevel`] with the Round Level driven by the `level` records.
fn driven_bevel_by(level: &[Record]) -> Scene {
    let mut f = File::new();
    let mut controls = vec![
        user("Width"),
        number("Width", WIDTH),
        wire("Width", BEVEL, "inset"),
    ];
    controls.extend_from_slice(level);
    f.item("locator", CONTROLS, "Controls", &controls);
    mesh_with(&mut f);
    // Without the list's rows, steps run in the order of their number on
    // the mesh (LMO-02b): the box is 0, the bevel 1.
    let cube = box_record([1., 1., 1.], 0., &[]);
    f.item("prim.cube.item", BOX, "", &cube);
    let bevel = [
        number("enable", 1.),
        number("mode", 0.),
        number("inset", 0.),
        number("level", 0.),
        link("deformers", MESH, 1),
    ];
    f.item("edge.bevel.item", BEVEL, "", &bevel);
    let c = f.import();
    let lost = "channel links between channels Operandi doesn't have not imported";
    assert_eq!(
        c.report.omissions.get(lost),
        None,
        "{:?}",
        c.report.omissions
    );
    c.scene
}

/// The bevel step's shown Segments.
fn segments(s: &Scene) -> f64 {
    let item = s.items.iter().find(|i| i.name == "Shape").unwrap();
    let ops = &item.mesh_stack.as_ref().unwrap().ops;
    let op = ops.iter().find(|o| o.kind.type_id() == "edge.bevel.item");
    shown(
        s,
        "Shape",
        &format!("op{}.segments", op.expect("a bevel").id),
    )
}

/// The evaluated mesh's point positions, for telling two shapes apart.
fn places(s: &Scene) -> Vec<[f64; 3]> {
    let e = Editor {
        scene: s.clone(),
        ..Default::default()
    };
    let t = e.evaluated(Purpose::Final);
    let m = &t.items.iter().find(|i| i.is_mesh()).expect("a mesh").mesh;
    m.vertices.iter().map(|v| [v.x, v.y, v.z]).collect()
}

#[test]
fn a_round_level_and_width_from_controls_bevel_the_box() {
    let s = driven_bevel();
    // Round Level 2 is four segments (EBC-B3-02), although the step's own
    // level is 0.
    assert_eq!(segments(&s), 4.);
    let (count, _, b) = shape(&s);
    assert!(count > 8, "the bevel appears: {count} points");
    assert!(close(b, centred(1., 1., 1.)), "{b:?}");
    let s = reopen(&s);
    assert_eq!(segments(&s), 4.);
    assert_eq!(shape(&s).0, count, "the same bevel after reopening");
}

#[test]
fn the_bevel_follows_its_level_and_width_controls() {
    let base = driven_bevel();
    let level = control(&base, "Level");
    let before = shape(&base).0;
    // Level 0 is one segment; a fraction or a negative level is cut
    // towards zero (the whole-number rule); never fewer than one.
    for (v, want) in [(0., 1.), (1., 2.), (3., 6.), (2.7, 4.), (-1., 1.)] {
        let mut s = base.clone();
        animation::write(&mut s, &level, v).unwrap();
        assert_eq!(segments(&s), want, "level {v}");
    }
    let mut s = base.clone();
    animation::write(&mut s, &level, 3.).unwrap();
    assert!(shape(&s).0 > before, "more segments, more points");
    let mut s = base.clone();
    animation::write(&mut s, &control(&base, "Width"), 2. * WIDTH).unwrap();
    assert_eq!(shape(&s).0, before, "the same segments");
    assert_ne!(places(&s), places(&base), "a wider bevel");
}

// --- an angle into a Round Level (PL-C4: it counts in degrees) -------------

/// A bevel whose Round Level is an angle control holding `degrees`.
fn angle_bevel(degrees: f64) -> Scene {
    driven_bevel_by(&[
        typed("Turn", "angle"),
        number("Turn", degrees.to_radians()),
        wire("Turn", BEVEL, "level"),
    ])
}

#[test]
fn an_angle_drives_a_round_level_in_degrees() {
    // 2.5 degrees is level 2, four segments, not the one its radians give.
    let s = angle_bevel(2.5);
    assert_eq!(segments(&s), 4.);
    let s = reopen(&s);
    assert_eq!(segments(&s), 4., "after reopening");
    let turn = control(&s, "Turn");
    for (degrees, want) in [(3.9, 6.), (0.5, 1.), (-2.5, 1.), (-7.9, 1.)] {
        let mut t = s.clone();
        animation::write(&mut t, &turn, f64::to_radians(degrees)).unwrap();
        assert_eq!(segments(&t), want, "{degrees} degrees");
    }
}

#[test]
fn a_whole_degree_of_round_level_isnt_cut_to_the_one_below() {
    // Going to radians and back lands some whole degrees a hair short;
    // a few steps further short is a smaller angle and is cut.
    let s = angle_bevel(1.);
    let turn = control(&s, "Turn");
    let want = |level: u32| f64::from((2 * level).max(1));
    for whole in 1..=45 {
        let held = f64::from(whole).to_radians();
        let short = f64::from_bits(held.to_bits() - 9);
        for (radians, level) in [(held, whole), (short, whole - 1)] {
            let mut t = s.clone();
            animation::write(&mut t, &turn, radians).unwrap();
            assert_eq!(segments(&t), want(level), "{whole}");
        }
    }
}
