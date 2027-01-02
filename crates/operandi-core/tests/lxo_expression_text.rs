//! LXO import of Expression formulas whose words mean something else here.
//!
//! In an LXO scene `mod(a, b)` keeps the sign of `a`. Operandi's own `mod`
//! takes the sign of `b`, and its `fmod` keeps the sign of `a`. `log` is the
//! natural logarithm in the file and base 10 here.
//!
//! Every file is written by this test from the format's layout: two number
//! controls on a locator feed one Expression, which drives the X position
//! of another locator.
use operandi_core::{Editor, animation, evaluate, lxo, persistence};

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

fn number_control(name: &str) -> Record {
    record(b"UCHN", |d| {
        text(d, name);
        text(d, "float");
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

/// Controls A and B on “Controls” -> an Expression -> “Result”'s X.
fn scene_file(formula: &str) -> Vec<u8> {
    let mut body = Vec::new();
    let (mut version, mut names) = (Vec::new(), Vec::new());
    long(&mut version, 16);
    long(&mut version, 0);
    text(&mut version, "Test writer");
    long(&mut names, 0);
    chunk(&mut body, b"VRSN", &version);
    chunk(&mut body, b"ENCO", &2_u32.to_be_bytes());
    chunk(&mut body, b"IASS", &[]);
    chunk(&mut body, b"CHNM", &names);
    let controls = [
        number_control("A"),
        number_control("B"),
        wire("A", 3, "inputA"),
        wire("B", 3, "inputB"),
    ];
    item(&mut body, "locator", 1, "Controls", &controls);
    item(&mut body, "locator", 2, "Result", &[]);
    let expression = [word("expression", formula), wire("output", 4, "pos.X")];
    item(&mut body, "Expression", 3, "Formula", &expression);
    let of_result = record(b"LINK", |d| {
        text(d, "xfrmCore");
        long(d, 2);
        long(d, 0);
    });
    let position = [word("type", "core"), of_result];
    item(&mut body, "translation", 4, "", &position);
    let mut action = Vec::new();
    text(&mut action, "setup");
    text(&mut action, "setup");
    long(&mut action, 2);
    chunk(&mut body, b"ACTN", &action);

    let mut file = b"FORM".to_vec();
    long(&mut file, body.len() as u32 + 4);
    file.extend_from_slice(b"LXOB");
    file.extend_from_slice(&body);
    file
}

fn import(formula: &str) -> Editor {
    let mut go = |_: &str| true;
    let file = scene_file(formula);
    let read = lxo::parse(&file, &mut lxo::Control::new(&mut go)).expect("imports");
    let left = &read.report.omissions;
    assert!(left.is_empty(), "{left:?}");
    Editor {
        scene: read.scene,
        ..Default::default()
    }
}

fn channel(e: &Editor, name: &str, channel: &str) -> animation::ChannelKey {
    let mut items = e.scene.items.iter();
    let item = items.find(|i| i.name == name).expect("imported");
    animation::ChannelKey::new(item.id, channel)
}

/// “Result”'s X with the two controls at `a` and `b`.
fn result(e: &mut Editor, a: f64, b: f64) -> f64 {
    for (name, v) in [("A", a), ("B", b)] {
        let key = channel(e, "Controls", name);
        animation::write(&mut e.scene, &key, v).unwrap();
    }
    let shown = e.evaluated(evaluate::Purpose::Final);
    animation::read(&shown, &channel(e, "Result", "pos.X")).unwrap()
}

/// The remainder keeps the sign of the number divided, as in the scene the
/// file came from.
#[test]
fn an_imported_remainder_keeps_the_sign_of_what_is_divided() {
    let mut e = import("mod(A, B)");
    let cases = [
        // (A, B, expected)
        (8., 3., 2.),
        (-8., 3., -2.),
        (8., -3., 2.),
        (-8., -3., -2.),
        (-6., 3., 0.),
        (0., -3., 0.),
        (7.5, 2., 1.5),
        (-7.5, 2., -1.5),
        (7.5, -2., 1.5),
        (-0.75, 0.5, -0.25),
        (1., 0.3, 0.1),
        (-2., 5., -2.),
    ];
    check(&mut e, "mod", &cases);
    // The formula is saved with the scene, in Operandi's words.
    let saved = persistence::encode(&e.scene).unwrap();
    let mut reopened = Editor {
        scene: persistence::decode(&saved).unwrap(),
        ..Default::default()
    };
    check(&mut reopened, "mod after reopening", &cases);
}

/// The sign is kept inside a longer formula, and `floor` goes down for a
/// negative number (PL-B8 B8-16, SG-10).
#[test]
fn a_remainder_in_a_longer_formula_keeps_its_sign() {
    let mut e = import("mod(A, 3) + floor(B)");
    check(&mut e, "B8-16", &[(-7., -2.5, -4.)]);
    let mut e = import("mod(floor(-2.5)*2,4)");
    check(&mut e, "SG-10", &[(0., 0., -2.)]);
}

/// A remainder by 0 is not a number, as in the file (PL-B8, handoff 1.7).
/// The channel it drives gets 0, as from any formula with no answer
/// (Operandi's rule, RNB-23).
#[test]
fn a_remainder_by_zero_is_not_a_number() {
    let mut e = import("mod(A, 6 * B) < 2 || mod(A, 6 * B) >= 2");
    check(
        &mut e,
        "mod on either side of 2",
        &[(8., 0., 0.), (0., 0., 0.), (8., 1., 1.), (7., 1., 1.)],
    );
    let mut e = import("mod(A, B) == mod(A, B)");
    check(&mut e, "mod == mod", &[(8., 0., 0.), (8., 5., 1.)]);
    let mut e = import("mod(A, B)");
    let position = channel(&e, "Result", "pos.X");
    animation::write(&mut e.scene, &position, 5.).unwrap();
    check(&mut e, "mod", &[(8., 0., 0.), (-8., 0., 0.)]);
    let mut e = import("3 * A / (B + B)");
    check(&mut e, "/", &[(8., 0., 0.), (0., 0., 0.), (8., -2., -6.)]);
}

/// Only an imported formula is translated; `mod` and `log` typed in
/// Operandi keep Operandi's meaning.
#[test]
fn operandis_own_functions_do_not_change() {
    let own = |formula: &str| {
        let parsed = operandi_core::rig_expression::Expr::parse(formula).unwrap();
        parsed.eval(&|_| None)
    };
    assert_eq!(own("mod(-8, 3)"), 1.);
    assert_eq!(own("mod(8, -3)"), -1.);
    assert!((own("log(100)") - 2.).abs() < 1e-12);
}

#[test]
fn an_imported_logarithm_is_the_natural_one() {
    let mut e = import("log(A) + log10(B)");
    check(
        &mut e,
        "log + log10",
        &[(1., 100., 2.), (20., 1., 20_f64.ln())],
    );
}

/// Each case is A, B and the expected result.
fn check(e: &mut Editor, what: &str, cases: &[(f64, f64, f64)]) {
    let mut wrong = Vec::new();
    for &(a, b, expected) in cases {
        let actual = result(e, a, b);
        if (actual - expected).abs() > 1e-9 {
            wrong.push(format!(
                "{what}({a}, {b}): expected {expected}, actual {actual}"
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
