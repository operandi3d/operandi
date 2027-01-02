//! Several nodes for one item on the rig level (NG-14a): split, join,
//! delete, wiring and saving.
use operandi_core::rigging::item_nodes;
use operandi_core::*;

fn line(e: &mut Editor, text: &str) -> Result<Option<String>> {
    command_line::run_line(e, text).expect("headless")
}

fn ok(e: &mut Editor, text: &str) {
    if let Err(err) = line(e, text) {
        panic!("{text}: {err}");
    }
}

fn refused(e: &mut Editor, text: &str) -> String {
    let before = e.scene.animation.rig.clone();
    let err = line(e, text).unwrap_err();
    assert_eq!(e.scene.animation.rig, before, "{err}");
    err
}

fn wires(e: &Editor) -> Vec<String> {
    let mut all: Vec<String> = rig_schematic::build(&e.scene)
        .wires
        .iter()
        .map(|w| format!("{}.{} > {}.{}", w.from, w.from_port, w.to, w.to_port))
        .collect();
    all.sort();
    all
}

fn ports(e: &Editor, key: &str) -> (String, Vec<String>, Vec<String>) {
    let s = rig_schematic::build(&e.scene);
    let n = s.nodes.iter().find(|n| n.key == key);
    let n = n.unwrap_or_else(|| panic!("no node {key}"));
    (n.label.clone(), n.inputs.clone(), n.outputs.clone())
}

/// What the rig gives a driven channel.
fn driven(e: &Editor, item: u64, channel: &str) -> Option<f64> {
    let result = rig_eval::evaluate(&e.scene);
    let key = animation::ChannelKey::new(item, channel);
    result
        .driven
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
}

/// Items 1 > 2 > 3 linked in a row, on one page; item 2 is in and out.
fn chain() -> (Editor, [u64; 3], u64) {
    let mut e = Editor::default();
    let mut ids = [0; 3];
    for id in &mut ids {
        e.scene.new_mesh().unwrap();
        *id = e.scene.items.last().unwrap().id;
    }
    let [a, b, c] = ids;
    ok(
        &mut e,
        &format!("operandi.rig.linkAdd driven:{b}:pos.X driver:{a}:pos.X"),
    );
    ok(
        &mut e,
        &format!("operandi.rig.linkAdd driven:{c}:pos.Y driver:{b}:pos.X"),
    );
    ok(
        &mut e,
        &format!(
            "operandi.rig.workspaceAdd name:Page place:{{item:{a}@0/0,item:{b}@300/0,item:{c}@900/0}}"
        ),
    );
    let ws = e.scene.animation.rig.workspaces[0].id;
    (e, ids, ws)
}

#[test]
fn ng14a_split_moves_the_outputs_and_changes_no_result() {
    let (mut e, [a, b, c], _) = chain();
    ok(
        &mut e,
        &format!("operandi.channel.setValues channels:{{{a}:pos.X}} values:2"),
    );
    let before = e.scene.animation.rig.clone();
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    let name = e.scene.item(b).unwrap().name.clone();
    assert_eq!(
        ports(&e, &format!("item:{b}")),
        (format!("{name} (1)"), vec!["pos.X".into()], vec![])
    );
    assert_eq!(
        ports(&e, &format!("item:{b}#2")),
        (format!("{name} (2)"), vec![], vec!["pos.X".into()])
    );
    assert_eq!(
        wires(&e),
        [
            format!("item:{a}.pos.X > item:{b}.pos.X"),
            format!("item:{b}#2.pos.X > item:{c}.pos.Y"),
        ]
    );
    assert_eq!(e.scene.animation.rig.pieces, before.pieces);
    assert_eq!(driven(&e, c, "pos.Y"), Some(2.));
    // Beside the old node, on the page that shows it.
    let w = &e.scene.animation.rig.workspaces[0];
    let at = |k: String| w.nodes.iter().find(|p| p.key == k).unwrap();
    let (old, new) = (at(format!("item:{b}")), at(format!("item:{b}#2")));
    assert_eq!((old.x, old.y, new.y), (300., 0., 0.));
    assert!(new.x > old.x);
    // One undo step.
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(e.scene.animation.rig, before);
}

#[test]
fn ng14a_a_split_node_goes_below_when_the_next_node_is_close() {
    let (mut e, [_, b, c], ws) = chain();
    ok(
        &mut e,
        &format!("operandi.rig.schematicPlace workspace:{ws} place:item:{c}@500/0"),
    );
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    let w = &e.scene.animation.rig.workspaces[0];
    let key = format!("item:{b}#2");
    let new = w.nodes.iter().find(|p| p.key == key).unwrap();
    // Not past the node it feeds, so its wire still runs forward.
    assert_eq!(new.x, 300.);
    assert!(new.y > 0.);
}

#[test]
fn ng14a_join_gives_everything_back() {
    let (mut e, [_, b, _], _) = chain();
    let (before, nodes) = (wires(&e), e.scene.animation.rig.workspaces.clone());
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    ok(&mut e, &format!("operandi.graph.joinNode node:item:{b}#2"));
    assert_eq!(wires(&e), before);
    assert_eq!(e.scene.animation.rig.workspaces, nodes);
    let (label, ..) = ports(&e, &format!("item:{b}"));
    assert_eq!(label, e.scene.item(b).unwrap().name);
    // A number is never used again (NG-13).
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    assert!(item_nodes::exists(&e.scene, b, 3));
    assert!(!item_nodes::exists(&e.scene, b, 2));
    ok(&mut e, &format!("operandi.graph.joinNode node:item:{b}"));
    assert_eq!(wires(&e), before);
}

#[test]
fn ng14a_refusals_say_why() {
    let (mut e, [a, b, _], _) = chain();
    let err = refused(&mut e, &format!("operandi.graph.splitNode node:item:{a}"));
    assert!(err.contains("one side only"), "{err}");
    let err = refused(&mut e, &format!("operandi.graph.joinNode node:item:{b}"));
    assert!(err.contains("one node only"), "{err}");
    refused(&mut e, &format!("operandi.graph.splitNode node:item:{b}#2"));
    refused(&mut e, "operandi.graph.splitNode node:piece:1");
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    refused(&mut e, &format!("operandi.graph.removeNode node:item:{b}"));
    // One driver per channel: an input on one of the item's nodes only.
    for text in [
        format!("operandi.graph.map node:item:{b}#2 channel:pos.X as:input"),
        format!("operandi.graph.connect from:item:{a}.pos.Z to:item:{b}#2.pos.X"),
    ] {
        let err = refused(&mut e, &text);
        assert!(
            err.contains("already an input on") && err.contains("(1)"),
            "{err}"
        );
    }
    refused(
        &mut e,
        &format!("operandi.rig.linkAdd driven:{b}#7:pos.Z driver:{a}:pos.X"),
    );
}

#[test]
fn ng14a_a_wire_stays_on_the_node_it_was_drawn_at() {
    let (mut e, [a, b, c], ws) = chain();
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    // The same output on both nodes, each with its own wire.
    ok(
        &mut e,
        &format!("operandi.graph.map node:item:{b} channel:pos.X as:output"),
    );
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{b}.pos.X to:item:{c}.rot.X"),
    );
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{b}#2.pos.X to:item:{c}.rot.Y"),
    );
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{a}.pos.Y to:item:{b}#2.scl.X"),
    );
    let all = wires(&e);
    for w in [
        format!("item:{b}.pos.X > item:{c}.rot.X"),
        format!("item:{b}#2.pos.X > item:{c}.rot.Y"),
        format!("item:{a}.pos.Y > item:{b}#2.scl.X"),
    ] {
        assert!(all.contains(&w), "{w} in {all:?}");
    }
    // Drawn again from the other node, it moves there.
    ok(
        &mut e,
        &format!("operandi.graph.disconnect to:item:{c}.rot.Y"),
    );
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{b}.pos.X to:item:{c}.rot.Y"),
    );
    assert!(wires(&e).contains(&format!("item:{b}.pos.X > item:{c}.rot.Y")));
    // A modifier's ends too.
    ok(&mut e, "operandi.graph.add kind:math");
    let piece = e.scene.animation.rig.pieces.last().unwrap().id;
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{b}#2.pos.X to:piece:{piece}.A"),
    );
    ok(
        &mut e,
        &format!("operandi.graph.connect from:piece:{piece}.out to:item:{b}#2.rot.Z"),
    );
    let all = wires(&e);
    assert!(
        all.contains(&format!("item:{b}#2.pos.X > piece:{piece}.A")),
        "{all:?}"
    );
    assert!(
        all.contains(&format!("piece:{piece}.out > item:{b}#2.rot.Z")),
        "{all:?}"
    );
    // Delete takes the later node with its wires; the first one stays.
    ok(
        &mut e,
        &format!("operandi.graph.delete page:{ws} nodes:{{item:{b}#2}}"),
    );
    let all = wires(&e);
    assert!(!all.iter().any(|w| w.contains('#')), "{all:?}");
    assert!(
        all.contains(&format!("item:{a}.pos.X > item:{b}.pos.X")),
        "{all:?}"
    );
    assert!(!all.iter().any(|w| w.contains("pos.Y")
        && w.contains("> ")
        && w.ends_with(&format!("item:{c}.pos.Y"))));
    assert!(e.scene.item(b).is_some() && !item_nodes::exists(&e.scene, b, 2));
    assert!(
        !e.scene.animation.rig.workspaces[0]
            .nodes
            .iter()
            .any(|n| n.key.contains('#'))
    );
}

#[test]
fn ng14a_whole_vectors_split_and_rename() {
    let (mut e, [a, b, c], _) = chain();
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{a}.rot to:item:{b}.rot"),
    );
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{b}.rot to:item:{c}.rot"),
    );
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    let all = wires(&e);
    assert!(
        all.contains(&format!("item:{a}.rot > item:{b}.rot")),
        "{all:?}"
    );
    assert!(
        all.contains(&format!("item:{b}#2.rot > item:{c}.rot")),
        "{all:?}"
    );
    // Drawn whole at a later node: one port, not one per part.
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{a}.scl to:item:{b}#2.scl"),
    );
    assert_eq!(ports(&e, &format!("item:{b}#2")).1, ["scl"]);
}

#[test]
fn ng14a_saves_opens_and_marks_the_file() {
    let (mut e, [_, b, _], _) = chain();
    let version = |bytes: &[u8]| {
        let saved: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        saved["version"].as_u64().unwrap()
    };
    let feature = scene_features::version_of("item_nodes").expect("a feature");
    assert!(version(&persistence::encode(&e.scene).unwrap()) < u64::from(feature));
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    let bytes = persistence::encode(&e.scene).unwrap();
    assert_eq!(version(&bytes), u64::from(feature));
    let back = persistence::decode(&bytes).unwrap();
    assert_eq!(
        back.animation.rig.item_nodes,
        e.scene.animation.rig.item_nodes
    );
    assert_eq!(rig_schematic::build(&back), rig_schematic::build(&e.scene));
}

#[test]
fn ng14a_groups_and_user_channels_follow() {
    let (mut e, [a, b, c], _) = chain();
    ok(
        &mut e,
        &format!("operandi.graph.group nodes:item:{b},item:{c} name:Arm"),
    );
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{b}"));
    let g = &e.scene.animation.rig.graph_groups[0];
    assert!(
        g.members.contains(&format!("item:{b}#2")),
        "{:?}",
        g.members
    );
    ok(
        &mut e,
        &format!("operandi.rig.userChannelAdd item:{b} name:bend type:float"),
    );
    ok(
        &mut e,
        &format!("operandi.graph.connect from:item:{a}.pos.Z to:item:{b}#2.bend"),
    );
    ok(
        &mut e,
        &format!("operandi.rig.userChannelEdit item:{b} name:bend rename:lean"),
    );
    let w = format!("item:{a}.pos.Z > item:{b}#2.lean");
    assert!(wires(&e).contains(&w), "{:?}", wires(&e));
}

/// Imported into a scene that has the same ids: the later nodes, their
/// wires and the mapped channels come along.
#[test]
fn ng14a_an_imported_rig_keeps_its_split_nodes() {
    let (mut source, [a, b, c], _) = chain();
    ok(
        &mut source,
        &format!("operandi.graph.splitNode node:item:{b}"),
    );
    ok(
        &mut source,
        &format!("operandi.graph.map node:item:{a} channel:rot.Z as:output"),
    );
    ok(
        &mut source,
        &format!("operandi.graph.map node:item:{b}#2 channel:scl.Y as:output"),
    );
    let mut e = source.clone();
    let count = source.scene.items.len();
    e.dispatch(Command::ImportScene {
        scene: Box::new(source.scene.clone()),
    })
    .unwrap();
    let new: Vec<u64> = e.scene.items[count..].iter().map(|i| i.id).collect();
    let [x, y, z] = new[..] else {
        panic!("{new:?}")
    };
    assert!(![a, b, c].contains(&x));
    let all = wires(&e);
    for w in [
        format!("item:{a}.pos.X > item:{b}.pos.X"),
        format!("item:{b}#2.pos.X > item:{c}.pos.Y"),
        format!("item:{x}.pos.X > item:{y}.pos.X"),
        format!("item:{y}#2.pos.X > item:{z}.pos.Y"),
    ] {
        assert!(all.contains(&w), "{w} in {all:?}");
    }
    assert_eq!(all.len(), 4);
    assert!(ports(&e, &format!("item:{x}")).2.contains(&"rot.Z".into()));
    assert!(
        ports(&e, &format!("item:{y}#2"))
            .2
            .contains(&"scl.Y".into())
    );
    // A later split never gives a number twice.
    ok(&mut e, &format!("operandi.graph.joinNode node:item:{y}#2"));
    ok(&mut e, &format!("operandi.graph.splitNode node:item:{y}"));
    assert!(item_nodes::exists(&e.scene, y, 3));
}
