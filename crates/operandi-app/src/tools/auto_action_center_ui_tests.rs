//! The Automatic Action Center's centre rows (spec ac-axis-fields-2026-12-12
//! AAX-01/02/14, issue #1166).
use crate::live_fields::LiveFields;
use crate::tool_form::{Item, ToolFields};
use crate::tools::auto_action_center_ui::{CENTER_KEY, SECTION};
use crate::*;
use operandi_core::{ActionContext, AxisOrientation, CenterMode};

fn live(tool: Tool, center: CenterMode) -> Operandi {
    let mut a = Operandi::empty();
    a.run(Command::NewMesh);
    a.editor.scene.active_mut().unwrap().mesh =
        operandi_core::CubeShape::default().mesh().unwrap().into();
    a.run(Command::Mode(Mode::Polygon));
    a.editor.scene.selection.faces = vec![0].into();
    a.run(Command::ActionContext(ActionContext {
        center,
        axis: AxisOrientation::World,
    }));
    a.activate(tool);
    assert!(a.editor.session.live.is_some(), "{tool:?}: {}", a.status);
    a
}

/// The keys of the rows in the "Auto Action Center" section, if shown.
fn section_keys(a: &Operandi) -> Option<Vec<String>> {
    let p = LiveFields::params(a).unwrap();
    LiveFields::form(a, &p)
        .items
        .iter()
        .find_map(|item| match item {
            Item::Section { name, items, .. } if *name == SECTION => Some(
                items
                    .iter()
                    .filter_map(|i| match i {
                        Item::Field(f) => Some(f.row.key.clone()),
                        _ => None,
                    })
                    .collect(),
            ),
            _ => None,
        })
}

fn centre(a: &Operandi) -> DVec3 {
    a.editor
        .session
        .live
        .as_ref()
        .unwrap()
        .action_frame
        .unwrap()
        .center
}

fn set(a: &mut Operandi, key: &str, value: &str) {
    a.tool_attr_form::<LiveFields>(key, value)
        .expect("the live panel is up")
        .expect("the row takes the value");
}

/// AAX-01: Automatic's transform tools show Center X / Y / Z.
#[test]
fn automatic_shows_the_centre_rows() {
    for tool in [Tool::Move, Tool::Rotate, Tool::Scale, Tool::Transform] {
        let a = live(tool, CenterMode::Automatic);
        let keys: Vec<String> = (0..3).map(|i| format!("{CENTER_KEY}{i}")).collect();
        assert_eq!(section_keys(&a), Some(keys), "{tool:?}");
    }
}

/// AAX-01: only Automatic has centre rows; (none) shares its centre rule
/// but not the section.
#[test]
fn other_action_centers_have_no_centre_rows() {
    for center in [CenterMode::None, CenterMode::Selection, CenterMode::Origin] {
        let a = live(Tool::Move, center);
        assert_eq!(section_keys(&a), None, "{center:?}");
    }
}

/// AAX-14: typing moves the centre at once and leaves the geometry; the
/// other two coordinates stay.
#[test]
fn typing_a_centre_moves_only_the_centre() {
    let mut a = live(Tool::Move, CenterMode::Automatic);
    let before = centre(&a);
    let points = a.editor.scene.active().unwrap().mesh.vertices.clone();
    set(&mut a, &format!("{CENTER_KEY}0"), "0.75");
    set(&mut a, &format!("{CENTER_KEY}2"), "-1.5");
    let now = centre(&a);
    assert!(
        (now - DVec3::new(0.75, before.y, -1.5)).length() < 1e-9,
        "{now}"
    );
    assert_eq!(a.editor.scene.active().unwrap().mesh.vertices, points);
    // The rows read the centre back.
    let p = LiveFields::params(&a).unwrap();
    assert_eq!(p.centre, Some(now));
}

/// AAX-14 / ACS-07: the tool then works about the typed centre: Scale
/// pulls the points toward it.
#[test]
fn the_tool_works_about_the_typed_centre() {
    let mut a = live(Tool::Scale, CenterMode::Automatic);
    set(&mut a, &format!("{CENTER_KEY}0"), "10");
    let at = centre(&a);
    assert!((at.x - 10.).abs() < 1e-9);
    let mut p = a.editor.session.live.as_ref().unwrap().params.clone();
    p.delta = DVec3::splat(0.5);
    a.run(Command::Preview(p));
    let mesh = &a.editor.scene.active().unwrap().mesh;
    let face = &mesh.faces[0];
    for v in &face.vertices {
        // Halfway from the point's old x (±0.5) to 10.
        let x = mesh.vertices[*v as usize].x;
        assert!(
            x > 4.5,
            "point at x {x} wasn't scaled about the typed centre"
        );
    }
}
