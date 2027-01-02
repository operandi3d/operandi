//! Watch (UIC-334): a whole lesson played once like a short film, with pause
//! and three speeds, before the person tries it.
//!
//! - It is Show Me going on to the end (`lesson_play.rs`), and it leaves each
//!   result up until there was time to read the step.
//! - Its pointer shows all the time and goes to each step (`lesson_hand.rs`).
//! - The ring, the menu path, the drawn pointer, the camera and the player all
//!   take the time from [`now`]. While a film is on that is the film's own
//!   clock, so Pause holds all of them and a speed changes all of them.
//! - Watching changes nothing: a press or a key pauses, and what it did to the
//!   practice scene or its view is put back. The 3D views lie under a
//!   [`shield`], so a drag there never starts.
//! - Watching isn't doing either: no ticks and no burst. At its end, or when it
//!   is stopped, the lesson waits at step 1. Watched from inside a lesson, it
//!   waits where the person was, with their scene as they had it.
use super::lesson::{Detail, Lesson};
use super::lesson_hand::Hand;
use super::lesson_play::{Demo, Did as Play, Playing};
use super::lesson_ui::{PRACTICE, SMALL, TEXT_SIZE, text};
use super::ui::record;
use crate::camera::ViewPose;
use crate::controls::dropdown::ComboBox;
use crate::toolbox::{Category, ToolSet};
use crate::window_layout::panel_registry::PanelKind;
use crate::window_layout::show_where::ShowWhere;
use crate::*;

/// Words read in a second, from when the step is lit, and the least its result
/// stays up (seconds).
const WORDS: f64 = 4.;
const LEAST: f64 = 1.;

/// The bar with the film's buttons: their height, the room round them, and how
/// wide the speed and Stop are. Play has the rest.
const BAR_BUTTON: f32 = 34.;
const BAR_PAD: f32 = 8.;
const SPEED: f32 = 56.;
const STOP: f32 = 48.;

const YOUR_TURN: &str = "Now you try.";

/// How fast a film runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Speed {
    Half,
    Normal,
    Double,
}

impl Speed {
    const ALL: [Speed; 3] = [Speed::Half, Speed::Normal, Speed::Double];

    fn label(self) -> &'static str {
        match self {
            Speed::Half => "0.5x",
            Speed::Normal => "1x",
            Speed::Double => "2x",
        }
    }

    fn times(self) -> f64 {
        match self {
            Speed::Half => 0.5,
            Speed::Normal => 1.,
            Speed::Double => 2.,
        }
    }
}

/// What was done with a film.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Did {
    /// The film of the lesson at this place in `Lesson::all()`.
    Watch(usize),
    /// The film of the lesson that is on, from inside it.
    Preview,
    /// The film of the lesson that is on.
    Again,
    Pause,
    Play,
    Speed(Speed),
    /// To the start of this step.
    Jump(usize),
    Stop,
    /// From the page after the film to the lesson's first step.
    Try,
}

/// A film that is on.
pub(super) struct Film {
    /// Its clock, and the app's when that last moved.
    now: f64,
    last: f64,
    speed: Speed,
    pub(super) paused: bool,
    /// The practice scene after the last command, its revision, and how far
    /// the film was: the step and the commands left in it.
    held: Box<Editor>,
    revision: u64,
    at: (usize, usize),
    /// The view now, and as the person had it.
    view: u32,
    pose: ViewPose,
    home: ViewPose,
    /// The person's own practice scene, when they watch from inside a lesson.
    own: Option<Box<Editor>>,
    /// The tool bar's tab before the ring went to others.
    tab: (ToolSet, Category, bool),
    pub(super) hand: Hand,
    /// The line that is lit, by its last step, and since when.
    lit: Option<(usize, f64)>,
    /// The ring, while another scene is open.
    ring: Option<ShowWhere>,
}

/// What the page tells the film each frame it draws.
#[derive(Default)]
pub(super) struct FromPage {
    /// Where a press is the film's own, in the page's window.
    controls: Vec<Rect>,
    /// What was pressed in a window of the page's own.
    pressed: Pressed,
    /// The speed menu is open: Esc closes that.
    menu: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pressed {
    esc: bool,
    /// Another key, or the pointer outside the film's buttons.
    other: bool,
}

impl Pressed {
    /// As the window of `ctx` got it, whoever took it since.
    fn of(ctx: &Context, controls: &[Rect]) -> Pressed {
        let mut pressed = Pressed::default();
        ctx.input(|i| {
            for event in &i.raw.events {
                match event {
                    Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        ..
                    } => pressed.esc = true,
                    Event::Key { pressed: true, .. }
                    | Event::Copy
                    | Event::Cut
                    | Event::Paste(_) => pressed.other = true,
                    Event::PointerButton {
                        pos, pressed: true, ..
                    } => pressed.other |= !controls.iter().any(|r| r.contains(*pos)),
                    _ => {}
                }
            }
        });
        pressed
    }
}

/// The film's clock, for everything that draws by it.
#[derive(Clone, Copy, Default)]
struct Clock {
    now: f64,
    paused: bool,
}

fn clock_id() -> Id {
    Id::new("lesson film clock")
}

fn clock(ctx: &Context) -> Option<Clock> {
    ctx.data(|d| d.get_temp(clock_id()))
}

/// The time a lesson goes by: the film's while one is on, else the app's.
pub(crate) fn now(ctx: &Context) -> f64 {
    clock(ctx).map_or_else(|| ctx.input(|i| i.time), |clock| clock.now)
}

/// Whether a film is on: then no press ends the ring.
pub(crate) fn is_on(ctx: &Context) -> bool {
    clock(ctx).is_some()
}

/// Draws the next frame of something that moves by [`now`].
pub(crate) fn repaint(ctx: &Context) {
    if !clock(ctx).is_some_and(|clock| clock.paused) {
        ctx.request_repaint();
    }
}

/// How long the result of `step` stays up, `lit` seconds after its line was
/// lit: until its words can have been read. Before the last step of a line
/// there is time left for that.
pub(super) fn reading(lesson: &Lesson, detail: Detail, step: usize, lit: f64) -> f64 {
    let lines = lesson.lines(detail);
    let line = lines.iter().find(|line| step == line.last);
    let count = |text: &str| text.split_whitespace().count();
    let words = line.map_or(0, |line| count(line.text) + count(line.why));
    (words as f64 / WORDS - lit).max(LEAST)
}

impl Film {
    /// `step` begins: its line is lit now, unless it was for the step before.
    pub(super) fn begins(&mut self, lesson: &Lesson, detail: Detail, step: usize) {
        let lines = lesson.lines(detail);
        let last = lines
            .iter()
            .map(|line| line.last)
            .find(|last| step <= *last);
        if let Some(last) = last
            && self.lit.is_none_or(|(line, _)| line != last)
        {
            self.lit = Some((last, self.now));
        }
    }

    /// Seconds since the line was lit.
    pub(super) fn lit_for(&self) -> f64 {
        self.lit.map_or(0., |(_, since)| self.now - since)
    }

    fn tick(&mut self, ctx: &Context) {
        let time = ctx.input(|i| i.time);
        if !self.paused {
            self.now += (time - self.last) * self.speed.times();
        }
        self.last = time;
        self.tell(ctx);
    }

    fn tell(&self, ctx: &Context) {
        let clock = Clock {
            now: self.now,
            paused: self.paused,
        };
        ctx.data_mut(|d| d.insert_temp(clock_id(), clock));
    }

    /// Its clock, `seconds` on.
    #[cfg(test)]
    pub(super) fn hurry(&mut self, seconds: f64) {
        self.last -= seconds;
    }
}

/// Lies over the 3D views, so no press, drag or hover reaches them.
fn shield(ctx: &Context, views: Rect) {
    if !views.is_positive() {
        return;
    }
    egui::Area::new(Id::new("lesson film shield"))
        .order(egui::Order::Foreground)
        .fixed_pos(views.min)
        .constrain(false)
        .show(ctx, |ui| {
            ui.allocate_exact_size(views.size(), Sense::click_and_drag());
        });
}

impl Operandi {
    pub(super) fn do_film(&mut self, ctx: &Context, did: Did) {
        match did {
            Did::Watch(place) => {
                self.do_lesson(ctx, Play::Start(place));
                let lesson = &Lesson::all()[place];
                let on = self.tips.lessons.on.as_ref();
                if on.is_some_and(|on| std::sync::Arc::ptr_eq(&on.lesson, lesson)) {
                    self.begin_film(ctx, false);
                }
            }
            Did::Preview => self.begin_film(ctx, true),
            Did::Again => {
                self.do_lesson(ctx, Play::Again);
                self.begin_film(ctx, false);
            }
            Did::Try => {
                if let Some(on) = &mut self.tips.lessons.on {
                    on.watched = false;
                }
            }
            Did::Pause | Did::Play | Did::Speed(_) => {
                let on = self.tips.lessons.on.as_mut();
                if let Some(film) = on.and_then(|on| on.film.as_mut()) {
                    match did {
                        Did::Speed(speed) => film.speed = speed,
                        _ => film.paused = did == Did::Pause,
                    }
                }
            }
            Did::Jump(_) | Did::Stop => {
                let Some(mut on) = self.tips.lessons.on.take() else {
                    return;
                };
                if self.in_lesson(&on) && on.film.is_some() {
                    match did {
                        Did::Jump(step) => self.jump_to(ctx, &mut on, step),
                        _ => self.end_film(ctx, &mut on),
                    }
                }
                self.tips.lessons.on = Some(on);
            }
        }
    }

    /// Plays the lesson that is on, from its first step. `inside`: the person
    /// is doing it, and goes on from where they are afterwards.
    fn begin_film(&mut self, ctx: &Context, inside: bool) {
        let Some(mut on) = self.tips.lessons.on.take() else {
            return;
        };
        let ready = if inside {
            !on.finished() && !on.showing()
        } else {
            on.done == 0
        };
        if self.in_lesson(&on) && ready && on.film.is_none() {
            let time = ctx.input(|i| i.time);
            let own = inside.then(|| Box::new(self.editor.clone()));
            if inside {
                self.camera_home(&mut on);
                self.put_scene(on.takes[0].clone());
            }
            let pose = self.camera.pose();
            let film = Film {
                now: time,
                last: time,
                speed: Speed::Normal,
                paused: false,
                held: Box::new(self.editor.clone()),
                revision: self.editor.revision,
                at: (0, 0),
                view: self.active_view,
                pose,
                home: pose,
                own,
                hand: Hand::new(self.viewport_rect),
                lit: None,
                tab: (self.layouts.tool_set, self.category, self.layouts.uv_tab),
                ring: None,
            };
            film.tell(ctx);
            on.film = Some(film);
            on.watched = false;
            on.note = "";
            let mut demo = Demo::new(&self.editor, 0);
            demo.rest = true;
            self.begin_step(ctx, &mut on, &mut demo);
            on.demo = Some(demo);
        }
        self.tips.lessons.on = Some(on);
    }

    fn jump_to(&mut self, ctx: &Context, on: &mut Playing, step: usize) {
        let Some(mut demo) = on.demo.take() else {
            return;
        };
        if let Some(scene) = on
            .takes
            .get(step)
            .filter(|_| step < on.lesson().steps.len())
        {
            self.put_scene(scene.clone());
            demo.step = step;
            if let Some(film) = &mut on.film {
                film.lit = None;
            }
            self.begin_step(ctx, on, &mut demo);
        }
        on.demo = Some(demo);
    }

    /// The film is over: the practice scene and its view are as before it, and
    /// the lesson waits at the step it was at.
    fn end_film(&mut self, ctx: &Context, on: &mut Playing) {
        let Some(film) = on.film.take() else {
            return;
        };
        on.demo = None;
        on.away = None;
        ctx.data_mut(|d| d.remove_temp::<Clock>(clock_id()));
        self.end_show_where();
        self.put_scene(film.own.map_or_else(|| on.takes[0].clone(), |own| *own));
        self.camera.restore_pose(film.home);
        (self.layouts.tool_set, self.category, self.layouts.uv_tab) = film.tab;
        ctx.request_repaint();
    }

    /// The last result was up long enough.
    pub(super) fn film_is_over(&mut self, ctx: &Context, on: &mut Playing) {
        let inside = on.film.as_ref().is_some_and(|film| film.own.is_some());
        self.end_film(ctx, on);
        if inside {
            on.note = YOUR_TURN;
        } else {
            on.watched = true;
        }
    }

    /// Before the lesson's frame: what was pressed, and the clock. `asked`:
    /// one of the page's buttons was, maybe with a key.
    pub(super) fn film_frame_begin(&mut self, ctx: &Context, asked: bool) {
        let page = std::mem::take(&mut self.tips.lessons.film_page);
        let Some(mut on) = self.tips.lessons.on.take() else {
            ctx.data_mut(|d| d.remove_temp::<Clock>(clock_id()));
            return;
        };
        let here = self.in_lesson(&on);
        let Some(film) = &mut on.film else {
            ctx.data_mut(|d| d.remove_temp::<Clock>(clock_id()));
            self.tips.lessons.on = Some(on);
            return;
        };
        if self.tips.open.is_none() && !self.registry_panel_open(PanelKind::Tips) {
            // Nothing is left to stop it with.
            self.tips.lessons.on = Some(on);
            self.stop_lesson();
            self.end_show_where();
            ctx.request_repaint();
            return;
        }
        if !here {
            film.paused = true;
            if film.ring.is_none() {
                film.ring = Some(std::mem::take(&mut self.show_where));
            }
        } else {
            if let Some(ring) = film.ring.take() {
                self.show_where = ring;
            }
            let pressed = Pressed::of(ctx, &page.controls);
            let changed = self.editor.revision != film.revision;
            if (pressed.esc || page.pressed.esc) && !asked && !page.menu {
                self.end_film(ctx, &mut on);
                self.tips.lessons.on = Some(on);
                return;
            }
            let other = pressed.other || page.pressed.other;
            film.paused |= (other && !asked) || changed && !asked;
            if changed && !asked || pressed.other {
                self.put_scene(Editor::clone(&film.held));
                film.revision = self.editor.revision;
            }
            self.hold_view(film);
        }
        film.tick(ctx);
        if here {
            self.hand_looks(ctx, &mut on);
        }
        self.tips.lessons.on = Some(on);
    }

    /// The view is the film's too, paused or not.
    fn hold_view(&mut self, film: &Film) {
        self.navigation = None;
        if self.active_view != film.view {
            self.activate_view(film.view);
        }
        if self.camera.pose() != film.pose {
            self.camera.restore_pose(film.pose);
        }
    }

    /// After the lesson's frame: keeps what the film itself did.
    pub(super) fn film_frame_end(&mut self, ctx: &Context, on: &mut Playing) {
        if !self.in_lesson(on) {
            return;
        }
        let (Some(film), Some(demo)) = (&mut on.film, &on.demo) else {
            return;
        };
        let at = (demo.step, demo.lines.len());
        if self.editor.revision != film.revision || at != film.at {
            *film.held = self.editor.clone();
            film.revision = self.editor.revision;
            film.at = at;
        }
        film.pose = self.camera.pose();
        let step = &on.lesson.steps[demo.step];
        self.hand_frame(ctx, film, step, demo.lines.len());
        // Drawn in the main window where the system has no others, the page
        // would be under it.
        if self.tips.open.is_none() || !ctx.embed_viewports() {
            let views = self.view_rects.values();
            shield(ctx, views.fold(Rect::NOTHING, |all, r| all.union(*r)));
        }
        if !film.paused {
            let left = (demo.next - film.now).max(0.) / film.speed.times();
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
    }

    /// Under the steps: the film's buttons, or what comes after it. `steps`:
    /// where the steps are, which go to their part of the film.
    pub(super) fn film_page(&mut self, ui: &mut Ui, on: &Playing, steps: Rect) -> Option<Play> {
        let mut did = None;
        let Some(film) = &on.film else {
            text(ui, YOUR_TURN, TEXT_SIZE, theme::text());
            let buttons = ui.horizontal_wrapped(|ui| {
                let tip = "Starts the lesson at its first step";
                button(ui, &mut did, "Start Lesson", tip, Play::Film(Did::Try));
                let tip = "Plays the film again from its beginning";
                button(ui, &mut did, "Watch Again", tip, Play::Film(Did::Again));
                let tip = "Closes the practice scene and goes back to yours";
                button(ui, &mut did, "Back to My Scene", tip, Play::Stop);
            });
            self.keep_in_view(ui, on, buttons.response.rect);
            text(ui, PRACTICE, SMALL, theme::weak_text());
            return did;
        };
        self.keep_step_in_view(ui, on);
        let (bar, menu) = player_bar(ui, film, &mut did);
        let shown = ui.clip_rect();
        let mut controls = vec![bar, steps.intersect(shown)];
        controls.extend(menu);
        let own_window = ui.ctx().viewport_id() != egui::ViewportId::ROOT;
        let pressed = if own_window {
            Pressed::of(ui.ctx(), &controls)
        } else {
            Pressed::default()
        };
        self.tips.lessons.film_page = FromPage {
            pressed,
            controls: if own_window { Vec::new() } else { controls },
            menu: menu.is_some(),
        };
        did
    }

    /// Scrolls to the lit step when another one is on, clear of the bar.
    fn keep_step_in_view(&self, ui: &mut Ui, on: &Playing) {
        let lines = on.lesson().lines(on.detail);
        let line = lines.iter().position(|line| on.step() <= line.last);
        let id = ui.id().with(("lesson step", line.unwrap_or(0)));
        let Some(row) = ui.ctx().read_response(id).map(|row| row.rect) else {
            return;
        };
        // A row grows once it is lit, so its height counts too.
        let shows = (on.step(), row.height() as i32);
        let id = Id::new("lesson film shows");
        let before = ui.data_mut(|d| {
            let before = d.get_temp(id);
            d.insert_temp(id, shows);
            before
        });
        if before != Some(shows) {
            let mut area = row;
            area.max.y += bar_height(ui) + BAR_PAD;
            ui.scroll_to_rect_animation(area, None, egui::style::ScrollAnimation::none());
        }
    }
}

fn note(ui: &Ui) -> std::sync::Arc<Galley> {
    let (font, width) = (FontId::proportional(SMALL), ui.max_rect().width());
    let words = PRACTICE.to_owned();
    ui.painter().layout(words, font, theme::weak_text(), width)
}

fn bar_height(ui: &Ui) -> f32 {
    BAR_PAD * 3. + BAR_BUTTON + note(ui).size().y
}

/// The film's buttons, in a bar that stays at the bottom of the page however
/// it scrolls. Gives where it is, and its open speed menu.
fn player_bar(ui: &mut Ui, film: &Film, did: &mut Option<Play>) -> (Rect, Option<Rect>) {
    let height = bar_height(ui);
    // The page can scroll its last words clear of the bar.
    ui.allocate_space(vec2(1., height));
    let (page, shown) = (ui.max_rect(), ui.clip_rect());
    let side = page.left() - shown.left();
    let right = (page.right() + side).min(shown.right());
    let bar = Rect::from_min_max(
        pos2(shown.left(), shown.bottom() - height),
        pos2(right, shown.bottom()),
    );
    // Takes what would reach the steps under it.
    ui.interact(bar, ui.id().with("film bar"), Sense::click_and_drag());
    ui.painter()
        .rect_filled(bar, 0., theme::workspace::tab_strip());
    let edge = Stroke::new(1_f32, theme::border());
    ui.painter().hline(bar.x_range(), bar.top(), edge);

    let row = Rect::from_min_size(
        pos2(page.left(), bar.top() + BAR_PAD),
        vec2(page.width(), BAR_BUTTON),
    );
    let words = note(ui);
    let under = pos2(row.left(), row.bottom() + BAR_PAD);
    ui.painter().galley(under, words, theme::weak_text());
    let layout = egui::Layout::left_to_right(Align::Center);
    let mut ui = ui.new_child(UiBuilder::new().max_rect(row).layout(layout));
    ui.spacing_mut().item_spacing.x = BAR_PAD;
    ui.spacing_mut().interact_size.y = BAR_BUTTON;

    let (name, tip, play) = if film.paused {
        ("Play", "Goes on from here", Did::Play)
    } else {
        let tip = "Holds the film still. So does a click or a key";
        ("Pause", tip, Did::Pause)
    };
    let fill = ui.visuals().selection.bg_fill;
    let ink = ui.visuals().selection.stroke.color;
    let words = egui::RichText::new(name).size(TEXT_SIZE).color(ink);
    let size = vec2(row.width() - SPEED - STOP - 2. * BAR_PAD, BAR_BUTTON);
    let main = ui.add(Button::new(words).fill(fill).min_size(size));
    record(name, main.rect);
    if main.on_hover_text(tip).clicked() {
        *did = Some(Play::Film(play));
    }
    let menu = ComboBox::from_id_salt("film speed")
        .width(SPEED)
        .selected_text(film.speed.label())
        .show_ui(&mut ui, |ui| {
            for speed in Speed::ALL {
                let choice = ui.selectable_label(film.speed == speed, speed.label());
                record(speed.label(), choice.rect);
                if choice.clicked() {
                    *did = Some(Play::Film(Did::Speed(speed)));
                }
            }
            ui.min_rect().expand(BAR_PAD)
        });
    record("speed", menu.response.rect);
    menu.response.on_hover_text("How fast the film plays");
    let stop = ui.add(Button::new("Stop").min_size(vec2(STOP, BAR_BUTTON)));
    record("Stop", stop.rect);
    let tip = if film.own.is_some() {
        "Ends the film. Your practice scene comes back as you left it"
    } else {
        "Ends the film. The lesson then waits at its first step"
    };
    if stop.on_hover_text(tip).clicked() {
        *did = Some(Play::Film(Did::Stop));
    }
    (bar, menu.inner)
}

fn button(ui: &mut Ui, did: &mut Option<Play>, name: &'static str, tip: &str, play: Play) {
    let button = ui.button(name).on_hover_text(tip);
    record(name, button.rect);
    if button.clicked() {
        *did = Some(play);
    }
}
