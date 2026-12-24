use super::DOF;
use crate::gpu::{GpuAvbdMultiSystem, GpuAvbdPose, GpuContactScene};
use ornis_gpu_avbd::{C_EPS, SCENE_PAIR_GAP, SCENE_PAIR_MU, SCENE_PAIR_N, SCENE_PAIR_T1};

/// Three words of a packed record as a vector.
pub(super) fn vec3_at(words: &[f32], base: usize) -> [f32; 3] {
    [words[base], words[base + 1], words[base + 2]]
}

/// Cross product of two 3-vectors.
pub(super) fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Dot product of two 3-vectors, in the kernel's operand order.
pub(super) fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Step-start position of a staged vertex.
pub(super) fn pos0_of(system: &GpuAvbdMultiSystem) -> [f32; 3] {
    [system.pos0[0], system.pos0[1], system.pos0[2]]
}

/// Write `h[row][col]` in the row-major 6×6.
pub(super) fn put(h: &mut [f32; DOF * DOF], row: usize, col: usize, value: f32) {
    h[row * DOF + col] = value;
}

/// Add one entry to the lower triangle of the dense 6×6.
pub(super) fn h_add(h: &mut [f32; DOF * DOF], row: usize, col: usize, value: f32) {
    h[row * DOF + col] += value;
}

/// Whether a row carries a live violation or a live warm force.
pub(super) fn row_live(c: f32, f: f32) -> bool {
    c.abs() >= C_EPS || f != 0.0
}

/// One linear row of a particle side: direction, side sign, penalty and the
/// projected force along the axis.
pub(super) struct LinearRow {
    pub(super) axis: [f32; 3],
    pub(super) sign: f32,
    pub(super) pen: f32,
    pub(super) force: f32,
}

/// Stamp one linear row of a particle side into the 3×3 block.
pub(super) fn stamp(h: &mut [f32; DOF * DOF], b: &mut [f32; DOF], row: LinearRow) {
    let na = [
        row.axis[0] * row.sign,
        row.axis[1] * row.sign,
        row.axis[2] * row.sign,
    ];
    h_add(h, 0, 0, row.pen * na[0] * na[0]);
    h_add(h, 1, 0, row.pen * na[1] * na[0]);
    h_add(h, 1, 1, row.pen * na[1] * na[1]);
    h_add(h, 2, 0, row.pen * na[2] * na[0]);
    h_add(h, 2, 1, row.pen * na[2] * na[1]);
    h_add(h, 2, 2, row.pen * na[2] * na[2]);
    b[0] += row.force * na[0];
    b[1] += row.force * na[1];
    b[2] += row.force * na[2];
}

/// Normal frame and Coulomb coefficients of one packed contact.
#[derive(Clone, Copy)]
pub(super) struct ContactFrame {
    pub(super) n: [f32; 3],
    pub(super) t1: [f32; 3],
    pub(super) t2: [f32; 3],
    pub(super) mu: [f32; 2],
    pub(super) gap: f32,
}

impl ContactFrame {
    /// Read the frame from the pair record at `base`.
    pub(super) fn load(words: &[f32], base: usize) -> Self {
        let n = vec3_at(words, base + SCENE_PAIR_N as usize);
        let t1 = vec3_at(words, base + SCENE_PAIR_T1 as usize);
        Self {
            n,
            t1,
            t2: cross3(t1, n),
            mu: [
                words[base + SCENE_PAIR_MU as usize],
                words[base + SCENE_PAIR_MU as usize + 1],
            ],
            gap: words[base + SCENE_PAIR_GAP as usize],
        }
    }
}
/// One staged particle scene: the base vertex records, their live poses and
/// the packed contacts they index.
#[derive(Clone, Copy)]
pub struct AvbdDeformScene<'a> {
    /// Base vertex records, one per vertex, solve gates on.
    pub systems: &'a [GpuAvbdMultiSystem],
    /// Live pose of every vertex.
    pub poses: &'a [GpuAvbdPose],
    /// Packed contact pairs and points.
    pub scene: &'a GpuContactScene,
    /// Per-vertex pair CSR exactly as the device systems carry it. `None`
    /// derives it from the pair endpoints (the legacy two-endpoint form);
    /// weighted contacts need the explicit list because one record is shared
    /// by several participants.
    pub pair_ranges: Option<&'a [(u32, u32)]>,
}
