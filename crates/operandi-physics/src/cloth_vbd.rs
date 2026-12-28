//! Vertex Block Descent for cloth (Chen, Macklin, Haas et al. 2024,
//! "Vertex Block Descent", ACM TOG 43(4)): each substep minimises the
//! implicit Euler energy, the inertia term plus the elastic energy of the
//! stretch and bend springs, by visiting one point at a time and taking a
//! Newton step on its 3x3 block with the others held fixed.
//!
//! Unlike XPBD's projections, the result converges to the implicit Euler
//! step as the passes go up, so stiff cloth stays stiff without more
//! substeps, and every step lowers the energy (the spring Hessians are
//! kept positive semi-definite), so it can't blow up. Points are visited
//! in index order, Gauss-Seidel, so a run is the same bit for bit every
//! time; the paper's graph colouring only matters for running in
//! parallel. The bodies' surfaces near the points (as planes) and the
//! cloth's touches with itself (a point against a triangle) are stiff
//! penalties inside the descent, as in the paper, so a heap's layers
//! don't fight the springs from one pass to the next. Collisions, pins
//! and the other constraints stay as with XPBD (`cloth_world.rs`) and
//! run after the descent each substep, to catch what it leaves.
//!
//! Operandi's own code, written from the paper; the springs are the same
//! stretch and bend pairs XPBD uses, with stiffness 1 / compliance.

use parry3d::math::Matrix;
use rapier3d::math::Vector;

/// Below this compliance (m/N) a spring counts as this stiff: "doesn't
/// stretch" is a very stiff spring, not an infinite one. Stiffer than
/// 10⁴ N/m, the sweeps in f32 grew unstable on a cloth folding over a
/// box edge (energy gained from round-off), while at 10⁴ a draped cloth
/// stretched about 1 % (`cloth_vbd_tests.rs`). Provisional.
const MIN_COMPLIANCE: f32 = 1.0e-4;
/// A block whose Hessian's determinant is below this is skipped for the
/// pass (a free point with no springs and no mass).
const SINGULAR: f32 = 1.0e-12;
/// A Newton step moves a point at most this share of its shortest
/// spring. Stiff springs in compression store energy that a free step
/// would release all at once as a buckle (the springs' energy isn't
/// convex there); a bounded step lets it out over several sweeps, as the
/// paper bounds steps for contact. Provisional.
const REACH: f32 = 0.2;
/// Halvings of a Newton step before the point is left where it is.
const BACKTRACKS: usize = 6;
/// Shorter than this a spring has no direction, metres.
const TINY: f32 = 1.0e-9;

/// A body's surface near a point, as a plane the point keeps on the
/// outer side of (its thickness already taken off): VBD's contact
/// energy, a stiff penalty on the gap below zero. `surface` is how far
/// the body's surface there moves this substep, which the point's slide
/// along it is measured against.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plane {
    pub normal: Vector,
    pub offset: f32,
    pub surface: Vector,
}

impl Plane {
    /// How far `p` is outside the plane (negative inside).
    pub(crate) fn gap(&self, p: Vector) -> f32 {
        self.normal.dot(p) - self.offset
    }
}

/// Contact stiffness as a multiple of a point's inertia (m/h²): the
/// contact wins over inertia and the springs pull it in by little.
/// Provisional.
pub(crate) const CONTACT: f32 = 1.0e3;
/// Below this slide speed (m/s) friction eases off smoothly instead of
/// flipping with the slide's direction (IPC's lagged, smoothed
/// friction, as the VBD paper uses it). Provisional.
pub(crate) const STICK_SPEED: f32 = 1.0e-3;

/// Two parts of the cloth that touch, held apart inside the solve: a
/// point and a triangle, by the point's weight 1 and the corners' minus
/// their barycentric weights along `normal` (`n · Σ k x`, the point's
/// height over the triangle), which stays at least `gap`. Its energy is
/// the stiff penalty on the shortfall, as against a body's plane.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Touch {
    pub ids: [u32; 4],
    pub k: [f32; 4],
    pub normal: Vector,
    pub gap: f32,
    pub stiffness: f32,
}

impl Touch {
    /// The shortfall below the gap (negative when short) with point `i`
    /// at `at`.
    fn short(&self, x: &[Vector], i: usize, at: Vector) -> f32 {
        let mut height = 0.0;
        for (&j, &k) in self.ids.iter().zip(&self.k) {
            let p = if j as usize == i { at } else { x[j as usize] };
            height += k * self.normal.dot(p);
        }
        height - self.gap
    }

    /// The penalty's force where the points are (N, none when apart).
    pub(crate) fn force_at(&self, x: &[Vector]) -> f32 {
        self.stiffness * (-self.short(x, usize::MAX, Vector::ZERO)).max(0.0)
    }

    /// Point `i`'s weight in it.
    fn weight(&self, i: usize) -> f32 {
        (self.ids.iter().zip(&self.k))
            .filter(|(j, _)| **j as usize == i)
            .map(|(_, k)| *k)
            .sum()
    }
}

/// Two points and their rest length.
pub(crate) type Pair = (u32, u32, f32);

/// Each point's springs: the other point, the rest length and the
/// stiffness (N/m).
#[derive(Clone)]
pub(crate) struct Springs {
    around: Vec<Vec<(u32, f32, f32)>>,
    /// How far each point may move in one Newton step: a share of its
    /// shortest spring.
    reach: Vec<f32>,
}

impl Springs {
    /// The stretch and bend pairs of a cloth with `n` points: each group
    /// with its compliance and a scale of the stiffness per pair (1 when
    /// the list is empty; a pair at 0 is left out; see
    /// `cloth_drive::scaled_compliance`).
    pub(crate) fn new(n: usize, groups: &[(&[Pair], f32, &[f32])]) -> Springs {
        let mut around = vec![Vec::new(); n];
        for &(pairs, compliance, scale) in groups {
            for (p, &(i, j, rest)) in pairs.iter().enumerate() {
                let c = match scale.get(p) {
                    None => compliance,
                    Some(s) => match crate::cloth_drive::scaled_compliance(compliance, *s) {
                        Some(c) => c,
                        None => continue,
                    },
                };
                let k = 1.0 / c.max(MIN_COMPLIANCE);
                around[i as usize].push((j, rest, k));
                around[j as usize].push((i, rest, k));
            }
        }
        let reach = around
            .iter()
            .map(|a| {
                let shortest = a.iter().map(|s| s.1).fold(f32::INFINITY, f32::min);
                if shortest.is_finite() {
                    REACH * shortest
                } else {
                    f32::INFINITY
                }
            })
            .collect();
        Springs { around, reach }
    }
}

impl Springs {
    /// Point `i`'s springs: the other point, rest length and stiffness.
    #[cfg(feature = "gpu")]
    pub(crate) fn of(&self, i: usize) -> &[(u32, f32, f32)] {
        &self.around[i]
    }

    /// How far point `i` may move in one Newton step.
    #[cfg(feature = "gpu")]
    pub(crate) fn reach(&self, i: usize) -> f32 {
        self.reach[i]
    }
}

/// One substep's inputs to [`descend`].
pub(crate) struct Step<'a> {
    /// Each point's inverse mass as the springs see it: a point attached
    /// to a dynamic body weighs as much as point and body together
    /// (`cloth_attach::weigh`), so its inertia comes from this.
    pub inv_mass: &'a [f32],
    /// Where inertia, gravity and the forces alone take each point.
    pub predicted: &'a [Vector],
    /// The body surface near each point, if any.
    pub planes: &'a [Option<Plane>],
    /// Where each point started the substep: friction holds its slide
    /// from there.
    pub start: &'a [Vector],
    pub friction: f32,
    /// The cloth's contacts with itself this substep.
    pub touches: &'a [Touch],
    pub h: f32,
    pub passes: usize,
}

/// `passes` sweeps over the points, moving each `x` toward the minimum of
/// `m/(2h²)|x - y|²` plus its springs and contacts, `y` being the
/// predicted place. Points with no inverse mass (pinned) stay put.
pub(crate) fn descend(springs: &Springs, step: &Step, x: &mut [Vector]) {
    let Step {
        inv_mass,
        predicted: y,
        planes,
        start,
        friction,
        touches,
        h,
        passes,
    } = *step;
    let mut by_point: Vec<Vec<u32>> = vec![Vec::new(); x.len()];
    for (t, touch) in touches.iter().enumerate() {
        for &j in &touch.ids {
            let list = &mut by_point[j as usize];
            if list.last() != Some(&(t as u32)) {
                list.push(t as u32);
            }
        }
    }
    let stick = STICK_SPEED * h;
    let over_h2 = 1.0 / (h * h);
    // Each point's grip on a plane the step carries it into, held through
    // the sweeps (IPC lags the normal force a step): what presses it in
    // where the substep starts, its springs and its momentum with
    // gravity. Read off the plane's stiff penalty inside the sweeps
    // instead, the small misses of a sweep made the friction flicker.
    let grips: Vec<Option<Grip>> = (0..x.len())
        .map(|i| {
            let plane = planes.get(i).copied().flatten()?;
            if inv_mass[i] <= 0.0 || friction <= 0.0 || plane.gap(y[i]) > 0.0 {
                return None;
            }
            let mut push = (y[i] - start[i]) * (over_h2 / inv_mass[i]);
            for &(j, rest, k) in &springs.around[i] {
                let d = x[i] - x[j as usize];
                let length = d.length();
                if length > TINY {
                    push -= d / length * (k * (length - rest));
                }
            }
            let pressed = (-plane.normal.dot(push)).max(0.0);
            (pressed > 0.0).then_some(Grip {
                normal: plane.normal,
                anchor: start[i] + plane.surface,
                weight: friction * pressed,
                stick,
            })
        })
        .collect();
    let n = x.len();
    for pass in 0..passes {
        // Every other sweep runs backwards (symmetric Gauss-Seidel), so
        // the visiting order doesn't push the cloth one way.
        for k in 0..n {
            let i = if pass % 2 == 0 { k } else { n - 1 - k };
            if inv_mass[i] <= 0.0 {
                continue;
            }
            let inertia = over_h2 / inv_mass[i];
            let contact = planes
                .get(i)
                .copied()
                .flatten()
                .map(|p| (p, inertia * CONTACT));
            let contact = Contact {
                plane: contact,
                grip: grips[i],
                touches: (touches, &by_point[i]),
            };
            let around = &springs.around[i];
            let weigh =
                |at: Vector, x: &[Vector]| energy(around, x, (i, at), inertia, y[i], contact);
            let (force, hessian, before) = block(around, x, i, inertia, y[i], (contact, false));
            if hessian.determinant().abs() <= SINGULAR {
                continue;
            }
            let newton = clamp(hessian.inverse() * force, springs.reach[i]);
            // Backtracking: the projected Hessian is a model, and on a
            // strongly compressed spring a full Newton step can climb.
            let (mut best, mut least) = (x[i], before);
            let mut scale = 1.0;
            for _ in 0..BACKTRACKS {
                let tried = x[i] + newton * scale;
                let e = weigh(tried, x);
                if e <= before {
                    (best, least) = (tried, e);
                    break;
                }
                scale *= 0.5;
            }
            // From a slide, Newton on friction's kinked energy reaches the
            // stick only over many sweeps (its curvature along the slide
            // is none): try the step that holds the point, too, and keep
            // the lower.
            if contact.grips() {
                let (force, hessian, _) = block(around, x, i, inertia, y[i], (contact, true));
                if hessian.determinant().abs() > SINGULAR {
                    let held = x[i] + clamp(hessian.inverse() * force, springs.reach[i]);
                    let e = weigh(held, x);
                    if e < least {
                        best = held;
                    }
                }
            }
            x[i] = best;
        }
    }
}

/// f1(y)/y of the smoothed slide (f1 = f0'), finite at y = 0; `held`,
/// its value at no slide, as a spring back to the stick.
fn f1_over(y: f32, e: f32, held: bool) -> f32 {
    if held {
        2.0 / e
    } else if y < e {
        2.0 / e - y / (e * e)
    } else {
        1.0 / y
    }
}

impl Contact<'_> {
    /// Whether friction holds the point anywhere.
    fn grips(&self) -> bool {
        self.grip.is_some()
    }
}

/// A point's contact this substep: its plane with the penalty's
/// stiffness, the friction holding it on the plane, and its touches with
/// the rest of the cloth.
#[derive(Clone, Copy)]
struct Contact<'a> {
    plane: Option<(Plane, f32)>,
    grip: Option<Grip>,
    /// The cloth's touches, and the ones of this point.
    touches: (&'a [Touch], &'a [u32]),
}

/// Friction on a point pressed onto a plane: the plane's normal, where
/// the slide is measured from (the point's start moved with the surface),
/// friction × the normal force (held for the point's step, as IPC lags
/// it), and the slide below which it eases off.
#[derive(Clone, Copy)]
struct Grip {
    normal: Vector,
    anchor: Vector,
    weight: f32,
    stick: f32,
}

impl Grip {
    /// The slide along the plane with the point at `at`.
    fn slide(&self, at: Vector) -> Vector {
        let moved = at - self.anchor;
        moved - self.normal * moved.dot(self.normal)
    }

    /// Friction's energy at `at`: weight × f0(slide), f0 IPC's smoothed
    /// slide length (y²/ε - y³/(3ε²) + ε/3 under ε, then y).
    fn energy(&self, at: Vector) -> f32 {
        let y = self.slide(at).length();
        let e = self.stick;
        let f0 = if y < e {
            y * y / e - y * y * y / (3.0 * e * e) + e / 3.0
        } else {
            y
        };
        self.weight * f0
    }

    /// Friction's force and its Hessian along the plane at `at`:
    /// weight × f1(y)/y against the slide, f1 = 2y/ε - y²/ε² under ε.
    fn force(&self, at: Vector, held: bool) -> (Vector, Matrix) {
        let slide = self.slide(at);
        let per = f1_over(slide.length(), self.stick, held);
        let along = Matrix::IDENTITY - outer(self.normal);
        (-slide * (self.weight * per), along * (self.weight * per))
    }
}

/// Point `i`'s force (minus the energy's gradient), its 3x3 Hessian and
/// its share of the energy where it is (as [`energy`] works it out, term
/// for term, so a step is weighed against the same number).
fn block(
    around: &[(u32, f32, f32)],
    x: &[Vector],
    i: usize,
    inertia: f32,
    y: Vector,
    (contact, held): (Contact<'_>, bool),
) -> (Vector, Matrix, f32) {
    let mut force = (y - x[i]) * inertia;
    let mut hessian = Matrix::IDENTITY * inertia;
    let mut e = 0.5 * inertia * (x[i] - y).length_squared();
    if let Some((plane, k)) = contact.plane {
        let gap = plane.gap(x[i]);
        if gap < 0.0 {
            force -= plane.normal * (k * gap);
            hessian += outer(plane.normal) * k;
        }
        let gap = gap.min(0.0);
        e += 0.5 * k * gap * gap;
    }
    if let Some(grip) = contact.grip {
        let (f, h) = grip.force(x[i], held);
        force += f;
        hessian += h;
        e += grip.energy(x[i]);
    }
    let (all, mine) = contact.touches;
    for &t in mine {
        let touch = &all[t as usize];
        let short = touch.short(x, i, x[i]);
        if short < 0.0 {
            let w = touch.weight(i);
            force -= touch.normal * (touch.stiffness * short * w);
            hessian += outer(touch.normal) * (touch.stiffness * w * w);
            e += 0.5 * touch.stiffness * short * short;
        }
    }
    for &(j, rest, k) in around {
        let d = x[i] - x[j as usize];
        let length = d.length();
        let stretch = length - rest;
        e += 0.5 * k * stretch * stretch;
        if length <= TINY {
            continue;
        }
        let u = d / length;
        force -= u * (k * (length - rest));
        let along = outer(u);
        // The full spring Hessian has (1 - rest/length) across the spring,
        // negative when compressed: dropping that part keeps the block
        // positive (the paper's PSD projection for springs).
        let across = (1.0 - rest / length).max(0.0);
        hessian += (along + (Matrix::IDENTITY - along) * across) * k;
    }
    (force, hessian, e)
}

/// Point `i`'s share of the energy with it at `at`: inertia plus its
/// springs.
fn energy(
    around: &[(u32, f32, f32)],
    x: &[Vector],
    (i, at): (usize, Vector),
    inertia: f32,
    y: Vector,
    contact: Contact<'_>,
) -> f32 {
    let mut e = 0.5 * inertia * (at - y).length_squared();
    if let Some((plane, k)) = contact.plane {
        let gap = plane.gap(at).min(0.0);
        e += 0.5 * k * gap * gap;
    }
    if let Some(grip) = contact.grip {
        e += grip.energy(at);
    }
    let (all, mine) = contact.touches;
    for &t in mine {
        let touch = &all[t as usize];
        let short = touch.short(x, i, at).min(0.0);
        e += 0.5 * touch.stiffness * short * short;
    }
    for &(j, rest, k) in around {
        let stretch = (at - x[j as usize]).length() - rest;
        e += 0.5 * k * stretch * stretch;
    }
    e
}

/// `step`, shortened to at most `reach` long.
fn clamp(step: Vector, reach: f32) -> Vector {
    let length = step.length();
    if length > reach {
        step * (reach / length)
    } else {
        step
    }
}

fn outer(u: Vector) -> Matrix {
    Matrix::from_cols(u * u.x, u * u.y, u * u.z)
}
