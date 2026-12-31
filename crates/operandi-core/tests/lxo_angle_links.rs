//! LXO import of links and modifiers that read or drive an angle. A link
//! in the file carries degrees; the channels hold radians, there and here.
//!
//! Every file is written by this test from the format's layout.
use operandi_core::{Editor, animation, evaluate, lxo, persistence};
use std::f64::consts::FRAC_PI_2;

type Record = ([u8; 4], Vec<u8>);

/// Text ends with a zero and fills an even number of bytes.
fn text(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
    out.push(0);
    if !(s.len() + 1).is_multiple_of(2) {
        out.push(0);
    }
}

fn long(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn record(id: &[u8; 4], fill: impl FnOnce(&mut Vec<u8>)) -> Record {
    let mut data = Vec::new();
    fill(&mut data);
    (*id, data)
}

/// A wire from this item's `channel` to item `to`'s `input`.
fn wire(channel: &str, to: u32, input: &str) -> Record {
    record(b"CLNK", |d| {
        text(d, "chanLinks");
        text(d, channel);
        long(d, to);
        text(d, input);
        long(d, 0);
        long(d, 0);
    })
}

fn word(channel: &str, value: &str) -> Record {
    record(b"CHNS", |d| {
        text(d, channel);
        text(d, value);
    })
}

fn control(name: &str, kind: &str) -> Record {
    record(b"UCHN", |d| {
        text(d, name);
        text(d, kind);
    })
}

/// Item `target` is what this transform belongs to.
fn of(target: u32) -> Record {
    record(b"LINK", |d| {
        text(d, "xfrmCore");
        long(d, target);
        long(d, 0);
    })
}

fn chunk(out: &mut Vec<u8>, id: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(id);
    long(out, data.len() as u32);
    out.extend_from_slice(data);
    if !data.len().is_multiple_of(2) {
        out.push(0);
    }
}

fn item(out: &mut Vec<u8>, kind: &str, id: u32, name: &str, records: &[Record]) {
    let mut data = Vec::new();
    text(&mut data, kind);
    text(&mut data, name);
    long(&mut data, id);
    for (rid, body) in records {
        data.extend_from_slice(rid);
        data.extend_from_slice(&(body.len() as u16).to_be_bytes());
        data.extend_from_slice(body);
        if !body.len().is_multiple_of(2) {
            data.push(0);
        }
    }
    chunk(out, b"ITEM", &data);
}

/// The ids of the items every file has.
const PANEL: u32 = 1;
const OUT_MOVE: u32 = 12;
const OUT_TURN: u32 = 13;
const NODE: u32 = 20;

/// “Panel” with a number and an angle to set and a rotation of its own, and
/// “Out” with a position and a rotation to drive. `from_panel` and
/// `from_turn` are the wires out of Panel's controls and its rotation;
/// `node` is a modifier's type and what it holds.
fn import(from_panel: &[Record], from_turn: &[Record], node: Option<(&str, &[Record])>) -> Editor {
    let mut body = Vec::new();
    let mut version = Vec::new();
    long(&mut version, 16);
    long(&mut version, 0);
    text(&mut version, "Test writer");
    chunk(&mut body, b"VRSN", &version);
    chunk(&mut body, b"ENCO", &2_u32.to_be_bytes());
    chunk(&mut body, b"IASS", &[]);
    chunk(&mut body, b"CHNM", &0_u32.to_be_bytes());
    let mut panel = vec![control("Number", "float"), control("Angle", "angle")];
    panel.extend_from_slice(from_panel);
    item(&mut body, "locator", PANEL, "Panel", &panel);
    item(&mut body, "locator", 2, "Out", &[]);
    let mut turn = vec![word("type", "core"), of(PANEL)];
    turn.extend_from_slice(from_turn);
    item(&mut body, "rotation", 11, "", &turn);
    let out = [word("type", "core"), of(2)];
    item(&mut body, "translation", OUT_MOVE, "", &out);
    item(&mut body, "rotation", OUT_TURN, "", &out);
    if let Some((kind, records)) = node {
        item(&mut body, kind, NODE, "", records);
    }
    let mut action = Vec::new();
    text(&mut action, "setup");
    text(&mut action, "setup");
    long(&mut action, 2);
    chunk(&mut body, b"ACTN", &action);

    let mut file = b"FORM".to_vec();
    long(&mut file, body.len() as u32 + 4);
    file.extend_from_slice(b"LXOB");
    file.extend_from_slice(&body);
    let mut go = |_: &str| true;
    let read = lxo::parse(&file, &mut lxo::Control::new(&mut go)).expect("imports");
    let left = &read.report.omissions;
    assert!(left.is_empty(), "{left:?}");
    Editor {
        scene: read.scene,
        ..Default::default()
    }
}

fn key(e: &Editor, name: &str, channel: &str) -> animation::ChannelKey {
    let mut items = e.scene.items.iter();
    let item = items.find(|i| i.name == name).expect("imported");
    animation::ChannelKey::new(item.id, channel)
}

/// Sets Panel's `channel` to `v` and checks “Out”'s, before and after a
/// save and reopen.
fn gives(mut e: Editor, (channel, v): (&str, f64), (driven, expected): (&str, f64)) {
    let set = key(&e, "Panel", channel);
    animation::write(&mut e.scene, &set, v).unwrap();
    let reopened = Editor {
        scene: persistence::decode(&persistence::encode(&e.scene).unwrap()).unwrap(),
        ..Default::default()
    };
    for e in [&e, &reopened] {
        let shown = e.evaluated(evaluate::Purpose::Final);
        let actual = animation::read(&shown, &key(e, "Out", driven)).unwrap();
        assert!(
            (actual - expected).abs() < 1e-9,
            "{channel} at {v} gives {driven} {actual}, not {expected}"
        );
    }
}

/// A Math that adds nothing, reading A and driving `to`'s `input`.
fn add_zero(to: u32, input: &str) -> Vec<Record> {
    vec![word("operation", "add"), wire("output", to, input)]
}

/// The same as an Expression.
fn just_a(to: u32, input: &str) -> Vec<Record> {
    vec![word("expression", "A\n"), wire("output", to, input)]
}

#[test]
fn a_node_drives_a_rotation_in_degrees() {
    for axis in ["rot.X", "rot.Y", "rot.Z"] {
        let math = add_zero(OUT_TURN, axis);
        let wires = [wire("Number", NODE, "input1")];
        let e = import(&wires, &[], Some(("cmMathBasic", &math)));
        gives(e, ("Number", 90.), (axis, FRAC_PI_2));
    }
    let expression = just_a(OUT_TURN, "rot.Y");
    let wires = [wire("Number", NODE, "inputA")];
    let e = import(&wires, &[], Some(("Expression", &expression)));
    gives(e, ("Number", 90.), ("rot.Y", FRAC_PI_2));
}

#[test]
fn a_node_reads_an_angle_in_degrees() {
    let math = add_zero(OUT_MOVE, "pos.X");
    let expression = just_a(OUT_MOVE, "pos.X");
    for (kind, records, input) in [
        ("cmMathBasic", &math, "input1"),
        ("Expression", &expression, "inputA"),
    ] {
        let e = import(&[wire("Angle", NODE, input)], &[], Some((kind, records)));
        gives(e, ("Angle", FRAC_PI_2), ("pos.X", 90.));
        let e = import(&[], &[wire("rot.Z", NODE, input)], Some((kind, records)));
        gives(e, ("rot.Z", FRAC_PI_2), ("pos.X", 90.));
    }
}

#[test]
fn an_angle_through_a_node_into_a_rotation_keeps_its_size() {
    let math = add_zero(OUT_TURN, "rot.X");
    let from_control = [wire("Angle", NODE, "input1")];
    let e = import(&from_control, &[], Some(("cmMathBasic", &math)));
    gives(e, ("Angle", 0.5), ("rot.X", 0.5));
    let from_rotation = [wire("rot.Y", NODE, "input1")];
    let e = import(&[], &from_rotation, Some(("cmMathBasic", &math)));
    gives(e, ("rot.Y", 0.5), ("rot.X", 0.5));
}

#[test]
fn an_angle_linked_straight_to_a_rotation_passes_unchanged() {
    let e = import(&[wire("Angle", OUT_TURN, "rot.Y")], &[], None);
    gives(e, ("Angle", FRAC_PI_2), ("rot.Y", FRAC_PI_2));
    let e = import(&[], &[wire("rot.X", OUT_TURN, "rot.Y")], None);
    gives(e, ("rot.X", FRAC_PI_2), ("rot.Y", FRAC_PI_2));
}

#[test]
fn a_number_linked_straight_to_a_rotation_is_degrees() {
    let e = import(&[wire("Number", OUT_TURN, "rot.Y")], &[], None);
    gives(e, ("Number", 90.), ("rot.Y", FRAC_PI_2));
}

/// Two wired numbers and no angle: still a Math you can edit.
#[test]
fn a_math_without_angles_stays_a_math() {
    let wires = [
        wire("Number", NODE, "input1"),
        wire("Number", NODE, "input2"),
    ];
    let math = add_zero(OUT_MOVE, "pos.X");
    let e = import(&wires, &[], Some(("cmMathBasic", &math)));
    assert_eq!(e.scene.animation.rig.pieces[0].kind, "mod.math");
    gives(e, ("Number", 2.), ("pos.X", 4.));
}
