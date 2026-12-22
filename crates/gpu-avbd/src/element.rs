//! Shared pure element math for the AVBD deformable path (#348/#350).
//!
//! The CPU deformable sweep in `ornis-physics` and the device kernel
//! (`cs_main_multi`'s element stamping) call these functions, so an element's
//! gradient, Hessian block and row residuals cannot drift between the two
//! implementations. Everything here is `no_std`, fixed-size arrays and written
//! in the llvm2gpu subset: indexed loops over constant bounds, no allocation,
//! no iterators over runtime slices.
//!
//! # Element kinds
//!
//! Kind codes are the packed scene ABI (`ornis-physics`' `Element` enum
//! order): membrane `0`, bending `1`, tet `2`, edge `3`. M2 ported the triangle
//! StVK membrane and the dihedral bending hinge; M3 adds the Neo-Hookean tet,
//! so every kind of the packed ABI has a shared implementation. An unknown
//! kind stays inert in [`element_vertex`].

use ornis_gpu_shader::dot3;
use ornis_gpu_shader::length3;

use crate::{
    ELEMENT_BEND_REST_ANGLE, ELEMENT_EDGE_REST, ELEMENT_KIND_BEND, ELEMENT_KIND_EDGE,
    ELEMENT_KIND_MEMBRANE, ELEMENT_KIND_TET, SCENE_ELEMENT_PAYLOAD_WORDS,
};

mod bend;
mod membrane;
mod tet;

pub use bend::{bend_energy, bend_vertex, dihedral};
pub use membrane::{membrane_energy, membrane_vertex};
pub use tet::{J_MIN, tet_energy, tet_vertex};

use membrane::{membrane_frame, membrane_strain, payload_dm_inv};

/// Most vertices one packed element record can reference (the four ABI slots).
pub const MAX_ELEMENT_VERTICES: usize = 4;

/// Cartesian axes of one vertex block (shared by the CPU and device math).
pub const AXES: usize = 3;

/// Vertices of a membrane triangle (also its independent strain components).
const MEMBRANE_VERTICES: u32 = 3;

/// Half factor of the elastic energy split.
const HALF: f32 = 0.5;

/// Payload words in one packed element record.
pub const ELEMENT_PAYLOAD_WORDS: usize = SCENE_ELEMENT_PAYLOAD_WORDS as usize;

// One vertex visit of a packed element is passed as plain scalars and
// references (kind, local slot, vertex count, live positions, payload, first
// dual slot) rather than a struct: the llvm2gpu subset cannot store a
// reference inside an aggregate, and inlining keeps the reference arguments
// as direct pointers.

/// `a - b`.
fn sub3(a: [f32; AXES], b: [f32; AXES]) -> [f32; AXES] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `a + b`.
fn add3(a: [f32; AXES], b: [f32; AXES]) -> [f32; AXES] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `a * s`.
fn scale3(a: [f32; AXES], s: f32) -> [f32; AXES] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// Dot product through the SDK, so both targets sum in the same order.
fn dot(a: [f32; AXES], b: [f32; AXES]) -> f32 {
    dot3(a[0], a[1], a[2], b[0], b[1], b[2])
}

/// Cross product through the SDK (the GPU `cross` builtin per lane).
fn cross(a: [f32; AXES], b: [f32; AXES]) -> [f32; AXES] {
    [
        ornis_gpu_shader::cross_lane::<0>(a[0], a[1], a[2], b[0], b[1], b[2]),
        ornis_gpu_shader::cross_lane::<1>(a[0], a[1], a[2], b[0], b[1], b[2]),
        ornis_gpu_shader::cross_lane::<2>(a[0], a[1], a[2], b[0], b[1], b[2]),
    ]
}

/// Gradient and Hessian block of one edge vertex (M1 penalty row).
///
/// Shared per-kind entry: the CPU sweep (through [`element_vertex`]) and the
/// device kernel (which calls this directly in its edge pass) run this exact
/// function.
pub fn edge_vertex(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    local: u32,
    lambda: f32,
    pen: f32,
    grad: &mut [f32; AXES],
    hess: &mut [[f32; AXES]; AXES],
) {
    crate::edge_vertex_terms(
        crate::EdgeVertex {
            x0: x[0],
            x1: x[1],
            rest_length: payload[ELEMENT_EDGE_REST as usize],
            pen,
            lambda,
            local,
        },
        grad,
        hess,
    );
}

/// Whether the device element path implements this kind.
///
/// Since M3 every kind of the packed ABI is ported (membrane, bending, tet and
/// distance). The host staging, the upload validation and the CPU reference
/// all ask this one predicate so a kind cannot be accepted on one side and
/// dropped on the other.
pub fn element_kind_ported(kind: u32) -> bool {
    kind == ELEMENT_KIND_MEMBRANE
        || kind == ELEMENT_KIND_BEND
        || kind == ELEMENT_KIND_TET
        || kind == ELEMENT_KIND_EDGE
}

/// Vertices a ported kind's records must reference (`0` for an unported kind).
pub fn element_kind_vertices(kind: u32) -> u32 {
    if kind == ELEMENT_KIND_MEMBRANE {
        MEMBRANE_VERTICES
    } else if kind == ELEMENT_KIND_BEND || kind == ELEMENT_KIND_TET {
        MAX_ELEMENT_VERTICES as u32
    } else if kind == ELEMENT_KIND_EDGE {
        2
    } else {
        0
    }
}

/// Gradient and Hessian block of one visited vertex of a packed element.
///
/// This is the single seam the CPU deformable sweep and the device kernel
/// share: the kind selection (and every per-kind formula below it) is the same
/// compiled source on both targets. The block is the exact per-vertex block
/// for the membrane (PSD-clamped material tangent), the bending Gauss-Newton
/// block, the tet Neo-Hookean block (PSD-projected) and the edge penalty
/// block; unknown kinds are inert.
///
/// `kind` is the packed ABI's `f32` kind word (exact small integers) and the
/// selection is branchless: every kind's block is evaluated and weighted by
/// `0`/`1` masks. A multi-arm `if` chain here cannot be lowered once inlined
/// into the kernel's element loop -- the arms reach the loop exit, so the
/// branch's merge is the function exit and the shader subset has no
/// representation for a `break` that leaves the loop from inside a `switch`.
/// The weight masks are `select`s, and the per-kind formulas are the shared
/// ones either way.
// The visited vertex's inputs and both output blocks: splitting the signature
// would hand out half a block (the shader subset cannot pass an aggregate of
// pointers around).
#[allow(clippy::too_many_arguments)]
pub fn element_vertex(
    kind: f32,
    local: u32,
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    lambda: f32,
    pen: f32,
    grad: &mut [f32; AXES],
    hess: &mut [[f32; AXES]; AXES],
) {
    let mut i = 0usize;
    while i < AXES {
        grad[i] = 0.0;
        let mut j = 0usize;
        while j < AXES {
            hess[i][j] = 0.0;
            j += 1;
        }
        i += 1;
    }
    // Early-return dispatch: the CPU sweep is the hot path and pays one kind,
    // not four. This function is not reachable from the shader (the kernel
    // calls the per-kind entries directly), so its branch shape is free.
    if kind == ELEMENT_KIND_MEMBRANE as f32 {
        membrane_vertex(x, payload, local, grad, hess);
        return;
    }
    if kind == ELEMENT_KIND_BEND as f32 {
        bend_vertex(x, payload, local, grad, hess);
        return;
    }
    if kind == ELEMENT_KIND_TET as f32 {
        tet_vertex(x, payload, local, grad, hess);
        return;
    }
    if kind == ELEMENT_KIND_EDGE as f32 {
        edge_vertex(x, payload, local, lambda, pen, grad, hess);
    }
    // Any other kind stays inert.
}

/// Scalar row residuals `C` of one element in the fixed row order, written
/// into `c`; returns the row count.
///
/// The order is part of the seam contract: an edge has one row
/// `|x1 - x0| - rest`; a membrane has three Green strain rows
/// `[E00, E01, E11]` (the independent components of `E`, matching the
/// `[S00, S01, S11]` layout of its material tangent); a bending hinge has one
/// row `theta - theta0`; a tet has two rows `[J - 1, sqrt(I_C / 3) - 1]`
/// (volume ratio and mean stretch); an unknown kind has none. Rows are primal
/// diagnostics: element ALM state stays reserved (zero), so this is what the
/// parity gate and stretch reporting evaluate, not a dual update.
pub fn element_rows(
    kind: u32,
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    c: &mut [f32; MAX_ELEMENT_VERTICES],
) -> u32 {
    let mut i = 0usize;
    while i < MAX_ELEMENT_VERTICES {
        c[i] = 0.0;
        i += 1;
    }
    if kind == ELEMENT_KIND_MEMBRANE {
        let dm_inv = payload_dm_inv(payload);
        let mut f = [[0.0f32; AXES]; 2];
        membrane_frame(x, &dm_inv, &mut f);
        let e = membrane_strain(&f);
        c[0] = e[0];
        c[1] = e[1];
        c[2] = e[2];
        MEMBRANE_VERTICES
    } else if kind == ELEMENT_KIND_BEND {
        let mut grad = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
        let theta = dihedral(x, &mut grad);
        c[0] = theta - payload[ELEMENT_BEND_REST_ANGLE as usize];
        1
    } else if kind == ELEMENT_KIND_TET {
        tet::tet_rows(x, payload, c)
    } else if kind == ELEMENT_KIND_EDGE {
        let d = sub3(x[1], x[0]);
        c[0] = length3(d[0], d[1], d[2]) - payload[ELEMENT_EDGE_REST as usize];
        1
    } else {
        0
    }
}

/// Stamp a 3x3 block's lower triangle into a dense 6x6 system's top-left
/// corner (the particle block of the unified solve).
pub fn stamp_lower_3(h: &mut [f32; 36], block: &[[f32; AXES]; AXES]) {
    h[0] += block[0][0];
    h[6] += block[1][0];
    h[7] += block[1][1];
    h[12] += block[2][0];
    h[13] += block[2][1];
    h[14] += block[2][2];
}

#[cfg(test)]
mod tests;
