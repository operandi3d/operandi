//! LXO import: a channel link that doesn't come in is named in the report.
//!
//! Every file is written by this test from the format's layout.
use operandi_core::lxo;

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
const OUT: u32 = 2;
const OUT_MOVE: u32 = 12;
const NODE: u32 = 20;

/// The report's lines, with counts, for a file with “Panel” (a `kind` item
/// with the controls First and Second) wired by `wires`, “Out” with a
/// position, and a Math that drives it.
fn report(kind: &str, wires: &[Record]) -> Vec<(String, usize)> {
    let mut body = Vec::new();
    let mut version = Vec::new();
    long(&mut version, 16);
    long(&mut version, 0);
    text(&mut version, "Test writer");
    chunk(&mut body, b"VRSN", &version);
    chunk(&mut body, b"ENCO", &2_u32.to_be_bytes());
    chunk(&mut body, b"IASS", &[]);
    chunk(&mut body, b"CHNM", &0_u32.to_be_bytes());
    let mut panel = vec![control("First", "float"), control("Second", "float")];
    panel.extend_from_slice(wires);
    item(&mut body, kind, 1, "Panel", &panel);
    item(&mut body, "locator", OUT, "Out", &[]);
    let moved = [word("type", "core"), of(OUT)];
    item(&mut body, "translation", OUT_MOVE, "", &moved);
    let math = [word("operation", "add"), wire("output", OUT_MOVE, "pos.X")];
    item(&mut body, "cmMathBasic", NODE, "", &math);

    let mut file = b"FORM".to_vec();
    long(&mut file, body.len() as u32 + 4);
    file.extend_from_slice(b"LXOB");
    file.extend_from_slice(&body);
    let mut go = |_: &str| true;
    let read = lxo::parse(&file, &mut lxo::Control::new(&mut go)).expect("imports");
    read.report.omissions.into_iter().collect()
}

/// `wires` give one report line, which says `line` and counts them all.
#[track_caller]
fn reported(kind: &str, wires: &[Record], line: &str, count: usize) {
    let lines = report(kind, wires);
    let named: Vec<_> = lines.iter().filter(|(l, _)| l.contains("link")).collect();
    assert!(
        named.len() == 1 && named[0].0.contains(line) && named[0].1 == count,
        "{lines:?}"
    );
}

#[test]
fn links_that_come_in_are_not_reported() {
    let wires = [
        wire("First", NODE, "input1"),
        wire("Second", NODE, "input2"),
    ];
    assert_eq!(report("locator", &wires), []);
    assert_eq!(report("locator", &[wire("First", OUT_MOVE, "pos.Y")]), []);
}

#[test]
fn links_from_an_assemblys_controls_are_reported() {
    let into_node = wire("First", NODE, "input1");
    let into_item = wire("Second", OUT_MOVE, "pos.Y");
    let line = "to or from an assembly's controls";
    reported("assembly", &[into_node, into_item], line, 2);
}

#[test]
fn a_link_into_a_modifiers_switch_is_reported() {
    let wires = [wire("First", NODE, "enable")];
    reported("locator", &wires, "switch a modifier on or off", 1);
}

#[test]
fn a_second_link_into_one_input_is_reported() {
    let wires = [
        wire("First", NODE, "input1"),
        wire("Second", NODE, "input1"),
    ];
    reported("locator", &wires, "second links into one modifier input", 1);
}

#[test]
fn a_world_position_link_between_items_is_reported() {
    let wires = [wire("wposMatrix", OUT, "wposMatrix")];
    reported("locator", &wires, "world position or matrix links", 1);
}

#[test]
fn a_link_from_an_unknown_channel_into_a_modifier_is_reported() {
    let wires = [wire("notAChannel", NODE, "input1")];
    reported("locator", &wires, "a channel Operandi doesn't have", 1);
}
