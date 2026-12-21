//! Set Item Center: moves and/or turns the selected meshes' centers onto
//! the component selection, another item, the world origin or a side of
//! the bounding box, while the geometry, the children and (unlike the Edit
//! menu's center edits) every Mesh Instance of the mesh stay where they
//! are in the world. Ported from the h3d_propagate_tools kit, version 2.1
//! (`center_entries.py`, `center_core.py`), Copyright (c) 2025-2026 Dmytro
//! Holub and 2026 Leonard Billeke, MIT
//! (`LICENSES/MIT-h3d_propagate_tools.txt`). Only the behaviour is taken.
//!
//! Rules (provisional, SPECIFICATION_QUESTIONS.md PKT-Q07..Q09):
//! - `to:selection`: in a component mode, the active mesh's selected
//!   vertices, edges or polygons, fitted as Align Work Plane fits them
//!   (workplane_fit.rs); in Item mode each selected mesh's own polygons.
//! - `to:item`: the last-picked item's center; the other selected meshes
//!   change.
//! - `to:world`: the world origin and axes.
//! - `to:top|center|bottom`: that point of the mesh's world bounding box
//!   (position only, as the kit's three bounding box entries).
//! - `position` and `rotation` (both on by default) say what changes; the
//!   center keeps its scale.
//! - `keepInstances` (on by default): Mesh Instances of a changed mesh are
//!   moved so they still show the geometry where it was; off, the edit is
//!   refused for a mesh that has instances, as the Edit menu's are.
//! - Instances themselves, empty meshes and meshes with a Mesh Stack,
//!   multiresolution levels or a Solid Sketch are left out (their center
//!   can't be edited). One undo step.
use crate::item_shear::{own_axes, placed};
use crate::scene_items::center_pivot::{set_center, validate_targets, write_item_world};
use crate::{Command, Editor, Mode, Result, Scene};
use glam::{DMat3, DMat4};
use serde_json::{Map, Value};

type Args = Map<String, Value>;

/// The undo step name.
pub const SET_ITEM_CENTER: &str = "Set Item Center";

/// A center this close to its goal counts as already there (matches the
/// center edits' own frame tolerance), so no empty undo step is recorded.
const UNCHANGED: f64 = 1e-12;

/// Where the centers go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Selection,
    Item,
    World,
    /// A bounding box side, as `center_pivot_edit::BOUNDS_SIDES` numbers
    /// them (0 center, 1 top, 2 bottom).
    Bounds(usize),
}

/// What changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    pub position: bool,
    pub rotation: bool,
}

/// Whether mesh `id`'s center can be edited at all.
fn editable(scene: &Scene, id: u64) -> bool {
    scene.item(id).is_some_and(|i| {
        i.is_mesh()
            && i.instance_of.is_none()
            && i.mesh_stack.is_none()
            && i.multires.is_none()
            && i.mesh.attributes.solid_sketch.is_none()
            && !i.mesh.vertices.is_empty()
    })
}

/// The frame fitted to mesh `id`'s selection: the component selection in a
/// component mode, the whole mesh in Item mode.
fn selection_frame(scene: &Scene, id: u64) -> Result<DMat4> {
    let mut probe = scene.clone();
    if !matches!(
        probe.selection.mode,
        Mode::Vertex | Mode::Edge | Mode::Polygon
    ) {
        probe.select_item(Some(id));
        probe.selection.mode = Mode::Polygon;
    }
    let plane = crate::workplane_fit::fit_workplane(&probe, 0);
    Ok(placed(plane.frame(), plane.center))
}

/// The meshes that change and the frame each center goes to.
pub fn plan(scene: &Scene, target: Target) -> Result<Vec<(u64, DMat4)>> {
    let component = matches!(
        scene.selection.mode,
        Mode::Vertex | Mode::Edge | Mode::Polygon
    );
    let mut meshes: Vec<u64> = match (target, component) {
        (Target::Selection, true) => scene.selection.item.into_iter().collect(),
        _ => scene.picked_items(),
    };
    let goal = match target {
        Target::Item => {
            let last = meshes
                .pop()
                .ok_or("Select the meshes, then the target item last")?;
            Some(scene.item_frame(last, Mode::Center)?)
        }
        Target::World => Some(DMat4::IDENTITY),
        Target::Selection | Target::Bounds(_) => None,
    };
    meshes.retain(|&id| editable(scene, id));
    if meshes.is_empty() {
        return Err(match target {
            Target::Item => "Select the meshes, then the target item last",
            _ => "Select a mesh with geometry",
        }
        .into());
    }
    meshes
        .into_iter()
        .map(|id| {
            let frame = match (target, goal) {
                (_, Some(goal)) => goal,
                (Target::Bounds(side), _) => DMat4::from_translation(
                    crate::scene_items::center_pivot_edit::bounds(scene, id, side)?,
                ),
                _ => selection_frame(scene, id)?,
            };
            Ok((id, frame))
        })
        .collect()
}

/// The world matrix item `id` takes: `goal`'s position and/or turn, its
/// own scale (and lean) kept.
fn desired(scene: &Scene, id: u64, goal: DMat4, parts: Parts) -> Result<DMat4> {
    let old = scene.world_matrix(id)?;
    let linear = DMat3::from_mat4(old);
    let linear = if parts.rotation {
        let shape = own_axes(old).transpose() * linear;
        own_axes(goal) * shape
    } else {
        linear
    };
    let position = if parts.position {
        goal.w_axis
    } else {
        old.w_axis
    };
    Ok(placed(linear, position.truncate()))
}

/// The instances of mesh `id` (direct or through other instances), with
/// their world matrices and their children's.
type Kept = Vec<(u64, DMat4, Vec<(u64, DMat4)>)>;

fn instances(scene: &Scene, id: u64) -> Result<Kept> {
    let mut out = Vec::new();
    for item in scene.items.iter().filter(|i| i.instance_of.is_some()) {
        if scene.instance_source(item.id) != Some(id) {
            continue;
        }
        let children = scene
            .items
            .iter()
            .filter(|c| c.parent == Some(item.id))
            .map(|c| Ok((c.id, scene.world_matrix(c.id)?)))
            .collect::<Result<Vec<_>>>()?;
        out.push((item.id, scene.world_matrix(item.id)?, children));
    }
    out.sort_by_key(|&(i, _, _)| crate::item_transform_ops::depth(scene, i));
    Ok(out)
}

/// `set_center` for mesh `id`, moving its instances so they still show the
/// geometry where it was (`keep`), or refusing a mesh with instances.
fn recenter(scene: &mut Scene, id: u64, world: DMat4, keep: bool) -> Result<()> {
    let kept = if keep {
        instances(scene, id)?
    } else {
        Vec::new()
    };
    let old = scene.world_matrix(id)?;
    // set_center refuses a mesh that has instances: they are let go while
    // the mesh changes and pointed back at it after.
    let direct: Vec<(u64, Option<u64>)> = kept
        .iter()
        .filter_map(|&(i, _, _)| scene.item(i).map(|item| (i, item.instance_of)))
        .collect();
    for &(i, _) in &direct {
        scene.item_mut(i).ok_or("Missing item")?.instance_of = None;
    }
    set_center(scene, id, world)?;
    for &(i, of) in &direct {
        scene.item_mut(i).ok_or("Missing item")?.instance_of = of;
    }
    let actual = scene.world_matrix(id)?;
    // The mesh moved by old⁻¹·actual in its own space; each instance takes
    // the same move so mesh and instance cancel out.
    let follow = old.inverse() * actual;
    for (i, was, children) in kept {
        write_item_world(scene, i, was * follow)?;
        for (child, world) in children {
            write_item_world(scene, child, world)?;
        }
    }
    scene.sync_instances(None);
    Ok(())
}

/// Set Item Center on `scene` (left unchanged on an error). Returns how
/// many meshes changed; refused when none would.
pub fn apply(scene: &mut Scene, target: Target, parts: Parts, keep: bool) -> Result<usize> {
    let mut changes = plan(scene, target)?;
    validate_targets(
        scene,
        &changes.iter().map(|&(id, _)| id).collect::<Vec<_>>(),
    )?;
    // Parents first, so a child's goal is reached after its parent moved.
    changes.sort_by_key(|&(id, _)| (crate::item_transform_ops::depth(scene, id), id));
    let mut next = scene.clone();
    let mut changed = 0;
    for &(id, goal) in &changes {
        let world = desired(&next, id, goal, parts)?;
        if next.world_matrix(id)?.abs_diff_eq(world, UNCHANGED) {
            continue;
        }
        recenter(&mut next, id, world, keep)?;
        changed += 1;
    }
    if changed == 0 {
        return Err("The centers are already there".into());
    }
    next.validate()?;
    *scene = next;
    Ok(changed)
}

fn target_arg(a: &Args) -> Result<Target> {
    Ok(
        match a.get("to").and_then(Value::as_str).unwrap_or("selection") {
            "selection" => Target::Selection,
            "item" => Target::Item,
            "world" => Target::World,
            "center" => Target::Bounds(0),
            "top" => Target::Bounds(1),
            "bottom" => Target::Bounds(2),
            _ => return Err("to is selection, item, world, top, center or bottom".into()),
        },
    )
}

fn flag(a: &Args, key: &str) -> bool {
    a.get(key).and_then(Value::as_bool).unwrap_or(true)
}

/// `item.centerTo [to:…] [position:false] [rotation:false] [keepInstances:false]`.
pub fn run(e: &mut Editor, _name: &str, a: &Args) -> Result<Option<Command>> {
    e.require_idle()?;
    let target = target_arg(a)?;
    let parts = Parts {
        position: flag(a, "position"),
        rotation: flag(a, "rotation") && !matches!(target, Target::Bounds(_)),
    };
    if !parts.position && !parts.rotation {
        return Err("Turn on position or rotation".into());
    }
    let before = e.scene.clone();
    apply(&mut e.scene, target, parts, flag(a, "keepInstances"))?;
    e.record(SET_ITEM_CENTER.into(), before);
    Ok(None)
}
