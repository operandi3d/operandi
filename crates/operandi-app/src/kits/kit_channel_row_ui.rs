//! A kit's Properties row that makes its own channel (`create = true`,
//! core `kit_channel_rows.rs`; docs/KITS.md "Properties sections"). It is
//! never grey for want of a channel: it shows the kit's default, and the
//! first change adds the user channel and sets it as one undo step.
use super::kit_property_ui::{KitSection, in_range, read_value};
use crate::items::kit_item_ui::field_row;
use crate::unavailable::Gate;
use crate::*;
use operandi_core::animation::ChannelKey;
use operandi_core::channels::{self, Target};
use operandi_core::kits::kit_channel_rows::{COLOR, row_keys, set_lines, user_channel, user_value};
use operandi_core::kits::kit_fields;
use operandi_core::kits::kit_properties::FieldDecl;
use operandi_core::rig;
use serde_json::Value;

impl Operandi {
    /// What item `id`'s row shows, or why it can't: nothing yet when the
    /// item has no such channel.
    fn created_value(&self, field: &FieldDecl, id: u64) -> Result<Option<Value>> {
        let (Some(name), Some(row)) = (&field.channel, field.row()) else {
            return Ok(None);
        };
        let scene = &self.editor.scene;
        let user = user_channel(scene, id, name);
        let wrong = || format!("{name} holds something that isn't a {}", row.kind);
        if row.kind == COLOR {
            let held = user.map(|u| user_value(scene, u));
            return match held {
                None => Ok(None),
                Some(Some(Value::Array(rgb))) if rgb.len() == 3 => Ok(Some(rgb.into())),
                Some(_) => Err(wrong()),
            };
        }
        match channels::get(scene, Target::Item(id), name) {
            Ok(text) => read_value(&row, &text).map(Some).map_err(|_| wrong()),
            Err(_) if user.is_none() => Ok(None),
            Err(_) => Err(wrong()),
        }
    }

    /// The items a row edits: the active one, `id`, and the other selected
    /// items the section and the row are for, less the locked ones.
    fn created_targets(&self, section: &KitSection, field: &FieldDecl, id: u64) -> Vec<u64> {
        let scene = &self.editor.scene;
        let others = scene.selected_items().into_iter().filter(|other| {
            *other != id
                && scene.item(*other).is_some_and(|item| {
                    !item.is_locked() && section.is_for(item) && field.shows_for(item)
                })
        });
        std::iter::once(id).chain(others).collect()
    }

    pub(super) fn kit_section_created(
        &mut self,
        ui: &mut Ui,
        section: &KitSection,
        field: &FieldDecl,
        id: u64,
        locked: bool,
    ) {
        let (Some(name), Some(row)) = (&field.channel, field.row()) else {
            return;
        };
        let value = self.created_value(field, id);
        let targets = self.created_targets(section, field, id);
        let keys: Vec<ChannelKey> = targets
            .iter()
            .flat_map(|item| row_keys(*item, name, &row.kind))
            .collect();
        let why = match &value {
            Ok(_) => self.created_gate(&keys, locked),
            Err(why) => Some(why.as_str()),
        };
        let held = value.as_ref().ok().cloned().flatten();
        let look = row.field();
        let changed = held.is_some() && held != kit_fields::default_value(&look).ok();
        let shown = held.clone();
        // UIC-112/119: the status light keys the row like Operandi's own.
        // What it asks for waits until the channel is there.
        let waiting = form::rows::take_anim_requests();
        if value.is_ok() && !keys.is_empty() {
            self.anim_row_keys(&keys, changed);
        }
        let (response, next) = ui
            .gated_ui(why, |ui| field_row(ui, &look, shown, &[]))
            .inner;
        let asked = form::rows::take_anim_requests();
        form::rows::give_anim_requests(waiting);
        self.form_rects.insert(section.key(name), response.rect);
        self.run_created_requests(ui, field, name, &targets, asked);
        let Some(next) = next.map(|v| in_range(&row, v)) else {
            return;
        };
        if Some(&next) == held.as_ref() {
            return;
        }
        // A channel Operandi has itself, not one the row made.
        if held.is_some() && user_channel(&self.editor.scene, id, name).is_none() {
            self.set_kit_section_channel(ui, id, name, &row, &next, response.dragged());
            return;
        }
        match self.missing_lines(field, name, &targets) {
            Ok(mut lines) => {
                lines.extend(
                    targets
                        .iter()
                        .flat_map(|item| set_lines(*item, name, &next)),
                );
                self.run_kit_channel_lines(ui, id, name, &lines, response.dragged());
            }
            Err(why) => form::rows::note(ui, &why),
        }
    }

    /// Why the row can't be edited: its item is locked, or something else
    /// drives the channel (CP-54).
    fn created_gate(&self, keys: &[ChannelKey], locked: bool) -> Option<&'static str> {
        let scene = &self.editor.scene;
        let driven = |k: &ChannelKey| rig::driven_by(scene, k.item, &k.channel).is_some();
        crate::unavailable::unless(!locked, crate::unavailable::LOCKED).or_else(|| {
            crate::unavailable::unless(!keys.iter().any(driven), crate::anim::channel_row::DRIVEN)
        })
    }

    /// The lines that add the row's channel to each of `targets` without it.
    fn missing_lines(&self, field: &FieldDecl, name: &str, targets: &[u64]) -> Result<Vec<String>> {
        let scene = &self.editor.scene;
        let mut lines = Vec::new();
        for item in targets {
            if channels::get(scene, Target::Item(*item), name).is_err()
                && user_channel(scene, *item, name).is_none()
            {
                lines.extend(field.create_lines(*item)?);
            }
        }
        Ok(lines)
    }

    /// Runs what the row's light and menu asked for. A key or a pasted
    /// value on a channel that isn't there yet adds it first, in the same
    /// undo step; a channel that isn't there can't be picked or copied.
    fn run_created_requests(
        &mut self,
        ui: &Ui,
        field: &FieldDecl,
        name: &str,
        targets: &[u64],
        asked: Vec<String>,
    ) {
        if asked.is_empty() {
            return;
        }
        let missing = match self.missing_lines(field, name, targets) {
            Ok(missing) => missing,
            Err(why) => {
                self.status = why;
                return;
            }
        };
        if missing.is_empty() {
            return form::rows::give_anim_requests(asked);
        }
        let makes = |line: &String| MAKES_THE_CHANNEL.iter().any(|m| line.starts_with(m));
        let edits: Vec<String> = asked.into_iter().filter(makes).collect();
        if !edits.is_empty() {
            let lines = [missing, edits].concat();
            self.run_kit_channel_lines(ui, targets[0], name, &lines, false);
        }
    }
}

/// The requests of a channel row that need its channel and may add it.
const MAKES_THE_CHANNEL: [&str; 3] = [
    "operandi.key.toggle",
    "operandi.key.set",
    "operandi.channel.paste",
];
