//! LXO import: report lines for the channel links `rig_import` skips.
//! What isn't imported is reported (LXA-60); nothing in the scene changes.
//!
//! A modifier's input wired from another modifier isn't listed here: that
//! wire is to be imported, not reported.
use super::Report;
use super::anim_import::target;
use super::phase1::{ChannelLink, RawItem, scene_kind};
use std::collections::{BTreeMap, BTreeSet};

const FROM_ASSEMBLY: &str = "channel links to or from an assembly's controls";
const WORLD_POSITION: &str = "world position or matrix links between items";
const ENABLE: &str = "channel links that switch a modifier on or off";
const SECOND_LINK: &str = "second links into one modifier input (the first is kept)";
const UNKNOWN_SOURCE: &str = "channel links into a modifier from a channel Operandi doesn't have";

/// Adds one line, with a count, for each kind of link that is skipped.
pub(super) fn dropped_links(
    items: &BTreeMap<u32, RawItem>,
    links: &[ChannelLink],
    report: &mut Report,
) {
    let mut wired = BTreeSet::new();
    for link in links.iter().filter(|l| l.graph == "chanLinks") {
        let first = wired.insert((link.to, link.to_channel.as_str()));
        if let Some(why) = skipped(items, link, first) {
            report.omit(why);
        }
    }
}

/// Why `link` is skipped, if it is. `first` is whether no earlier link goes
/// into the same channel.
fn skipped(
    items: &BTreeMap<u32, RawItem>,
    link: &ChannelLink,
    first: bool,
) -> Option<&'static str> {
    let kind = |id: u32| items.get(&id).map_or("", |i| i.kind.as_str());
    let (from, to) = (kind(link.from), kind(link.to));
    if from == "assembly" || to == "assembly" {
        return Some(FROM_ASSEMBLY);
    }
    let matrix = |channel: &str| channel.contains("Matrix");
    if scene_kind(from) && scene_kind(to) {
        let world = matrix(&link.from_channel) || matrix(&link.to_channel);
        return world.then_some(WORLD_POSITION);
    }
    if !is_modifier(to) {
        return None;
    }
    if link.to_channel == "enable" {
        Some(ENABLE)
    } else if !first {
        Some(SECOND_LINK)
    } else if !rig_kind(from) && target(items, None, link.from, &link.from_channel).is_none() {
        Some(UNKNOWN_SOURCE)
    } else {
        None
    }
}

/// The modifiers whose inputs `rig_import` reads.
fn is_modifier(kind: &str) -> bool {
    matches!(kind, "cmMathBasic" | "Expression")
}

/// Whether `kind` is a modifier, constraint or other part of a rig.
fn rig_kind(kind: &str) -> bool {
    kind.starts_with("cm") || kind == "Expression"
}
