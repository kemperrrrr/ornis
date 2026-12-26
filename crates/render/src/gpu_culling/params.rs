//! The frame uniform of the GPU culling pass: the frustum planes, the
//! instance count, the detail limits (#233), and the LOD region and limits
//! (#126), packed exactly like the kernel's `CullParams`.

use glam::{Mat4, Vec4};

use super::FRUSTUM_PLANE_COUNT;
use crate::camera::Frustum;
use crate::detail_cull::{DetailCulling, DetailView};
use crate::lod::MAX_LOD_LEVELS;

/// Byte size of the [`CullParams`] uniform block: six `vec4` planes, the
/// instance count, the LOD level count and the region size padded to a
/// 16-byte stride, the two detail-culling `vec4`s (#233), and the two LOD
/// limit `vec4`s (#126).
pub const CULL_PARAMS_BYTE_SIZE: u64 = 176;

/// Pad words after [`CullParams::region`]: the count, the level count and
/// the region size are three `u32`s inside a 16-byte uniform stride.
const CULL_PARAM_PAD_WORDS: usize = 1;

/// Uniform block of [`CULL_COMPUTE_WGSL`](super::CULL_COMPUTE_WGSL): the
/// six normalized frustum planes, the source instance count, the LOD level
/// count and region size padded to a 16-byte stride, the distance and screen-size test of
/// [`DetailView`] (#233), and the LOD limits of
/// [`LodView`](crate::lod::LodView) (#126), `176` bytes in all (see
/// [`CULL_PARAMS_BYTE_SIZE`]). The first `112` bytes keep the
/// frustum-only layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CullParams {
    /// Normalized frustum planes (`vec4`: xyz normal, w distance).
    pub planes: [[f32; 4]; FRUSTUM_PLANE_COUNT],
    /// Source instances in the `src` storage buffer.
    pub count: u32,
    /// LOD levels the kept instances sort into (#126); `0` or `1` puts
    /// every instance in level 0 and leaves the level array alone.
    pub lod_levels: u32,
    /// Dense output slots of one level's region: level `L` writes from slot
    /// `L · region`, and a level holds at most `region` instances.
    pub region: u32,
    /// Padding to the 16-byte uniform stride (never read).
    _pad: [u32; CULL_PARAM_PAD_WORDS],
    /// World-space eye of the view (`w` unused); set when detail culling or
    /// LOD selection is on.
    pub eye: [f32; 4],
    /// The draw distance and the size scale of the [`DetailView`] (`0`
    /// switches a test off), then two unused words.
    pub detail: [f32; 4],
    /// Per LOD boundary (lanes 0–2), the eye distance per unit of radius
    /// within which an instance that drew coarser comes back; `+inf` past
    /// the usable boundaries and in lane 3.
    pub lod_near: [f32; 4],
    /// Per LOD boundary, the eye distance per unit of radius beyond which
    /// an instance that drew finer leaves; `+inf` like [`Self::lod_near`].
    pub lod_far: [f32; 4],
}

/// Packs the frame culling uniform from `view_proj`: the same six
/// normalized planes [`Frustum`] tests on the CPU, so the compute pass
/// and [`Frustum::sphere_visible`] agree by construction.
///
/// Non-finite planes (degenerate `view_proj`, unusable normals) are
/// replaced with the always-passing `(0, 0, 0, f32::MAX)` so the GPU
/// fails open exactly like [`Frustum::sphere_visible`], which skips
/// them on the CPU.
pub fn cull_params(view_proj: &Mat4, count: u32) -> CullParams {
    cull_params_with_detail(view_proj, count, DetailCulling::OFF)
}

/// [`cull_params`] with the distance and screen-size test of `detail` in
/// `view_proj` ([`DetailView::of`]); an off test packs zeros, which the
/// kernel skips. Every instance lands in level 0 of a `count`-slot region;
/// [`with_lod`](super::lod::with_lod) adds the LOD selection.
pub fn cull_params_with_detail(view_proj: &Mat4, count: u32, detail: DetailCulling) -> CullParams {
    cull_params_with_detail_ex(view_proj, count, detail, false)
}

/// [`cull_params_with_detail`] with reverse-Z frustum planes when `reverse_z`.
pub fn cull_params_with_detail_ex(
    view_proj: &Mat4,
    count: u32,
    detail: DetailCulling,
    reverse_z: bool,
) -> CullParams {
    let frustum = if reverse_z {
        Frustum::from_view_proj_reverse_z(view_proj)
    } else {
        Frustum::from_view_proj(view_proj)
    };
    let planes: [Vec4; FRUSTUM_PLANE_COUNT] = frustum.planes();
    let detail = DetailView::of(detail, view_proj);
    CullParams {
        planes: planes.map(|plane| {
            if plane.is_finite() {
                plane.to_array()
            } else {
                [0.0, 0.0, 0.0, f32::MAX]
            }
        }),
        count,
        lod_levels: 1,
        region: count,
        _pad: [0; CULL_PARAM_PAD_WORDS],
        eye: detail.map_or_else(Default::default, |view| view.eye.extend(0.0).to_array()),
        detail: detail.map_or_else(Default::default, |view| {
            [view.max_distance, view.size_scale, 0.0, 0.0]
        }),
        lod_near: [f32::INFINITY; MAX_LOD_LEVELS],
        lod_far: [f32::INFINITY; MAX_LOD_LEVELS],
    }
}
