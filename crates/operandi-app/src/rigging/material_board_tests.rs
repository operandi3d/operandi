//! A Material Group's board on the shared level (#2548), through the app.
use crate::Operandi;
use eframe::egui::{
    CentralPanel, Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2,
};
use operandi_core::shader_tree::NewLayer;

const EMPTY: Pos2 = pos2(60., 560.);

/// An app whose Schematic shows a new Material Group's board.
fn on_board() -> (Operandi, u64) {
    let mut app = crate::tests::box_app();
    app.shading_add(NewLayer::Group);
    let group = app.shading.selected[0];
    app.execute(&format!("operandi.graph.openLevel level:material:{group}"));
    assert!(app.graph_window.on_board(), "{}", app.status);
    (app, group)
}

fn frame(app: &mut Operandi, ctx: &Context, mods: Modifiers, events: Vec<Event>) {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
        modifiers: mods,
        events,
        ..Default::default()
    };
    let group = app.graph_window.group.unwrap();
    let _ = ctx.run(input, |ctx| {
        CentralPanel::default().show(ctx, |ui| app.group_board_body(ui, group));
    });
}

fn drag(app: &mut Operandi, ctx: &Context, mods: Modifiers, from: Pos2, to: Pos2) {
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: mods,
    };
    frame(app, ctx, mods, vec![Event::PointerMoved(from)]);
    frame(app, ctx, mods, vec![button(from, true)]);
    frame(
        app,
        ctx,
        mods,
        vec![Event::PointerMoved(from + (to - from) * 0.5)],
    );
    frame(app, ctx, mods, vec![Event::PointerMoved(to)]);
    frame(app, ctx, mods, vec![button(to, false)]);
}

/// X arms the board's own cut line, not the rig's.
#[test]
fn ng184a_cut_arms_on_the_board() {
    let (mut app, _) = on_board();
    app.execute("operandi.graph.tool value:cut");
    assert!(app.graph_window.board.shell.cut_armed, "{}", app.status);
    assert!(!app.schematic.cut_armed, "the rig's stays put");
    app.execute("operandi.graph.tool value:cut");
    assert!(!app.graph_window.board.shell.cut_armed);
}

/// The navigation preset's pan and zoom drags work on the board, and moving
/// round or fitting leaves the scene and its undo steps alone.
#[test]
fn the_board_follows_the_navigation_preset_and_changes_nothing() {
    let (mut app, _) = on_board();
    let ctx = Context::default();
    frame(&mut app, &ctx, Modifiers::NONE, vec![]);
    let (scene, steps) = (app.editor.scene.clone(), app.editor.history.undo.len());
    let (pan, zoom) = (app.graph_window.pan, app.graph_window.zoom);
    assert!(zoom > 0., "fitted");
    let to = EMPTY + vec2(40., 30.);
    drag(&mut app, &ctx, Modifiers::ALT | Modifiers::SHIFT, EMPTY, to);
    assert_eq!(app.graph_window.zoom, zoom);
    assert!((app.graph_window.pan - pan - vec2(40., 30.)).length() < 1.);
    drag(&mut app, &ctx, Modifiers::ALT | Modifiers::CTRL, EMPTY, to);
    assert_ne!(app.graph_window.zoom, zoom, "the zoom drag");
    app.graph_window.zoom = 0.;
    frame(&mut app, &ctx, Modifiers::NONE, vec![]);
    assert!((app.graph_window.pan - pan).length() < 0.01, "fitted again");
    assert_eq!(app.editor.scene, scene);
    assert_eq!(app.editor.history.undo.len(), steps);
}
