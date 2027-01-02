//! Which edges `hardedge.set` changes: its modes (HNS-05..13, KC-61a,
//! measured). Every mode reads the current selection mode's picks; an edge
//! no mode names keeps what it had.
use crate::topology::edge_key;
use crate::vertex_normals::uv_seams;
use crate::{Mesh, Mode, Result, Selection};
use std::collections::BTreeSet;

pub(crate) type Edges = BTreeSet<(u32, u32)>;

/// Angle mode's starting limit, degrees (HNS-12).
pub const DEFAULT_ANGLE: f64 = 40.;

/// `mode` of `hardedge.set`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HardEdgeMode {
    /// By the selection mode: Vertices, Edges or Polygons (HNS-05).
    #[default]
    Auto,
    /// Edges touching a picked point.
    Vertex,
    /// Edges with both ends picked.
    Endpoint,
    /// The picked edges, or the picked polygons' outline.
    Edge,
    /// Edges folded more (hard) or less (soft) than the angle.
    Angle,
    /// The picked polygons' outline; the edges inside go soft.
    Polygon,
    /// The picked polygons' outline alone.
    Boundary,
    /// Hard: UV borders. Soft: edges that aren't.
    UvBoundary,
}

impl HardEdgeMode {
    pub const ALL: [Self; 8] = [
        Self::Auto,
        Self::Vertex,
        Self::Endpoint,
        Self::Edge,
        Self::Angle,
        Self::Polygon,
        Self::Boundary,
        Self::UvBoundary,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Vertex => "vertex",
            Self::Endpoint => "endpoint",
            Self::Edge => "edge",
            Self::Angle => "angle",
            Self::Polygon => "polygon",
            Self::Boundary => "boundary",
            Self::UvBoundary => "uvboundary",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Automatic",
            Self::Vertex => "Vertices",
            Self::Endpoint => "Endpoints",
            Self::Edge => "Edges",
            Self::Angle => "By Angle",
            Self::Polygon => "Polygons",
            Self::Boundary => "Polygon Boundary",
            Self::UvBoundary => "UV Boundary",
        }
    }

    /// `default` is Auto: no stored default mode yet.
    pub fn from_word(word: &str) -> Result<Self> {
        if word == "default" {
            return Ok(Self::Auto);
        }
        Self::ALL
            .into_iter()
            .find(|m| m.word() == word)
            .ok_or_else(|| {
                let words = Self::ALL.map(Self::word).join(", ");
                // uvisland has no measured rule of its own (HNS-Q1).
                format!("mode is one of {words}, not {word}")
            })
    }
}

/// One `hardedge.set`, read from its arguments.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Request {
    pub hard: bool,
    pub mode: HardEdgeMode,
    /// Every other edge goes soft first (HNS-06).
    pub clear: bool,
    /// Degrees.
    pub angle: f64,
}

/// The edges that go hard and the edges that go soft on one mesh.
#[derive(Default)]
pub(crate) struct Change {
    pub harden: Edges,
    pub soften: Edges,
}

/// What is picked on one mesh, in the current selection mode.
enum Picks<'a> {
    Points(BTreeSet<u32>),
    Edges(Edges),
    Polygons(&'a [u32]),
    /// Nothing on any of the meshes, or Items mode: the whole mesh counts.
    Nothing,
}

impl<'a> Picks<'a> {
    /// `any`: something is picked on one of the selected meshes. A mesh
    /// without picks of its own then stays as it was (KC-61b).
    fn of(s: &'a Selection, id: u64, any: bool) -> Self {
        match s.mode {
            Mode::Vertex if any => Self::Points(s.vertices_of(id).iter().copied().collect()),
            Mode::Edge if any => {
                let edges = s.edges_of(id);
                Self::Edges(edges.iter().map(|&(a, b)| edge_key(a, b)).collect())
            }
            Mode::Polygon if any => Self::Polygons(s.faces_of(id)),
            _ => Self::Nothing,
        }
    }

    fn is_empty(&self) -> bool {
        match self {
            Self::Points(p) => p.is_empty(),
            Self::Edges(e) => e.is_empty(),
            Self::Polygons(f) => f.is_empty(),
            Self::Nothing => false,
        }
    }
}

/// What `request` does to mesh `id`.
pub(crate) fn change(
    mesh: &Mesh,
    s: &Selection,
    id: u64,
    any: bool,
    request: &Request,
    old: &Edges,
) -> Change {
    let picks = Picks::of(s, id, any);
    if picks.is_empty() {
        return Change::default();
    }
    let mut change = picked_change(mesh, s.mode, &picks, request);
    if request.clear {
        let others = old.difference(&change.harden).copied();
        change.soften.extend(others);
    }
    change
}

fn picked_change(mesh: &Mesh, selecting: Mode, picks: &Picks, request: &Request) -> Change {
    let hard = request.hard;
    let edges = match resolve(request.mode, selecting) {
        HardEdgeMode::Auto => mesh.edges().iter().copied().collect(),
        HardEdgeMode::Polygon => return polygon_change(mesh, picks, hard),
        HardEdgeMode::Vertex => touching(mesh, picks),
        HardEdgeMode::Endpoint => within(mesh, picks),
        HardEdgeMode::Edge => looked_at(mesh, picks),
        HardEdgeMode::Boundary => match picks {
            Picks::Polygons(faces) => outline(mesh, faces).0,
            _ => Edges::new(),
        },
        HardEdgeMode::Angle => folded(mesh, &looked_at(mesh, picks), request),
        HardEdgeMode::UvBoundary => uv_change(mesh, picks, hard),
    };
    if hard {
        Change {
            harden: edges,
            soften: Edges::new(),
        }
    } else {
        Change {
            harden: Edges::new(),
            soften: edges,
        }
    }
}

/// HNS-05. Auto stays Auto in Items mode: every edge (KC-61a).
fn resolve(mode: HardEdgeMode, selecting: Mode) -> HardEdgeMode {
    match (mode, selecting) {
        (HardEdgeMode::Auto, Mode::Vertex) => HardEdgeMode::Vertex,
        (HardEdgeMode::Auto, Mode::Edge) => HardEdgeMode::Edge,
        (HardEdgeMode::Auto, Mode::Polygon) => HardEdgeMode::Polygon,
        _ => mode,
    }
}

/// The outline of `faces` (edges between them and another polygon) and the
/// edges inside. The mesh's own border is in neither (KC-61a).
fn outline(mesh: &Mesh, faces: &[u32]) -> (Edges, Edges) {
    let on: BTreeSet<usize> = faces.iter().map(|&f| f as usize).collect();
    let (mut around, mut inside) = (Edges::new(), Edges::new());
    for (&edge, users) in mesh.edge_faces().iter() {
        let picked = users.iter().filter(|f| on.contains(f)).count();
        if picked == 0 || users.len() < 2 {
            continue;
        }
        if picked < users.len() {
            around.insert(edge);
        } else {
            inside.insert(edge);
        }
    }
    (around, inside)
}

/// HNS-11: the outline goes hard or soft, the edges inside always soft.
/// With nothing picked every polygon counts, so there is no outline.
fn polygon_change(mesh: &Mesh, picks: &Picks, hard: bool) -> Change {
    let all: Vec<u32>;
    let faces = match picks {
        Picks::Polygons(faces) => faces,
        Picks::Nothing => {
            all = (0..mesh.faces.len() as u32).collect();
            &all[..]
        }
        _ => return Change::default(),
    };
    let (around, inside) = outline(mesh, faces);
    let mut change = Change {
        harden: Edges::new(),
        soften: inside,
    };
    if hard {
        change.harden = around;
    } else {
        change.soften.extend(around);
    }
    change
}

/// Every edge touching a picked point, or an end or corner of a pick.
fn touching(mesh: &Mesh, picks: &Picks) -> Edges {
    let points: BTreeSet<u32> = match picks {
        Picks::Points(points) => points.clone(),
        Picks::Edges(edges) => edges.iter().flat_map(|&(a, b)| [a, b]).collect(),
        Picks::Polygons(faces) => (faces.iter())
            .filter_map(|&f| mesh.faces.get(f as usize))
            .flat_map(|f| f.vertices.iter().copied())
            .collect(),
        Picks::Nothing => return mesh.edges().iter().copied().collect(),
    };
    (mesh.edges().iter().copied())
        .filter(|(a, b)| points.contains(a) || points.contains(b))
        .collect()
}

/// Endpoint: both ends picked; for polygons, the outline and inside.
fn within(mesh: &Mesh, picks: &Picks) -> Edges {
    match picks {
        Picks::Polygons(faces) => {
            let (mut around, inside) = outline(mesh, faces);
            around.extend(inside);
            around
        }
        _ => looked_at(mesh, picks),
    }
}

/// The edges modes Edge and Angle look at.
fn looked_at(mesh: &Mesh, picks: &Picks) -> Edges {
    match picks {
        Picks::Points(points) => (mesh.edges().iter().copied())
            .filter(|(a, b)| points.contains(a) && points.contains(b))
            .collect(),
        Picks::Edges(edges) => edges.clone(),
        Picks::Polygons(faces) => outline(mesh, faces).0,
        Picks::Nothing => mesh.edges().iter().copied().collect(),
    }
}

/// HNS-12: of `among`, those folded more than the angle (hard) or less
/// (soft). An edge without two polygons has no fold and stays as it was.
fn folded(mesh: &Mesh, among: &Edges, request: &Request) -> Edges {
    let limit = request.angle.to_radians();
    let users = mesh.edge_faces();
    let fold = |edge: &(u32, u32)| {
        let &[f, g] = users.get(edge)?.as_slice() else {
            return None;
        };
        let (a, b) = (mesh.normal(f), mesh.normal(g));
        let flat = a == glam::DVec3::ZERO || b == glam::DVec3::ZERO;
        (!flat).then(|| a.angle_between(b))
    };
    (among.iter().copied())
        .filter(|edge| {
            fold(edge).is_some_and(|f| {
                if request.hard {
                    f > limit + 1e-9
                } else {
                    f < limit - 1e-9
                }
            })
        })
        .collect()
}

/// HNS-13. With nothing picked, Hard takes the mesh's own border too and
/// Soft leaves it alone.
fn uv_change(mesh: &Mesh, picks: &Picks, hard: bool) -> Edges {
    if mesh.uv_maps.is_empty() {
        return Edges::new();
    }
    let seams = uv_seams(mesh, mesh.attributes.current_uv_map.as_deref());
    match (picks, hard) {
        (Picks::Nothing, true) => {
            let users = mesh.edge_faces();
            let border = users.iter().filter(|(_, f)| f.len() == 1).map(|(e, _)| *e);
            seams.iter().copied().chain(border).collect()
        }
        (Picks::Nothing, false) => {
            let users = mesh.edge_faces();
            let inside = users.iter().filter(|(_, f)| f.len() > 1).map(|(e, _)| *e);
            inside.filter(|e| !seams.contains(e)).collect()
        }
        _ => (looked_at(mesh, picks).into_iter())
            .filter(|e| seams.contains(e) == hard)
            .collect(),
    }
}
