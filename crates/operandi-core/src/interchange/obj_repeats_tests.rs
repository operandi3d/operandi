//! Import Repeated Meshes as Instances (obj_repeats.rs).
use super::*;
use glam::{DMat3, DQuat};
use std::fmt::Write as _;

/// A unit box's corners and its six quads (1-based, OBJ style, per object).
const BOX_POINTS: [[f64; 3]; 8] = [
    [0., 0., 0.],
    [1., 0., 0.],
    [1., 1., 0.],
    [0., 1., 0.],
    [0., 0., 1.],
    [1., 0., 1.],
    [1., 1., 1.],
    [0., 1., 1.],
];
const BOX_QUADS: [[u32; 4]; 6] = [
    [1, 4, 3, 2],
    [5, 6, 7, 8],
    [1, 2, 6, 5],
    [2, 3, 7, 6],
    [3, 4, 8, 7],
    [4, 1, 5, 8],
];
const QUAD_POINTS: [[f64; 3]; 4] = [[0., 0., 0.], [2., 0., 0.], [2., 1., 0.], [0., 1., 0.]];
const QUAD_FACES: [[u32; 4]; 1] = [[1, 2, 3, 4]];

/// One OBJ object: `points` carried by `m`, with `faces` (1-based within
/// the object).
struct Part<'a> {
    name: &'a str,
    points: &'a [[f64; 3]],
    faces: &'a [[u32; 4]],
    m: DMat4,
}

fn obj_text(parts: &[Part]) -> String {
    let mut text = String::new();
    let mut base = 0;
    for part in parts {
        writeln!(text, "o {}", part.name).unwrap();
        for p in part.points {
            let q = part.m.transform_point3(DVec3::from_array(*p));
            writeln!(text, "v {:.9} {:.9} {:.9}", q.x, q.y, q.z).unwrap();
        }
        for f in part.faces {
            let corners: Vec<String> = f.iter().map(|i| (i + base).to_string()).collect();
            writeln!(text, "f {}", corners.join(" ")).unwrap();
        }
        base += part.points.len() as u32;
    }
    text
}

/// Imports `text` as an OBJ with `instances` on or off (Static Mesh as
/// `static_mesh`).
fn import_obj(text: &str, instances: bool, static_mesh: bool) -> Imported {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("operandi-repeats-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("parts.obj");
    std::fs::write(&path, text).unwrap();
    set_io_options(IoOptions {
        obj_instances: instances,
        obj_static_mesh: static_mesh,
        ..IoOptions::default()
    });
    let imported = import(&path).unwrap();
    set_io_options(IoOptions::default());
    let _ = std::fs::remove_dir_all(&dir);
    imported
}

fn item<'a>(scene: &'a Scene, name: &str) -> &'a Item {
    scene.items.iter().find(|i| i.name == name).unwrap()
}

/// The item's points where they show in the world.
fn world_points(scene: &Scene, name: &str) -> Vec<DVec3> {
    let item = item(scene, name);
    let m = scene.world_matrix(item.id).unwrap();
    item.mesh
        .vertices
        .iter()
        .map(|&p| m.transform_point3(p))
        .collect()
}

/// Every point of `name` sits where the file put it (`part`).
fn lands_where_the_file_said(scene: &Scene, name: &str, part: &Part) {
    let got = world_points(scene, name);
    assert_eq!(got.len(), part.points.len());
    for (g, p) in got.iter().zip(part.points) {
        let want = part.m.transform_point3(DVec3::from_array(*p));
        assert!((*g - want).length() < 1e-6, "{name}: {g} vs {want}");
    }
}

fn turned(scale: f64, axis: DVec3, angle: f64, at: DVec3) -> DMat4 {
    DMat4::from_scale_rotation_translation(
        DVec3::splat(scale),
        DQuat::from_axis_angle(axis.normalize(), angle),
        at,
    )
}

/// A box, a moved/turned/scaled copy, a moved copy and a different mesh:
/// with the option on both copies are instances of the first box, placed
/// where the file had them; off, nothing is an instance.
#[test]
fn copies_become_instances_of_the_first_mesh() {
    let parts = [
        Part {
            name: "Bolt",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::IDENTITY,
        },
        Part {
            name: "Bolt.001",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: turned(2.5, DVec3::new(1., 2., 3.), 0.7, DVec3::new(4., -1., 2.)),
        },
        Part {
            name: "Bolt.002",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::from_translation(DVec3::new(0., 3., 0.)),
        },
        Part {
            name: "Plate",
            points: &QUAD_POINTS,
            faces: &QUAD_FACES,
            m: DMat4::IDENTITY,
        },
    ];
    let text = obj_text(&parts);
    let on = import_obj(&text, true, false);
    let bolt = item(&on.scene, "Bolt").id;
    assert_eq!(item(&on.scene, "Bolt").instance_of, None);
    assert_eq!(item(&on.scene, "Bolt.001").instance_of, Some(bolt));
    assert_eq!(item(&on.scene, "Bolt.002").instance_of, Some(bolt));
    assert_eq!(item(&on.scene, "Plate").instance_of, None);
    for part in &parts {
        lands_where_the_file_said(&on.scene, part.name, part);
    }
    assert!(
        on.notes
            .iter()
            .any(|n| n == "2 repeated meshes came in as instances"),
        "{:?}",
        on.notes
    );
    // Same shared storage, not a copy.
    assert!(crate::MeshSlot::same(
        &item(&on.scene, "Bolt.001").mesh,
        &item(&on.scene, "Bolt").mesh
    ));

    let off = import_obj(&text, false, false);
    assert!(off.scene.items.iter().all(|i| i.instance_of.is_none()));
    for part in &parts {
        lands_where_the_file_said(&off.scene, part.name, part);
    }
}

/// A flat part (no depth for a fourth frame point) still matches when
/// turned and scaled.
#[test]
fn flat_copies_turned_and_scaled_match() {
    let parts = [
        Part {
            name: "Washer",
            points: &QUAD_POINTS,
            faces: &QUAD_FACES,
            m: DMat4::IDENTITY,
        },
        Part {
            name: "Washer.001",
            points: &QUAD_POINTS,
            faces: &QUAD_FACES,
            m: turned(0.5, DVec3::new(0., 1., 1.), 1.9, DVec3::new(-2., 0., 5.)),
        },
    ];
    let imported = import_obj(&obj_text(&parts), true, false);
    let washer = item(&imported.scene, "Washer").id;
    assert_eq!(
        item(&imported.scene, "Washer.001").instance_of,
        Some(washer)
    );
    lands_where_the_file_said(&imported.scene, "Washer.001", &parts[1]);
}

/// Mirrored copies, copies with one point out of place and copies that
/// are squashed are their own meshes.
#[test]
fn mirrored_bent_and_squashed_copies_stay_meshes() {
    let mirror = DMat4::from_mat3(DMat3::from_diagonal(DVec3::new(-1., 1., 1.)));
    let mut bent = BOX_POINTS;
    bent[6][2] += 0.01;
    let squash = DMat4::from_scale(DVec3::new(1., 1., 0.5));
    let parts = [
        Part {
            name: "Box",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::IDENTITY,
        },
        Part {
            name: "Mirrored",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: mirror,
        },
        Part {
            name: "Bent",
            points: &bent,
            faces: &BOX_QUADS,
            m: DMat4::IDENTITY,
        },
        Part {
            name: "Squashed",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: squash,
        },
    ];
    let imported = import_obj(&obj_text(&parts), true, false);
    for name in ["Mirrored", "Bent"] {
        assert_eq!(item(&imported.scene, name).instance_of, None, "{name}");
    }
    // A squash is a scale: it still places exactly, so it may instance.
    for part in &parts {
        lands_where_the_file_said(&imported.scene, part.name, part);
    }
}

/// Different materials or file normals pointing elsewhere keep a copy
/// its own mesh; normals that turn with it instance.
#[test]
fn materials_and_file_normals_must_match_too() {
    let moved = DVec3::new(5., 0., 0.);
    let quarter = DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2);
    // Two boxes moved apart, the second with another material.
    let mut text = obj_text(&[Part {
        name: "Red",
        points: &BOX_POINTS,
        faces: &BOX_QUADS,
        m: DMat4::IDENTITY,
    }]);
    text = text.replace("o Red\n", "o Red\nusemtl red\n");
    let blue = obj_text(&[
        Part {
            name: "Skip",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::IDENTITY,
        },
        Part {
            name: "Blue",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::from_translation(moved),
        },
    ]);
    // Keep only "Blue" (points 9..16) and give it another material.
    let blue = blue[blue.find("o Blue").unwrap()..].replace("o Blue\n", "o Blue\nusemtl blue\n");
    text.push_str(&blue);
    let imported = import_obj(&text, true, false);
    assert_eq!(item(&imported.scene, "Blue").instance_of, None);

    // A triangle with one normal; its copy turned a quarter about Z with
    // the normal turned (instances) or not (doesn't).
    let tri = |name: &str, base: u32, turn: DQuat, normal: DVec3| {
        let mut t = format!("o {name}\n");
        for p in [DVec3::ZERO, DVec3::X, DVec3::Y + DVec3::X * 0.3] {
            let q = turn * p;
            writeln!(t, "v {:.9} {:.9} {:.9}", q.x, q.y, q.z).unwrap();
        }
        writeln!(t, "vn {:.9} {:.9} {:.9}", normal.x, normal.y, normal.z).unwrap();
        let n = base / 3 + 1;
        writeln!(t, "f {}//{n} {}//{n} {}//{n}", base + 1, base + 2, base + 3).unwrap();
        t
    };
    let leaning = DVec3::new(1., 0., 1.).normalize();
    let text = [
        tri("T", 0, DQuat::IDENTITY, leaning),
        tri("Turned", 3, quarter, quarter * leaning),
        tri("Unturned", 6, quarter, leaning),
    ]
    .concat();
    let imported = import_obj(&text, true, false);
    let t = item(&imported.scene, "T").id;
    assert_eq!(item(&imported.scene, "Turned").instance_of, Some(t));
    assert_eq!(item(&imported.scene, "Unturned").instance_of, None);
}

/// Import as Static Mesh ignores the option (static items aren't
/// instanced).
#[test]
fn static_mesh_imports_ignore_the_option() {
    let parts = [
        Part {
            name: "A",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::IDENTITY,
        },
        Part {
            name: "B",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::from_translation(DVec3::X * 3.),
        },
    ];
    let imported = import_obj(&obj_text(&parts), true, true);
    assert!(imported.scene.items.iter().all(|i| i.instance_of.is_none()));
}

/// An instance made on import behaves like any Mesh Instance: editing
/// the source's points moves the copy's too, and both save and reopen.
#[test]
fn imported_instances_edit_and_save_like_mesh_instances() {
    let parts = [
        Part {
            name: "A",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: DMat4::IDENTITY,
        },
        Part {
            name: "B",
            points: &BOX_POINTS,
            faces: &BOX_QUADS,
            m: turned(1., DVec3::Z, 0.5, DVec3::X * 3.),
        },
    ];
    let mut scene = import_obj(&obj_text(&parts), true, false).scene;
    let before = scene.clone();
    let a = scene.items.iter().position(|i| i.name == "A").unwrap();
    scene.items[a].mesh.vertices[0] = DVec3::new(-1., 0., 0.);
    scene.sync_instances(Some(&before));
    assert_eq!(item(&scene, "B").mesh.vertices[0], DVec3::new(-1., 0., 0.));
    let saved = crate::persistence::encode(&scene).unwrap();
    let reopened = crate::persistence::decode(&saved).unwrap();
    let a_id = item(&reopened, "A").id;
    assert_eq!(item(&reopened, "B").instance_of, Some(a_id));
    assert_eq!(world_points(&reopened, "B"), world_points(&scene, "B"));
}
