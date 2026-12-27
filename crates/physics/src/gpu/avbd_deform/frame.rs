use super::DOF;
use crate::gpu::{GpuAvbdMultiSystem, GpuAvbdPose, GpuContactScene};
use ornis_gpu_avbd::{
    C_EPS, SCENE_PAIR_GAP, SCENE_PAIR_MU, SCENE_PAIR_N, SCENE_PAIR_SIDE_A, SCENE_PAIR_SIDE_A_COUNT,
    SCENE_PAIR_SIDE_B, SCENE_PAIR_SIDE_B_COUNT, SCENE_PAIR_T1, SCENE_POINT_RB, SCENE_POINT_WORDS,
    quat_apply,
};

/// Endpoints and point range of a packed pair record (#350 M4, #629).
pub(super) struct PairHeader {
    pub a: usize,
    pub b: usize,
    pub point_start: usize,
    pub point_count: usize,
    pub ranges: SideRanges,
}

impl PairHeader {
    /// Read the pair header at word offset `base`.
    pub fn load(words: &[f32], base: usize) -> Self {
        Self {
            a: words[base + ornis_gpu_avbd::SCENE_PAIR_A as usize] as u32 as usize,
            b: words[base + ornis_gpu_avbd::SCENE_PAIR_B as usize] as u32 as usize,
            point_start: words[base + ornis_gpu_avbd::SCENE_PAIR_POINT_START as usize] as u32
                as usize,
            point_count: words[base + ornis_gpu_avbd::SCENE_PAIR_POINT_COUNT as usize] as u32
                as usize,
            ranges: SideRanges::load(words, base),
        }
    }
}

/// Weighted participant ranges of a packed pair record (#350 M4, #629).
#[derive(Clone, Copy)]
pub(super) struct SideRanges {
    pub a_start: u32,
    pub a_count: u32,
    pub b_start: u32,
    pub b_count: u32,
}

impl SideRanges {
    /// Read the four side-range words of the pair at `base`.
    pub fn load(words: &[f32], base: usize) -> Self {
        Self {
            a_start: words[base + SCENE_PAIR_SIDE_A as usize] as u32,
            a_count: words[base + SCENE_PAIR_SIDE_A_COUNT as usize] as u32,
            b_start: words[base + SCENE_PAIR_SIDE_B as usize] as u32,
            b_count: words[base + SCENE_PAIR_SIDE_B_COUNT as usize] as u32,
        }
    }
}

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

/// Material anchor `rb` of the point at `point_start` (#629).
pub(super) fn point_rb_local(words: &[f32], points_off: usize, point_start: usize) -> [f32; 3] {
    vec3_at(
        words,
        points_off + point_start * SCENE_POINT_WORDS as usize + SCENE_POINT_RB as usize,
    )
}

/// Rigid material-anchor displacement along `u` in the kernel's exact scalar
/// order (`rigid_anchor_axis_delta`, #629).
pub(super) fn rigid_anchor_delta(
    system: &GpuAvbdMultiSystem,
    pose: &GpuAvbdPose,
    rb_local: [f32; 3],
    u: [f32; 3],
) -> f32 {
    let pos = pose.position;
    let pos0 = system.pos0;
    let ra_now = quat_apply(pose.orientation, rb_local);
    let ra0 = quat_apply(system.rot0, rb_local);
    dot3(
        u,
        [
            (pos[0] + ra_now[0]) - (pos0[0] + ra0[0]),
            (pos[1] + ra_now[1]) - (pos0[1] + ra0[1]),
            (pos[2] + ra_now[2]) - (pos0[2] + ra0[2]),
        ],
    )
}

/// Velocity of a rigid material anchor point `v + ω × r` (#629).
pub(super) fn rigid_point_velocity(
    system: &GpuAvbdMultiSystem,
    pose: &GpuAvbdPose,
    rb_local: [f32; 3],
) -> [f32; 3] {
    let r = quat_apply(pose.orientation, rb_local);
    let w = system.state.angular;
    let v = system.state.velocity;
    [
        v[0] + (w[1] * r[2] - w[2] * r[1]),
        v[1] + (w[2] * r[0] - w[0] * r[2]),
        v[2] + (w[0] * r[1] - w[1] * r[0]),
    ]
}
