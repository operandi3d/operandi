//! Two nodes for one Mesh Stack step (NG-14a, NG-15): its mesh input on
//! one, its mesh output on the other (`meshops/stack_split.rs`).
use operandi_core::stack_level::{self, StackGraph};
use operandi_core::*;

fn line(e: &mut Editor, text: &str) -> Result<Option<String>> {
    command_line::run_line(e, text).expect("headless")
}

fn ok(e: &mut Editor, text: &str) {
    line(e, text).unwrap_or_else(|why| panic!("{text}: {why}"));
}

/// A mesh with a three-step stack; its item.
fn stacked() -> (Editor, u64) {
    let mut e = Editor::default();
    e.scene.new_mesh().unwrap();
    let id = e.scene.items.last().unwrap().id;
    e.scene.selection.item = Some(id);
    for _ in 0..3 {
        e.dispatch(Command::MeshOpCreate("prim.cube.item".into()))
            .unwrap();
    }
    (e, id)
}

fn level(e: &Editor, id: u64) -> StackGraph {
    stack_level::build(e, id).unwrap()
}

fn wires(g: &StackGraph) -> Vec<String> {
    let wires = g.wires.iter();
    wires
        .map(|w| format!("{}.{} > {}.{}", w.from, w.from_port, w.to, w.to_port))
        .collect()
}

fn order(e: &Editor, id: u64) -> Vec<(u64, bool)> {
    let stack = e.scene.item(id).unwrap().mesh_stack.as_ref().unwrap();
    stack.ops.iter().map(|o| (o.id, o.unplugged)).collect()
}

#[test]
fn ng14a_a_step_splits_into_mesh_in_and_mesh_out() {
    let (mut e, id) = stacked();
    let (before, ops) = (level(&e, id), order(&e, id));
    ok(
        &mut e,
        &format!("operandi.graph.splitNode level:stack:{id} node:op:2"),
    );
    let g = level(&e, id);
    let (first, second) = (g.node("op:2").unwrap(), g.node("op:2#2").unwrap());
    assert!(first.input("mesh").is_some() && first.outputs.is_empty());
    assert!(second.output("mesh").is_some() && second.inputs.is_empty());
    assert!(first.label.ends_with(" (1)") && second.label.ends_with(" (2)"));
    assert_eq!(
        wires(&g),
        [
            "base.mesh > op:1.mesh",
            "op:1.mesh > op:2.mesh",
            "op:2#2.mesh > op:3.mesh",
            "op:3.mesh > result.mesh",
        ]
    );
    // Still one step, in the same place.
    assert_eq!(stack_level::chain_steps(&g), [1, 2, 3]);
    assert_eq!(order(&e, id), ops);
    let again = format!("operandi.graph.splitNode level:stack:{id} node:op:2");
    assert!(line(&mut e, &again).unwrap_err().contains("split already"));
    // One undo step; joining gives the same graph, and the number is spent.
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(level(&e, id), before);
    e.dispatch(Command::Redo).unwrap();
    ok(
        &mut e,
        &format!("operandi.graph.joinNode level:stack:{id} node:op:2#2"),
    );
    assert_eq!(level(&e, id), before);
    ok(&mut e, &again);
    assert!(level(&e, id).node("op:2#3").is_some());
}

#[test]
fn ng14a_wires_at_a_split_step_edit_the_stack() {
    let (mut e, id) = stacked();
    ok(
        &mut e,
        &format!("operandi.graph.splitNode level:stack:{id} node:op:2"),
    );
    let at = format!("level:stack:{id}");
    // Out of the second node, past a step: that step comes off the chain.
    ok(
        &mut e,
        &format!("operandi.graph.connect {at} from:op:2#2.mesh to:result.mesh"),
    );
    assert_eq!(stack_level::end_node(&level(&e, id)), "op:2#2");
    e.dispatch(Command::Undo).unwrap();
    // The first node's input pulled: the step is unplugged, both nodes stay.
    ok(
        &mut e,
        &format!("operandi.graph.disconnect {at} to:op:2.mesh"),
    );
    assert_eq!(order(&e, id), [(1, false), (3, false), (2, true)]);
    let g = level(&e, id);
    assert!(g.node("op:2").unwrap().unplugged && g.node("op:2#2").unwrap().unplugged);
    // Wired in again from the second node.
    ok(
        &mut e,
        &format!("operandi.graph.connect {at} from:op:2#2.mesh to:op:3.mesh"),
    );
    assert_eq!(order(&e, id), [(1, false), (2, false), (3, false)]);
    // A node can't feed the step's own other node.
    let own = format!("operandi.graph.connect {at} from:op:2#2.mesh to:op:2.mesh");
    assert!(line(&mut e, &own).unwrap_err().contains("feed itself"));
}

#[test]
fn ng14a_deleting_the_second_node_keeps_the_step() {
    let (mut e, id) = stacked();
    let at = format!("level:stack:{id}");
    ok(
        &mut e,
        &format!("operandi.graph.place {at} nodes:{{op:2,op:3}} along:{{0,210}} across:{{0,0}}"),
    );
    ok(&mut e, &format!("operandi.graph.splitNode {at} node:op:2"));
    // Below the first: the next step is right after it.
    let place = level(&e, id).layout["op:2#2"];
    assert!(place[0] == 0. && place[1] > 0., "{place:?}");
    ok(
        &mut e,
        &format!("operandi.graph.delete {at} nodes:{{op:2#2}}"),
    );
    assert_eq!(order(&e, id).len(), 3);
    assert!(!level(&e, id).layout.contains_key("op:2#3"));
    ok(&mut e, &format!("operandi.graph.splitNode {at} node:op:2"));
    // The first one goes with its step, and the second with it.
    ok(
        &mut e,
        &format!("operandi.graph.delete {at} nodes:{{op:2}}"),
    );
    assert_eq!(order(&e, id), [(1, false), (3, false)]);
    let g = level(&e, id);
    assert!(g.nodes.iter().all(|n| !n.key.starts_with("op:2")));
    assert!(!g.layout.contains_key("op:2#3"));
}

#[test]
fn ng14a_split_steps_are_saved_and_only_steps_split() {
    let (mut e, id) = stacked();
    let at = format!("level:stack:{id}");
    let why = line(&mut e, &format!("operandi.graph.splitNode {at} node:base")).unwrap_err();
    assert!(why.contains("only the steps can"), "{why}");
    ok(&mut e, &format!("operandi.graph.splitNode {at} node:op:1"));
    let saved = persistence::encode(&e.scene).unwrap();
    let scene = persistence::decode(&saved).unwrap();
    let stack = |s: &operandi_core::Scene| s.item(id).unwrap().mesh_stack.clone().unwrap();
    assert_eq!(stack(&scene).step_nodes, stack(&e.scene).step_nodes);
    assert_eq!(stack(&scene).step_nodes[0].out, Some(2));
}
