//! Strands, core side: hair grown with Grow Strands, made a cloth with
//! Strands on, its roots attached to a head, simulates; the strand
//! settings undo, save, reopen and query, and stay out of the file at
//! their defaults. Names and defaults are provisional (PHYS-Q15).
#![cfg(feature = "physics")]
use glam::{DVec3, dvec3};
use operandi_core::evaluate::Purpose;
use operandi_core::meshop_strand_grow::ROOTS_MAP;
use operandi_core::physics_cloth::weighted_points;
use operandi_core::*;
use serde_json::{Value, json};

fn ok(e: &mut Editor, text: &str) {
    if let Err(err) = command_line::run_line(e, text).expect("headless") {
        panic!("{text}: {err}");
    }
}

fn go_to(e: &mut Editor, frame: i64) {
    let t = e.scene.time.rate.tick_of(frame);
    e.set_current_time(t, false).unwrap();
}

/// A box head as a static collider, and hair grown on its top, frozen
/// into the hair item's mesh: the item id and its roots.
fn head_and_hair(e: &mut Editor) -> (u64, u64, Vec<u32>) {
    e.dispatch(Command::NewMesh).unwrap();
    let head = e.scene.active_mut().unwrap();
    head.name = "Head".into();
    head.mesh = cube_geometry(DVec3::ZERO, DVec3::splat(0.2))
        .unwrap()
        .into();
    head.transform.translation = dvec3(0., 1.6, 0.);
    let head = head.id;
    ok(e, &format!("operandi.physics.makeCollider item:{head}"));
    e.dispatch(Command::NewMesh).unwrap();
    let hair = e.scene.active_mut().unwrap();
    hair.name = "Hair".into();
    hair.mesh = cube_geometry(DVec3::ZERO, DVec3::splat(0.2))
        .unwrap()
        .into();
    hair.transform.translation = dvec3(0., 1.6, 0.);
    let hair = hair.id;
    e.scene.select_item(Some(hair));
    e.dispatch(Command::MeshOpCreate("strand.grow".into()))
        .unwrap();
    let op = e.scene.item(hair).unwrap().mesh_stack.as_ref().unwrap().ops[0].id;
    let values = json!({ "count": 40, "length": 0.15, "segments": 10, "keepSurface": false });
    e.dispatch(Command::MeshOpSet {
        op: mesh_stack_editor::OpRef { item: hair, op },
        values: values.as_object().unwrap().clone(),
    })
    .unwrap();
    e.dispatch(Command::MeshOpFreezeAll).unwrap();
    let roots = weighted_points(&e.scene.item(hair).unwrap().mesh, ROOTS_MAP);
    assert_eq!(roots.len(), 40, "the frozen mesh keeps the roots");
    (head, hair, roots)
}

#[test]
fn grown_hair_attached_to_a_head_simulates_as_strands() {
    let mut e = Editor::default();
    let (head, hair, roots) = head_and_hair(&mut e);
    ok(&mut e, &format!("operandi.physics.cloth.make item:{hair}"));
    for (attr, value) in [
        ("strands", "true"),
        ("styleHold", "0.2"),
        ("styleTip", "0.3"),
        ("strandVolume", "true"),
        ("massPerLength", "0.0005"),
        ("thickness", "0.002"),
    ] {
        ok(
            &mut e,
            &format!("operandi.physics.cloth.set item:{hair} attr:{attr} value:{value}"),
        );
    }
    let points: Vec<String> = roots.iter().map(u32::to_string).collect();
    ok(
        &mut e,
        &format!(
            "operandi.physics.cloth.attach item:{hair} body:{head} points:[{}]",
            points.join(",")
        ),
    );
    let rest: Vec<DVec3> = {
        let item = e.scene.item(hair).unwrap();
        let world = e.scene.world_matrix(hair).unwrap();
        item.mesh
            .vertices
            .iter()
            .map(|p| world.transform_point3(*p))
            .collect()
    };
    ok(&mut e, "operandi.physics.simulate frame:24");
    go_to(&mut e, 24);
    let world = e.scene.world_matrix(hair).unwrap();
    let shown: Vec<DVec3> = (e
        .evaluated(Purpose::Final)
        .item(hair)
        .unwrap()
        .mesh
        .vertices)
        .iter()
        .map(|p| world.transform_point3(*p))
        .collect();
    assert!(shown.iter().all(|p| p.is_finite()));
    for &r in &roots {
        let off = shown[r as usize].distance(rest[r as usize]);
        assert!(off < 1e-3, "root {r} stays on the head, moved {off}");
    }
    let moved = (shown.iter().zip(&rest))
        .map(|(a, b)| a.distance(*b))
        .fold(0.0, f64::max);
    assert!(moved > 1e-3, "the strands move under gravity: {moved}");
}

#[test]
fn strand_settings_undo_save_and_query() {
    let mut e = Editor::default();
    let (_, hair, _) = head_and_hair(&mut e);
    ok(&mut e, &format!("operandi.physics.cloth.make item:{hair}"));
    let text = String::from_utf8(persistence::encode(&e.scene).unwrap()).unwrap();
    assert!(
        !text.contains("\"strands\""),
        "the defaults stay out of the file"
    );
    ok(
        &mut e,
        &format!("operandi.physics.cloth.set item:{hair} attr:strands value:true"),
    );
    ok(
        &mut e,
        &format!("operandi.physics.cloth.set item:{hair} attr:volumeCell value:0.02"),
    );
    let c = e.scene.item(hair).unwrap().cloth().unwrap().clone();
    assert!(c.strands.enabled && c.strands.volume_cell == 0.02);
    let q: Value = {
        let a = command_line::run_line(&mut e, "operandi.physics.query")
            .unwrap()
            .unwrap()
            .unwrap();
        serde_json::from_str(&a).unwrap()
    };
    assert_eq!(q["cloths"][0]["strands"]["volumeCell"], 0.02, "{q}");
    let back = persistence::decode(&persistence::encode(&e.scene).unwrap()).unwrap();
    assert_eq!(back.item(hair).unwrap().cloth(), Some(&c));
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(
        e.scene
            .item(hair)
            .unwrap()
            .cloth()
            .unwrap()
            .strands
            .volume_cell,
        0.01
    );
    e.dispatch(Command::Undo).unwrap();
    assert!(!e.scene.item(hair).unwrap().cloth().unwrap().strands.enabled);
    let refused = command_line::run_line(
        &mut e,
        &format!("operandi.physics.cloth.set item:{hair} attr:styleHold value:2"),
    )
    .unwrap();
    assert!(refused.unwrap_err().contains("between"));
}
