//! FP-01: fast Move must match the full preview at every extent.
use glam::DVec3;
use operandi_core::*;

fn params(z: f64) -> Parameters {
    Parameters {
        extent: DVec3::new(0., 0., z),
        extrude_mode: ExtrudeMode::Shift,
        extrude_uvs: ExtrudeUvs::None,
        ..Default::default()
    }
}

fn armed_oblique_p0() -> Editor {
    // Original admitted P0; rotate positions only, preserving its authored data.
    let mut scene: Scene = serde_json::from_slice(
        &std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/i2/expectations/graphs/P0.json"),
        )
        .unwrap(),
    )
    .unwrap();
    for v in &mut scene.items[0].mesh.vertices {
        *v = DVec3::new(v.z, v.x, v.y);
    }
    scene.validate().unwrap();
    assert_eq!(scene.items[0].mesh.normal(0), DVec3::X);
    let mut e = Editor {
        scene,
        ..Default::default()
    };
    e.dispatch(Command::Activate(Tool::Extrude)).unwrap();
    e.dispatch(Command::ConfigureExtrude(params(0.))).unwrap();
    e
}

/// The fast Move and the full preview have to give the same mesh, in every
/// order of straight and oblique samples.
#[test]
fn oblique_named_set_move_matches_a_fresh_extrude() {
    for configure in [false, true] {
        let command = |z| {
            if configure {
                Command::ConfigureExtrude(params(z))
            } else {
                Command::Preview(params(z))
            }
        };
        let armed = armed_oblique_p0();
        let fresh = |z| {
            let (mode, none) = (ExtrudeMode::Shift, ExtrudeUvs::None);
            let source = &armed.scene.items[0].mesh;
            let faces = &armed.scene.selection.faces;
            let extent = params(z).extent;
            extrude_geometry(source, faces, extent, 1, mode, none, Some("Texture"), None)
                .unwrap()
                .mesh
        };
        let mut e = armed.clone();
        assert!(e.i2_begin_source_supported());
        e.dispatch(Command::BeginExtrude).unwrap();
        for z in [0., 5e-11, 0.5, 0., 0.5, -0.25, 5e-11, 0.5] {
            e.dispatch(command(z)).unwrap();
            let mesh = e.scene.items[0].mesh.to_owned_value();
            assert_eq!(mesh, fresh(z), "sample {z}");
            e.identities.current.validate(&e.scene).unwrap();
        }
    }
}
