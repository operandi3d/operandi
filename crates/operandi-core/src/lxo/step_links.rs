//! LXO import of channel links into or out of a Mesh Operation's setting:
//! each becomes a link to its Mesh Stack step's op channel
//! (`op<id>.<name>`, meshop_channels.rs), so a control in the file still
//! drives the procedural mesh. A link into an operation on several meshes
//! drives its step on each; a link out of one reads its first step, which
//! the same links and keys drive. The steps are made after the rig pieces
//! (keys on them need the pieces), so `rig_import` leaves these links to
//! this module.
use super::anim_import::target;
use super::mesh_stack_import::{self, Steps};
use super::phase1::{Extras, RawItem};
use super::{Report, Result};
use crate::Scene;
use crate::animation::ChannelKey;
use crate::rig::Piece;
use std::collections::BTreeMap;

/// What a link this module can't make is counted as; the same line as
/// `rig_import`'s for other links.
const LOST: &str = "channel links between channels Operandi doesn't have not imported";

/// What a wire between a step setting and a rig node is counted as: the
/// modifier import doesn't read or drive step settings yet (that needs
/// its rework, #2863), so the rig node would see its stored value instead.
const RIG_NODE: &str = "wires between a Mesh Operation setting and a rig node not imported (the rig node uses its own value)";

/// Whether Modo item `id` is (part of) a Mesh Operation.
pub(super) fn on_step(items: &BTreeMap<u32, RawItem>, id: u32) -> bool {
    items
        .get(&id)
        .is_some_and(|i| mesh_stack_import::handled(&i.kind))
}

/// Whether Modo item `id` is a rig node (a modifier or constraint).
fn rig_node(items: &BTreeMap<u32, RawItem>, id: u32) -> bool {
    items
        .get(&id)
        .is_some_and(|i| super::rig_import::handled(&i.kind) || i.kind.starts_with("cm"))
}

/// Makes the links with an end on a Mesh Operation.
pub(super) fn apply(
    scene: &mut Scene,
    items: &BTreeMap<u32, RawItem>,
    extras: &Extras,
    steps: &Steps,
    report: &mut Report,
) -> Result<()> {
    let links = extras.clinks.iter().filter(|l| l.graph == "chanLinks");
    let step = |l: &&super::phase1::ChannelLink| on_step(items, l.from) || on_step(items, l.to);
    for l in links.filter(step) {
        if rig_node(items, l.from) || rig_node(items, l.to) {
            // Only a number setting is lost; others (a Loop Slice's string
            // of positions) the stack import reads from the node itself.
            let (id, channel) = match on_step(items, l.from) {
                true => (l.from, &l.from_channel),
                false => (l.to, &l.to_channel),
            };
            if end(scene, items, steps, id, channel).is_some() {
                *report.omissions.entry(RIG_NODE.into()).or_default() += 1;
            }
            continue;
        }
        let (Some(from), Some(to)) = (
            end(scene, items, steps, l.from, &l.from_channel),
            end(scene, items, steps, l.to, &l.to_channel),
        ) else {
            *report.omissions.entry(LOST.into()).or_default() += 1;
            continue;
        };
        // Into an operation on several meshes: every copy of its step.
        let copies = steps.copies(l.to, &l.to_channel);
        for to in std::iter::once(to).chain(copies) {
            let factor = conversion(scene, &from, &to);
            link(scene, &from, to, factor);
        }
    }
    Ok(())
}

/// Channel name starts that are rotations, in radians.
const ROTATIONS: [&str; 3] = ["rot.", "pivot.rot.", "pivot.rotComp."];

/// A light's angles, as the light import names them.
const LIGHT_ANGLES: [&str; 3] = ["coneAngle", "softEdge", "spread"];

/// Whether `key` holds an angle: a rotation, a light's angle, an angle
/// user channel, or a step's angle setting. The file's links carry degrees: a plain number
/// into an angle is a number of degrees, an angle into an angle passes
/// unchanged, and an angle into a plain number arrives as degrees
/// (measured on a step's angle setting: PL-C4; items: LXO-AR-Q03). The
/// same rule as `angle_units::is_angle` on the modifier side, plus steps.
pub(super) fn is_angle(scene: &Scene, key: &ChannelKey) -> bool {
    use crate::meshop_channels::{OpUnit, unit};
    // An item's rotation, and the pivot rows `anim_import::target` maps a
    // pivot's or compensation's `rot.X` onto, are angles.
    if ROTATIONS.iter().any(|r| key.channel.starts_with(r)) {
        return true;
    }
    if let Some(user) = scene.animation.rig.user_channel(key.item, &key.channel) {
        return user.ty == crate::rig::UserType::Angle;
    }
    let light = scene.item(key.item).is_some_and(|i| i.light.is_some());
    (light && LIGHT_ANGLES.contains(&key.channel.as_str()))
        || unit(scene, key.item, &key.channel) == Some(OpUnit::Angle)
}

/// What a link from `from` to `to` multiplies by, if anything (degrees
/// to radians or back, [`is_angle`]).
fn conversion(scene: &Scene, from: &ChannelKey, to: &ChannelKey) -> Option<f64> {
    use std::f64::consts::PI;
    match (is_angle(scene, from), is_angle(scene, to)) {
        (false, true) => Some(PI / 180.),
        (true, false) => Some(180. / PI),
        _ => None,
    }
}

/// A link from `from` driving `to`: direct, or an Expression that converts
/// by `factor`, as `rig_import` makes for items.
fn link(scene: &mut Scene, from: &ChannelKey, to: ChannelKey, factor: Option<f64>) {
    let id = scene.next_id;
    scene.next_id += 1;
    let mut p = match factor {
        None => {
            let mut p = Piece::new(id, "link", to.item, vec![from.item]);
            p.names.insert("driver".into(), from.channel.clone());
            p.names.insert("mode".into(), "direct".into());
            p
        }
        Some(f) => {
            let mut p = Piece::new(id, "mod.expression", to.item, Vec::new());
            p.names.insert("in.A".into(), from.text());
            p.names.insert("expr".into(), format!("A * {f}"));
            p
        }
    };
    p.names.insert("driven".into(), to.channel);
    scene.animation.rig.pieces.push(p);
}

/// Where a link's end `channel` of Modo item `id` is in the scene: a step's
/// op channel holding a number, or any channel `anim_import` knows.
fn end(
    scene: &Scene,
    items: &BTreeMap<u32, RawItem>,
    steps: &Steps,
    id: u32,
    channel: &str,
) -> Option<ChannelKey> {
    if !on_step(items, id) {
        let key = target(items, None, id, channel)?;
        return scene.item(key.item).is_some().then_some(key);
    }
    let key = steps.channel(items, id, channel)?;
    let read = crate::meshop_channels::read(scene, key.item, &key.channel);
    read.flatten().is_some().then_some(key)
}
