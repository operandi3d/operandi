//! Colours that change with a point's place or UV, in the 3D view.
use super::*;
use operandi_core::gradient::{Curve, GradientInput, Key, KeyShape};
use operandi_core::shader_tree::{NewLayer, NodeKind, ShaderTreeEdit, TextureSource};
use operandi_core::{Command, Editor};

/// A one-polygon scene with UVs 0 to 1 and a red to blue
/// Gradient reading `input` on its Diffuse Color.
fn plane_with_gradient(input: GradientInput) -> Editor {
    let mut e = Editor::default();
    e.scene.new_mesh().unwrap();
    let mut mesh = Mesh::box_mesh(DVec3::ZERO, DVec3::ONE, 0).unwrap();
    mesh.faces = vec![mesh.faces[0].clone()].into();
    let corners = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let uv = corners.map(glam::DVec2::from_array).to_vec();
    mesh.faces.iter_mut().for_each(|f| f.uv = Some(uv.clone()));
    e.scene.items[0].mesh = mesh.into();
    e.dispatch(Command::ShaderTree(ShaderTreeEdit::Add {
        layer: NewLayer::Gradient,
        selected: None,
    }))
    .unwrap();
    let is_gradient = |n: &&operandi_core::shader_tree::Node| matches!(&n.kind, NodeKind::Texture(t) if matches!(t.source, TextureSource::Gradient(_)));
    let mut node = e
        .scene
        .shader_tree
        .nodes
        .iter()
        .find(is_gradient)
        .unwrap()
        .clone();
    if let NodeKind::Texture(t) = &mut node.kind
        && let TextureSource::Gradient(g) = &mut t.source
    {
        g.input = input;
        let key = |at, out| Key {
            at,
            out,
            shape: KeyShape::Linear,
        };
        let (red, blue) = ([1., 0., 0., 1.], [0., 0., 1., 1.]);
        g.color = Curve {
            keys: vec![key(0., red), key(1., blue)],
        };
    }
    e.dispatch(Command::ShaderTree(ShaderTreeEdit::Replace {
        node,
        continuing: false,
    }))
    .unwrap();
    e
}

/// #3075: a Gradient on Texture U was one flat colour in the view, the one
/// at its start. A material program draws it per pixel, from the UVs.
#[test]
fn a_gradient_on_texture_u_draws_per_pixel() {
    for input in [GradientInput::TextureU, GradientInput::DistanceToLocator] {
        let e = plane_with_gradient(input);
        let mut resident = Resident::default();
        resident.set_materials(MaterialLooks::of(&e.scene));
        let item = e.scene.items.iter().find(|i| i.is_mesh()).unwrap();
        let smoothing = SmoothingSettings::default();
        let g = resident
            .item(item, DMat4::IDENTITY, None, None, &smoothing)
            .0;
        let source = resident.gpu_materials().unwrap().source.clone();
        // `program` alone may only carry shading values; `op_m1` is colour.
        assert!(
            !g.fill.is_empty() && g.fill.iter().all(|v| v.program != 0),
            "{input:?} has no material program"
        );
        assert!(
            source.contains("fn op_m1("),
            "{input:?} isn't coloured per pixel"
        );
        let us: Vec<f32> = g.fill.iter().map(|v| v.uv[0]).collect();
        assert!(us.contains(&0.) && us.contains(&1.), "{us:?}");
        crate::material_gpu::valid(&crate::gpu::world_shader_for_tests(&source)).unwrap();
    }
}
