//! Several nodes for one item on the rig level (NG-14a): Camera 1 near the
//! nodes that drive it and again near the nodes it feeds.
//!
//! The first node keeps the item's key (`item:5`) and its map in
//! `Rig::node_maps`, so scripts and older files work as before. Each later
//! one (`item:5#2`) is an [`ExtraNode`]: its own mapping, and the wires
//! that leave it. A wire into the item needs no record, because a channel
//! is an input on one of its nodes only; an output can be on several, so
//! the node a wire leaves is saved by the input it ends in, which takes one
//! wire. A wire nobody claims is the first node's.
//!
//! Nodes never change a result (NG-41): the rig's pieces name the item.

use crate::nodes::graph_model::channels_overlap;
use crate::rig::Rig;
use crate::rig_schematic::{self, Node, Schematic};
use crate::rigging::rig_node_maps::{self, NodeMap};
use crate::rigging::schematic_pages::{self, Placement};
use crate::schematic_layout::Metrics;
use crate::{Editor, Scene};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The number of an item's first node, never written in its key.
pub const FIRST: u32 = 1;

/// An item's nodes after the first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemNodes {
    pub item: u64,
    /// The highest number given so far: numbers are never used again
    /// (NG-13), so this stays when the nodes go.
    pub last: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraNode>,
}

/// One more node of an item.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtraNode {
    /// 2 and up.
    pub number: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<String>,
    /// The inputs its wires end in, `node|port` ([`end`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feeds: Vec<String>,
}

/// Whether a scene keeps more than one node for an item (scene-features).
pub(crate) fn has_item_nodes(scene: &Scene) -> bool {
    !scene.animation.rig.item_nodes.is_empty() || crate::meshops::stack_split::has_step_nodes(scene)
}

/// The key of node `number` of `item`.
pub fn key(item: u64, number: u32) -> String {
    if number == FIRST {
        format!("item:{item}")
    } else {
        format!("item:{item}#{number}")
    }
}

/// The item and the node's number in an item node's key.
pub fn parse(key: &str) -> Option<(u64, u32)> {
    let rest = key.strip_prefix("item:")?;
    match rest.split_once('#') {
        None => Some((rest.parse().ok()?, FIRST)),
        Some((item, n)) => {
            let n = n.parse().ok().filter(|n| *n > FIRST)?;
            Some((item.parse().ok()?, n))
        }
    }
}

/// The item an item node stands for, whichever of its nodes it is.
pub fn item_of(key: &str) -> Option<u64> {
    parse(key).map(|(item, _)| item)
}

/// An input a wire ends in, named by its target: every node of an item
/// stands for the same channels.
fn end(node: &str, port: &str) -> String {
    match parse(node) {
        Some((item, _)) => format!("{}|{port}", key(item, FIRST)),
        None => format!("{node}|{port}"),
    }
}

/// Whether two ends are the same input, or one a part of the other.
fn same_end(a: &str, b: &str) -> bool {
    match (a.split_once('|'), b.split_once('|')) {
        (Some((n, p)), Some((m, q))) => n == m && channels_overlap(p, q),
        _ => false,
    }
}

/// `item`'s nodes after the first.
pub fn extras(scene: &Scene, item: u64) -> &[ExtraNode] {
    let all = &scene.animation.rig.item_nodes;
    all.iter()
        .find(|n| n.item == item)
        .map_or(&[], |n| &n.extra)
}

fn extra(scene: &Scene, item: u64, number: u32) -> Option<&ExtraNode> {
    extras(scene, item).iter().find(|n| n.number == number)
}

fn extra_mut(scene: &mut Scene, item: u64, number: u32) -> Option<&mut ExtraNode> {
    let all = &mut scene.animation.rig.item_nodes;
    let nodes = all.iter_mut().find(|n| n.item == item)?;
    nodes.extra.iter_mut().find(|n| n.number == number)
}

/// Whether `item` has a node with this number.
pub fn exists(scene: &Scene, item: u64, number: u32) -> bool {
    scene.item(item).is_some() && (number == FIRST || extra(scene, item, number).is_some())
}

/// The mapped channels of one node: inputs and outputs.
pub fn mapping(scene: &Scene, item: u64, number: u32) -> (&[String], &[String]) {
    if number == FIRST {
        rig_node_maps::map_of(scene, item).map_or((&[], &[]), |m| (&m.inputs, &m.outputs))
    } else {
        extra(scene, item, number).map_or((&[], &[]), |n| (&n.inputs, &n.outputs))
    }
}

/// Changes one node's mapping. A first node left with none has no entry.
pub(super) fn edit_mapping(
    scene: &mut Scene,
    (item, number): (u64, u32),
    edit: impl FnOnce(&mut Vec<String>, &mut Vec<String>),
) {
    if number != FIRST {
        if let Some(n) = extra_mut(scene, item, number) {
            edit(&mut n.inputs, &mut n.outputs);
        }
        return;
    }
    let maps = &mut scene.animation.rig.node_maps;
    let at = maps.iter().position(|m| m.item == item).unwrap_or_else(|| {
        maps.push(NodeMap {
            item,
            ..NodeMap::default()
        });
        maps.len() - 1
    });
    let m = &mut maps[at];
    edit(&mut m.inputs, &mut m.outputs);
    if m.inputs.is_empty() && m.outputs.is_empty() {
        maps.remove(at);
    }
}

/// Runs `edit` on every later node of `item` (its inputs, its outputs).
pub(super) fn each_extra(
    scene: &mut Scene,
    item: u64,
    mut edit: impl FnMut(&mut Vec<String>, &mut Vec<String>),
) {
    for nodes in &mut scene.animation.rig.item_nodes {
        if nodes.item == item {
            for n in &mut nodes.extra {
                edit(&mut n.inputs, &mut n.outputs);
            }
        }
    }
}

/// Brings the items' mapped channels and their later nodes along to
/// another scene, where items and pieces have the ids in `map`.
pub(crate) fn carry(to: &mut Rig, from: &Rig, map: &BTreeMap<u64, u64>) {
    to.node_maps.extend(from.node_maps.iter().filter_map(|m| {
        let item = *map.get(&m.item)?;
        Some(NodeMap { item, ..m.clone() })
    }));
    // `item:5|pos.X` or `piece:7|a`, renumbered.
    let feed = |text: &String| {
        let (kind, rest) = text.split_once(':')?;
        let (id, port) = rest.split_once('|')?;
        let new = map.get(&id.parse().ok()?)?;
        Some(format!("{kind}:{new}|{port}"))
    };
    to.item_nodes.extend(from.item_nodes.iter().filter_map(|n| {
        let mut copy = n.clone();
        copy.item = *map.get(&n.item)?;
        for e in &mut copy.extra {
            e.feeds = e.feeds.iter().filter_map(feed).collect();
        }
        Some(copy)
    }));
}

/// A channel of `item` was renamed: the wires into it keep their node.
pub(super) fn rename_end(scene: &mut Scene, item: u64, old: &str, new: &str) {
    let first = key(item, FIRST);
    let (old, new) = (end(&first, old), end(&first, new));
    for nodes in &mut scene.animation.rig.item_nodes {
        for f in nodes.extra.iter_mut().flat_map(|n| &mut n.feeds) {
            if *f == old {
                f.clone_from(&new);
            }
        }
    }
}

fn bare(scene: &Scene, item: u64, number: u32) -> Option<Node> {
    let mut node = schematic_pages::item_node(scene, item)?;
    node.key = key(item, number);
    node.column = 2;
    Some(node)
}

/// Gives each item with later nodes its nodes in `model`, each with the
/// wires that are its own. Runs before parts are gathered into composed
/// wires and before the mapped channels come in ([`extend`]).
pub(super) fn split_wires(model: &mut Schematic, scene: &Scene) {
    for nodes in &scene.animation.rig.item_nodes {
        if nodes.extra.is_empty() || scene.item(nodes.item).is_none() {
            continue;
        }
        let first = key(nodes.item, FIRST);
        if !model.nodes.iter().any(|n| n.key == first) {
            model.nodes.extend(bare(scene, nodes.item, FIRST));
        }
        for n in &nodes.extra {
            let Some(mut node) = bare(scene, nodes.item, n.number) else {
                continue;
            };
            let maps = |list: &[String], port: &str| list.iter().any(|c| channels_overlap(c, port));
            for w in &mut model.wires {
                if w.to == first && maps(&n.inputs, &w.to_port) {
                    w.to.clone_from(&node.key);
                    if !node.inputs.contains(&w.to_port) {
                        node.inputs.push(w.to_port.clone());
                    }
                }
                let to = end(&w.to, &w.to_port);
                if w.from == first
                    && maps(&n.outputs, &w.from_port)
                    && n.feeds.iter().any(|f| same_end(f, &to))
                {
                    w.from.clone_from(&node.key);
                    if !node.outputs.contains(&w.from_port) {
                        node.outputs.push(w.from_port.clone());
                    }
                }
            }
            model.nodes.push(node);
        }
        let Schematic { nodes: all, wires } = model;
        if let Some(node) = all.iter_mut().find(|n| n.key == first) {
            let wire_in = |p: &String| wires.iter().any(|w| w.to == first && w.to_port == *p);
            let wire_out = |p: &String| wires.iter().any(|w| w.from == first && w.from_port == *p);
            node.inputs.retain(wire_in);
            node.outputs.retain(wire_out);
        }
    }
}

/// Adds the later nodes' mapped channels, and each node's number to its
/// name ("Camera 1 (2)", NG-14a).
pub(super) fn extend(model: &mut Schematic, scene: &Scene) {
    for nodes in &scene.animation.rig.item_nodes {
        if nodes.extra.is_empty() || scene.item(nodes.item).is_none() {
            continue;
        }
        let numbers = nodes.extra.iter().map(|n| n.number);
        for number in std::iter::once(FIRST).chain(numbers) {
            let at = key(nodes.item, number);
            let Some(node) = model.nodes.iter_mut().find(|n| n.key == at) else {
                continue;
            };
            node.label = format!("{} ({number})", node.label);
            if number == FIRST {
                continue;
            }
            let (inputs, outputs) = mapping(scene, nodes.item, number);
            for (list, ports) in [(inputs, &mut node.inputs), (outputs, &mut node.outputs)] {
                for c in rig_node_maps::live(scene, nodes.item, list) {
                    // A part under its whole wire is that wire's port.
                    if !crate::rigging::composed_ports::lists(ports, c) {
                        ports.push(c.clone());
                    }
                }
            }
        }
    }
}

/// Why `channel` can't be an input on `node`: another node of the item
/// has it (NG-14a, one driver per channel).
pub fn input_taken(model: &Schematic, node: &str, channel: &str) -> Option<String> {
    let item = item_of(node)?;
    let other = model.nodes.iter().find(|n| {
        n.key != node
            && item_of(&n.key) == Some(item)
            && n.inputs.iter().any(|p| channels_overlap(p, channel))
    })?;
    Some(format!("{channel} is already an input on {}", other.label))
}

/// A channel as a rig command names it, `5:pos.X`, with the node of the
/// item it is wired at: `5#2:pos.X`.
pub(super) fn channel_arg(
    scene: &Scene,
    text: &str,
) -> Result<(crate::animation::ChannelKey, u32), String> {
    let parse = crate::animation::ChannelKey::parse;
    let numbered = text
        .split_once(':')
        .and_then(|(node, channel)| Some((node.split_once('#')?, channel)));
    let Some(((item, n), channel)) = numbered else {
        return Ok((parse(text)?, FIRST));
    };
    let k = parse(&format!("{item}:{channel}"))?;
    let number = n.trim().parse().unwrap_or(0);
    if !exists(scene, k.item, number) {
        return Err(format!("Item {} has no node #{n}", k.item));
    }
    Ok((k, number))
}

/// The item part of a wire's end in a rig command, for the node `key`.
pub(super) fn arg(key: &str) -> &str {
    key.strip_prefix("item:").unwrap_or(key)
}

/// An end of a wire just made: an item's channel at one of its nodes, or
/// another node's port.
pub(super) enum End<'a> {
    Item(&'a crate::animation::ChannelKey, u32),
    Port(String, &'a str),
}

/// Records which nodes a new wire joins, and maps its channels there.
pub(super) fn wired(scene: &mut Scene, from: &End, to: &End) {
    let target = match to {
        End::Item(k, _) => end(&key(k.item, FIRST), &k.channel),
        End::Port(node, port) => end(node, port),
    };
    for nodes in &mut scene.animation.rig.item_nodes {
        for n in &mut nodes.extra {
            n.feeds.retain(|f| !same_end(f, &target));
        }
    }
    let map = |list: &mut Vec<String>, channel: &String| {
        if !list.iter().any(|c| channels_overlap(c, channel)) {
            list.push(channel.clone());
        }
    };
    if let End::Item(k, number) = from
        && let Some(n) = extra_mut(scene, k.item, *number)
    {
        map(&mut n.outputs, &k.channel);
        n.feeds.push(target);
    }
    if let End::Item(k, number) = to
        && let Some(n) = extra_mut(scene, k.item, *number)
    {
        map(&mut n.inputs, &k.channel);
    }
}

/// Renames node `from` to `to` where the level's drawing names its
/// outputs: nodegraph ports, group ports and elbows; with `inputs`, its
/// inputs too.
fn rename_ends(scene: &mut Scene, from: &str, to: &str, inputs: bool) {
    let rig = &mut scene.animation.rig;
    let swap = |text: &mut String| {
        if let Some((node, port)) = text.split_once('|')
            && node == from
        {
            *text = format!("{to}|{port}");
        }
    };
    for p in rig.graph_groups.iter_mut().flat_map(|g| &mut g.ports) {
        p.source.iter_mut().for_each(swap);
        if inputs {
            p.feeds.iter_mut().chain(&mut p.targets).for_each(swap);
        }
    }
    for p in &mut rig.graph_ports {
        if p.node == from {
            to.clone_into(&mut p.node);
        }
        if inputs {
            let feeds = p.instances.iter_mut().flat_map(|i| &mut i.feeds);
            feeds.for_each(swap);
        }
    }
    for e in rig.workspaces.iter_mut().flat_map(|w| &mut w.elbows) {
        if let Some((a, b)) = e.wire.split_once('>') {
            let (mut a, mut b) = (a.to_owned(), b.to_owned());
            swap(&mut a);
            if inputs {
                swap(&mut b);
            }
            e.wire = format!("{a}>{b}");
        }
    }
}

/// Where a split's new node goes: right after the old one (`rows` ports)
/// along the page's flow, else beside it, clear of the page's other nodes.
fn free_place(
    w: &schematic_pages::Workspace,
    at: &Placement,
    rows: usize,
    m: &Metrics,
) -> [f32; 2] {
    use crate::rigging::schematic_flow::Flow;
    let vertical = w.flow == Some(Flow::Vertical);
    let tall = |rows: usize| m.head_h + m.row_h * rows as f32;
    let usual = tall(rows.max(3));
    let taken = |[x, y]: [f32; 2]| {
        let near = |p: &Placement| (p.x - x).abs() < m.node_w && (p.y - y).abs() < usual;
        w.nodes.iter().any(near)
    };
    let (after, mut beside) = if vertical {
        let x = at.x + m.node_w + m.gap_x;
        ([at.x, at.y + usual + m.gap_x], [x, at.y])
    } else {
        let x = at.x + m.node_w + m.gap_x;
        ([x, at.y], [at.x, at.y + usual + m.row_h])
    };
    if !taken(after) {
        return after;
    }
    while taken(beside) {
        if vertical {
            beside[0] += m.node_w / 2.;
        } else {
            beside[1] += m.row_h;
        }
    }
    beside
}

/// Moves what node `n` gives to a new node of its item; the new key.
fn split(scene: &mut Scene, model: &Schematic, n: &Node) -> Result<String, String> {
    let (item, number) = parse(&n.key).ok_or("Only an item's node can be split")?;
    if n.inputs.is_empty() || n.outputs.is_empty() {
        return Err(format!(
            "{} has ports on one side only: there is nothing to split",
            n.label
        ));
    }
    let feeds: Vec<String> = model
        .wires
        .iter()
        .filter(|w| w.from == n.key)
        .map(|w| end(&w.to, &w.to_port))
        .collect();
    let all = &mut scene.animation.rig.item_nodes;
    let at = all.iter().position(|i| i.item == item).unwrap_or_else(|| {
        all.push(ItemNodes {
            item,
            last: FIRST,
            extra: vec![],
        });
        all.len() - 1
    });
    let nodes = &mut all[at];
    nodes.last = nodes.last.checked_add(1).ok_or("Too many nodes")?;
    let new = key(item, nodes.last);
    for old in nodes.extra.iter_mut().filter(|o| o.number == number) {
        old.feeds.clear();
    }
    nodes.extra.push(ExtraNode {
        number: nodes.last,
        inputs: vec![],
        outputs: n.outputs.clone(),
        feeds,
    });
    edit_mapping(scene, (item, number), |_, outputs| outputs.clear());
    rename_ends(scene, &n.key, &new, false);
    for g in &mut scene.animation.rig.graph_groups {
        if g.members.contains(&n.key) {
            g.members.push(new.clone());
        }
    }
    let m = Metrics::default();
    for w in &mut scene.animation.rig.workspaces {
        let Some(old) = w.nodes.iter().find(|p| p.key == n.key).cloned() else {
            continue;
        };
        let [x, y] = free_place(w, &old, n.inputs.len() + n.outputs.len(), &m);
        w.nodes.push(Placement {
            key: new.clone(),
            x,
            y,
            pinned: old.pinned,
            split: old.split,
            ..Placement::default()
        });
    }
    Ok(new)
}

/// Takes node `number` off the item's list.
fn take(scene: &mut Scene, item: u64, number: u32) -> Option<ExtraNode> {
    let all = &mut scene.animation.rig.item_nodes;
    let nodes = all.iter_mut().find(|n| n.item == item)?;
    let at = nodes.extra.iter().position(|n| n.number == number)?;
    Some(nodes.extra.remove(at))
}

/// Gives a later node's ports and wires back to the first node.
fn join(scene: &mut Scene, item: u64, number: u32) {
    let Some(gone) = take(scene, item, number) else {
        return;
    };
    let (old, first) = (key(item, number), key(item, FIRST));
    edit_mapping(scene, (item, FIRST), |inputs, outputs| {
        for (list, back) in [(inputs, gone.inputs), (outputs, gone.outputs)] {
            for c in back {
                if !list.iter().any(|x| channels_overlap(x, &c)) {
                    list.push(c);
                }
            }
        }
    });
    rename_ends(scene, &old, &first, true);
    let rig = &mut scene.animation.rig;
    for g in &mut rig.graph_groups {
        g.members.retain(|m| *m != old);
    }
    for w in &mut rig.workspaces {
        if w.nodes.iter().any(|p| p.key == first) {
            w.nodes.retain(|p| p.key != old);
        } else if let Some(p) = w.nodes.iter_mut().find(|p| p.key == old) {
            p.key.clone_from(&first);
        }
    }
}

/// Deletes a later node with its mapping and its wires; the item and its
/// other nodes stay (NG-14a).
fn remove(scene: &mut Scene, model: &Schematic, item: u64, number: u32) -> Result<(), String> {
    let old = key(item, number);
    for w in &model.wires {
        // A wire its own piece makes goes back to the first node.
        if (w.from != old && w.to != old) || w.locked {
            continue;
        }
        let Some((piece, port)) = crate::rigging::graph_delete::wire_selection(w) else {
            return Err("It is wired to a kit driver: change the driver first".into());
        };
        let kept = rig_node_maps::wire_ports(scene, piece, &port);
        crate::rigging::rig_commands::unwire(scene, piece, &port)?;
        rig_node_maps::keep(scene, &kept);
    }
    take(scene, item, number);
    let rig = &mut scene.animation.rig;
    for g in &mut rig.graph_groups {
        g.members.retain(|m| *m != old);
    }
    for w in &mut rig.workspaces {
        w.nodes.retain(|p| p.key != old);
        let (a, b) = (format!("{old}|"), format!(">{old}|"));
        w.elbows
            .retain(|e| !e.wire.starts_with(&a) && !e.wire.contains(&b));
    }
    Ok(())
}

/// `operandi.graph.splitNode`, `joinNode` and `removeNode`.
pub fn run(
    e: &mut Editor,
    name: &str,
    a: &Map<String, Value>,
) -> Result<Option<crate::Command>, String> {
    let node = a
        .get("node")
        .and_then(Value::as_str)
        .ok_or("Give node (item:<id>)")?
        .trim()
        .to_owned();
    // A Mesh Stack graph's steps (NG-15: its mesh ports split alike).
    if let Some(mesh) = crate::stack_level::level_of(a) {
        crate::meshops::stack_split::run(e, name, mesh?, &node)?;
        return Ok(None);
    }
    let (item, number) = parse(&node).ok_or("Only an item's node can be split or joined")?;
    if !exists(&e.scene, item, number) {
        return Err(format!("No node {node} on the rig level"));
    }
    let model = rig_schematic::build_with_drivers(&e.scene, &e.eval.driver_catalog());
    match name {
        "operandi.graph.splitNode" => {
            let n = model
                .nodes
                .iter()
                .find(|n| n.key == node)
                .ok_or_else(|| format!("{node} has no ports: there is nothing to split"))?;
            e.anim_step("Split Node", |e| {
                split(&mut e.scene, &model, n).map(|_| true)
            })?;
        }
        "operandi.graph.joinNode" => {
            let numbers: Vec<u32> = extras(&e.scene, item)
                .iter()
                .map(|n| n.number)
                .filter(|n| number == FIRST || *n == number)
                .collect();
            if numbers.is_empty() {
                return Err("This item has one node only: there is nothing to join".into());
            }
            e.anim_step("Join Nodes", |e| {
                for n in numbers {
                    join(&mut e.scene, item, n);
                }
                Ok(true)
            })?;
        }
        "operandi.graph.removeNode" => {
            if number == FIRST {
                return Err(
                    "The item's first node leaves a page (operandi.rig.schematicRemove)".into(),
                );
            }
            e.anim_step("Delete Node", |e| {
                remove(&mut e.scene, &model, item, number).map(|()| true)
            })?;
        }
        _ => return Err(format!("Unknown command {name}")),
    }
    Ok(None)
}
