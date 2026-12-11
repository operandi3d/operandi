//! `MeshCarry`: the one place that carries a mesh's extra data (UV maps,
//! weights, colours, normals, sets, labels, ...) through a change to its
//! polygons. A tool says where each polygon goes; the helper moves every
//! record that hangs on a polygon or one of its corners.
//!
//! The helper owns *how* data is transferred; each tool owns what its
//! operation means (design note, revision 2, 2026-12-11). This first step
//! covers whole polygons that move or go: [`FaceMap`] and [`carry_faces`],
//! which `Mesh::permute_faces` and `Mesh::remove_faces` are built on. New
//! polygons, blended points and UV identity follow with the tools that
//! need them.
//!
//! Every field of `Mesh` and `MeshAttributes` is named in [`carry_faces`]
//! with no `..`: a field added to either doesn't build until it has a rule
//! here.
use crate::{Mesh, MeshAttributes, Result};
use std::collections::BTreeSet;

/// Where each polygon of a mesh goes: to a new index, or away. The kept
/// polygons fill `0..len_after()` with no gaps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceMap {
    /// New index of each old polygon; `None` for one that is removed.
    new_of_old: Vec<Option<u32>>,
    /// How many polygons stay.
    kept: usize,
    /// The kept polygons keep their order (a removal), so lists close up
    /// in place instead of being rebuilt.
    in_order: bool,
}

impl FaceMap {
    /// Every polygon stays and `old` moves to `new_of_old[old]`, which must
    /// be a permutation of `0..count`.
    pub fn permutation(count: usize, new_of_old: &[usize]) -> Result<Self> {
        let mut seen = vec![false; count];
        if new_of_old.len() != count
            || new_of_old
                .iter()
                .any(|&j| j >= count || std::mem::replace(&mut seen[j], true))
        {
            return Err("Invalid face permutation".into());
        }
        Ok(Self {
            new_of_old: new_of_old.iter().map(|&j| Some(j as u32)).collect(),
            kept: count,
            in_order: new_of_old.iter().enumerate().all(|(old, &new)| old == new),
        })
    }

    /// The polygons in `remove` go; the others close up in their order.
    pub fn removal(count: usize, remove: &BTreeSet<usize>) -> Result<Self> {
        if remove.iter().any(|&f| f >= count) {
            return Err("Invalid face removal".into());
        }
        let mut next = 0u32;
        let new_of_old = (0..count)
            .map(|f| {
                (!remove.contains(&f)).then(|| {
                    next += 1;
                    next - 1
                })
            })
            .collect();
        Ok(Self {
            new_of_old,
            kept: count - remove.len(),
            in_order: true,
        })
    }

    /// Polygons before the change.
    pub fn len_before(&self) -> usize {
        self.new_of_old.len()
    }

    /// Polygons after the change.
    pub fn len_after(&self) -> usize {
        self.kept
    }

    /// Some polygon is removed.
    fn shrinks(&self) -> bool {
        self.kept < self.new_of_old.len()
    }

    /// A list with one entry per polygon, rearranged. A list of another
    /// length is not per polygon: it is left alone, or cut to the kept
    /// count when polygons were removed and `cut_other_lengths` is set (the
    /// corner maps, as `Mesh::remove_faces` always did).
    fn place<T>(&self, items: &mut Vec<T>, cut_other_lengths: bool) {
        if items.len() != self.new_of_old.len() {
            if cut_other_lengths && self.shrinks() {
                items.truncate(self.kept);
            }
            return;
        }
        if self.in_order {
            let mut keep = self.new_of_old.iter();
            items.retain(|_| keep.next().is_some_and(Option::is_some));
            return;
        }
        let mut slots: Vec<Option<T>> = (0..self.kept).map(|_| None).collect();
        for (item, new) in items.drain(..).zip(&self.new_of_old) {
            if let Some(new) = new {
                slots[*new as usize] = Some(item);
            }
        }
        items.extend(slots.into_iter().flatten());
    }

    /// A reference to a polygon, renumbered; `None` when its polygon goes.
    /// A number past the polygon list stays as it is while nothing is
    /// removed, and goes otherwise (as the two `Mesh` functions did).
    fn reference(&self, f: u32) -> Option<u32> {
        match self.new_of_old.get(f as usize) {
            Some(new) => *new,
            None => (!self.shrinks()).then_some(f),
        }
    }

    /// A set of polygon numbers, renumbered.
    fn references(&self, set: &BTreeSet<u32>) -> BTreeSet<u32> {
        set.iter().filter_map(|&f| self.reference(f)).collect()
    }
}

/// Move or remove the mesh's polygons as `map` says, with every record
/// that belongs to a polygon or its corners and every reference to a
/// polygon. Point and edge data don't change: no point is touched.
///
/// The exceptional-edge ledger (`extrude_edge_uses`) loses the uses of
/// removed polygons and, when polygons were removed, entries with no use
/// left. Whether a remaining entry is still exceptional is the calling
/// tool's rule (Polygon Remove applies it), not decided here.
pub fn carry_faces(mesh: &mut Mesh, map: &FaceMap) {
    debug_assert_eq!(mesh.faces.len(), map.len_before());
    let Mesh {
        attributes,
        // No point moves or is renumbered.
        vertices: _,
        faces,
        uv_maps,
    } = mesh;
    map.place(faces, false);
    for corners in uv_maps.values_mut() {
        map.place(corners, true);
    }
    let MeshAttributes {
        typed_maps,
        // Point data.
        vertex_sets: _,
        polygon_sets,
        // Edge data, by point pair: its points are untouched. Whether a
        // crease or edge-set entry outlives its last polygon is the
        // calling tool's rule.
        edge_sets: _,
        creases: _,
        // Groups name sets, never polygons.
        set_groups: _,
        point_uvs: _,
        corner_weights,
        corner_colors,
        extrude_edge_uses,
        relative_morphs: _,
        smoothing_labels,
        representations,
        uv_records,
        // Map names, in creation order.
        normal_map_order: _,
        corner_normals,
        point_weights: _,
        point_colors: _,
        degenerate_faces,
        // Whole-mesh records: they stay with the mesh.
        solid_sketch: _,
        current_uv_map: _,
    } = &mut **attributes;
    for m in typed_maps.values_mut() {
        // `points` is point data; only the corner rows follow polygons.
        map.place(&mut m.corners, true);
    }
    for set in polygon_sets.values_mut() {
        *set = map.references(set);
    }
    for m in corner_weights.values_mut() {
        map.place(m, true);
    }
    for m in corner_colors.values_mut() {
        map.place(m, true);
    }
    for m in corner_normals.values_mut() {
        map.place(m, true);
    }
    for m in uv_records.values_mut() {
        map.place(m, true);
    }
    for uses in extrude_edge_uses.values_mut() {
        *uses = uses
            .iter()
            .filter_map(|&[f, a, b]| map.reference(f).map(|f| [f, a, b]))
            .collect();
    }
    if map.shrinks() {
        extrude_edge_uses.retain(|_, uses| !uses.is_empty());
    }
    map.place(smoothing_labels, false);
    map.place(representations, false);
    *degenerate_faces = map.references(degenerate_faces);
    debug_assert_eq!(faces.len(), map.len_after());
}

/// Old code against new code on random meshes.
#[cfg(test)]
mod old_vs_new;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_removal_closes_up_in_order() {
        let map = FaceMap::removal(5, &BTreeSet::from([1, 3])).unwrap();
        assert_eq!(map.len_before(), 5);
        assert_eq!(map.len_after(), 3);
        let mut items = vec!['a', 'b', 'c', 'd', 'e'];
        map.place(&mut items, false);
        assert_eq!(items, ['a', 'c', 'e']);
        assert_eq!(
            map.references(&BTreeSet::from([0, 1, 4, 9])),
            BTreeSet::from([0, 2])
        );
    }

    #[test]
    fn bad_maps_are_refused() {
        assert!(FaceMap::removal(2, &BTreeSet::from([2])).is_err());
        assert!(FaceMap::permutation(2, &[0, 0]).is_err());
        assert!(FaceMap::permutation(2, &[0, 2]).is_err());
        assert!(FaceMap::permutation(2, &[0]).is_err());
    }

    #[test]
    fn a_list_of_another_length_is_not_rearranged() {
        let swap = FaceMap::permutation(2, &[1, 0]).unwrap();
        let mut labels = vec!['a', 'b', 'c'];
        swap.place(&mut labels, true);
        assert_eq!(labels, ['a', 'b', 'c']);
        let drop = FaceMap::removal(2, &BTreeSet::from([0])).unwrap();
        let mut strict = vec!['a', 'b', 'c'];
        drop.place(&mut strict, false);
        assert_eq!(strict, ['a', 'b', 'c']);
        drop.place(&mut labels, true);
        assert_eq!(labels, ['a']);
    }
}
