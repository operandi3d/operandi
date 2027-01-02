//! Select Loop from one edge (LOOP-01..05, 07) and from two edges of a cube
//! (LOOP-06), measured 2027-01-02 for #3319.
//!
//! Where nothing is measured the walk takes the step Loop always took
//! (`LoopWalk` in `selection.rs`): points with two edges or with eight and
//! more, edges with three or more polygons, and points where the polygons
//! don't join up (`docs/questions/select-loop.md`).
use super::selection::{LoopIncidence, LoopWalk, Step};
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// Which rule an edge loop follows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EdgeLoopRule {
    /// Loop and a double-click.
    Measured,
    /// As Loop worked before #3319, for what nobody has measured: Next and
    /// Previous Loop, Loop on points, and the Topology Pen's Edge Loop.
    Before,
}

/// Most edges a point can have and still follow LOOP-02.
const MOST_MEASURED_SPOKES: usize = 7;

impl LoopIncidence {
    /// The loop of one edge. `None`: it met a point where the direction is
    /// ambiguous.
    pub(super) fn measured_loop(
        &self,
        edges: &[(u32, u32)],
        seed: usize,
    ) -> Option<BTreeSet<usize>> {
        let before = LoopWalk {
            incidence: self,
            edges,
        };
        let mut reached = BTreeSet::from([seed]);
        let mut pending = vec![seed];
        let mut all_measured = true;
        while let Some(edge) = pending.pop() {
            for vertex in [edges[edge].0, edges[edge].1] {
                let step = self.measured_step(edge, vertex).unwrap_or_else(|| {
                    all_measured = false;
                    before.step(edge, vertex, None)
                });
                match step {
                    Step::To(next, _) => {
                        if reached.insert(next) {
                            pending.push(next);
                        }
                    }
                    Step::Stop => {}
                    Step::Ambiguous => return None,
                }
            }
        }
        if reached.len() == 1 && all_measured {
            reached.extend(self.round_one_polygon(seed));
        }
        Some(reached)
    }

    /// Where a loop on `edge` goes at `vertex`; `None` where it isn't
    /// measured.
    fn measured_step(&self, edge: usize, vertex: u32) -> Option<Step> {
        let spokes = &self.vertex_edges[vertex as usize];
        let polygons = |e: usize| self.edge_faces[e].len();
        if !spokes.iter().all(|&e| matches!(polygons(e), 1 | 2)) || !self.fan_connected(vertex) {
            return None;
        }
        let border = |e: usize| polygons(e) == 1;
        if border(edge) {
            // LOOP-01: along the border.
            let next = spokes.iter().find(|&&e| e != edge && border(e))?;
            return Some(Step::To(*next, None));
        }
        if spokes.iter().any(|&e| border(e)) {
            return Some(Step::Stop);
        }
        match spokes.len() {
            n if !(3..=MOST_MEASURED_SPOKES).contains(&n) => None,
            n if n.is_multiple_of(2) => self.opposite(edge, vertex).map(|e| Step::To(e, None)),
            _ => Some(Step::Stop),
        }
    }

    /// LOOP-02: the edge with as many edges on each side of it, across a
    /// point inside the surface.
    fn opposite(&self, edge: usize, vertex: u32) -> Option<usize> {
        let spokes = &self.vertex_edges[vertex as usize];
        let (mut current, mut face) = (edge, self.edge_faces[edge][0]);
        for _ in 0..spokes.len() / 2 {
            current =
                (self.faces[face].iter().copied()).find(|e| *e != current && spokes.contains(e))?;
            face = self.across(current, face)?;
        }
        Some(current)
    }

    /// LOOP-03: every edge of one polygon at `seed`, the one with more
    /// corners or else the first in the mesh.
    fn round_one_polygon(&self, seed: usize) -> Vec<usize> {
        self.edge_faces[seed]
            .iter()
            .min_by_key(|&&f| (Reverse(self.faces[f].len()), f))
            .map(|&f| self.faces[f].clone())
            .unwrap_or_default()
    }

    /// LOOP-06: the loops of two edges of a cube, or `None` when they
    /// aren't. The second edge's loop counts only when it shares no edge
    /// with the first one's.
    pub(super) fn two_cube_loops(
        &self,
        edges: &[(u32, u32)],
        seeds: &[usize],
    ) -> Option<Vec<usize>> {
        let &[first, second] = seeds else {
            return None;
        };
        if !self.on_cube(edges, first) || !self.on_cube(edges, second) {
            return None;
        }
        let mut out = vec![first, second];
        let one = self.round_one_polygon(first);
        let two = self.round_one_polygon(second);
        let apart = !two.iter().any(|e| one.contains(e));
        for e in one.into_iter().chain(two.into_iter().filter(|_| apart)) {
            if !out.contains(&e) {
                out.push(e);
            }
        }
        Some(out)
    }

    /// Whether `edge` is part of a plain cube: quads only, three edges at
    /// every point. The two polygons at the edge and the ones round them
    /// are the whole cube.
    fn on_cube(&self, edges: &[(u32, u32)], edge: usize) -> bool {
        let beside = &self.edge_faces[edge];
        let quad = |f: usize| self.faces[f].len() == 4;
        beside.len() == 2
            && beside.iter().flat_map(|&f| &self.faces[f]).all(|&e| {
                [edges[e].0, edges[e].1].into_iter().all(|v| {
                    let spokes = &self.vertex_edges[v as usize];
                    spokes.len() == 3
                        && spokes.iter().all(|&s| {
                            let around = &self.edge_faces[s];
                            around.len() == 2 && around.iter().all(|&f| quad(f))
                        })
                })
            })
    }
}
