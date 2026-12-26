//! Replicator copies stay where they are when their mesh's center moves
//! (Leo, 2026-12-25; REPC-Q01, provisional).
//!
//! A copy sits on its point by its mesh's center: world = cloud × point ×
//! offset, with the mesh's points in its own space. A center edit rebases
//! those points (`center_pivot.rs`, `keep_geometry`), so every copy would
//! slide by the same step. Instead each Replicator that copies the mesh
//! keeps a matrix for it, [`Replicator::center_offsets`], the last factor
//! of the copy's offset, which undoes the rebase. It works whatever makes
//! the points (a point cloud, a visible mesh, a Surface Generator), and
//! renders, exports and Freeze Instancer read the same copies.
//!
//! **Copies Follow Center** in the Replicator's Properties clears the
//! matrices, so the copies sit on their points by the new center again.
use super::replicator::{Replicator, Variant, copy_variant_items};
use crate::Scene;
use glam::{DMat3, DMat4};

/// The rotation and scale of `m` without its translation.
fn linear(m: DMat4) -> DMat4 {
    DMat4::from_mat3(DMat3::from_mat4(m))
}

/// Whether Replicator `rep` shows copies of item `id`.
fn copies(scene: &Scene, rep: &Replicator, id: u64) -> bool {
    rep.prototype == id
        || rep.members.contains(&id)
        || rep.variants.iter().any(|v: &Variant| v.item == id)
        || copy_variant_items(scene, rep).contains(&id)
}

/// After mesh `id`'s center moved from world `old` to `new` and its points
/// were rebased by `rebase` (new = rebase × old, in the mesh's own space),
/// every Replicator copying it takes a matrix that keeps its copies where
/// they were. With Use Source Transforms the copies also take the mesh's
/// turn and size, so the change of those is taken out too.
pub(crate) fn keep_copies(scene: &mut Scene, id: u64, old: DMat4, new: DMat4, rebase: DMat4) {
    if rebase.abs_diff_eq(DMat4::IDENTITY, 0.0) {
        return;
    }
    let Some(undo) = invertible(rebase) else {
        return;
    };
    let turned = invertible(linear(new)).map(|n| n * linear(old));
    let users: Vec<u64> = scene
        .items
        .iter()
        .filter(|i| {
            i.replicator
                .as_deref()
                .is_some_and(|r| copies(scene, r, id))
        })
        .map(|i| i.id)
        .collect();
    for rep_id in users {
        let Some(rep) = scene
            .item_mut(rep_id)
            .and_then(|i| i.replicator.as_deref_mut())
        else {
            continue;
        };
        let kept = rep
            .center_offsets
            .get(&id)
            .copied()
            .unwrap_or(DMat4::IDENTITY);
        let own = match (rep.use_source_transforms, turned) {
            (false, _) => DMat4::IDENTITY,
            (true, Some(turned)) => turned,
            // A flat mesh's turn can't be undone; its copies move.
            (true, None) => continue,
        };
        let next = own * kept * undo;
        if next.abs_diff_eq(DMat4::IDENTITY, KEPT_EPSILON) {
            rep.center_offsets.remove(&id);
        } else {
            rep.center_offsets.insert(id, next);
        }
    }
}

/// A kept matrix this close to identity is dropped, so moving a center
/// there and back leaves the file as it was.
const KEPT_EPSILON: f64 = 1e-12;

fn invertible(m: DMat4) -> Option<DMat4> {
    (m.determinant().abs() > f64::EPSILON).then(|| m.inverse())
}

/// Whether a scene has a Replicator that keeps copies in place after a
/// center edit (scene-features/replica_centers.feature).
pub(crate) fn has_center_offsets(scene: &Scene) -> bool {
    scene.items.iter().any(|i| {
        i.replicator
            .as_deref()
            .is_some_and(|r| !r.center_offsets.is_empty())
    })
}
