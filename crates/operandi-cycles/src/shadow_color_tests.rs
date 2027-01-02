//! A light's Shadow Color (SHC-01..14): which copies a light becomes, and
//! renders of a floor under a plate against the measured numbers.
use super::*;
use operandi_core::camera_light::{LightLayer, LightSettings};
use operandi_core::scene::Transform;

const TINT: [f64; 3] = [0.5, 0.25, 0.1];

fn light_with(kind: LightKind, color: [f64; 3]) -> LightSettings {
    let mut light = LightSettings::new(kind);
    light.color = [1.0, 0.5, 0.25];
    light.stored.shadow_color = color;
    light
}

/// The Cycles lights of one light item.
fn lights_of(light: LightSettings) -> Vec<SceneLight> {
    let mut scene = Scene::default();
    scene.add_light(light, Transform::default()).unwrap();
    scene_lights(&scene)
}

#[test]
fn a_black_shadow_color_or_no_shadow_changes_nothing() {
    for (color, shadow) in [([0.0; 3], ShadowType::RayTraced), (TINT, ShadowType::None)] {
        let mut light = light_with(LightKind::Spot, color);
        light.shadow = shadow;
        let out = lights_of(light);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].reach, LightReach::All);
    }
}

#[test]
fn the_copies_add_up_to_the_light() {
    let plain = lights_of(light_with(LightKind::Point, [0.0; 3]))[0].clone();
    let out = lights_of(light_with(LightKind::Point, TINT));
    let [lit, fill, rest] = &out[..] else {
        panic!("{out:?}")
    };
    assert!(lit.cast_shadow && !fill.cast_shadow);
    assert!([lit, fill].iter().all(|l| l.reach == LightReach::Surfaces));
    for (i, tint) in TINT.into_iter().enumerate() {
        let sum = lit.strength[i] + fill.strength[i];
        assert!((sum - plain.strength[i]).abs() < 1e-4 * plain.strength[0]);
        // SHC-02: as if the light were white.
        let want = plain.strength[0] * tint as f32;
        assert!((fill.strength[i] - want).abs() < 1e-4 * want);
    }
    // Smoke and the camera get the light as it was.
    let whole = SceneLight {
        reach: LightReach::Rest,
        ..plain
    };
    assert_eq!(*rest, whole);
}

#[test]
fn a_light_seen_in_mirrors_stays_whole() {
    let mut light = light_with(LightKind::Area, TINT);
    light.stored.visible_to_reflection = true;
    let out = lights_of(light.clone());
    light.stored.shadow_color = [0.0; 3];
    assert_eq!(out[0], lights_of(light)[0]);
    assert!(out[1..].iter().all(|l| !l.visible_to_reflection));
    assert_eq!(out[1].strength, out[2].strength.map(|c| -c));
    assert!(out[1].cast_shadow && !out[2].cast_shadow);
}

#[test]
fn lights_left_out_keep_their_look_and_say_so() {
    let mut light = light_with(LightKind::Spot, TINT);
    light.layers.push(LightLayer {
        image: "gobo.png".into(),
        ..Default::default()
    });
    let notes = |light: &LightSettings| {
        let mut scene = Scene::default();
        scene
            .add_light(light.clone(), Transform::default())
            .unwrap();
        light_notes(&scene).join(" ").contains("Shadow Color")
    };
    assert_eq!(lights_of(light.clone()).len(), 1);
    assert!(notes(&light));
    assert!(notes(&light_with(LightKind::Dome, TINT)));
    assert!(!notes(&light_with(LightKind::Dome, [0.0; 3])));
    assert!(!notes(&light_with(LightKind::Spot, TINT)));
}

#[cfg(feature = "cycles")]
mod renders {
    use super::*;
    use operandi_core::camera_light::Volumetrics;
    use operandi_core::mesh::Mesh;

    /// A floor of Diffuse Amount 0.8, and a plate 1 m above its left half.
    struct Setup {
        lights: Vec<(LightSettings, Transform)>,
        plate: bool,
        /// Transparent Amount of the plate.
        clear: f64,
        samples: u32,
    }

    /// What the floor gets: under the plate's middle, out in the open, and
    /// the whole picture.
    struct Seen {
        shadow: [f64; 3],
        lit: [f64; 3],
        all: Vec<f32>,
    }

    const SIZE: usize = 48;
    const SAMPLES: u32 = 256;
    /// For a Shadow Color brighter than the light, whose copies cancel out
    /// where it is lit only on average (5 % off at 64 samples).
    const BRIGHT_SAMPLES: u32 = 4096;

    fn slab(center: DVec3, size: DVec3) -> Mesh {
        Mesh::box_mesh(center, size, 1).unwrap()
    }

    fn meshes(setup: &Setup) -> Vec<RenderMesh> {
        let one = |mesh: Mesh, clear: f64| {
            let mut scene = Scene::default();
            scene.new_mesh().unwrap();
            scene.items.last_mut().unwrap().mesh = mesh.into();
            for node in &mut scene.shader_tree.nodes {
                if let NodeKind::Material(m) = &mut node.kind {
                    m.diffuse_color = [0.8; 3];
                    m.specular_amount = 0.0;
                    m.dissolve = clear;
                }
            }
            scene_meshes(&scene).unwrap()
        };
        let mut out = one(
            slab(DVec3::new(0.0, -0.05, 0.0), DVec3::new(40.0, 0.1, 40.0)),
            0.0,
        );
        if setup.plate {
            out.extend(one(
                slab(DVec3::new(-3.0, 1.0, 0.0), DVec3::new(4.0, 0.02, 4.0)),
                setup.clear,
            ));
        }
        out
    }

    /// Seen from below the plate's height, straight down.
    fn render_floor(setup: &Setup) -> Seen {
        let mut scene = Scene::default();
        for (light, place) in &setup.lights {
            scene.add_light(light.clone(), place.clone()).unwrap();
        }
        let mut view = View::perspective(
            DVec3::new(0.0, 0.9, 0.0),
            DVec3::X,
            -DVec3::Z,
            -DVec3::Y,
            0.1,
        );
        view.orthographic = Some(5.0);
        let mut settings =
            Settings::studio(SIZE as u32, SIZE as u32, view).with_only_scene_lights(&scene);
        settings.world = Vec::new();
        settings.samples = setup.samples;
        settings.gpu = false;
        settings.denoise = false;
        settings.light_paths = LightPaths {
            shadows: true,
            diffuse: false,
            glossy: false,
            transmission: false,
        };
        let mut all_meshes = meshes(setup);
        all_meshes.extend(light_volumes(&scene).unwrap());
        let all = render(&all_meshes, &settings).unwrap().rgba;
        // 48 px span 10 m.
        let mean = |x: f64| {
            let px = ((x / 10.0 + 0.5) * SIZE as f64) as usize;
            let mut sum = [0.0; 3];
            for dy in 0..4 {
                for dx in 0..4 {
                    let at = ((SIZE / 2 - 2 + dy) * SIZE + px - 2 + dx) * 4;
                    for i in 0..3 {
                        sum[i] += f64::from(all[at + i]) / 16.0;
                    }
                }
            }
            sum
        };
        Seen {
            shadow: mean(-3.0),
            lit: mean(3.0),
            all,
        }
    }

    fn close(got: [f64; 3], want: [f64; 3], by: f64, what: &str) {
        eprintln!("{what}: {got:.4?}, want {want:.4?}");
        for i in 0..3 {
            // `by`, or that share of a value above 1.
            let allowed = by * want[i].abs().max(1.0);
            assert!(
                (got[i] - want[i]).abs() < allowed,
                "{what}: {got:?} vs {want:?}"
            );
        }
    }

    /// Radiance 3 at 45 degrees about Z, its shadow falling along Z.
    fn sun(color: [f64; 3], shadow_color: [f64; 3]) -> (LightSettings, Transform) {
        let mut light = LightSettings::new(LightKind::Directional);
        light.intensity = 3.0;
        light.spread_angle = 0.0;
        light.color = color;
        light.stored.shadow_color = shadow_color;
        let tilt = Transform {
            rotation: DVec3::new(-std::f64::consts::FRAC_PI_4, 0.0, 0.0),
            ..Default::default()
        };
        (light, tilt)
    }

    fn under(lights: Vec<(LightSettings, Transform)>) -> Setup {
        Setup {
            lights,
            plate: true,
            clear: 0.0,
            samples: SAMPLES,
        }
    }

    /// Groups A, B_col, D and E of the measured numbers.
    #[test]
    fn a_full_shadow_has_the_measured_color() {
        let (white, orange) = ([1.0; 3], [1.0, 0.5, 0.25]);
        for (light, color, shadow) in [
            (white, [0.0; 3], [0.0; 3]),
            (white, TINT, [0.26953, 0.13477, 0.05273]),
            (white, white, [0.53906; 3]),
            (white, [2.0, 3.0, 0.0], [1.07812, 1.61719, 0.0]),
            (orange, TINT, [0.26953, 0.13477, 0.05273]),
        ] {
            let mut setup = under(vec![sun(light, color)]);
            if color[0] > light[0] {
                setup.samples = BRIGHT_SAMPLES;
            }
            let seen = render_floor(&setup);
            let what = format!("light {light:?}, Shadow Color {color:?}");
            close(seen.shadow, shadow, 0.006, &what);
            close(seen.lit, light.map(|c| c * 0.53906), 0.006, "lit");
        }
        let two = under(vec![
            sun([1.0; 3], [0.5, 0.0, 0.0]),
            sun([1.0; 3], [0.0, 0.0, 0.5]),
        ]);
        close(render_floor(&two).shadow, [0.27, 0.0, 0.27], 0.01, "two");
        let mut half = under(vec![sun([1.0; 3], TINT)]);
        // The plate has two faces: half the light gets through both.
        half.clear = 0.5f64.sqrt();
        close(
            render_floor(&half).shadow,
            [0.4043, 0.33594, 0.29688],
            0.008,
            "half",
        );
    }

    /// SHC-01 over the whole picture, soft edges included: black's picture
    /// plus Shadow Color times what the plate took away from a white light.
    #[test]
    fn every_light_type_fills_its_shadow_by_the_rule() {
        let down = Transform {
            translation: DVec3::new(-2.0, 3.0, 0.0),
            rotation: DVec3::new(-std::f64::consts::FRAC_PI_2, 0.0, 0.0),
            ..Default::default()
        };
        for (kind, in_mirrors) in [
            (LightKind::Directional, false),
            (LightKind::Point, false),
            (LightKind::Spot, false),
            (LightKind::Area, false),
            (LightKind::Photometric, false),
            // Sent as three lights, so noisier.
            (LightKind::Area, true),
        ] {
            let picture = |color: [f64; 3], plate: bool| {
                let mut light = LightSettings::new(kind);
                light.intensity = 3.0;
                light.radius = 0.3;
                light.spread_angle = 0.3;
                light.stored.visible_to_reflection = in_mirrors;
                light.cone_angle = 2.0;
                light.stored.shadow_color = color;
                let mut setup = under(vec![(light, down.clone())]);
                setup.plate = plate;
                setup.samples = 256;
                render_floor(&setup).all
            };
            let (open, black, tinted) = (
                picture([0.0; 3], false),
                picture([0.0; 3], true),
                picture(TINT, true),
            );
            let (mut off, mut filled, mut total) = (0.0, 0.0, 0.0);
            for (k, got) in tinted.iter().enumerate().filter(|(k, _)| k % 4 < 3) {
                let fill = TINT[k % 4] as f32 * (open[k] - black[k]);
                off += (got - black[k] - fill).abs();
                filled += fill;
                total += open[k];
            }
            eprintln!("{kind:?}, mirrors {in_mirrors}: off {off}, filled {filled}, total {total}");
            assert!(filled > 0.02 * total, "{kind:?}: no shadow in view");
            let noise = if in_mirrors { 0.1 } else { 0.02 };
            assert!(off < noise * total, "{kind:?}: {off} of {total}");
        }
    }

    /// Not measured, so as before: a light's own shape in view, and its beam.
    #[test]
    fn the_light_itself_and_its_beam_stay_as_they_were() {
        let down = |y: f64| Transform {
            translation: DVec3::new(3.0, y, 0.0),
            rotation: DVec3::new(-std::f64::consts::FRAC_PI_2, 0.0, 0.0),
            ..Default::default()
        };
        let seen = |color: [f64; 3], beam: bool| {
            let mut light = LightSettings::new(if beam {
                LightKind::Spot
            } else {
                LightKind::Point
            });
            light.intensity = 3.0;
            light.radius = 0.4;
            light.visible_to_camera = !beam;
            light.stored.shadow_color = color;
            if beam {
                light.volumetrics = Some(Volumetrics {
                    enabled: true,
                    ..Volumetrics::new(LightKind::Spot)
                });
            }
            let mut setup = under(vec![(light, down(if beam { 3.0 } else { 0.5 }))]);
            setup.samples = 256;
            render_floor(&setup).lit
        };
        for beam in [false, true] {
            let (black, tinted) = (seen([0.0; 3], beam), seen(TINT, beam));
            assert!(black[0] > 0.0);
            close(
                tinted,
                black,
                0.05 * black[0],
                if beam { "beam" } else { "shape" },
            );
        }
    }
}
