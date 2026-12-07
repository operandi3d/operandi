//! The top bar's zone toggles (#809, zone_toggles.rs): always at the bar's
//! right end, a click opens and closes its zone, lit while it is open.
use crate::layouts_tests::{SIZE, data_root, frames, launch};
use crate::tests::{draw, key};
use crate::window_layout::window_state::MIN_SIZE;
use crate::window_layout::zone_toggles::ORDER;
use crate::window_pie::Zone;
use crate::*;

fn app() -> (Operandi, Context) {
    let ctx = Context::default();
    let mut a = launch(&data_root(), &ctx);
    frames(&mut a, &ctx, 2);
    (a, ctx)
}

fn pointer(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Press and release at `at`, hovering first, as a hand would.
fn click_at(a: &mut Operandi, ctx: &Context, at: Pos2) {
    click_at_size(a, ctx, SIZE, at);
}

fn click_at_size(a: &mut Operandi, ctx: &Context, size: Vec2, at: Pos2) {
    draw(a, ctx, size, vec![Event::PointerMoved(at)]);
    draw(a, ctx, size, vec![pointer(at, true)]);
    draw(a, ctx, size, vec![pointer(at, false)]);
    draw(a, ctx, size, vec![]);
    draw(a, ctx, size, vec![]);
}

fn open(a: &Operandi, zone: Zone) -> bool {
    a.zone_pane(zone).is_some()
}

#[test]
fn the_toggles_sit_at_the_top_bars_right_end_in_zone_order() {
    let (a, _ctx) = app();
    let logo = a.layouts.logo_rect.expect("the top bar drew");
    let rects: Vec<Rect> = ORDER.iter().map(|z| a.window_pie.toggles[z]).collect();
    for pair in rects.windows(2) {
        assert!(pair[0].right() <= pair[1].left(), "{rects:?}");
    }
    for r in &rects {
        assert!(r.left() > logo.right());
        assert!(r.right() <= SIZE.x);
        assert!(
            (r.center().y - logo.center().y).abs() < 2.,
            "{r:?} {logo:?}"
        );
    }
    // The last one ends near the window's right edge.
    assert!(SIZE.x - rects[2].right() < 24., "{rects:?}");
}

#[test]
fn a_click_opens_and_closes_each_zone_and_the_toggles_stay() {
    let (mut a, ctx) = app();
    for zone in ORDER {
        let was = open(&a, zone);
        let at = a.window_pie.toggles[&zone].center();
        click_at(&mut a, &ctx, at);
        assert_eq!(open(&a, zone), !was, "{zone:?}");
        assert_eq!(a.line_state(&zone.line()).unwrap().on, !was);
        let at = a.window_pie.toggles[&zone].center();
        click_at(&mut a, &ctx, at);
        assert_eq!(open(&a, zone), was, "{zone:?}");
    }
    // Every zone hidden: the toggles are still drawn, and bring one back.
    for zone in ORDER {
        a.execute(&format!("{} on:false", zone.line()));
    }
    a.window_pie.toggles.clear();
    frames(&mut a, &ctx, 2);
    assert!(ORDER.iter().all(|z| !open(&a, *z)));
    assert_eq!(a.window_pie.toggles.len(), 3);
    let at = a.window_pie.toggles[&Zone::Right].center();
    click_at(&mut a, &ctx, at);
    assert!(open(&a, Zone::Right));
}

#[test]
fn the_toggles_need_no_undo_step() {
    let (mut a, ctx) = app();
    let history = a
        .editor
        .history_eligibility(HistoryAction::Undo)
        .label
        .map(|l| l.to_string());
    let at = a.window_pie.toggles[&Zone::Left].center();
    click_at(&mut a, &ctx, at);
    assert_eq!(
        a.editor
            .history_eligibility(HistoryAction::Undo)
            .label
            .map(|l| l.to_string()),
        history
    );
}

#[test]
fn minimum_width_keeps_all_toggles_clickable_with_a_long_undo_label() {
    let (mut a, ctx) = app();
    a.menus_in_system_bar = false;
    let mark = a.editor.history_mark();
    a.run(Command::NewMesh);
    let label = "Rebuild the front and side panels of the cabinet ".repeat(3);
    operandi_core::command_exec::fold_steps(&mut a.editor, mark, &label);
    assert_eq!(
        a.editor.history_eligibility(HistoryAction::Undo).label,
        Some(label.as_str())
    );
    let size = Vec2::from(MIN_SIZE);
    draw(&mut a, &ctx, size, vec![]);
    for zone in ORDER {
        let rect = a.window_pie.toggles[&zone];
        assert!(
            Rect::from_min_size(Pos2::ZERO, size).contains_rect(rect),
            "{rect:?}"
        );
        let was_open = open(&a, zone);
        click_at_size(&mut a, &ctx, size, rect.center());
        assert_eq!(open(&a, zone), !was_open, "{zone:?}");
    }
}

#[test]
fn the_tooltip_shows_the_bound_key_that_toggles_the_zone() {
    let (mut a, ctx) = app();
    let zone = Zone::Right;
    let line = zone.line();
    assert_eq!(
        a.zone_tooltip(zone, &line),
        "Right Viewport\nShows or hides it"
    );
    a.execute(&format!("operandi.key.bind key:F10 command:{{{line}}}"));
    assert_eq!(
        a.zone_tooltip(zone, &line),
        "Right Viewport  [F10]\nShows or hides it"
    );
    let was_open = open(&a, zone);
    draw(&mut a, &ctx, SIZE, vec![key(Key::F10)]);
    frames(&mut a, &ctx, 2);
    assert_eq!(open(&a, zone), !was_open, "{}", a.status);
}

#[test]
fn f1_and_a_zone_toggle_open_the_viewport_zone_guide_without_toggling() {
    let (mut a, ctx) = app();
    let zone = Zone::Right;
    let was_open = open(&a, zone);
    draw(&mut a, &ctx, SIZE, vec![key(Key::F1)]);
    let at = a.window_pie.toggles[&zone].center();
    click_at(&mut a, &ctx, at);
    assert_eq!(
        a.opened_url,
        Some(crate::help_mode::help_url(crate::window_pie::ZONE))
    );
    assert_eq!(open(&a, zone), was_open);
}
