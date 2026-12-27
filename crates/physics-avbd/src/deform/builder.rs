//! Constructors for deformable bodies: cloth sheets and tet solids.

use std::collections::BTreeMap;

use glam::Vec3;

use super::bend::Bend;
use super::element::Element;
use super::math::{invert_2, invert_3};
use super::membrane::Membrane;
use super::tet::Tet;
use super::{AXES, DEGENERATE, DeformableBody, HALF, TET_VERTS, TRI_VERTS};
use ornis_physics_core::constants::TET_VOLUME_DIVISOR;
use ornis_physics_xpbd::soft::ClothPin;

/// Contact radius of cloth particles as a fraction of the grid spacing
/// (same idea as the XPBD strand fraction).
pub(super) const CLOTH_CONTACT_RADIUS_FRAC: f32 = 0.2;
/// Contact radius of tet particles as a fraction of the cell size.
const TET_CONTACT_RADIUS_FRAC: f32 = 0.1;
/// Default Coulomb friction of deformable contacts (0.5 is the rigid sphere
/// default in `RigidBody::new_sphere`).
pub(super) const DEFAULT_SOFT_FRICTION: f32 = 0.5;

/// Cloth sheet construction parameters for
/// [`DeformableBody::cloth_grid`](DeformableBody::cloth_grid).
#[derive(Clone, Copy, Debug)]
pub struct ClothDesc {
    /// Top-left corner (rows run toward `-Y`, columns toward `+X`).
    pub origin: Vec3,
    /// Particles per row.
    pub cols: usize,
    /// Number of rows.
    pub rows: usize,
    /// Grid spacing (m).
    pub spacing: f32,
    /// Mass per particle (kg).
    pub mass: f32,
    /// Surface shear modulus (N/m).
    pub mu: f32,
    /// Surface first Lamé parameter (N/m).
    pub lambda: f32,
    /// Bending hinge stiffness (N m/rad, `0` disables bending).
    pub bending: f32,
    /// Which particles start pinned.
    pub pin: ClothPin,
}

impl ClothDesc {
    /// Sheet of `cols x rows` particles with unit defaults: 0.1 m spacing,
    /// 1 kg per particle, `mu = 1e3`, `lambda = 5e2`, no bending, no pins.
    pub fn new(origin: Vec3, cols: usize, rows: usize) -> Self {
        Self {
            origin,
            cols,
            rows,
            spacing: 0.1,
            mass: 1.0,
            mu: 1.0e3,
            lambda: 5.0e2,
            bending: 0.0,
            pin: ClothPin::None,
        }
    }
}

/// Tet solid construction parameters for
/// [`DeformableBody::tet_cube`](DeformableBody::tet_cube).
#[derive(Clone, Copy, Debug)]
pub struct TetDesc {
    /// Minimum corner.
    pub origin: Vec3,
    /// Cube edge length (m).
    pub size: f32,
    /// Cells per axis (`0` is treated as one).
    pub subdivisions: usize,
    /// Mass per particle (kg).
    pub mass: f32,
    /// Shear modulus.
    pub mu: f32,
    /// First Lamé parameter.
    pub lambda: f32,
}

impl TetDesc {
    /// Cube of edge `size` with `subdivisions^3` cells and unit defaults:
    /// 1 kg per particle, `mu = 1e3`, `lambda = 5e2`.
    pub fn new(origin: Vec3, size: f32, subdivisions: usize) -> Self {
        Self {
            origin,
            size,
            subdivisions,
            mass: 1.0,
            mu: 1.0e3,
            lambda: 5.0e2,
        }
    }
}

/// Last vertex of a tet (named for the fourth-corner index arithmetic).
const LAST_TET: usize = TET_VERTS - 1;

/// The six Kuhn tet axis orders along a cell's main diagonal.
const ORDERS: [[usize; AXES]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

impl DeformableBody {
    /// Cloth sheet in the local XY plane: `desc.cols x desc.rows` particles,
    /// two StVK membrane triangles per cell and one bending hinge per
    /// interior edge. `desc.pin` uses the same vocabulary as the XPBD soft
    /// cloth ([`ClothPin`]). Degenerate sizes (fewer than 2 columns or rows)
    /// still produce particles, but no membrane elements.
    // qual:allow(iosp) reason: "construction sequence: particles, cells, bending, pins, then the contact defaults derived from the spacing"
    pub fn cloth_grid(desc: ClothDesc) -> Self {
        let mut body = Self::empty();
        body.add_cloth_particles(&desc);
        body.add_cloth_cells(&desc);
        body.add_cloth_bending(desc.bending);
        body.apply_cloth_pins(desc.pin, desc.cols, desc.rows);
        body.rebuild_element_csr();
        body.contact_radius = desc.spacing * CLOTH_CONTACT_RADIUS_FRAC;
        body.friction = DEFAULT_SOFT_FRICTION;
        body.faces = body.surface.clone();
        body
    }

    /// Solid cube of tets: `subdivisions^3` cubes, six Kuhn tets each, on a
    /// `(subdivisions+1)^3` particle grid. The mesh is a closed tet filling,
    /// oriented to positive volume by construction (a reversed tet is
    /// swapped, never left inverted).
    // qual:allow(iosp) reason: "construction sequence: particles, Kuhn tets, then the contact defaults derived from the cell size"
    // qual:api
    pub fn tet_cube(desc: TetDesc) -> Self {
        let mut body = Self::empty();
        body.add_tet_particles(&desc);
        body.add_tet_cells(&desc);
        body.rebuild_element_csr();
        let cell = desc.size / (desc.subdivisions.max(1)) as f32;
        body.contact_radius = cell * TET_CONTACT_RADIUS_FRAC;
        body.friction = DEFAULT_SOFT_FRICTION;
        body.faces = super::element::boundary_faces(&body.elements);
        body
    }

    /// Cloth particles on the `cols x rows` grid (rows toward `-Y`).
    fn add_cloth_particles(&mut self, desc: &ClothDesc) {
        let grid = (0..desc.rows).flat_map(|r| (0..desc.cols).map(move |c| (c, r)));
        for (c, r) in grid {
            let pos =
                desc.origin + Vec3::new(c as f32 * desc.spacing, -(r as f32) * desc.spacing, 0.0);
            self.push_particle(pos, desc.mass);
        }
    }

    /// Two membrane triangles and the render surface per grid cell.
    fn add_cloth_cells(&mut self, desc: &ClothDesc) {
        let cells = (0..desc.rows.saturating_sub(1))
            .flat_map(|r| (0..desc.cols.saturating_sub(1)).map(move |c| (c, r)));
        for (c, r) in cells {
            let cols = desc.cols;
            let a = grid_index(c, r, cols);
            let b = grid_index(c + 1, r, cols);
            let d = grid_index(c, r + 1, cols);
            let e = grid_index(c + 1, r + 1, cols);
            self.push_membrane([a, d, e], desc.mu, desc.lambda);
            self.push_membrane([a, e, b], desc.mu, desc.lambda);
            self.surface.push([a, d, e]);
            self.surface.push([a, e, b]);
        }
    }

    /// One bending hinge per interior edge of the current surface.
    fn add_cloth_bending(&mut self, stiffness: f32) {
        if stiffness <= 0.0 {
            return;
        }
        let mut edges: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
        for [a, b, c] in &self.surface {
            for (u, w, opp) in [(*a, *b, *c), (*b, *c, *a), (*c, *a, *b)] {
                edges.entry((u.min(w), u.max(w))).or_default().push(opp);
            }
        }
        let hinges: Vec<[u32; TET_VERTS]> = edges
            .into_iter()
            .filter(|(_, opp)| opp.len() == 2)
            .map(|((u, w), opp)| [u, w, opp[0], opp[1]])
            .collect();
        for v in hinges {
            let rest_angle = self.hinge_rest_angle(v);
            self.push_element(Element::Bend(Bend {
                v,
                rest_angle,
                stiffness,
            }));
        }
    }

    /// Rest dihedral angle of one hinge at the current (rest) positions.
    fn hinge_rest_angle(&self, v: [u32; TET_VERTS]) -> f32 {
        let p = [
            self.positions[v[0] as usize],
            self.positions[v[1] as usize],
            self.positions[v[2] as usize],
            self.positions[v[3] as usize],
        ];
        super::bend::dihedral(p[0], p[1], p[2], p[3]).0
    }

    /// Apply a [`ClothPin`] selection to a `cols x rows` grid.
    pub(super) fn apply_cloth_pins(&mut self, pin: ClothPin, cols: usize, rows: usize) {
        let grid = (0..rows).flat_map(|r| (0..cols).map(move |c| (c, r)));
        for (c, r) in grid {
            let pinned = match pin {
                ClothPin::None => false,
                ClothPin::TopRow => r == 0,
                ClothPin::Corners => r == 0 && (c == 0 || c + 1 == cols),
            };
            if pinned {
                self.inv_masses[r * cols + c] = 0.0;
            }
        }
    }

    /// Tet particles on the `(n+1)^3` grid.
    fn add_tet_particles(&mut self, desc: &TetDesc) {
        let side = desc.subdivisions.max(1) + 1;
        let grid =
            (0..side).flat_map(|k| (0..side).flat_map(move |j| (0..side).map(move |i| (i, j, k))));
        for (i, j, k) in grid {
            let unit = Vec3::new(i as f32, j as f32, k as f32) / (side - 1) as f32;
            self.push_particle(desc.origin + unit * desc.size, desc.mass);
        }
    }

    /// Six Kuhn tets per cell (the six axis orders along the main diagonal).
    fn add_tet_cells(&mut self, desc: &TetDesc) {
        let n = desc.subdivisions.max(1);
        let side = n + 1;
        let cells = (0..n).flat_map(|k| (0..n).flat_map(move |j| (0..n).map(move |i| (i, j, k))));
        for (i, j, k) in cells {
            for order in ORDERS {
                let tet = cell_tet(i, j, k, side, order);
                self.push_tet(tet, desc.mu, desc.lambda);
            }
        }
    }

    /// Append a particle and return its index.
    pub(super) fn push_particle(&mut self, position: Vec3, mass: f32) -> u32 {
        self.positions.push(position);
        self.prev_positions.push(position);
        self.velocities.push(Vec3::ZERO);
        self.inertial.push(position);
        self.inv_masses
            .push(if mass > 0.0 { 1.0 / mass } else { 0.0 });
        self.topology_dirty = true;
        (self.positions.len() - 1) as u32
    }

    /// Append an element and register it in each referenced particle's
    /// adjacency list.
    pub(super) fn push_element(&mut self, element: Element) {
        self.elements.push(element);
        self.topology_dirty = true;
    }

    /// Append a StVK membrane triangle (skipped when degenerate at rest).
    fn push_membrane(&mut self, v: [u32; TRI_VERTS], mu: f32, lambda: f32) {
        let p = v.map(|i| self.positions[i as usize]);
        let Some((dm_inv, rest_area)) = rest_frame_2d(p) else {
            return;
        };
        self.push_element(Element::Membrane(Membrane {
            v,
            dm_inv,
            rest_area,
            mu,
            lambda,
        }));
    }

    /// Append a Neo-Hookean tet (skipped when degenerate at rest).
    fn push_tet(&mut self, v: [u32; TET_VERTS], mu: f32, lambda: f32) {
        let edges = |v: &[u32; TET_VERTS]| {
            let p = |i: usize| self.positions[v[i] as usize];
            [p(1) - p(0), p(2) - p(0), p(LAST_TET) - p(0)]
        };
        let mut v = v;
        let mut e = edges(&v);
        let mut det = e[0].dot(e[1].cross(e[2]));
        if det.abs() < DEGENERATE {
            return;
        }
        if det < 0.0 {
            v.swap(2, LAST_TET);
            e = edges(&v);
            det = e[0].dot(e[1].cross(e[2]));
        }
        let mut dm_inv = [[0.0f32; AXES]; AXES];
        if !invert_3(columns_3(e), &mut dm_inv) {
            return;
        }
        self.push_element(Element::Tet(Tet {
            v,
            dm_inv,
            rest_volume: det / TET_VOLUME_DIVISOR,
            mu,
            lambda,
        }));
    }
}

/// Grid particle index for column `c`, row `r`.
fn grid_index(c: usize, r: usize, cols: usize) -> u32 {
    (r * cols + c) as u32
}

/// One Kuhn tet of a cell: walk from corner `000` along `order`, setting one
/// axis to `1` per step (the main diagonal `000 -> 111`).
fn cell_tet(i: usize, j: usize, k: usize, side: usize, order: [usize; AXES]) -> [u32; TET_VERTS] {
    let at = |corner: [usize; AXES]| {
        ((k + corner[2]) * side * side + (j + corner[1]) * side + (i + corner[0])) as u32
    };
    let mut corner = [0usize; AXES];
    let mut tet = [at(corner); TET_VERTS];
    for (slot, axis) in order.into_iter().enumerate() {
        corner[axis] = 1;
        tet[slot + 1] = at(corner);
    }
    tet
}

/// Rest 2x2 edge frame and area of a triangle (columns `x1-x0`, `x2-x0` in
/// the triangle plane). `None` for a degenerate triangle.
fn rest_frame_2d(p: [Vec3; TRI_VERTS]) -> Option<([[f32; 2]; 2], f32)> {
    let e1 = p[1] - p[0];
    let e2 = p[2] - p[0];
    let u = e1.normalize_or_zero();
    if u == Vec3::ZERO {
        return None;
    }
    let proj = e2 - u * e2.dot(u);
    let len_v = proj.length();
    if len_v <= DEGENERATE {
        return None;
    }
    let v = proj / len_v;
    let dm = [[e1.dot(u), e2.dot(u)], [0.0, e2.dot(v)]];
    let dm_inv = invert_2(dm)?;
    Some((dm_inv, HALF * e1.cross(e2).length()))
}

/// Matrix with the three vectors as columns (`m[row][col]`).
fn columns_3(v: [Vec3; AXES]) -> [[f32; AXES]; AXES] {
    [
        [v[0].x, v[1].x, v[2].x],
        [v[0].y, v[1].y, v[2].y],
        [v[0].z, v[1].z, v[2].z],
    ]
}
