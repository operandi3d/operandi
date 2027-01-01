//! The card F1 shows for what was clicked (UIC-06): what it is, why it can't
//! run now, and the ways on: its lesson, its button, its User Guide page.
//! It goes at the next click elsewhere or key, which do what they always do.
//!
//! The words are the first paragraph of the guide page about the command
//! (built in by build.rs), else the command's one line in the registry.
use super::help_mode::COMMAND;
use crate::*;
use operandi_core::command_registry::{Entry, find};

/// Title, first paragraph, help ids.
type Page = (&'static str, &'static str, &'static [&'static str]);
const PAGES: &[Page] = include!(concat!(env!("OUT_DIR"), "/guide_words.rs"));

const WIDTH: f32 = 320.;
const AWAY: Vec2 = vec2(12., 16.);
/// The card says this much of a long paragraph, in whole sentences.
const MOST: usize = 320;

pub(crate) struct Card {
    pub(crate) id: String,
    pub(super) title: String,
    pub(super) words: String,
    /// Where the click was; a menu entry's has no place.
    at: Option<Pos2>,
    /// The button itself was clicked, so there is nothing to point at.
    is_control: bool,
    lesson: bool,
    /// Where it drew, once it has.
    pub(super) area: Option<Rect>,
}

#[derive(Clone, Copy)]
enum Did {
    Lesson,
    Where,
    Guide,
}

#[cfg(test)]
thread_local! {
    /// Where the buttons drew.
    pub(super) static RECTS: std::cell::RefCell<Vec<(&'static str, Rect)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What to call command `entry`: its phrase, or the page's title.
fn name_of(entry: &Entry) -> String {
    let names = entry.aliases.iter().chain(&entry.spelled);
    let mut phrases = [&entry.name].into_iter().chain(names);
    let phrase = phrases.find(|n| !n.contains('.') && n.starts_with(char::is_uppercase));
    phrase.map_or_else(|| spaced(entry.name), |name| (*name).to_owned())
}

/// "Report Bug" for `operandi.help.reportBug`.
fn spaced(name: &str) -> String {
    let last = name.rsplit('.').next().unwrap_or(name);
    let mut out = String::new();
    for c in last.chars() {
        if out.is_empty() {
            out.extend(c.to_uppercase());
        } else {
            if c.is_uppercase() {
                out.push(' ');
            }
            out.push(c);
        }
    }
    out
}

/// Whole sentences of `words`, at most [`MOST`] characters, one at least.
fn shortened(words: &str) -> &str {
    if words.len() <= MOST {
        return words;
    }
    let ends = words.match_indices(". ").map(|(i, _)| i + 1);
    let mut last = None;
    for end in ends {
        if last.is_some() && end > MOST {
            break;
        }
        last = Some(end);
    }
    last.map_or(words, |end| &words[..end])
}

/// Title and words for help id `id`, if there are any.
pub(super) fn words_for(id: &str) -> Option<(String, String)> {
    let entry = find(id);
    let same = |other: &str| {
        other.eq_ignore_ascii_case(id)
            || entry.is_some_and(|e| find(other).is_some_and(|o| o.name == e.name))
    };
    let pages = || {
        PAGES
            .iter()
            .filter(|(_, _, ids)| ids.iter().any(|i| same(i)))
    };
    // A page lists more ids than it is about: the first, and its title.
    let about = pages()
        .find(|(title, ..)| same(title))
        .or_else(|| pages().find(|(_, _, ids)| same(ids[0])));
    let title = || entry.map_or_else(|| id.to_owned(), name_of);
    if let Some((_, words, _)) = about {
        return Some((title(), shortened(words).to_owned()));
    }
    let help = entry.map(|e| e.help).filter(|help| !help.is_empty());
    help.map(|help| (title(), help.to_owned()))
}

impl Operandi {
    /// Shows the card for `id` and leaves help mode. With no words for it,
    /// its page opens instead.
    pub(super) fn show_help_card(&mut self, id: &str, at: Option<Pos2>, is_control: bool) {
        let Some((title, words)) = words_for(id) else {
            self.open_help(id);
            return;
        };
        self.leave_help_mode("");
        self.help_mode.card = Some(Card {
            id: id.to_owned(),
            title,
            words,
            at,
            is_control,
            lesson: self.lesson_about(id).is_some(),
            area: None,
        });
    }

    pub(super) fn help_card_frame(&mut self, ctx: &Context) {
        let Some(mut card) = self.help_mode.card.take() else {
            return;
        };
        if let Some(area) = card.area
            && ctx.input(|i| {
                let at = i.pointer.interact_pos();
                let press = i.pointer.any_pressed() && !at.is_some_and(|at| area.contains(at));
                let key = |e: &Event| matches!(e, Event::Key { pressed: true, .. });
                press || i.events.iter().any(key)
            })
        {
            ctx.request_repaint();
            return;
        }
        let view = if self.viewport_rect.is_positive() {
            self.viewport_rect
        } else {
            ctx.content_rect()
        };
        let at = card.at.map_or(view.min + vec2(24., 48.), |at| at + AWAY);
        let shown = egui::Area::new(Id::new("help-card"))
            .order(egui::Order::Foreground)
            .fixed_pos(at)
            .constrain_to(ctx.content_rect().shrink(4.))
            .show(ctx, |ui| {
                let frame = egui::Frame::popup(ui.style()).fill(theme::popup_fill());
                let inside = frame
                    .inner_margin(12)
                    .show(ui, |ui| self.help_card(ui, &card));
                inside.inner
            });
        card.area = Some(shown.response.rect);
        match shown.inner {
            Some(did) => self.leave_help_card(&card.id, did),
            None => self.help_mode.card = Some(card),
        }
    }

    fn help_card(&self, ui: &mut Ui, card: &Card) -> Option<Did> {
        ui.set_width(WIDTH);
        ui.spacing_mut().item_spacing = vec2(8., 8.);
        let entry = find(&card.id);
        let key = self.help_card_key(&card.id, entry);
        ui.horizontal_wrapped(|ui| {
            let title = egui::RichText::new(&card.title).size(18.);
            ui.label(title.color(theme::text()));
            if let Some(key) = key {
                ui.label(egui::RichText::new(key).color(theme::weak_text()));
            }
        });
        ui.label(egui::RichText::new(&card.words).color(theme::text()));
        let state = entry.and_then(|entry| self.line_state(entry.name));
        if let Some(why) = state.and_then(|state| state.unavailable) {
            let words = format!("Not right now: {why}");
            ui.label(egui::RichText::new(words).color(theme::error()));
        }
        let mut did = None;
        ui.horizontal_wrapped(|ui| {
            let mut add = |name: &'static str, what| {
                let button = ui.button(name);
                #[cfg(test)]
                RECTS.with(|r| r.borrow_mut().push((name, button.rect)));
                if button.clicked() {
                    did = Some(what);
                }
            };
            if card.lesson {
                add("Start Lesson", Did::Lesson);
            }
            if entry.is_some_and(|e| e.name != COMMAND) && !card.is_control {
                add("Show Me Where", Did::Where);
            }
            add("Open Guide Page", Did::Guide);
        });
        did
    }

    fn help_card_key(&self, id: &str, entry: Option<&Entry>) -> Option<String> {
        let names = entry.into_iter().flat_map(|e| {
            let names = e.aliases.iter().chain(&e.spelled);
            [&e.name].into_iter().chain(names).copied()
        });
        let mut names = std::iter::once(id).chain(names);
        let key = names.find_map(|n| self.shortcut_binding(n).filter(|key| !key.is_empty()))?;
        Some(input::display_chord(key))
    }

    fn leave_help_card(&mut self, id: &str, did: Did) {
        match did {
            Did::Lesson => self.execute(&format!("operandi.help.lessons about:{{{id}}}")),
            Did::Where => self.show_where(id, id),
            Did::Guide => self.open_help(id),
        }
    }
}
