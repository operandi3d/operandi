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
/// In [`import_with_pivot`]'s files.
const OUT_PIVOT_TURN: u32 = 14;

/// “Panel” with a number and an angle to set and a rotation of its own, and
/// “Out” with a position, a rotation and controls to drive. `from_panel` and
/// `from_turn` are the wires out of Panel's controls and its rotation;
/// `node` is a modifier's type and what it holds.
fn import(from_panel: &[Record], from_turn: &[Record], node: Option<(&str, &[Record])>) -> Editor {
    read(from_panel, from_turn, node, &[])
}

/// [`import`], with a turned pivot on “Out”.
fn import_with_pivot(from_panel: &[Record], node: Option<(&str, &[Record])>) -> Editor {
    let inverse = 15;
    let undo = [word("type", "inv"), of(2)];
    let local = record(b"LINK", |d| {
        text(d, "xfrmLocal");
        long(d, inverse);
        long(d, 0);
    });
    let turn = [word("type", "sys"), of(2), local];
    let pivot = [
        ("transform", inverse, &undo[..]),
        ("rotation", OUT_PIVOT_TURN, &turn[..]),
    ];
    read(from_panel, &[], node, &pivot)
}

fn read(
    from_panel: &[Record],
    from_turn: &[Record],
    node: Option<(&str, &[Record])>,
    more: &[(&str, u32, &[Record])],
) -> Editor {
    let mut body = Vec::new();
    let mut version = Vec::new();
    long(&mut version, 16);
    long(&mut version, 0);
    text(&mut version, "Test writer");
    chunk(&mut body, b"VRSN", &version);
    chunk(&mut body, b"ENCO", &2_u32.to_be_bytes());
    chunk(&mut body, b"IASS", &[]);
    chunk(&mut body, b"CHNM", &0_u32.to_be_bytes());
    let mut panel = vec![
        control("Number", "float"),
        control("Angle", "angle"),
        control("Distance", "distance"),
        control("Percent", "percent"),
    ];
    panel.extend_from_slice(from_panel);
    item(&mut body, "locator", PANEL, "Panel", &panel);
    let driven = [
        control("Plain", "float"),
        control("Length", "distance"),
        control("Share", "percent"),
        control("Turn", "angle"),
    ];
    item(&mut body, "locator", 2, "Out", &driven);
    let mut turn = vec![word("type", "core"), of(PANEL)];
    turn.extend_from_slice(from_turn);
    item(&mut body, "rotation", 11, "", &turn);
    let out = [word("type", "core"), of(2)];
    item(&mut body, "translation", OUT_MOVE, "", &out);
    item(&mut body, "rotation", OUT_TURN, "", &out);
    for (kind, id, records) in more {
        item(&mut body, kind, *id, kind, records);
    }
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
fn gives(e: Editor, from: (&str, f64), to: (&str, f64)) {
    item_gets(e, from, "Out", to);
}

fn item_gets(
    mut e: Editor,
    (channel, v): (&str, f64),
    item: &str,
    (driven, expected): (&str, f64),
) {
    let set = key(&e, "Panel", channel);
    animation::write(&mut e.scene, &set, v).unwrap();
    let reopened = Editor {
        scene: persistence::decode(&persistence::encode(&e.scene).unwrap()).unwrap(),
        ..Default::default()
    };
    for e in [&e, &reopened] {
        let shown = e.evaluated(evaluate::Purpose::Final);
        let actual = animation::read(&shown, &key(e, item, driven)).unwrap();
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

#[test]
fn a_pivots_rotation_is_driven_in_degrees() {
    let wires = [wire("Number", OUT_PIVOT_TURN, "rot.X")];
    let e = import_with_pivot(&wires, None);
    gives(e, ("Number", 90.), ("pivot.rot.X", FRAC_PI_2));
    let wires = [wire("Number", NODE, "input1")];
    let math = add_zero(OUT_PIVOT_TURN, "rot.X");
    let e = import_with_pivot(&wires, Some(("cmMathBasic", &math)));
    gives(e, ("Number", 90.), ("pivot.rot.X", FRAC_PI_2));
}

/// Every way from `from` to “Out”'s control `to`: linked straight, through
/// a Math and through an Expression.
fn every_way(from: (&str, f64), to: (&str, f64)) {
    gives(import(&[wire(from.0, 2, to.0)], &[], None), from, to);
    let math = add_zero(2, to.0);
    let wires = [wire(from.0, NODE, "input1")];
    gives(import(&wires, &[], Some(("cmMathBasic", &math))), from, to);
    let expression = just_a(2, to.0);
    let wires = [wire(from.0, NODE, "inputA")];
    let e = import(&wires, &[], Some(("Expression", &expression)));
    gives(e, from, to);
}

/// Distances go over in metres and percentages as fractions, so neither is
/// converted.
#[test]
fn distances_and_percentages_are_not_converted() {
    every_way(("Distance", 1.5), ("Plain", 1.5));
    every_way(("Distance", 1.5), ("Length", 1.5));
    every_way(("Number", 1.5), ("Length", 1.5));
    every_way(("Percent", 0.5), ("Plain", 0.5));
    every_way(("Percent", 0.5), ("Share", 0.5));
    every_way(("Number", 0.5), ("Share", 0.5));
}

/// Between an angle and any other kind there is one conversion.
#[test]
fn an_angle_and_any_other_kind_convert_once() {
    every_way(("Angle", FRAC_PI_2), ("Plain", 90.));
    every_way(("Angle", FRAC_PI_2), ("Length", 90.));
    every_way(("Number", 90.), ("Turn", FRAC_PI_2));
    every_way(("Distance", 1.5), ("Turn", 1.5_f64.to_radians()));
    every_way(("Percent", 0.5), ("Turn", 0.5_f64.to_radians()));
    every_way(("Angle", 0.5), ("Turn", 0.5));
}

const LIGHT: u32 = 30;

/// [`read`], with a light whose own wires are `from_light`.
fn light(
    wires: &[Record],
    from_light: &[Record],
    node: Option<(&str, &[Record])>,
    kind: &str,
) -> Editor {
    read(wires, &[], node, &[(kind, LIGHT, from_light)])
}

/// A light's angles, driven and read, straight and through a node.
#[test]
fn a_lights_angles_go_over_in_degrees() {
    for (kind, channel, here) in [
        ("spotLight", "cone", "coneAngle"),
        ("spotLight", "edge", "softEdge"),
        ("sunLight", "spread", "spread"),
    ] {
        let to = (here, 30_f64.to_radians());
        let e = light(&[wire("Number", LIGHT, channel)], &[], None, kind);
        item_gets(e, ("Number", 30.), kind, to);
        let math = add_zero(LIGHT, channel);
        let wires = [wire("Number", NODE, "input1")];
        let e = light(&wires, &[], Some(("cmMathBasic", &math)), kind);
        item_gets(e, ("Number", 30.), kind, to);
        let e = light(&[wire("Angle", LIGHT, channel)], &[], None, kind);
        item_gets(e, ("Angle", 0.5), kind, (here, 0.5));
        // Panel's Number drives the light, which drives Out.
        let on = [wire(channel, OUT_MOVE, "pos.X")];
        let e = light(&[wire("Number", LIGHT, channel)], &on, None, kind);
        gives(e, ("Number", 30.), ("pos.X", 30.));
    }
}

/// Trigonometry works in radians there and here, so an angle that arrives
/// in degrees isn't turned back for it, and a result isn't either.
#[test]
fn trigonometry_in_a_formula_stays_in_radians() {
    for (formula, from, to) in [
        ("sin(A)", ("Angle", FRAC_PI_2), ("Plain", 90_f64.sin())),
        (
            "atan(A)",
            ("Number", 1.),
            ("Turn", 1_f64.atan().to_radians()),
        ),
    ] {
        let records = [word("expression", formula), wire("output", 2, to.0)];
        let wires = [wire(from.0, NODE, "inputA")];
        gives(
            import(&wires, &[], Some(("Expression", &records))),
            from,
            to,
        );
    }
}

/// Division by 0 gives an angle of 0, as main's rig rule says (RNB-20),
/// also where the Math comes in as an Expression.
#[test]
fn a_division_by_zero_gives_an_angle_of_zero() {
    let math = [word("operation", "div"), wire("output", OUT_TURN, "rot.X")];
    let wires = [
        wire("Number", NODE, "input1"),
        wire("Distance", NODE, "input2"),
    ];
    let e = import(&wires, &[], Some(("cmMathBasic", &math)));
    gives(e, ("Number", 90.), ("rot.X", 0.));
}

/// A Math divides by nothing smaller than this (RNB-20).
const DIVISOR_ZERO: f64 = 1e-12;

/// A Math, “Distance” / `divisor`, driving `to`. “Distance” is 100 times
/// the limit, so a divisor at the limit would give 100.
fn divide_by(divisor: &str, to: (u32, &str)) -> Editor {
    let math = [word("operation", "div"), wire("output", to.0, to.1)];
    let wires = [
        wire("Distance", NODE, "input1"),
        wire(divisor, NODE, "input2"),
    ];
    let mut e = import(&wires, &[], Some(("cmMathBasic", &math)));
    let distance = key(&e, "Panel", "Distance");
    animation::write(&mut e.scene, &distance, 100. * DIVISOR_ZERO).unwrap();
    e
}

/// Divisors around the limit, in both signs, and what they give.
fn around_the_limit() -> Vec<(f64, f64)> {
    let sizes = [
        (0., 0.),
        (0.5, 0.),
        (1., 0.),
        (1.001, 100. / 1.001),
        (2., 50.),
    ];
    let both = sizes.iter().flat_map(|&(b, v)| [(b, v), (-b, -v)]);
    both.map(|(b, v)| (b * DIVISOR_ZERO, v)).collect()
}

/// A Math that converts is an Expression here, and still takes a tiny
/// divisor as 0, like the Math that needs no conversion.
#[test]
fn a_tiny_divisor_counts_as_zero_with_and_without_an_angle() {
    for (divisor, quotient) in around_the_limit() {
        let plain = divide_by("Number", (OUT_MOVE, "pos.X"));
        assert_eq!(plain.scene.animation.rig.pieces[0].kind, "mod.math");
        gives(plain, ("Number", divisor), ("pos.X", quotient));

        let turned = divide_by("Number", (OUT_TURN, "rot.X"));
        assert_eq!(turned.scene.animation.rig.pieces[0].kind, "mod.expression");
        let turn = quotient.to_radians();
        gives(turned, ("Number", divisor), ("rot.X", turn));
    }
}

/// The Math reads an angle in degrees, so the limit is in degrees too.
#[test]
fn a_tiny_angle_as_divisor_is_compared_in_degrees() {
    // Away from the limit itself, which the conversion can round across.
    for (divisor, quotient) in around_the_limit() {
        if divisor.abs() != DIVISOR_ZERO {
            let e = divide_by("Angle", (OUT_MOVE, "pos.X"));
            gives(e, ("Angle", divisor.to_radians()), ("pos.X", quotient));
        }
    }
}

/// Only a Math has this rule. A formula that divides is left as written.
#[test]
fn an_expression_that_divides_is_left_as_written() {
    let node = [
        word("expression", "A / B"),
        wire("output", OUT_MOVE, "pos.X"),
    ];
    let wires = [
        wire("Number", NODE, "inputA"),
        wire("Distance", NODE, "inputB"),
    ];
    let mut e = import(&wires, &[], Some(("Expression", &node)));
    assert_eq!(e.scene.animation.rig.pieces[0].names["expr"], "A / B");
    let distance = key(&e, "Panel", "Distance");
    animation::write(&mut e.scene, &distance, DIVISOR_ZERO).unwrap();
    gives(e, ("Number", 2. * DIVISOR_ZERO), ("pos.X", 2.));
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
