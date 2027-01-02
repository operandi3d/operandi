//! Several nodes for one item on a rig page, or for one step on a Mesh
//! Stack graph (NG-14a): Split Node and Join
//! Nodes on a node's right-click menu, and the item's other nodes lit
//! while one is under the pointer. Core's `item_nodes.rs` and
//! `stack_split.rs` do the work.

use crate::node_canvas::canvas::CanvasOutput;
use crate::node_canvas::model::CanvasModel;
use crate::*;
use eframe::egui::{Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use operandi_core::rigging::item_nodes;
use operandi_core::schematic_pages::PageView;
use operandi_core::stack_level::{StackGraph, StackNode};

/// How far outside a node its item's light is drawn, in screen points.
const LIGHT_GAP: f32 = 3.;
const LIGHT_WIDTH: f32 = 1.5;
const LIGHT_CORNER: f32 = 6.;

/// The right-click entries of item node `key`; whether one was picked.
pub(super) fn menu(
    ui: &mut Ui,
    scene: &operandi_core::Scene,
    view: &PageView,
    key: &str,
    lines: &mut Vec<String>,
) -> bool {
    use crate::unavailable::{Gate, unless};
    let Some((item, _)) = item_nodes::parse(key) else {
        return false;
    };
    let node = view.schematic.nodes.iter().find(|n| n.key == key);
    let both = node.is_some_and(|n| !n.inputs.is_empty() && !n.outputs.is_empty());
    let why = unless(both, "It has ports on one side only");
    let mut picked = false;
    if ui
        .gated(why, egui::Button::new("Split Node"))
        .on_hover_text("Give the outputs a node of their own, so the graph runs one way (NG-14a)\noperandi.graph.splitNode")
        .clicked()
    {
        lines.push(format!("operandi.graph.splitNode node:{key}"));
        picked = true;
    }
    if !item_nodes::extras(scene, item).is_empty()
        && ui
            .button("Join Nodes")
            .on_hover_text("Put this node back into the item's first one; on the first, take all of them back\noperandi.graph.joinNode")
            .clicked()
    {
        lines.push(format!("operandi.graph.joinNode node:{key}"));
        picked = true;
    }
    picked
}

/// The keys of every node `items` have: a split item comes onto a page
/// with all of its nodes.
pub(super) fn all_nodes(scene: &operandi_core::Scene, items: &[u64]) -> Vec<String> {
    let nodes = |item: &u64| {
        let later = item_nodes::extras(scene, *item).iter().map(|n| n.number);
        let numbers = std::iter::once(item_nodes::FIRST).chain(later);
        numbers
            .map(|n| item_nodes::key(*item, n))
            .collect::<Vec<_>>()
    };
    items.iter().flat_map(nodes).collect()
}

/// The Mesh Stack graph's entry for step, selection or falloff node `n`: Split Node, or Join
/// Nodes once it has two; the line it runs when picked. A step's mesh
/// ports split as an item's channels do (NG-15).
pub(super) fn step_entry(ui: &mut Ui, g: &StackGraph, n: &StackNode) -> Option<String> {
    let split = n.inputs.is_empty() || n.outputs.is_empty();
    let (label, tip, command) = if split {
        ("Join Nodes", "Put the two nodes back together", "joinNode")
    } else {
        (
            "Split Node",
            "Give what this node makes a node of its own, so inputs and outputs are apart (NG-14a)",
            "splitNode",
        )
    };
    let picked = ui
        .button(label)
        .on_hover_text(format!("{tip}\noperandi.graph.{command}"))
        .clicked();
    let level = operandi_core::stack_level::address(g.item);
    picked.then(|| format!("operandi.graph.{command} level:{level} node:{}", n.key))
}

/// What several nodes stand for: a key without its number.
fn target(key: &str) -> &str {
    key.split_once('#').map_or(key, |(own, _)| own)
}

/// Lights the other nodes of the item or step under the pointer.
pub(super) fn light_siblings(ui: &Ui, shown: &CanvasOutput, model: &CanvasModel) {
    let Some(over) = shown.hover.node.as_ref().map(|b| b.0.as_str()) else {
        return;
    };
    let painter = ui.painter_at(shown.response.rect);
    for b in &model.boxes {
        if b.hidden || b.id.0 == over || target(&b.id.0) != target(over) {
            continue;
        }
        let [x, y, w, h] = b.rect;
        let corner = |p| shown.transform.to_screen(p);
        let at = Rect::from_two_pos(corner(pos2(x, y)), corner(pos2(x, y) + vec2(w, h)));
        painter.rect_stroke(
            at.expand(LIGHT_GAP),
            LIGHT_CORNER,
            Stroke::new(LIGHT_WIDTH, ui.visuals().selection.bg_fill),
            StrokeKind::Outside,
        );
    }
}

/// The lines mapping channels dropped on a later node there, rather than on
/// the item's first one; none when `over` isn't one of theirs.
pub(super) fn drop_lines(over: &str, channels: &[String], input: bool) -> Option<Vec<String>> {
    let (item, number) = item_nodes::parse(over)?;
    if number == item_nodes::FIRST {
        return None;
    }
    let side = if input { "input" } else { "output" };
    channels
        .iter()
        .map(|c| {
            let k = operandi_core::animation::ChannelKey::parse(c).ok()?;
            (k.item == item).then(|| {
                format!(
                    "operandi.graph.map node:{over} channel:{{{}}} as:{side}",
                    k.channel
                )
            })
        })
        .collect()
}
