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
fn ng14a_split_steps_are_saved_and_base_mesh_has_nothing_to_split() {
    let (mut e, id) = stacked();
    let at = format!("level:stack:{id}");
    let why = line(&mut e, &format!("operandi.graph.splitNode {at} node:base")).unwrap_err();
    assert!(why.contains("ports on one side only"), "{why}");
    ok(&mut e, &format!("operandi.graph.splitNode {at} node:op:1"));
    let saved = persistence::encode(&e.scene).unwrap();
    let scene = persistence::decode(&saved).unwrap();
    let stack = |s: &operandi_core::Scene| s.item(id).unwrap().mesh_stack.clone().unwrap();
    assert_eq!(stack(&scene).step_nodes, stack(&e.scene).step_nodes);
    assert_eq!(stack(&scene).step_nodes[0].out, Some(2));
}

/// A Polygon Bevel step with two selection rows and a falloff; the mesh,
/// the step and the keys of the rows, bottom first, then the falloff.
fn with_rows() -> (Editor, u64, u64, [String; 3]) {
    let mut e = Editor::default();
    e.scene.new_mesh().unwrap();
    let id = e.scene.items.last().unwrap().id;
    e.scene.selection.item = Some(id);
    for step in ["prim.cube.item", "poly.bevel.item"] {
        e.dispatch(Command::MeshOpCreate(step.into())).unwrap();
    }
    let op = order(&e, id)[1].0;
    for _ in 0..2 {
        ok(
            &mut e,
            &format!("selop.create type:selbyrange.selop.item item:op:{id}:{op}"),
        );
    }
    ok(
        &mut e,
        &format!("meshop.falloffAdd type:linear op:op:{id}:{op}"),
    );
    let stack = e.scene.item(id).unwrap().mesh_stack.as_ref().unwrap();
    let (rows, falloffs) = (&stack.ops[1].selection, &stack.ops[1].falloffs);
    let keys = [
        stack_level::sel_key(rows[0].item),
        stack_level::sel_key(rows[1].item),
        stack_level::falloff_key(falloffs[0].falloff),
    ];
    (e, id, op, keys)
}

fn steps(e: &Editor, id: u64) -> Vec<mesh_stack::MeshOp> {
    let stack = e.scene.item(id).unwrap().mesh_stack.as_ref().unwrap();
    stack.ops.clone()
}

#[test]
fn ng14a_selection_and_falloff_rows_split_and_join() {
    let (mut e, id, op, [low, top, falloff]) = with_rows();
    let at = format!("level:stack:{id}");
    let (before, ops) = (level(&e, id), steps(&e, id));
    for (key, port) in [(&top, "selection"), (&falloff, "falloff")] {
        ok(&mut e, &format!("operandi.graph.splitNode {at} node:{key}"));
        let g = level(&e, id);
        let (first, second) = (g.node(key).unwrap(), g.second_of(key).unwrap());
        assert!(first.input(port).is_some() && first.outputs.is_empty());
        assert!(second.output(port).is_some() && second.inputs.is_empty());
        assert!(wires(&g).contains(&format!("{key}#2.{port} > op:{op}.{port}")));
    }
    // The row below still comes into the first node.
    assert!(wires(&level(&e, id)).contains(&format!("{low}.selection > {top}.selection")));
    assert_eq!(steps(&e, id), ops, "layout only");
    let saved = persistence::encode(&e.scene).unwrap();
    let scene = persistence::decode(&saved).unwrap();
    assert_eq!(
        scene.item(id).unwrap().mesh_stack,
        e.scene.item(id).unwrap().mesh_stack
    );
    for key in [&top, &falloff] {
        ok(
            &mut e,
            &format!("operandi.graph.joinNode {at} node:{key}#2"),
        );
    }
    assert_eq!(level(&e, id), before);
}

#[test]
fn ng14a_wires_at_a_split_row_edit_the_chain() {
    let (mut e, id, op, [low, top, _]) = with_rows();
    let at = format!("level:stack:{id}");
    ok(&mut e, &format!("operandi.graph.splitNode {at} node:{top}"));
    // Pulling the wire into the first node unlinks the row below it.
    ok(
        &mut e,
        &format!("operandi.graph.disconnect {at} to:{top}.selection"),
    );
    assert_eq!(steps(&e, id)[1].selection.len(), 1);
    e.dispatch(Command::Undo).unwrap();
    // Pulling the second node's wire unlinks the row itself.
    ok(
        &mut e,
        &format!("operandi.graph.disconnect {at} from:{top}#2.selection to:op:{op}.selection"),
    );
    let left: Vec<String> = steps(&e, id)[1]
        .selection
        .iter()
        .map(|r| stack_level::sel_key(r.item))
        .collect();
    assert_eq!(left, [low]);
}

#[test]
fn ng14a_deleting_a_split_rows_nodes() {
    let (mut e, id, _, [_, top, falloff]) = with_rows();
    let at = format!("level:stack:{id}");
    for key in [&top, &falloff] {
        ok(&mut e, &format!("operandi.graph.splitNode {at} node:{key}"));
    }
    // The second alone: the row stays, with one node.
    ok(
        &mut e,
        &format!("operandi.graph.delete {at} nodes:{{{top}#2}}"),
    );
    assert_eq!(steps(&e, id)[1].selection.len(), 2);
    assert!(level(&e, id).second_of(&top).is_none());
    // The first: the row is unlinked and both nodes go, in one undo step.
    let undo = e.history.undo.len();
    ok(
        &mut e,
        &format!("operandi.graph.delete {at} nodes:{{{falloff}}}"),
    );
    assert_eq!(e.history.undo.len(), undo + 1);
    assert!(steps(&e, id)[1].falloffs.is_empty());
    let g = level(&e, id);
    assert!(g.nodes.iter().all(|n| !n.key.starts_with("falloff:")));
    let stack = e.scene.item(id).unwrap().mesh_stack.as_ref().unwrap();
    assert!(stack.step_nodes.iter().all(|s| s.out.is_none()));
}

/// Imported into a scene that has the same ids: split rows, places and
/// elbows follow the new ones.
#[test]
fn ng14a_split_rows_and_places_follow_an_import() {
    let (mut source, id, op, [_, top, falloff]) = with_rows();
    let at = format!("level:stack:{id}");
    ok(
        &mut source,
        &format!("operandi.meshStack.place item:{id} place:{{{top}@-300/200,{falloff}@-300/400}}"),
    );
    for key in [&top, &falloff] {
        ok(
            &mut source,
            &format!("operandi.graph.splitNode {at} node:{key}"),
        );
    }
    let wire = format!("{top}#2|selection>op:{op}|selection");
    ok(
        &mut source,
        &format!("operandi.graph.wireElbows {at} wire:{{{wire}}} points:{{10/20}}"),
    );
    let mut e = source.clone();
    e.dispatch(Command::ImportScene {
        scene: Box::new(source.scene.clone()),
    })
    .unwrap();
    let stacked = e.scene.items.iter().filter(|i| i.mesh_stack.is_some());
    let new = stacked.map(|i| i.id).find(|i| *i != id).unwrap();
    let step = &steps(&e, new)[1];
    let g = level(&e, new);
    let top_new = stack_level::sel_key(step.selection[1].item);
    let falloff_new = stack_level::falloff_key(step.falloffs[0].falloff);
    assert!(top_new != top && falloff_new != falloff);
    let old = level(&source, id);
    for (was, now) in [(&top, &top_new), (&falloff, &falloff_new)] {
        assert!(g.second_of(now).is_some(), "{now}");
        assert_eq!(g.layout[now], old.layout[was]);
        assert_eq!(
            g.layout[&format!("{now}#2")],
            old.layout[&format!("{was}#2")]
        );
    }
    let elbows = |g: &StackGraph| {
        g.wires
            .iter()
            .filter(|w| g.elbows.iter().any(|e| e.wire == w.elbow_key()))
            .count()
    };
    assert_eq!(elbows(&g), 1);
}

/// A duplicated mesh gets its own selection items; its graph looks as the
/// original's does.
#[test]
fn ng14a_a_duplicated_mesh_keeps_its_split_rows() {
    let (mut e, id, _, [_, top, falloff]) = with_rows();
    let at = format!("level:stack:{id}");
    ok(
        &mut e,
        &format!("operandi.meshStack.place item:{id} place:{{{top}@-300/200}}"),
    );
    for key in [&top, &falloff] {
        ok(&mut e, &format!("operandi.graph.splitNode {at} node:{key}"));
    }
    let original = level(&e, id);
    e.scene.select_item(Some(id));
    e.dispatch(Command::DuplicateItem).unwrap();
    let copy = e.scene.selection.item.unwrap();
    assert_ne!(copy, id);
    let top_new = stack_level::sel_key(steps(&e, copy)[1].selection[1].item);
    assert_ne!(top_new, top);
    let g = level(&e, copy);
    assert!(g.second_of(&top_new).is_some());
    assert!(g.second_of(&falloff).is_some(), "the falloff is shared");
    assert_eq!(g.layout[&top_new], original.layout[&top]);
    assert!(!g.layout.contains_key(&top));
    assert_eq!(level(&e, id), original);
}
