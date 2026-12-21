//! Select by Name Index: selects every item whose name, with its trailing
//! number taken off, is the same as a selected item's ("Chair", "Chair 2",
//! "Chair_03" and "Chair (4)" go together). A custom pattern can say what
//! the shared part is. Ported from the h3d_propagate_tools kit, version 2.1
//! (`select_by_name.py`, `select_by_regex.py`, `is_name_similar`),
//! Copyright (c) 2025 Dmytro Holub, MIT
//! (`LICENSES/MIT-h3d_propagate_tools.txt`). The default pattern is the
//! kit's.
//!
//! Rules (provisional, SPECIFICATION_QUESTIONS.md PKT-Q06):
//! - The shared part of a name is the pattern's first group where it
//!   matches (the whole match when it has no group, the whole name when it
//!   doesn't match), trimmed of spaces.
//! - Hidden items (eye off, or under a parent whose eye hides its
//!   children) are left out unless `hidden:true`; texture items always.
//! - The selected items stay selected; the matches are added after them,
//!   in Items-list order. Works in any selection mode.
use crate::{Command, Editor, Result, Scene};
use regex::Regex;
use serde_json::{Map, Value};

type Args = Map<String, Value>;

/// The kit's default name index pattern: the name up to its trailing
/// separators, brackets and digits.
pub const DEFAULT_PATTERN: &str = r"^(.*?)[._ ()\d]*[ ().\d]*\d*\)?$";

/// The part of `name` items share under `pattern`.
pub fn stem<'a>(name: &'a str, pattern: &Regex) -> &'a str {
    let Some(found) = pattern.captures(name) else {
        return name.trim();
    };
    found
        .get(1)
        .or_else(|| found.get(0))
        .map_or(name, |m| m.as_str())
        .trim()
}

/// Whether item `id` takes part: not a texture item, and shown unless
/// `hidden` asks for hidden items too.
fn eligible(scene: &Scene, id: u64, hidden: bool) -> bool {
    scene
        .item(id)
        .is_some_and(|i| !i.is_texture_item() && (hidden || scene.shows(i)))
}

/// The items named like the `picked` ones, `picked` first (those that take
/// part), then the others in Items-list order.
pub fn similar(scene: &Scene, picked: &[u64], pattern: &Regex, hidden: bool) -> Vec<u64> {
    let picked: Vec<u64> = picked
        .iter()
        .copied()
        .filter(|&id| eligible(scene, id, hidden))
        .collect();
    let stems: std::collections::HashSet<String> = picked
        .iter()
        .filter_map(|&id| scene.item(id))
        .map(|i| stem(&i.name, pattern).to_owned())
        .collect();
    let mut out = picked.clone();
    for item in &scene.items {
        if !picked.contains(&item.id)
            && eligible(scene, item.id, hidden)
            && stems.contains(stem(&item.name, pattern))
        {
            out.push(item.id);
        }
    }
    out
}

/// The `pattern` argument as a regular expression (the default when it is
/// missing or empty).
fn pattern_arg(a: &Args) -> Result<Regex> {
    let text = a
        .get("pattern")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(DEFAULT_PATTERN);
    Regex::new(text).map_err(|e| format!("The pattern isn't a valid regular expression: {e}"))
}

/// `select.itemNameIndex [pattern:<regex>] [hidden:true]`.
pub fn run(e: &mut Editor, _name: &str, a: &Args) -> Result<Option<Command>> {
    let pattern = pattern_arg(a)?;
    let hidden = a.get("hidden").and_then(Value::as_bool).unwrap_or(false);
    let picked = e.scene.picked_items();
    if picked.is_empty() {
        return Err("Select an item first".into());
    }
    let mut order = similar(&e.scene, &picked, &pattern, hidden);
    if order.is_empty() {
        return Err("The selected items are hidden".into());
    }
    // `SelectItems` makes its first id the primary item; keep the
    // last-picked item primary.
    if let Some(primary) = e.scene.selection.item
        && let Some(at) = order.iter().position(|&id| id == primary)
    {
        let id = order.remove(at);
        order.insert(0, id);
    }
    Ok(Some(Command::SelectItems(order)))
}
