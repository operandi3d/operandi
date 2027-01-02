//! Bridge with a profile (BRP-01..11, measured 2027-01-02, #3276): each
//! inner point of the profile is one ring, pushed off the straight line
//! between the two sides by the point's height.
//!
//! Refused, because nobody has measured them (`docs/questions/bridge-profile.md`):
//! a profile whose ends aren't level, Twist, a falloff, a curve, sides with
//! different numbers of points, and edge runs that bend or close.
use super::{BridgeParameters, RingPoint};
use crate::Result;
use glam::{DVec2, DVec3};

/// Heights and directions closer than this count as the same.
const SAME: f64 = 1e-9;
/// Most rings one bridge takes from a profile.
const MAX_RINGS: usize = 4096;

/// The profile as a bridge lays it: each ring's place along the bridge (0
/// to 1, from the side picked first) and height. `None` without a profile.
pub(crate) fn rings(p: &BridgeParameters, falloff: bool) -> Result<Option<Vec<DVec2>>> {
    let Some(profile) = &p.profile.shape else {
        return Ok(None);
    };
    if !p.inset.is_finite() {
        return Err("Bridge Inset must be a number".into());
    }
    if p.twist != 0 {
        return Err("Bridge can't twist with a profile yet: set Twist to 0".into());
    }
    if falloff {
        return Err("Bridge can't use a profile under a falloff yet: turn one of them off".into());
    }
    if !ends_level(profile) {
        return Err(
            "Bridge can't use a profile whose two ends are at different heights yet; pick another"
                .into(),
        );
    }
    let mut line = profile.points();
    if p.profile.reverse_direction {
        line.reverse();
        for q in &mut line {
            q.x = 1. - q.x;
        }
    }
    // The bridge's two sides are the profile's ends, also for a groove that
    // starts a little way in.
    line.retain(|q| *q != DVec2::ZERO && *q != DVec2::X);
    line.insert(0, DVec2::ZERO);
    line.push(DVec2::X);
    let mut line = with_segments(line, p.segments as usize)?;
    line.pop();
    line.remove(0);
    Ok(Some(line))
}

/// Whether both ends of `profile` are at the surface.
pub(super) fn ends_level(profile: &crate::Profile) -> bool {
    let points = profile.points();
    points.len() >= 2
        && [points.first(), points.last()]
            .into_iter()
            .flatten()
            .all(|q| q.y.abs() < SAME)
}

/// BRP-02: Segments, when set, is the number of stretches. Fewer than the
/// profile has drops points from its end; more splits its stretches in half
/// one after another from the start, and again from the start when each has
/// been split.
fn with_segments(mut line: Vec<DVec2>, segments: usize) -> Result<Vec<DVec2>> {
    if segments > MAX_RINGS || line.len() > MAX_RINGS {
        return Err(format!(
            "Bridge with a profile takes up to {MAX_RINGS} Segments"
        ));
    }
    if segments == 0 {
        return Ok(line);
    }
    let stretches = line.len() - 1;
    if segments < stretches {
        let end = line[stretches];
        line.truncate(segments);
        line.push(end);
        return Ok(line);
    }
    while line.len() - 1 < segments {
        let split = (segments - (line.len() - 1)).min(line.len() - 1);
        let mut next = Vec::with_capacity(line.len() + split);
        for (k, w) in line.windows(2).enumerate() {
            next.push(w[0]);
            if k < split {
                next.push(w[0].lerp(w[1], 0.5));
            }
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    Ok(line)
}

/// How far a point of height `height` moves on a column `length` long, on
/// top of its direction (BRP-03, BRP-05, BRP-06).
fn push(p: &BridgeParameters, height: f64, length: f64) -> f64 {
    let amount = if p.profile.keep_aspect {
        height * length
    } else {
        p.inset * height * length * length
    };
    if p.profile.reverse_inset {
        -amount
    } else {
        amount
    }
}

/// The inner points of a bridge between two loops, column by column.
/// `ends` is each column's pair of end points, in order round the loop.
pub(super) fn loop_points(
    ends: &[(DVec3, DVec3)],
    rings: &[DVec2],
    p: &BridgeParameters,
) -> Vec<Vec<RingPoint>> {
    let mut out: Vec<Vec<RingPoint>> = ends.iter().map(|_| Vec::new()).collect();
    for ring in rings {
        let straight: Vec<DVec3> = ends.iter().map(|(a, b)| a.lerp(*b, ring.x)).collect();
        for (i, column) in out.iter_mut().enumerate() {
            let length = ends[i].0.distance(ends[i].1);
            let point = straight[i] + inward(&straight, i) * push(p, ring.y, length);
            column.push(RingPoint::New(point));
        }
    }
    out
}

/// BRP-03: from corner `i` of a loop into it, along the line halfway between
/// its two sides.
fn inward(points: &[DVec3], i: usize) -> DVec3 {
    let n = points.len();
    let normal = (0..n)
        .map(|k| (points[k] - points[0]).cross(points[(k + 1) % n] - points[0]))
        .sum::<DVec3>()
        .normalize_or_zero();
    let side = |from: DVec3, to: DVec3| normal.cross(to - from).normalize_or_zero();
    (side(points[(i + n - 1) % n], points[i]) + side(points[i], points[(i + 1) % n]))
        .normalize_or_zero()
}

/// One column of a bridge between two open edge runs.
pub(crate) struct RunColumn {
    pub from: DVec3,
    pub to: DVec3,
    /// The way both runs go at this column.
    pub along: DVec3,
}

/// BRP-10: the inner points of a bridge between two open, straight runs:
/// each row moves off the straight line towards the side the runs' polygons
/// are on. `beside` points from each run to the middle of its polygons.
pub(crate) fn run_points(
    columns: &[RunColumn],
    beside: &[DVec3],
    rings: &[DVec2],
    p: &BridgeParameters,
) -> Result<Vec<Vec<RingPoint>>> {
    columns
        .iter()
        .map(|c| {
            let across = c.to - c.from;
            let off = across.cross(c.along).normalize_or_zero();
            let sides: Vec<f64> = beside
                .iter()
                .map(|b| b.normalize_or_zero().dot(off))
                .collect();
            let way = if sides.iter().all(|&s| s > SAME) {
                off
            } else if sides.iter().all(|&s| s < -SAME) {
                -off
            } else {
                return Err(
                    "Bridge can't tell which way to push the profile: the polygons at the two sides don't both lie on one side of the bridge"
                        .into(),
                );
            };
            Ok(rings
                .iter()
                .map(|r| {
                    let moved = way * push(p, r.y, across.length());
                    RingPoint::New(c.from.lerp(c.to, r.x) + moved)
                })
                .collect())
        })
        .collect()
}
