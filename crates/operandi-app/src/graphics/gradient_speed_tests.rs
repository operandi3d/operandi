//! Timing only, never merged: Gradients on Texture U and Distance to
//! Locator in the Advanced view, before and after #3079. Prints GRAD lines.
use crate::*;
use operandi_core::Mesh;
use operandi_core::gradient::{Curve, GradientInput, Key, KeyShape};
use operandi_core::shader_tree::{NewLayer, NodeKind, ShaderTreeEdit, TextureSource};
use std::time::Instant;

/// A wavy grid of `n` x `n` quads with UVs, 4 m wide, moved by `at`.
fn grid(n: u32, at: DVec3) -> Mesh {
    let mut m = Mesh::default();
    let s = 4. / f64::from(n);
    for z in 0..=n {
        for x in 0..=n {
            let (px, pz) = (f64::from(x) * s - 2., f64::from(z) * s - 2.);
            m.vertices
                .push(at + DVec3::new(px, 0.1 * (px * 5.).sin() * (pz * 4.).cos(), pz));
        }
    }
    let w = n + 1;
    let mut faces = Vec::with_capacity((n * n) as usize);
    for z in 0..n {
        for x in 0..n {
            let a = z * w + x;
            let uv = |x: u32, z: u32| {
                glam::DVec2::new(f64::from(x) / f64::from(n), f64::from(z) / f64::from(n))
            };
            faces.push(operandi_core::Face {
                vertices: vec![a, a + w, a + w + 1, a + 1],
                uv: Some(vec![uv(x, z), uv(x, z + 1), uv(x + 1, z + 1), uv(x + 1, z)]),
                material: "Default".into(),
                smooth: true,
                part: None,
                material_label: None,
            });
        }
    }
    m.faces = faces.into();
    m
}

fn key(at: f64, out: [f64; 4]) -> Key<[f64; 4]> {
    Key {
        at,
        out,
        shape: KeyShape::Linear,
    }
}

/// Sets the scene's one Gradient layer to read `input`, red to `to`.
fn set_gradient(app: &mut Operandi, input: GradientInput, to: [f64; 4]) {
    let is_gradient = |n: &&operandi_core::shader_tree::Node| matches!(&n.kind, NodeKind::Texture(t) if matches!(t.source, TextureSource::Gradient(_)));
    let nodes = &app.editor.scene.shader_tree.nodes;
    let mut node = nodes.iter().find(is_gradient).unwrap().clone();
    if let NodeKind::Texture(t) = &mut node.kind
        && let TextureSource::Gradient(g) = &mut t.source
    {
        g.input = input;
        g.color = Curve {
            keys: vec![key(0., [1., 0., 0., 1.]), key(1., to)],
        };
    }
    let edit = ShaderTreeEdit::Replace {
        node,
        continuing: false,
    };
    app.editor.dispatch(Command::ShaderTree(edit)).unwrap();
}

#[test]
#[ignore = "a timing run on a real graphics card"]
fn gradient_speed() {
    let Some(state) = crate::performance_tests::headless_gpu() else {
        println!("GRAD no graphics device");
        return;
    };
    let small = std::env::var_os("GRAD_SMALL").is_some();
    println!("GRAD adapter {:?}", state.adapter.get_info().name);
    // One mesh of 2 million triangles, then 400 meshes of 5,000.
    for (scene, side, quads) in [("one_mesh", 1, 1000), ("many_parts", 20, 50)] {
        let quads = if small { quads / 10 } else { quads };
        let device = state.device.clone();
        let ctx = Context::default();
        theme::install(&ctx);
        let mut app = Operandi::empty();
        app.viewport_gpu = Some(gpu::ViewportGpu::new(state.clone()));
        for i in 0..side * side {
            let at = DVec3::new(f64::from(i % side), 0., f64::from(i / side)) * 4.;
            app.run(Command::NewMesh);
            app.editor.scene.active_mut().unwrap().mesh = grid(quads, at).into();
        }
        app.editor.scene.select_item(None);
        app.display.settings.active.style = view_display::Style::Advanced;
        app.display.settings.inactive.style = view_display::Style::Advanced;
        app.camera.view = crate::camera::View::Perspective;
        let mid = f64::from(side - 1) * 2.;
        app.camera.target = DVec3::new(mid, 0., mid);
        app.camera.distance = f64::from(side) as _;
        app.camera.distance *= 4.;
        let frame = |a: &mut Operandi| {
            std::hint::black_box(crate::tests::draw(a, &ctx, vec2(1440., 900.), vec![]));
            let _ = device.poll(egui_wgpu::wgpu::PollType::wait_indefinitely());
        };
        let time = |a: &mut Operandi, name: &str, step: &mut dyn FnMut(&mut Operandi, usize)| {
            for i in 0..12 {
                step(a, i);
                frame(a);
            }
            let mut ms: Vec<f64> = (0..60)
                .map(|i| {
                    step(a, i);
                    let start = Instant::now();
                    frame(a);
                    start.elapsed().as_secs_f64() * 1000.
                })
                .collect();
            ms.sort_by(f64::total_cmp);
            println!(
                "GRAD {scene}_{name} median={:.2} p95={:.2} max={:.2}",
                ms[30], ms[57], ms[59]
            );
        };
        let orbit = &mut |a: &mut Operandi, _: usize| a.camera.yaw += 0.01;
        // Every mesh is built before any timing.
        for _ in 0..60 {
            frame(&mut app);
        }
        time(&mut app, "plain_orbit", orbit);
        let add = ShaderTreeEdit::Add {
            layer: NewLayer::Gradient,
            selected: None,
        };
        app.editor.dispatch(Command::ShaderTree(add)).unwrap();
        for (name, input) in [
            ("texture_u", GradientInput::TextureU),
            ("distance", GradientInput::DistanceToLocator),
            ("incidence", GradientInput::Incidence),
        ] {
            set_gradient(&mut app, input, [0., 0., 1., 1.]);
            let start = Instant::now();
            frame(&mut app);
            println!(
                "GRAD {scene}_{name}_first median={:.2}",
                start.elapsed().as_secs_f64() * 1000.
            );
            for _ in 0..60 {
                frame(&mut app);
            }
            time(&mut app, &format!("{name}_orbit"), orbit);
            time(&mut app, &format!("{name}_colour_drag"), &mut |a, i| {
                set_gradient(a, input, [0., 0.005 * (i + 1) as f64, 1., 1.]);
            });
            let ([w, h], rgba) = app
                .viewport_gpu
                .as_ref()
                .unwrap()
                .read_view(app.active_view)
                .unwrap();
            let at = |x: u32| ((h / 2 * w + x) * 4) as usize;
            let px = [w * 2 / 5, w / 2, w * 3 / 5].map(|x| rgba[at(x)..at(x) + 3].to_vec());
            println!("GRAD {scene}_{name} view {w}x{h} pixels {px:?}");
        }
    }
}
