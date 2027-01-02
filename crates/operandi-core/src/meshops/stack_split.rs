//! Two nodes for one step on a Mesh Stack graph level (NG-14a, NG-15):
//! the first (`op:5`) takes the mesh and the step's other inputs, the
//! second (`op:5#2`) gives its mesh and its values. Domain ports split the
//! way mapped channels do on the rig (`rigging/item_nodes.rs`).
//!
//! Layout only. The step stays one row of the stack, and evaluation never
//! reads this: [`apply`] moves the outputs of a built level to the second
//! node, and every edit joins the level again first ([`joined`]), so the
//! stack's own lines never see a second node.

use super::mesh_stack::MeshStack;
use super::stack_level::{StackGraph, op_key};
use crate::rigging::schematic_elbows::{parse_wire_key, wire_key};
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

/// A step that is, or was, split.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepNodes {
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

/// The step a node stands for: `op:5` and `op:5#2` are step 5's.
pub fn step_of(key: &str) -> Option<u64> {
    first(key).strip_prefix("op:")?.parse().ok()
}

/// The key of a step's first node; any other key as it is.
pub fn first(key: &str) -> &str {
    match key.split_once(MARK) {
        Some((step, n)) if step.starts_with("op:") && n.parse::<u32>().is_ok() => step,
        _ => key,
    }
}

/// Whether `key` is a step's second node.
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

fn second_key(op: u64, number: u32) -> String {
    format!("{}{MARK}{number}", op_key(op))
}

/// Gives the split steps of a built level their second node, right after
/// the first.
pub(super) fn apply(g: &mut StackGraph, stack: &MeshStack) {
    for s in &stack.step_nodes {
        let Some(number) = s.out else { continue };
        let own = op_key(s.op);
        let Some(at) = g.nodes.iter().position(|n| n.key == own) else {
            continue;
        };
        let mut second = g.nodes[at].clone();
        second.key = second_key(s.op, number);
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

fn split(stack: &mut MeshStack, g: &StackGraph, op: u64) -> Result<(), String> {
    let at = stack.step_nodes.iter().position(|s| s.op == op);
    let at = at.unwrap_or_else(|| {
        stack.step_nodes.push(StepNodes {
            op,
            last: 1,
            out: None,
        });
        stack.step_nodes.len() - 1
    });
    let s = &mut stack.step_nodes[at];
    if s.out.is_some() {
        return Err("This step is split already: one node takes the mesh, one gives it".into());
    }
    s.last = s.last.checked_add(1).ok_or("Too many nodes")?;
    s.out = Some(s.last);
    let (own, new) = (op_key(op), second_key(op, s.last));
    if let Some(p) = place(g, &own) {
        stack.layout.insert(new.clone(), p);
    }
    rename_elbows(stack, &own, &new);
    Ok(())
}

fn join(stack: &mut MeshStack, op: u64) -> Result<(), String> {
    let s = stack.step_nodes.iter_mut().find(|s| s.op == op);
    let number = s
        .and_then(|s| s.out.take())
        .ok_or("This step has one node only: there is nothing to join")?;
    let second = second_key(op, number);
    stack.layout.remove(&second);
    rename_elbows(stack, &second, &op_key(op));
    Ok(())
}

/// The line that puts second node `key` back into the step's first one.
pub(super) fn join_line(item: u64, key: &str) -> String {
    format!("operandi.graph.joinNode level:stack:{item} node:{key}")
}

/// `operandi.graph.splitNode`, `joinNode` and `removeNode` on `item`'s
/// level. A step always gives its mesh, so taking its second node away
/// gives the ports back to the first. One undo step.
pub(crate) fn run(e: &mut Editor, name: &str, item: u64, node: &str) -> Result<(), String> {
    e.require_idle()?;
    let g = super::stack_level::build(e, item)?;
    let n = g
        .node(node)
        .ok_or_else(|| format!("No node {node} on stack:{item}"))?;
    let op = step_of(node).ok_or_else(|| {
        format!(
            "{} can't be split or joined: on a Mesh Stack graph only the steps can",
            n.label
        )
    })?;
    if name == "operandi.graph.removeNode" && !is_second(node) {
        return Err("A step's first node goes with the step (operandi.graph.delete)".into());
    }
    let before = e.scene.clone();
    let stack = e.scene.item_mut(item).and_then(|i| i.mesh_stack.as_mut());
    let stack = stack.ok_or("The item has no Mesh Stack")?;
    let label = match name {
        "operandi.graph.splitNode" => split(stack, &g, op).map(|()| "Split Node"),
        "operandi.graph.joinNode" => join(stack, op).map(|()| "Join Nodes"),
        _ => join(stack, op).map(|()| "Delete Node"),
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
