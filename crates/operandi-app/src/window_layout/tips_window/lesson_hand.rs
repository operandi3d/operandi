//! The pointer of a lesson's film (UIC-334): it shows from the first step to
//! the last, goes from one place to the next and clicks there, so the person
//! can follow what does what. Show Me has it only where a ring can't say it
//! (`lesson_mouse.rs`).
//!
//! What a step rings or plays says where it is (`ringed`, `at`); the film
//! draws it, by its own clock.
use super::lesson::{Step, VIEW};
use super::lesson_film::{self, Film};
use super::lesson_play::Playing;
use crate::window_layout::ghost_pointer::{self, ease};
use crate::window_layout::show_where;
use crate::*;

/// The way to a place, and how long a click is seen (seconds).
const GLIDE: f64 = 0.8;
const CLICK: f64 = 0.35;
/// From the click on a button that opens a menu to the one in it.
const PICK: f64 = 1.1;
/// How long its words stay after a click.
const WORDS: f64 = 0.8;
const ROOM: f32 = 10.;
/// Where it comes in from, off the middle of the view.
const FROM: Vec2 = vec2(70., 90.);

/// Where the step that is on has it.
pub(super) struct Hand {
    /// Where it was as the step began, and is now.
    start: Pos2,
    pub(super) at: Pos2,
    down: bool,
    /// The button the step is about, or its spot in the view.
    target: Option<Target>,
    /// When it clicks, and whether it has.
    press: f64,
    pressed: bool,
    /// A drag or a menu path moves it in this step.
    led: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Target {
    rect: Rect,
    /// It opens a menu, which has the command.
    opens: bool,
}

/// What the step drew since the film's last frame.
#[derive(Clone, Copy, Default)]
struct Told {
    start: Pos2,
    target: Option<Target>,
    at: Option<(Pos2, bool)>,
}

fn told_id() -> Id {
    Id::new("lesson film hand")
}

fn tell(ctx: &Context, what: impl FnOnce(&mut Told)) {
    if lesson_film::is_on(ctx) {
        ctx.data_mut(|d| what(d.get_temp_mut_or_default(told_id())));
    }
}

/// The ring is round `rect`, which opens a menu with the command or runs it.
pub(crate) fn ringed(ctx: &Context, rect: Rect, opens: bool) {
    // In a window of its own its place isn't one in the main window.
    if ctx.viewport_id() == egui::ViewportId::ROOT {
        tell(ctx, |told| told.target = Some(Target { rect, opens }));
    }
}

/// A drag or a menu path has its pointer at `at`. False outside a film: then
/// it draws its own.
pub(crate) fn leads(ctx: &Context, at: Pos2, down: bool) -> bool {
    tell(ctx, |told| told.at = Some((at, down)));
    lesson_film::is_on(ctx)
}

/// In a film, where the pointer was as the step began.
pub(crate) fn start(ctx: &Context) -> Option<Pos2> {
    let told = ctx.data(|d| d.get_temp::<Told>(told_id()));
    told.filter(|_| lesson_film::is_on(ctx))
        .map(|told| told.start)
}

/// What is picked in the menu that the step's button opens.
fn picked(step: &Step) -> Option<&str> {
    let line = step.show.last().filter(|line| !line.contains(['.', ':']))?;
    let rest = line.strip_prefix(&step.at).map(str::trim_start);
    Some(rest.filter(|rest| !rest.is_empty()).unwrap_or(line))
}

impl Hand {
    pub(super) fn new(view: Rect) -> Hand {
        let at = view.center() + FROM;
        Hand {
            start: at,
            at,
            down: false,
            target: None,
            press: 0.,
            pressed: false,
            led: false,
        }
    }

    /// A step begins: it goes on from where it is.
    pub(super) fn begin(&mut self, ctx: &Context) {
        *self = Hand {
            start: self.at,
            at: self.at,
            ..Hand::new(Rect::ZERO)
        };
        let told = Told {
            start: self.at,
            ..Told::default()
        };
        ctx.data_mut(|d| d.insert_temp(told_id(), told));
    }

    /// Where the menu's entry is drawn, under its button.
    fn entry(&self, painter: &egui::Painter, words: &str) -> Option<Rect> {
        let target = self.target.filter(|target| target.opens)?;
        let size = ghost_pointer::label_size(painter, words);
        let at = target.rect.left_bottom() + vec2(0., ROOM);
        Some(Rect::from_min_size(at, size))
    }

    /// On its way to the click, and after it.
    fn goes(&mut self, now: f64, entry: Option<Rect>) {
        let Some(target) = self.target else {
            return;
        };
        let way = |from: Pos2, to: Pos2, over: f64, takes: f64| {
            from.lerp(to, ease(1. - (over - now) / takes))
        };
        let button = target.rect.center();
        let Some(entry) = entry else {
            self.at = way(self.start, button, self.press, GLIDE);
            self.down = (0. ..CLICK).contains(&(now - self.press));
            return;
        };
        let opens = self.press - PICK;
        self.at = if now < opens + CLICK {
            way(self.start, button, opens, GLIDE)
        } else {
            // At its end, so its words can be read.
            let end = entry.right_center() + vec2(-6., 4.);
            way(button, end, self.press, PICK - CLICK)
        };
        let clicks = [opens, self.press];
        self.down = clicks.iter().any(|at| (0. ..CLICK).contains(&(now - at)));
    }

    #[cfg(test)]
    pub(super) fn now(&self) -> (Pos2, bool) {
        (self.at, self.down)
    }
}

impl Operandi {
    /// Before the step's commands: where it has to go, and time to get there.
    pub(super) fn hand_looks(&self, ctx: &Context, on: &mut Playing) {
        let (Some(film), Some(demo)) = (&mut on.film, &mut on.demo) else {
            return;
        };
        let step = &on.lesson.steps[demo.step];
        let hand = &mut film.hand;
        if hand.pressed {
            return;
        }
        let told = ctx.data(|d| d.get_temp::<Told>(told_id()));
        let target = if step.at == VIEW {
            let spot = Rect::from_center_size(self.mouse_start(step), Vec2::ZERO);
            Some(Target {
                rect: spot,
                opens: false,
            })
        } else {
            told.and_then(|told| told.target)
        };
        if let Some(target) = target {
            if hand.target.is_none() {
                let opens = target.opens && picked(step).is_some();
                let takes = GLIDE + if opens { PICK } else { 0. };
                demo.next = demo.next.max(lesson_film::now(ctx) + takes);
            }
            hand.target = Some(target);
        }
        hand.press = demo.next;
    }

    /// Draws it, on top of everything.
    pub(super) fn hand_frame(&self, ctx: &Context, film: &mut Film, step: &Step, left: usize) {
        let now = lesson_film::now(ctx);
        let painter = show_where::painter(ctx);
        let hand = &mut film.hand;
        hand.pressed |= left < step.show.len();
        let mut led = None;
        tell(ctx, |told| led = told.at.take());
        hand.led |= led.is_some();
        hand.down = false;
        if let Some((at, down)) = led {
            (hand.at, hand.down) = (at, down);
        } else if !hand.led {
            let words = picked(step).unwrap_or_default();
            let entry = hand.entry(&painter, words).filter(|_| !words.is_empty());
            hand.goes(now, entry);
            let after = now - hand.press;
            if let Some(entry) = entry.filter(|_| (CLICK - PICK..WORDS).contains(&after)) {
                let lit = entry.contains(hand.at);
                ghost_pointer::label(&painter, entry.min, words, lit, 1.);
            }
            if step.at == VIEW && step.mark.is_some() && (-CLICK..WORDS).contains(&after) {
                ghost_pointer::label(&painter, hand.at + vec2(24., 14.), "Click", true, 1.);
            }
            if hand.target.is_some() && after < WORDS {
                lesson_film::repaint(ctx);
            }
        }
        ghost_pointer::draw(&painter, hand.at, hand.down, 1.);
    }
}
