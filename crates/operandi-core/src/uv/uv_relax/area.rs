//! Which UVs Relax works on (URS-01..12, measured 2027-01-02, #3325).
use super::{Layout, RelaxOptions, key, layout};
use crate::{Item, Mesh, Mode, Result, Scene};
use glam::DVec2;
use std::collections::{BTreeMap, BTreeSet};

/// How far one run goes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reach {
    /// Every visible polygon, whatever is selected; each polygon left out
    /// keeps all its UVs (the Mesh Stack's steps, Unwrap & Relax).
    Visible,
    /// The tool: the selected polygons or points, or everything visible and
    /// unlocked when none are. A polygon left out follows at the points it
    /// shares with the others (URS-05, URS-08).
    Selection,
}

/// The UV positions one run may move, and the corners that show them.
pub(super) struct Area {
    pub(super) l: Layout,
    /// Per polygon, whether it is visible and not locked.
    pub(super) shown: Vec<bool>,
    /// Per polygon, whether the solver gets it.
    pub(super) solved: Vec<bool>,
    /// Per position, whether the selection leaves it out.
    pub(super) still: Vec<bool>,
    /// `(polygon, corner, position)` of every corner that goes along, in
    /// order.
    pub(super) owners: Vec<(usize, usize, usize)>,
}

impl Area {
    pub(super) fn of(
        scene: &Scene,
        item: &Item,
        rows: &[Vec<Option<DVec2>>],
        o: &RelaxOptions,
        reach: Reach,
    ) -> Result<Self> {
        let mesh = &item.mesh;
        let shown = shown_polygons(item, rows, reach);
        // Only the current mode's selection counts (URS-10). Pins with a
        // selection aren't measured (URS-Q01): Interactive keeps to the whole
        // map.
        let by_selection = reach == Reach::Selection && !o.interactive;
        let selection = &scene.selection;
        let mut used = shown.clone();
        if by_selection && selection.mode == Mode::Polygon && !selection.faces.is_empty() {
            let chosen: BTreeSet<u32> = selection.faces.iter().copied().collect();
            for (f, on) in used.iter_mut().enumerate() {
                *on &= chosen.contains(&(f as u32));
            }
        }
        let l = layout(mesh, rows, &used);
        if l.uv.is_empty() {
            return Err(if used == shown {
                "No visible polygons have UVs in this map"
            } else {
                "The selection has no visible UVs in this map"
            }
            .into());
        }
        let still = if by_selection && selection.mode == Mode::Vertex {
            unselected_points(&selection.vertices, selection.uv_copy_picks(), &l)?
        } else {
            vec![false; l.uv.len()]
        };
        let owners = owners(mesh, rows, &l, reach);
        Ok(Self {
            solved: islands_that_move(&l, &still),
            l,
            shown,
            still,
            owners,
        })
    }
}

/// Per polygon, whether it can be relaxed at all: visible, with UVs, not a
/// line, and for the tool not locked either (URS-08).
fn shown_polygons(item: &Item, rows: &[Vec<Option<DVec2>>], reach: Reach) -> Vec<bool> {
    let mesh = &item.mesh;
    let protection = crate::Protection::of(mesh, &item.elements);
    let out = |f: usize| {
        protection
            .as_ref()
            .is_some_and(|p| p.face_hidden[f] || (reach == Reach::Selection && p.face_locked[f]))
    };
    mesh.faces
        .iter()
        .enumerate()
        .map(|(f, face)| {
            !out(f)
                && !mesh.is_polyline(f)
                && rows.get(f).is_some_and(|r| {
                    r.len() == face.vertices.len() && r.iter().all(Option::is_some)
                })
        })
        .collect()
}

/// Per position, whether it isn't among the selected points (URS-02). Of a
/// point picked in a UV view only the picked copies count. No points
/// selected: nothing is left out (URS-03).
fn unselected_points(
    points: &[u32],
    picks: Option<&BTreeMap<u32, BTreeSet<(u32, u32)>>>,
    l: &Layout,
) -> Result<Vec<bool>> {
    if points.is_empty() {
        return Ok(vec![false; l.uv.len()]);
    }
    let chosen: BTreeSet<u32> = points.iter().copied().collect();
    let by_copy = |p: &u32| picks.is_some_and(|m| m.contains_key(p));
    let picked: BTreeSet<usize> = picks
        .into_iter()
        .flat_map(|m| m.values().flatten())
        .filter_map(|&(f, c)| l.corners.get(f as usize)?.get(c as usize).copied())
        .collect();
    let still: Vec<bool> = l
        .point
        .iter()
        .enumerate()
        .map(|(x, p)| !chosen.contains(p) || (by_copy(p) && !picked.contains(&x)))
        .collect();
    if still.iter().all(|&s| s) {
        return Err("The selection has no visible UVs in this map".into());
    }
    Ok(still)
}

/// Per polygon, whether its island has a position that can move; the rest
/// needn't be solved.
fn islands_that_move(l: &Layout, still: &[bool]) -> Vec<bool> {
    let mut moves = vec![false; l.islands];
    for (x, _) in still.iter().enumerate().filter(|(_, s)| !**s) {
        moves[l.island[x]] = true;
    }
    l.corners
        .iter()
        .map(|ids| ids.first().is_some_and(|&x| moves[l.island[x]]))
        .collect()
}

fn owners(
    mesh: &Mesh,
    rows: &[Vec<Option<DVec2>>],
    l: &Layout,
    reach: Reach,
) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    for (f, ids) in l.corners.iter().enumerate() {
        if !ids.is_empty() {
            out.extend(ids.iter().enumerate().map(|(c, &x)| (f, c, x)));
        } else if reach == Reach::Selection
            && let Some(row) = rows.get(f)
        {
            let corners = mesh.faces[f].vertices.iter().zip(row).enumerate();
            out.extend(corners.filter_map(|(c, (&v, q))| {
                let x = l.at.get(&(v, key((*q)?)))?;
                Some((f, c, *x))
            }));
        }
    }
    out
}
