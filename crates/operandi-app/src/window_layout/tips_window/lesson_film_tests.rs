//! Watching a lesson as a film (UIC-334): it ends where the lesson's own check
//! does, at any speed and with any pause; nothing pressed meanwhile changes
//! the scene or the view; and watching is never counted as doing.
use super::lesson::{Lesson, Seen};
use super::lesson_film::{Did, reading};
use super::lesson_play::{Did as Play, Playing};
use super::lesson_ui::STEP_ROW;
use super::ui::RECTS;
use super::*;
use crate::tests::{box_app, draw, key, pointer};
use std::sync::Arc;

const SIZE: Vec2 = vec2(1440., 900.);
/// More frames than any film here has.
const LONG: usize = 2_000;

struct Test {
    a: Operandi,
    ctx: Context,
}

impl Test {
    /// The Tips panel with the list of lessons, beside a box of the user's own.
    fn new() -> Test {
        let mut t = Test {
            a: box_app(),
            ctx: Context::default(),
        };
        t.a.native_panels = true;
        t.a.tips.launch_done = true;
        t.a.execute("operandi.panel.show kind:{Tips}");
        t.a.execute("operandi.help.lessons");
        t.frames(3);
        t
    }

    /// With the Bevel lesson's film on.
    fn bevel() -> Test {
        let mut t = Test::new();
        t.click("watch");
        assert!(t.on().film.is_some(), "{}", t.a.status);
        t
    }

    /// The film of any lesson, one that doesn't ship too.
    fn film_of(lesson: Lesson) -> Test {
        let mut t = Test::new();
        let started = t.a.start_this(Arc::new(lesson));
        assert!(started.is_ok(), "{}", t.a.status);
        t.film(Did::Again);
        t
    }

    fn frame(&mut self, events: Vec<Event>) {
        draw(&mut self.a, &self.ctx, SIZE, events);
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.frame(vec![]);
        }
    }

    fn film(&mut self, did: Did) {
        self.a.tips.lessons.asked = Some(Play::Film(did));
        self.frame(vec![]);
    }

    fn rect(&self, name: &str) -> Option<Rect> {
        RECTS.with(|r| {
            let rects = r.borrow();
            rects.iter().find(|(n, _)| *n == name).map(|(_, r)| *r)
        })
    }

    fn click(&mut self, name: &str) {
        let rect = self.rect(name);
        self.click_at(rect.unwrap_or_else(|| panic!("no {name}")).center());
    }

    fn click_at(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![pointer(at, true, Modifiers::NONE)]);
        self.frame(vec![pointer(at, false, Modifiers::NONE)]);
        self.frames(2);
    }

    fn click_step(&mut self, step: usize) {
        let row = RECTS.with(|r| {
            let rects = r.borrow();
            let mut rows = rects.iter().filter(|(n, _)| *n == STEP_ROW);
            rows.nth(step).expect("that step has a row").1
        });
        self.click_at(row.center());
    }

    fn on(&self) -> &Playing {
        self.a.tips.lessons.on.as_ref().expect("a lesson is on")
    }

    fn paused(&self) -> bool {
        self.on().film.as_ref().expect("a film is on").paused
    }

    fn points(&self) -> Vec<DVec3> {
        self.a.editor.scene.active().unwrap().mesh.vertices.clone()
    }

    fn polygons(&self) -> usize {
        self.a.editor.scene.active().unwrap().mesh.faces.len()
    }

    /// Lets the film go on until `there`: frame by frame through a drag, and
    /// with less waiting between.
    fn until(&mut self, what: &str, there: impl Fn(&Test) -> bool) {
        for _ in 0..LONG {
            if there(self) {
                return;
            }
            let on = self.a.tips.lessons.on.as_mut().expect("a lesson is on");
            let lines = on.demo.as_ref().map_or(0, |demo| demo.lines.len());
            let drags = on.lesson().steps[on.step()].show.len() > lines && lines > 0;
            if let Some(film) = on.film.as_mut().filter(|_| !drags) {
                film.hurry(0.3);
            }
            self.frame(vec![]);
        }
        panic!("never {what}: step {}, {}", self.on().step(), self.a.status);
    }

    /// To the middle of Bevel's drag.
    fn play_to_drag(&mut self) {
        self.until("in the drag", |t| {
            let left = t.on().demo.as_ref().unwrap().lines.len();
            t.on().step() == 3 && left == 8
        });
    }

    /// The mesh at the end of the last step, and the film to its end.
    fn play_to_end(&mut self) -> Vec<DVec3> {
        let last = self.on().lesson().steps.len() - 1;
        self.until("at the last result", |t| {
            t.on().step() == last && t.on().demo.as_ref().unwrap().lines.is_empty()
        });
        let points = self.points();
        self.until("over", |t| t.on().film.is_none());
        points
    }
}

/// Plays `lesson` and checks the scene after each step, as its own check does.
fn plays_to_its_end(lesson: Lesson) {
    let id = lesson.title.clone();
    let steps = lesson.steps.len();
    let mut t = Test::film_of(lesson);
    for step in 0..steps {
        t.until("at that result", |t| {
            t.on().step() == step && t.on().demo.as_ref().unwrap().lines.is_empty()
        });
        let seen = Seen::of(&t.a);
        assert_eq!(t.on().lesson().steps_done(&seen), step + 1, "{id}");
        assert!(!t.paused(), "{id}: nothing but a press pauses it");
        // On to the next, without the wait.
        let on = t.a.tips.lessons.on.as_mut().unwrap();
        on.film.as_mut().unwrap().hurry(60.);
        t.frame(vec![]);
    }
    t.frame(vec![]);
    assert!(t.on().film.is_none() && t.on().watched, "{id}");
    assert_eq!(t.on().done, 0);
}

#[test]
fn every_lesson_plays_as_a_film() {
    for lesson in Lesson::all() {
        // One that a change elsewhere broke is off the list.
        let fits = lesson.unknown_command().is_none() && box_app().try_this_lesson(lesson).is_ok();
        if fits {
            plays_to_its_end(Lesson::clone(lesson));
        }
    }
}

/// So does one handed over through the MCP Bridge.
#[test]
fn a_lesson_from_an_ai_plays_as_a_film() {
    let mut lesson = Lesson::clone(&Lesson::all()[0]);
    lesson.from_ai = true;
    plays_to_its_end(lesson);
}

/// A lesson file to try, from outside the repository:
/// `OPERANDI_LESSON_FILE=<path> cargo test ... -- --ignored this_file_plays`.
#[test]
#[ignore = "needs OPERANDI_LESSON_FILE"]
fn this_file_plays_as_a_film() {
    let path = std::env::var("OPERANDI_LESSON_FILE").expect("a lesson file");
    let text = std::fs::read_to_string(path).unwrap();
    plays_to_its_end(serde_json::from_str(&text).unwrap());
}

#[test]
fn a_pause_in_the_drag_holds_everything_and_changes_nothing() {
    let whole = Test::bevel().play_to_end();
    let mut t = Test::bevel();
    t.play_to_drag();
    let middle = t.points();
    assert!(t.polygons() == 10 && middle != whole);
    t.click("Pause");
    assert!(t.paused());
    let (held, pointer) = (t.points(), t.on().demo.as_ref().unwrap().pointer(&t.ctx));
    assert!(pointer.is_some_and(|(_, down)| down), "{pointer:?}");
    t.frames(300);
    assert_eq!(t.points(), held);
    assert_eq!(t.on().demo.as_ref().unwrap().pointer(&t.ctx), pointer);
    t.click("Play");
    assert!(!t.paused());
    assert_eq!(t.play_to_end(), whole);
}

#[test]
fn every_speed_ends_with_the_same_mesh() {
    let mut ends = Vec::new();
    for speed in ["0.5x", "1x", "2x"] {
        let mut t = Test::bevel();
        t.click("speed");
        t.click(speed);
        assert!(t.rect(speed).is_none(), "the menu closed");
        assert!(!t.paused(), "its own button");
        let mut frames = 0;
        let left = |t: &Test| t.on().demo.as_ref().unwrap().lines.len();
        t.film(Did::Jump(3));
        let lines = left(&t);
        t.until("in the drag", |t| left(t) < lines);
        while left(&t) > 0 {
            t.frame(vec![]);
            frames += 1;
        }
        ends.push((t.play_to_end(), frames));
    }
    assert!(ends[0].0 == ends[1].0 && ends[1].0 == ends[2].0);
    for pair in ends.windows(2) {
        let times = pair[0].1 as f64 / pair[1].1 as f64;
        assert!((times - 2.).abs() < 0.1, "twice as fast: {times}");
    }
}

#[test]
fn a_click_or_a_key_pauses_and_changes_nothing() {
    let view = |t: &Test| t.a.viewport_rect.center() + vec2(60., 60.);
    let click = |t: &mut Test| t.click_at(view(t));
    let drag = |t: &mut Test| {
        let from = view(t);
        t.frame(vec![Event::PointerMoved(from)]);
        t.frame(vec![pointer(from, true, Modifiers::NONE)]);
        for i in 1..=8 {
            t.frame(vec![Event::PointerMoved(from - vec2(9., 9.) * i as f32)]);
        }
        t.frame(vec![pointer(from, false, Modifiers::NONE)]);
    };
    // Move, Undo's own key and Delete.
    let keys = [Key::W, Key::Z, Key::Delete, Key::Num1];
    for step in [1, 3] {
        let mut t = Test::bevel();
        for act in 0..keys.len() + 2 {
            t.film(Did::Jump(step));
            t.film(Did::Play);
            t.until("at its result", |t| {
                t.on().demo.as_ref().unwrap().lines.is_empty()
            });
            let (scene, camera) = (t.a.editor.scene.clone(), t.a.camera.pose());
            let tool = t.a.editor.session.live.as_ref().map(|live| live.tool);
            match act {
                0 => click(&mut t),
                1 => drag(&mut t),
                n => {
                    let mut event = key(keys[n - 2]);
                    if let Event::Key { modifiers, key, .. } = &mut event
                        && *key == Key::Z
                    {
                        *modifiers = Modifiers::COMMAND;
                    }
                    t.frame(vec![event]);
                }
            }
            t.frames(3);
            assert!(t.paused(), "step {step}, {act}");
            assert!(t.a.editor.scene == scene, "step {step}, {act}");
            assert_eq!(t.a.camera.pose(), camera, "step {step}, {act}");
            let now = t.a.editor.session.live.as_ref().map(|live| live.tool);
            assert_eq!(now, tool, "step {step}, {act}");
            // Nor while it is paused.
            click(&mut t);
            drag(&mut t);
            t.a.execute("Delete");
            t.a.camera.yaw += 1.;
            t.frames(2);
            assert!(
                t.paused() && t.a.editor.scene == scene,
                "step {step}, {act}"
            );
            assert_eq!(t.a.camera.pose(), camera, "step {step}, {act}");
        }
    }
}

/// The bar stays at the bottom and the lit step clear of it, in any size.
#[test]
fn the_bar_fits_and_stays_at_the_bottom() {
    let mut a = box_app();
    a.start_this_lesson(0);
    let ctx = Context::default();
    theme::install(&ctx);
    a.do_film(&ctx, Did::Again);
    for size in [vec2(200., 900.), vec2(240., 300.), vec2(340., 470.)] {
        let area = Rect::from_min_size(Pos2::ZERO, size);
        for step in [0, 4, 1] {
            a.do_film(&ctx, Did::Jump(step));
            for _ in 0..6 {
                let input = RawInput {
                    screen_rect: Some(area),
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    let panel = CentralPanel::default().frame(Frame::NONE);
                    panel.show(ctx, |ui| a.tips_panel(ui, area));
                });
            }
            let rects = RECTS.with(|r| r.borrow().clone());
            let named = |name: &str| rects.iter().find(|(n, _)| *n == name).unwrap().1;
            let bar = ["Pause", "speed", "Stop"].map(named);
            for rect in bar {
                assert!(area.contains_rect(rect), "{size}: {rect}");
                assert!(area.bottom() - rect.bottom() < 60., "{size}: {rect}");
            }
            assert!(bar[0].right() < bar[1].left() && bar[1].right() < bar[2].left());
            let mut rows = rects.iter().filter(|(n, _)| *n == STEP_ROW);
            let lit = rows.nth(step).unwrap().1;
            assert!(
                lit.top() >= 0. && lit.bottom() <= bar[0].top(),
                "{size}, step {step}: {lit}"
            );
        }
    }
}

#[test]
fn a_click_on_a_step_jumps_there_both_ways() {
    let mut t = Test::bevel();
    t.click_step(4);
    assert_eq!((t.on().step(), t.polygons(), t.paused()), (4, 10, false));
    t.click_step(1);
    assert_eq!((t.on().step(), t.polygons(), t.paused()), (1, 6, false));
    assert_eq!(t.a.editor.scene.selection.mode, Mode::Polygon);
    t.click("Pause");
    t.click_step(3);
    assert_eq!((t.on().step(), t.polygons(), t.paused()), (3, 6, true));
    assert!(t.a.editor.session.live.is_some(), "Bevel is open there");
    // The lit one begins again.
    t.click("Play");
    t.play_to_drag();
    t.click_step(3);
    assert_eq!((t.on().step(), t.polygons()), (3, 6));
    let whole = Test::bevel().play_to_end();
    assert_eq!(t.play_to_end(), whole);
}

/// Stop and Esc end the film and leave the lesson at step 1, as it began.
#[test]
fn stop_and_esc_go_back_to_the_first_step() {
    for esc in [false, true] {
        let mut t = Test::bevel();
        let home = t.a.camera.pose();
        t.play_to_drag();
        if esc {
            t.frame(vec![key(Key::Escape)]);
        } else {
            t.click("Stop");
        }
        t.frames(3);
        let on = t.on();
        assert!(on.film.is_none() && !on.showing() && !on.watched);
        assert_eq!((on.done, t.polygons()), (0, 6));
        assert_eq!(t.a.editor.scene.selection.mode, Mode::Item);
        assert!(t.a.editor.session.live.is_none());
        assert_eq!(t.a.camera.pose(), home);
        assert!(!t.a.show_where_on() && t.a.in_practice_scene());
        // And the person can do it.
        t.click("Skip Step");
        assert_eq!(t.on().done, 1);
    }
}

/// Watched from inside a lesson it is a preview: their own scene, undo steps
/// and view are back after it, at the step they were at.
#[test]
fn watch_inside_a_lesson_goes_back_to_the_persons_own_step() {
    for (at, stop) in [(0, false), (2, false), (2, true)] {
        let mut t = Test::new();
        t.click("start");
        for _ in 0..at {
            t.click("Skip Step");
        }
        // Something of their own, and a view the camera left for a moment.
        t.a.execute("item.name name:{Mine} item:1");
        t.a.camera.pitch = -0.6;
        t.frames(2);
        let home = t.a.camera.pose();
        t.click("Show Me Where");
        t.frames(5);
        let scene = t.a.editor.scene.clone();
        let undo = t.a.editor.history.undo.len();
        let tab = |t: &Test| (t.a.layouts.tool_set, t.a.category, t.a.layouts.uv_tab);
        let tools = tab(&t);
        t.click("Watch");
        assert!(t.on().film.is_some() && t.on().step() == 0);
        assert!(t.a.editor.scene != scene, "the lesson's own scene plays");
        // As the ring does for a button on another tab.
        t.a.layouts.uv_tab = !t.a.layouts.uv_tab;
        if stop {
            t.play_to_drag();
            t.click("Stop");
        } else {
            t.play_to_end();
        }
        t.frames(3);
        let on = t.on();
        assert!(on.film.is_none() && !on.watched && !on.showing());
        assert_eq!((on.done, t.a.camera.pose()), (at, home));
        assert!(t.a.editor.scene == scene, "step {at}");
        assert!(tab(&t) == tools, "step {at}");
        assert_eq!(t.a.editor.history.undo.len(), undo);
        assert_eq!(on.note.is_empty(), stop, "says whose turn it is");
        assert!(t.a.completed_lessons().is_empty());
        t.click("Skip Step");
        assert_eq!(t.on().done, at + 1);
    }
}

#[test]
fn closing_the_panel_or_the_window_brings_the_users_scene_back() {
    let mut t = Test::new();
    let own = t.a.editor.scene.clone();
    t.click("watch");
    t.play_to_drag();
    t.a.close_registry_panel(PanelKind::Tips).unwrap();
    t.frames(2);
    assert!(t.a.tips.lessons.on.is_none());
    assert_eq!(t.a.scenes.tabs.len(), 1);
    assert!(t.a.editor.scene == own);

    let mut t = Test::new();
    t.a.close_registry_panel(PanelKind::Tips).unwrap();
    t.a.execute("operandi.help.lessons");
    t.frames(2);
    t.film(Did::Watch(0));
    t.frames(30);
    assert!(t.on().film.is_some() && t.a.tips.open.is_some());
    // What `tips_window_frame` does when the window is closed.
    t.a.tips.open = None;
    t.a.tips.lessons.asked = Some(Play::Stop);
    t.frames(2);
    assert!(t.a.tips.lessons.on.is_none());
    assert_eq!(t.a.scenes.tabs.len(), 1);
    assert!(t.a.editor.scene == own);
}

#[test]
fn another_scene_pauses_it() {
    let mut t = Test::bevel();
    t.play_to_drag();
    let held = t.points();
    assert!(t.a.switch_scene(0));
    t.frames(40);
    assert!(t.paused() && !t.a.show_where_on(), "no ring over there");
    // The user's own scene can be worked in.
    t.a.execute("item.name name:{Mine} item:1");
    t.frame(vec![]);
    assert_eq!(t.a.editor.scene.active().unwrap().name, "Mine");
    t.click("Back to Practice");
    assert!(t.paused() && t.a.show_where_on());
    assert_eq!(t.points(), held);
    t.click("Play");
    let whole = Test::bevel().play_to_end();
    assert_eq!(t.play_to_end(), whole);
}

#[test]
fn watching_is_not_doing() {
    let mut t = Test::bevel();
    t.play_to_end();
    t.frames(2);
    assert!(t.on().watched && !t.on().finished());
    assert_eq!(t.on().ended.get(), None, "no burst");
    assert!(t.a.completed_lessons().is_empty());
    assert!(t.rect("Skip Step").is_none());
    t.click("Watch Again");
    assert!(t.on().film.is_some() && !t.on().watched);
    t.play_to_end();
    t.frames(2);
    t.click("Start Lesson");
    assert!(t.rect("Show Me").is_some() && t.on().done == 0);
    // Doing a step straight from the end page starts it as well.
    t.film(Did::Again);
    t.play_to_end();
    t.a.execute("Polygons");
    t.frames(2);
    assert!(t.on().done == 1 && t.rect("Show Me").is_some());
    t.click("Stop Lesson");
    assert_eq!(t.a.scenes.tabs.len(), 1);
}

#[test]
fn a_result_stays_as_long_as_it_takes_to_read() {
    use super::lesson::Detail;
    let mut lesson = Lesson::clone(&Lesson::all()[0]);
    lesson.steps[0].text = "one two three four five".into();
    lesson.steps[0].why = "six seven eight nine".into();
    lesson.steps[0].why.push_str(" ten eleven twelve");
    let rests = |lesson: &Lesson, lit| reading(lesson, Detail::Detailed, 0, lit);
    assert_eq!(rests(&lesson, 0.), 3.);
    assert_eq!(rests(&lesson, 1.2), 1.8, "the time before counts");
    assert_eq!(rests(&lesson, 9.), 1., "the least");
    // Short says two steps in one line: the first doesn't wait for it.
    let lines = lesson.lines(Detail::Short);
    let two = lines.iter().position(|line| line.last == 1);
    assert_eq!(two, Some(0));
    assert_eq!(reading(&lesson, Detail::Short, 0, 0.), 1.);
    assert!(reading(&lesson, Detail::Short, 1, 0.) > 2.);
}

/// The pointer shows in every step. It goes to the button or the spot, is
/// there as the command runs, and never jumps.
#[test]
fn the_pointer_goes_to_each_step_and_clicks_there() {
    let mut lesson = Lesson::clone(&Lesson::all()[0]);
    // A command that is in the menu of a button, and one in the menus.
    let mut falloff = lesson.steps[0].clone();
    (falloff.at, falloff.show) = ("Falloff".into(), vec!["Falloff Linear".into()]);
    falloff.done = serde_json::from_str(r#"{"falloff": "Linear"}"#).unwrap();
    lesson.steps.insert(0, falloff);
    lesson.steps.truncate(5);
    let mut t = Test::new();
    assert!(t.a.start_this(Arc::new(lesson)).is_ok(), "{}", t.a.status);
    t.film(Did::Again);
    let hand = |t: &Test| t.on().film.as_ref().map(|film| film.hand.now());
    let left = |t: &Test| (t.on().step(), t.on().demo.as_ref().map(|d| d.lines.len()));
    let (mut at, mut before) = (hand(&t).unwrap().0, left(&t));
    let (mut down_at, mut clicks) = (false, [0; 5]);
    while let Some((now, down)) = hand(&t) {
        assert!(now.distance(at) < 60., "{before:?}: from {at} to {now}");
        let (step, lines) = left(&t);
        clicks[step] += usize::from(down && !down_at);
        if (step, lines) != before && before.0 == step {
            // The last of the drag may be when it is over.
            assert!(down || step == 4, "step {step} is done by a click");
            if step == 2 {
                let spot = t.on().lesson().steps[2].mark.as_ref().unwrap();
                let spot = t.a.mark_spot(spot, t.a.viewport_rect).unwrap();
                assert!(now.distance(spot.bounds().center()) < 2., "{now}");
            }
        }
        (at, before, down_at) = (now, (step, lines), down);
        t.frame(vec![]);
        if t.on().film.is_none() {
            break;
        }
    }
    assert_eq!(clicks, [2, 1, 1, 1, 1], "Falloff opens, then Linear");
}

/// The camera's way, the ring and the menu path all stand still in a pause.
#[test]
fn a_pause_holds_the_camera_and_the_menu_path() {
    let mut t = Test::new();
    t.click("watch");
    t.a.camera.pitch = -0.6;
    // As if the person had looked from below before they began.
    t.film(Did::Stop);
    t.a.camera.pitch = -0.6;
    let home = t.a.camera.pose();
    t.film(Did::Again);
    t.film(Did::Jump(1));
    t.frames(10);
    let on_its_way = t.a.camera.pose();
    assert!(on_its_way != home);
    t.film(Did::Pause);
    let there = t.a.camera.pose();
    t.frames(120);
    assert_eq!(t.a.camera.pose(), there);
    t.film(Did::Play);
    t.frames(60);
    assert!(t.a.camera.pose() != there, "it goes on");
    t.film(Did::Stop);
    assert_eq!(t.a.camera.pose(), home);

    let mut lesson = Lesson::clone(&Lesson::all()[0]);
    lesson.steps[0].at = "operandi.help.tips".into();
    let mut t = Test::film_of(lesson);
    t.until("on the menu path", |t| {
        // While it still looks for the command it says 0.05.
        let left = t.a.menu_tour_left(&t.ctx);
        left.is_some_and(|left| left > 0.05 && left < 1.4)
    });
    t.film(Did::Pause);
    let left = t.a.menu_tour_left(&t.ctx);
    t.frames(200);
    assert_eq!(t.a.menu_tour_left(&t.ctx), left);
    assert_eq!(t.a.editor.scene.selection.mode, Mode::Item);
    t.film(Did::Play);
    t.until("done", |t| t.a.editor.scene.selection.mode == Mode::Polygon);
}
