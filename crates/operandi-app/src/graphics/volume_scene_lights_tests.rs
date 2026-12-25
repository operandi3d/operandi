//! Use Scene Lights (volume_scene_lights.rs): in the Advanced view a VDB
//! Volume takes the scene's lights and the meshes' shadows, and with it
//! off (or no scene light) the item's own light, as before.
use crate::camera::View;
use crate::*;
use operandi_core::camera_light::{LightSettings, look_at_rotation};
use operandi_core::channels::{self, Target};
use operandi_core::item_list::AddItemKind;

fn set(app: &mut Operandi, setting: &str, value: &str) {
    app.execute(&format!("operandi.view3d.{setting} {value}"));
}

/// An Advanced view, from the front, of the fixture sphere volume (1.1 m
/// across, at the origin) under a red light shining straight down.
/// Returns the volume.
fn lit_volume(app: &mut Operandi) -> u64 {
    let light = LightSettings {
        color: [1.0, 0.0, 0.0],
        intensity: 1.0,
        ..Default::default()
    };
    let down = look_at_rotation(DVec3::ZERO, DVec3::new(0.02, -1.0, 0.0));
    volume_under(app, light, DVec3::ZERO, down)
}

/// [`lit_volume`] under `light`, placed at `at` and turned by `rotation`.
fn volume_under(app: &mut Operandi, light: LightSettings, at: DVec3, rotation: DVec3) -> u64 {
    app.run(Command::AddItem(AddItemKind::Volume));
    let id = app.editor.scene.selection.item.unwrap();
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/volumes/sphere.vdb"
    );
    channels::set(&mut app.editor, Target::Item(id), "vdbFile", file).unwrap();
    let v = app.editor.scene.item(id).unwrap().volume.clone().unwrap();
    let state = app.volumes.get_blocking(&v.source_key());
    assert!(
        matches!(state, Some(crate::volume_cache::VolumeState::Ready(_))),
        "the fixture reads"
    );
    let light = app
        .editor
        .scene
        .add_light(
            light,
            operandi_core::Transform {
                translation: at,
                rotation,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(app.editor.scene.item(light).is_some());
    app.editor.scene.select_item(None);
    app.display.settings.active.style = view_display::Style::Advanced;
    app.display.settings.inactive.style = view_display::Style::Advanced;
    app.display.settings.drawing.grid = false;
    app.display.settings.drawing.grid_axes = false;
    set(app, "advancedDither", "Off");
    set(app, "advancedLighting", "Scene");
    set(app, "advancedDisplay", "{Without Wireframe and Widgets}");
    app.execute("view3d.showGnzShadows true");
    app.camera.view = View::Front;
    app.camera.target = DVec3::ZERO;
    app.camera.distance = 3.;
    id
}

/// The mean colour of the view's middle, where the smoke is thickest.
fn middle(app: &mut Operandi, ctx: &Context) -> [f64; 3] {
    patches(app, ctx, &[0.0])[0]
}

/// The mean colours of small patches across the view's middle row, each
/// `x` (-1 to 1) along it.
fn patches(app: &mut Operandi, ctx: &Context, xs: &[f64]) -> Vec<[f64; 3]> {
    for _ in 0..3 {
        crate::tests::draw(app, ctx, vec2(600., 400.), vec![]);
    }
    let ([w, h], rgba) = app
        .viewport_gpu
        .as_ref()
        .unwrap()
        .read_view(app.active_view)
        .unwrap();
    const HALF: u32 = 4;
    xs.iter()
        .map(|t| {
            let cx = (f64::from(w) * (0.5 + 0.5 * t)) as u32;
            let mut sum = [0.0; 3];
            for y in h / 2 - HALF..h / 2 + HALF {
                for x in cx - HALF..cx + HALF {
                    let i = ((y * w + x) * 4) as usize;
                    for (c, s) in sum.iter_mut().enumerate() {
                        *s += f64::from(rgba[i + c]);
                    }
                }
            }
            sum.map(|s| s / f64::from(4 * HALF * HALF))
        })
        .collect()
}

#[test]
fn scene_lights_colour_the_smoke_and_meshes_shadow_it() {
    let Some(state) = crate::performance_tests::headless_gpu() else {
        eprintln!("skipped: no graphics device");
        return;
    };
    let ctx = Context::default();
    theme::install(&ctx);
    let mut app = Operandi::empty();
    app.viewport_gpu = Some(gpu::ViewportGpu::new(state));
    let id = lit_volume(&mut app);
    // Off: the item's own warm white light, whatever the scene's lights.
    let own = middle(&mut app, &ctx);
    assert!((own[0] - own[1]).abs() < 20.0, "a grey smoke: {own:?}");
    channels::set(&mut app.editor, Target::Item(id), "vdbSceneLights", "true").unwrap();
    let red = middle(&mut app, &ctx);
    assert!(red[0] > red[1] + 15.0, "the red light colours it: {red:?}");
    // A slab over the volume, in the light's way.
    app.run(Command::NewMesh);
    let slab = app.editor.scene.active_mut().unwrap();
    slab.mesh = operandi_core::MeshSlot::from(
        operandi_core::cube_geometry(DVec3::ZERO, DVec3::new(4.0, 0.05, 4.0)).unwrap(),
    );
    slab.transform.translation = DVec3::new(0.0, 1.2, 0.0);
    app.editor.scene.select_item(None);
    let shaded = middle(&mut app, &ctx);
    assert!(
        shaded[0] < red[0] - 20.0,
        "the slab's shadow darkens it: {shaded:?} against {red:?}"
    );
    // The view's lights off: the item's own light again.
    set(&mut app, "advancedLighting", "Environment");
    let fallback = middle(&mut app, &ctx);
    assert!(
        (fallback[0] - fallback[1]).abs() < 20.0,
        "no scene light: the item's own light: {fallback:?}"
    );
}

#[test]
fn a_point_light_beside_the_smoke_lights_its_near_side() {
    let Some(state) = crate::performance_tests::headless_gpu() else {
        eprintln!("skipped: no graphics device");
        return;
    };
    let ctx = Context::default();
    theme::install(&ctx);
    let mut app = Operandi::empty();
    app.viewport_gpu = Some(gpu::ViewportGpu::new(state));
    let light = LightSettings {
        intensity: 1.5,
        ..LightSettings::new(operandi_core::camera_light::LightKind::Point)
    };
    let id = volume_under(&mut app, light, DVec3::new(1.5, 0.0, 0.0), DVec3::ZERO);
    channels::set(&mut app.editor, Target::Item(id), "vdbSceneLights", "true").unwrap();
    let sides = patches(&mut app, &ctx, &[-0.15, 0.15]);
    assert!(
        sides[1][0] > sides[0][0] + 10.0,
        "the side toward the light is brighter: {sides:?}"
    );
    // Moved to the other side, the other side is.
    let light = (app.editor.scene.items.iter())
        .find(|i| i.light.is_some())
        .unwrap()
        .id;
    app.editor
        .scene
        .item_mut(light)
        .unwrap()
        .transform
        .translation
        .x = -1.5;
    let moved = patches(&mut app, &ctx, &[-0.15, 0.15]);
    assert!(
        moved[0][0] > moved[1][0] + 10.0,
        "the light moved, so did the bright side: {moved:?}"
    );
}
