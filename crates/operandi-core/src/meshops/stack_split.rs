//! Two nodes for one step on a Mesh Stack graph level (NG-14a, NG-15):
//! the first (`op:5`) takes the mesh and the step's other inputs, the
//! second (`op:5#2`) gives its mesh and its values. Domain ports split the
//! way mapped channels do on the rig (`rigging/item_nodes.rs`). A selection
//! or falloff row (`sel:3`, `falloff:4`) splits the same way: the rows below
//! it come into the first node, its own result leaves the second.
//!
//! Layout only. The step stays one row of the stack, and evaluation never
//! reads this: [`apply`] moves the outputs of a built level to the second
//! node, and every edit joins the level again first ([`joined`]), so the
//! stack's own lines never see a second node.

use super::mesh_stack::MeshStack;
use super::stack_level::{FALLOFF, SELECTION, StackGraph, chain_key, op_key};
use crate::rigging::schematic_elbows::{parse_wire_key, wire_key};
use crate::scene_items::new_ids::NewIds;
use crate::{Editor, Scene};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// What a node key puts before its number.
const MARK: char = '#';
/// From one node's left edge to the next one's, and a header and a port
/// row, as the canvas draws them.
const STEP_X: f32 = 210.;
const NODE_W: f32 = 150.;
const HEADER_H: f32 = 24.;
const ROW_H: f32 = 21.;

/// What a level's node stands for, when it can have two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeOf {
    #[default]
    Step,
    Selection,
    Falloff,
}

impl NodeOf {
    fn is_step(&self) -> bool {
        *self == NodeOf::Step
    }

    /// The key of the first node of this kind's `id`.
    fn key(self, id: u64) -> String {
        match self {
            NodeOf::Step => op_key(id),
            NodeOf::Selection => chain_key(SELECTION, id),
            NodeOf::Falloff => chain_key(FALLOFF, id),
        }
    }

    /// What a first node's key names; `None` for a node with outputs only
    /// (Base Mesh, a linked item) or inputs only.
    fn parse(key: &str) -> Option<(Self, u64)> {
        let (kind, id) = key.split_once(':')?;
        let of = match kind {
            "op" => NodeOf::Step,
            "sel" => NodeOf::Selection,
            "falloff" => NodeOf::Falloff,
            _ => return None,
        };
        Some((of, id.parse().ok()?))
    }
}

/// A step, or a selection or falloff row, that is, or was, split.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepNodes {
    #[serde(default, skip_serializing_if = "NodeOf::is_step")]
    pub of: NodeOf,
    /// The step's id, or the selection's or falloff's.
    pub op: u64,
    /// The last number a second node had: never used again (NG-13).
    pub last: u32,
    /// The second node's number while the step is split.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<u32>,
}

/// Whether any Mesh Stack step has two nodes, or had
/// (scene-features/item_nodes.feature).
pub(crate) fn has_step_nodes(scene: &Scene) -> bool {
    let mut stacks = scene.items.iter().filter_map(|i| i.mesh_stack.as_ref());
    stacks.any(|s| !s.step_nodes.is_empty())
}

/// Whether a selection or falloff row has two nodes, or had
/// (scene-features/split_rows.feature).
pub(crate) fn has_split_rows(scene: &Scene) -> bool {
    let stacks = scene.items.iter().filter_map(|i| i.mesh_stack.as_ref());
    stacks.flat_map(|s| &s.step_nodes).any(|s| !s.of.is_step())
}

/// The step a node stands for: `op:5` and `op:5#2` are step 5's.
pub fn step_of(key: &str) -> Option<u64> {
    first(key).strip_prefix("op:")?.parse().ok()
}

/// The key of a step's or row's first node; any other key as it is.
pub fn first(key: &str) -> &str {
    match key.split_once(MARK) {
        Some((own, n)) if NodeOf::parse(own).is_some() && n.parse::<u32>().is_ok() => own,
        _ => key,
    }
}

/// Whether `key` is a step's or row's second node.
pub fn is_second(key: &str) -> bool {
    first(key) != key
}

/// `node.port` with the step's first node.
pub(super) fn first_end(end: &str) -> String {
    match end.trim().split_once('.') {
        Some((node, port)) => format!("{}.{port}", first(node)),
        None => first(end.trim()).to_owned(),
    }
}

fn second_key(own: &str, number: u32) -> String {
    format!("{own}{MARK}{number}")
}

/// Gives the split steps of a built level their second node, right after
/// the first.
pub(super) fn apply(g: &mut StackGraph, stack: &MeshStack) {
    for s in &stack.step_nodes {
        let Some(number) = s.out else { continue };
        let own = s.of.key(s.op);
        let Some(at) = g.nodes.iter().position(|n| n.key == own) else {
            continue;
        };
        let mut second = g.nodes[at].clone();
        second.key = second_key(&own, number);
        second.label = format!("{} ({number})", second.label);
        second.inputs.clear();
        let n = &mut g.nodes[at];
        n.label.push_str(FIRST_LABEL);
        n.outputs.clear();
        for w in g.wires.iter_mut().filter(|w| w.from == own) {
            w.from.clone_from(&second.key);
        }
        g.nodes.insert(at + 1, second);
    }
}

/// What a split step's first node adds to its name.
const FIRST_LABEL: &str = " (1)";

/// The level with each step as one node again.
pub(super) fn joined(g: &StackGraph) -> Cow<'_, StackGraph> {
    if !g.nodes.iter().any(|n| is_second(&n.key)) {
        return Cow::Borrowed(g);
    }
    let mut g = g.clone();
    while let Some(at) = g.nodes.iter().position(|n| is_second(&n.key)) {
        let second = g.nodes.remove(at);
        let own = first(&second.key);
        for w in g.wires.iter_mut().filter(|w| w.from == second.key) {
            w.from = own.to_owned();
        }
        let Some(n) = g.nodes.iter_mut().find(|n| n.key == own) else {
            continue;
        };
        if let Some(label) = n.label.strip_suffix(FIRST_LABEL) {
            n.label = label.to_owned();
        }
        for p in second.outputs {
            if n.output(&p.name).is_none() {
                n.outputs.push(p);
            }
        }
        for p in second.inputs {
            if n.input(&p.name).is_none() {
                n.inputs.push(p);
            }
        }
    }
    Cow::Owned(g)
}

impl StackGraph {
    /// The node with step `op`'s outputs: its second one when it is split.
    pub fn output_node(&self, op: u64) -> Option<&super::stack_level::StackNode> {
        let mut own = self.nodes.iter().filter(|n| step_of(&n.key) == Some(op));
        own.next_back()
    }

    /// The second node of the step or row whose first node is `key`.
    pub fn second_of(&self, key: &str) -> Option<&super::stack_level::StackNode> {
        let mut nodes = self.nodes.iter();
        nodes.find(|n| is_second(&n.key) && first(&n.key) == key)
    }
}

/// Where the second node goes: right after the first, else below it, clear
/// of the nodes with a place. None when the first has none: the canvas lays
/// both out along the chain.
fn place(g: &StackGraph, key: &str) -> Option<[f32; 2]> {
    let [x, y] = *g.layout.get(key)?;
    let rows = g.node(key).map_or(1, |n| n.inputs.len().max(1)) as f32;
    let tall = HEADER_H + ROW_H * rows;
    let taken = |x: f32, y: f32| {
        let near = |[a, b]: &[f32; 2]| (a - x).abs() < NODE_W && (b - y).abs() < tall;
        g.layout.values().any(near)
    };
    if !taken(x + STEP_X, y) {
        return Some([x + STEP_X, y]);
    }
    let mut below = y + tall + ROW_H;
    while taken(x, below) {
        below += ROW_H;
    }
    Some([x, below])
}

/// Wires out of node `from` keep their elbows when they come from `to`.
fn rename_elbows(stack: &mut MeshStack, from: &str, to: &str) {
    for e in &mut stack.elbows {
        if let Some((a, ap, b, bp)) = parse_wire_key(&e.wire)
            && a == from
        {
            e.wire = wire_key(to, ap, b, bp);
        }
    }
}

fn split(stack: &mut MeshStack, g: &StackGraph, (of, op): (NodeOf, u64)) -> Result<(), String> {
    let same = |s: &StepNodes| s.of == of && s.op == op;
    let at = stack.step_nodes.iter().position(same);
    let at = at.unwrap_or_else(|| {
        stack.step_nodes.push(StepNodes {
            of,
            op,
            last: 1,
            out: None,
        });
        stack.step_nodes.len() - 1
    });
    let s = &mut stack.step_nodes[at];
    if s.out.is_some() {
        return Err("It is split already: one node takes its inputs, one gives its outputs".into());
    }
    s.last = s.last.checked_add(1).ok_or("Too many nodes")?;
    s.out = Some(s.last);
    let own = of.key(op);
    let new = second_key(&own, s.last);
    if let Some(p) = place(g, &own) {
        stack.layout.insert(new.clone(), p);
    }
    rename_elbows(stack, &own, &new);
    Ok(())
}

fn join(stack: &mut MeshStack, (of, op): (NodeOf, u64)) -> Result<(), String> {
    let mut all = stack.step_nodes.iter_mut();
    let s = all.find(|s| s.of == of && s.op == op);
    let number = s
        .and_then(|s| s.out.take())
        .ok_or("It has one node only: there is nothing to join")?;
    let own = of.key(op);
    let second = second_key(&own, number);
    stack.layout.remove(&second);
    rename_elbows(stack, &second, &own);
    Ok(())
}

/// Points the graph of a stack that arrived with new ids (`NewIds`) at
/// them: split rows, places and elbows. What names nothing now goes.
pub(super) fn relink(stack: &mut MeshStack, ids: &NewIds, selections: &NewIds) {
    stack.step_nodes.retain_mut(|s| {
        let new = match s.of {
            NodeOf::Step => Some(s.op),
            NodeOf::Selection => selections.get(s.op),
            NodeOf::Falloff => ids.get(s.op),
        };
        new.map(|new| s.op = new).is_some()
    });
    let renamed = |key: &str| -> Option<String> {
        let own = first(key);
        let Some((kind, id)) = own.split_once(':') else {
            return Some(key.to_owned());
        };
        let id = id.parse().ok()?;
        let new = match kind {
            "sel" => selections.get(id)?,
            "falloff" | "item" => ids.get(id)?,
            _ => id,
        };
        Some(format!("{kind}:{new}{}", &key[own.len()..]))
    };
    let places = std::mem::take(&mut stack.layout);
    stack.layout = places
        .into_iter()
        .filter_map(|(k, at)| Some((renamed(&k)?, at)))
        .collect();
    stack.elbows.retain_mut(|e| {
        let new = parse_wire_key(&e.wire)
            .and_then(|(a, ap, b, bp)| Some(wire_key(&renamed(a)?, ap, &renamed(b)?, bp)));
        new.map(|new| e.wire = new).is_some()
    });
}

/// The line that puts second node `key` back into the first one.
pub(super) fn join_line(item: u64, key: &str) -> String {
    format!("operandi.graph.joinNode level:stack:{item} node:{key}")
}

/// `operandi.graph.splitNode`, `joinNode` and `removeNode` on `item`'s
/// level. A step always gives its mesh, and a row its result, so taking its second node away
/// gives the ports back to the first. One undo step.
pub(crate) fn run(e: &mut Editor, name: &str, item: u64, node: &str) -> Result<(), String> {
    e.require_idle()?;
    let g = super::stack_level::build(e, item)?;
    let n = g
        .node(node)
        .ok_or_else(|| format!("No node {node} on stack:{item}"))?;
    let target = NodeOf::parse(first(node)).ok_or_else(|| {
        format!(
            "{} has ports on one side only: there is nothing to split or join",
            n.label
        )
    })?;
    if name == "operandi.graph.removeNode" && !is_second(node) {
        return Err("The first node goes with its step or row (operandi.graph.delete)".into());
    }
    let before = e.scene.clone();
    let stack = e.scene.item_mut(item).and_then(|i| i.mesh_stack.as_mut());
    let stack = stack.ok_or("The item has no Mesh Stack")?;
    let label = match name {
        "operandi.graph.splitNode" => split(stack, &g, target).map(|()| "Split Node"),
        "operandi.graph.joinNode" => join(stack, target).map(|()| "Join Nodes"),
        _ => join(stack, target).map(|()| "Delete Node"),
    };
    match label {
        Ok(label) => {
            e.record(label.into(), before);
            Ok(())
        }
        Err(why) => {
            e.scene = before;
            Err(why)
        }
    }
}
