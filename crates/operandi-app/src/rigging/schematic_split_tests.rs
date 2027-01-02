//! Splitting an item's node on a rig page (NG-14a), through the real panel:
//! the right-click menu, selecting, and deleting the new node.
use super::schematic_canvas_tests::{Rig, button, key};
use eframe::egui::epaint::Shape;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2};
use operandi_core::rig_schematic;

fn run(rig: &mut Rig, line: &str) {
    rig.s.a.execute(line);
    let ok = rig.s.a.history.log.records.back().is_some_and(|r| r.ok);
    assert!(ok, "{line}: {}", rig.s.a.status);
}

/// The middle of the text `label`, when it is drawn.
fn text(rig: &mut Rig, label: &str) -> Option<Pos2> {
    let (shapes, _) = rig.frame(vec![]);
    shapes.iter().rev().find_map(|s| match s {
        Shape::Text(t) if t.galley.text() == label => {
            Some(t.galley.rect.translate(t.pos.to_vec2()).center())
        }
        _ => None,
    })
}

/// Right-clicks node `key` and picks `entry`; the lines it ran.
fn pick(rig: &mut Rig, key: &str, entry: &str) -> Vec<String> {
    let at = rig.on_node(key);
    for down in [true, false] {
        let press = button(at, PointerButton::Secondary, down, Modifiers::NONE);
        rig.frame(vec![Event::PointerMoved(at), press]);
    }
    let at = text(rig, entry).unwrap_or_else(|| panic!("no {entry}"));
    let mut lines = rig.click_at(at);
    lines.extend(rig.frame(vec![]).1);
    lines
}

/// The third item drives another channel: its node has both sides.
fn both_sides() -> (Rig, String) {
    let mut rig = Rig::new();
    let (b, c) = (rig.s.ids[1], rig.s.ids[2]);
    run(
        &mut rig,
        &format!("operandi.rig.linkAdd driven:{b}:pos.Y driver:{c}:rot.Y"),
    );
    let ws = rig.s.a.editor.scene.animation.rig.workspaces[0].id;
    run(
        &mut rig,
        &format!("operandi.rig.schematicPlace workspace:{ws} place:item:{b}@1100/0"),
    );
    let node = rig.item(2);
    (rig, node)
}

fn from(rig: &Rig, port: &str) -> Vec<String> {
    let model = rig_schematic::build(&rig.s.a.editor.scene);
    let wires = model.wires.iter().filter(|w| w.from_port == port);
    wires.map(|w| w.from.clone()).collect()
}

#[test]
fn ng14a_split_and_join_from_the_right_click_menu() {
    let (mut rig, node) = both_sides();
    let steps = rig.s.a.editor.history.undo.len();
    let lines = pick(&mut rig, &node, "Split Node");
    assert_eq!(lines, [format!("operandi.graph.splitNode node:{node}")]);
    assert_eq!(rig.s.a.editor.history.undo.len(), steps + 1);
    let second = format!("{node}#2");
    assert_eq!(from(&rig, "rot.Y"), std::slice::from_ref(&second));
    assert!(rig.node_screen(&second).is_some(), "drawn on the page");
    let lines = pick(&mut rig, &second, "Join Nodes");
    assert_eq!(lines, [format!("operandi.graph.joinNode node:{second}")]);
    assert_eq!(from(&rig, "rot.Y"), [node]);
}

#[test]
fn ng14a_a_later_node_selects_its_item_and_deletes_alone() {
    let (mut rig, node) = both_sides();
    run(&mut rig, &format!("operandi.graph.splitNode node:{node}"));
    let second = format!("{node}#2");
    let at = rig.on_node(&second);
    rig.click_at(at);
    let picked = &rig.s.a.schematic.selected_nodes;
    assert_eq!(picked.iter().collect::<Vec<_>>(), [&second]);
    let item = rig.s.ids[2];
    assert_eq!(rig.s.a.editor.scene.selected_items(), [item]);
    let lines = rig.frame(vec![key(Key::Delete)]).1;
    let remove = format!("operandi.graph.removeNode node:{second}");
    assert!(lines.iter().any(|l| l.contains(&remove)), "{lines:?}");
    let scene = &rig.s.a.editor.scene;
    assert!(scene.item(item).is_some());
    let w = &scene.animation.rig.workspaces[0];
    assert!(w.nodes.iter().any(|n| n.key == node));
    assert!(!w.nodes.iter().any(|n| n.key == second));
    assert!(from(&rig, "rot.Y").is_empty(), "its wire went with it");
}

/// The level's wires, as `from > to`.
fn stack_wires(app: &crate::Operandi, id: u64) -> Vec<String> {
    let g = operandi_core::stack_level::build(&app.editor, id).unwrap();
    let wires = g.wires.iter().map(|w| format!("{} > {}", w.from, w.to));
    wires.collect()
}

#[test]
fn ng14a_a_split_mesh_stack_step_works_as_one_step() {
    use super::stack_canvas_tests::{event, ops, port, stacked};
    use crate::node_canvas::events::{CanvasEvent, WireDrop};
    use crate::node_canvas::geometry::Hits;
    use crate::node_canvas::model::{BoxId, Side};
    let (mut app, id, steps) = stacked(3);
    app.execute(&format!("operandi.graph.openLevel level:stack:{id}"));
    app.execute(&format!(
        "operandi.graph.splitNode level:stack:{id} node:op:2"
    ));
    let g = operandi_core::stack_level::build(&app.editor, id).unwrap();
    let places = super::stack_canvas::places(&g);
    let at = |key: &str| places[g.nodes.iter().position(|n| n.key == key).unwrap()];
    // Along the chain: in, out, then the next step.
    assert!(at("op:2").x < at("op:2#2").x && at("op:2#2").x < at("op:3").x);
    // A click on the second node picks the step's row.
    let hits = Hits {
        node: Some(BoxId::new("op:2#2")),
        ..Hits::default()
    };
    event(&mut app, id, CanvasEvent::Clicked(hits));
    assert_eq!(app.stack_selected_row(id).as_deref(), Some("op:2"));
    // Turned off from either node, as one step.
    let both = ["op:2", "op:2#2"].map(str::to_owned).into();
    let lines = super::stack_menu::enable_lines(&g, &both, g.node("op:2#2").unwrap());
    assert_eq!(
        lines,
        [format!("deformer.enable deformer:op:{id}:2 enable:false")]
    );
    // Its mesh wired to the stack's output ends the stack there.
    let drop = CanvasEvent::WireDropped {
        from: port("op:2#2", Side::Output),
        lifted: None,
        drop: WireDrop::Compatible {
            to: super::stack_end_port::end_port(),
        },
    };
    event(&mut app, id, drop);
    assert!(
        stack_wires(&app, id).contains(&"op:2#2 > result".to_owned()),
        "{}",
        app.status
    );
    // Delete on the second node alone keeps the step.
    app.schematic.stack.shell.selected = [String::from("op:2#2")].into();
    event(&mut app, id, CanvasEvent::DeleteKey { backspace: false });
    assert_eq!(ops(&app, id), steps);
    assert!(
        stack_wires(&app, id).contains(&"op:2 > result".to_owned()),
        "{}",
        app.status
    );
}

#[test]
fn ng75a_a_stack_node_shows_its_whole_name_beside_its_number() {
    use crate::node_canvas::paint_card::mark_end_room;
    let (app, id, _) = super::stack_canvas_tests::stacked(1);
    let g = operandi_core::stack_level::build(&app.editor, id).unwrap();
    for key in ["base", "op:1"] {
        let n = g.node(key).unwrap();
        let name = operandi_core::schematic_layout::name_room(&n.label, true);
        let mark = mark_end_room(key == "op:1", key == "base");
        assert!(mark > 0.);
        assert!(super::stack_canvas::box_size(n)[0] >= name + mark, "{key}");
    }
}

#[test]
fn ng14a_a_split_falloff_row_is_laid_out_and_clicked_as_one_row() {
    use super::stack_canvas_tests::{event, stacked};
    use crate::node_canvas::events::CanvasEvent;
    use crate::node_canvas::geometry::Hits;
    use crate::node_canvas::model::BoxId;
    let (mut app, id, steps) = stacked(1);
    app.editor
        .dispatch(operandi_core::Command::MeshOpCreate(
            "poly.bevel.item".into(),
        ))
        .unwrap();
    let bevel = *super::stack_canvas_tests::ops(&app, id).last().unwrap();
    assert!(!steps.contains(&bevel), "{}", app.status);
    for _ in 0..2 {
        app.execute(&format!("meshop.falloffAdd type:linear op:op:{id}:{bevel}"));
    }
    let rows = |app: &crate::Operandi| -> Vec<u64> {
        let stack = app.editor.scene.item(id).unwrap().mesh_stack.as_ref();
        let op = stack.unwrap().ops.iter().find(|o| o.id == bevel).unwrap();
        op.falloffs.iter().map(|f| f.falloff).collect()
    };
    let [low, top] = rows(&app)[..] else {
        panic!("{}", app.status)
    };
    let (low, top) = (format!("falloff:{low}"), format!("falloff:{top}"));
    app.execute(&format!("operandi.graph.openLevel level:stack:{id}"));
    app.execute(&format!(
        "operandi.graph.splitNode level:stack:{id} node:{top}"
    ));
    let mut g = operandi_core::stack_level::build(&app.editor, id).unwrap();
    let second = format!("{top}#2");
    let places = super::stack_canvas::places(&g);
    let at = |key: &str| places[g.nodes.iter().position(|n| n.key == key).unwrap()];
    // Left to right: the row below, in, out, each in a place of its own.
    assert!(at(&low).x < at(&top).x && at(&top).x < at(&second).x);
    // Clicking the second node shows the falloff, as its first one does.
    let hits = Hits {
        node: Some(BoxId::new(&second)),
        ..Hits::default()
    };
    event(&mut app, id, CanvasEvent::Clicked(hits));
    assert_eq!(app.editor.meshop_row.and_then(|r| r.op), Some(bevel));
    // Past the stack's end, both nodes of the row are off.
    for n in g
        .nodes
        .iter_mut()
        .filter(|n| n.key == format!("op:{bevel}"))
    {
        n.past_end = true;
    }
    let off = super::stack_end_port::off_nodes(&g);
    for key in [&low, &top, &second] {
        assert!(off.contains(key.as_str()), "{key}");
    }
}

#[test]
fn ng14a_an_item_comes_onto_a_page_with_all_its_nodes() {
    let (mut rig, node) = both_sides();
    run(&mut rig, &format!("operandi.graph.splitNode node:{node}"));
    let scene = &rig.s.a.editor.scene;
    let keys = super::schematic_split::all_nodes(scene, &rig.s.ids[1..3]);
    let other = rig.item(1);
    assert_eq!(keys, [other, node.clone(), format!("{node}#2")]);
}
