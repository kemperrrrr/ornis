//! GPU split-sum helpers: cosine irradiance and GGX prefilter samples.

use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::TextureCube;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::cos;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::length3;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::sqrt;

use crate::{
    EPS, MIRROR_ROUGHNESS, SAMPLE_COUNT, SAMPLE_COUNT_F, TAU, UP_PARALLEL, VDC_BITS, VDC_SCALE,
    XI_MAX,
};

#[inline(always)]
pub(crate) fn convolve_irradiance(env: TextureCube<0, 5>, samp: Sampler<0, 1>, n: Vec3) -> Vec3 {
    let mut sr = 0.0;
    let mut sg = 0.0;
    let mut sb = 0.0;
    let mut i = 0u32;
    while i < SAMPLE_COUNT {
        let l = cosine_dir(n, i);
        sr += env.sample_level_lane::<0, 1, 0>(samp, l, 0.0);
        sg += env.sample_level_lane::<0, 1, 1>(samp, l, 0.0);
        sb += env.sample_level_lane::<0, 1, 2>(samp, l, 0.0);
        i += 1;
    }
    Vec3::new(
        sr / SAMPLE_COUNT_F,
        sg / SAMPLE_COUNT_F,
        sb / SAMPLE_COUNT_F,
    )
}

#[inline(always)]
pub(crate) fn convolve_specular(
    env: TextureCube<0, 5>,
    samp: Sampler<0, 1>,
    n: Vec3,
    roughness: f32,
) -> Vec3 {
    if roughness <= MIRROR_ROUGHNESS {
        return Vec3::new(
            env.sample_level_lane::<0, 1, 0>(samp, n, 0.0),
            env.sample_level_lane::<0, 1, 1>(samp, n, 0.0),
            env.sample_level_lane::<0, 1, 2>(samp, n, 0.0),
        );
    }
    let mut sr = 0.0;
    let mut sg = 0.0;
    let mut sb = 0.0;
    let mut sw = 0.0;
    let mut i = 0u32;
    while i < SAMPLE_COUNT {
        let l = specular_dir(n, roughness, i);
        let w = dot3(n.x, n.y, n.z, l.x, l.y, l.z);
        if w > 0.0 {
            sr += env.sample_level_lane::<0, 1, 0>(samp, l, 0.0) * w;
            sg += env.sample_level_lane::<0, 1, 1>(samp, l, 0.0) * w;
            sb += env.sample_level_lane::<0, 1, 2>(samp, l, 0.0) * w;
            sw += w;
        }
        i += 1;
    }
    if sw <= 0.0 {
        Vec3::new(0.0, 0.0, 0.0)
    } else {
        Vec3::new(sr / sw, sg / sw, sb / sw)
    }
}

#[inline(always)]
fn cosine_dir(n: Vec3, index: u32) -> Vec3 {
    let phi = TAU * hammersley_x(index);
    let cos_theta = sqrt(radical_inverse(index));
    let sin_theta = sqrt((1.0 - cos_theta * cos_theta).max(0.0));
    world_from_local(
        n,
        Vec3::new(sin_theta * cos(phi), sin_theta * sin(phi), cos_theta),
    )
}

#[inline(always)]
fn specular_dir(n: Vec3, roughness: f32, index: u32) -> Vec3 {
    let h = world_from_local(
        n,
        ggx_half(roughness, hammersley_x(index), radical_inverse(index)),
    );
    reflect_vec(n, h)
}

#[inline(always)]
fn ggx_half(roughness: f32, xi_x: f32, xi_y: f32) -> Vec3 {
    let a = roughness * roughness;
    let a2 = a * a;
    let phi = TAU * xi_x;
    let xi = if xi_y < XI_MAX { xi_y } else { XI_MAX };
    let cos_theta = sqrt((1.0 - xi) / (1.0 + (a2 - 1.0) * xi));
    let sin_theta = sqrt((1.0 - cos_theta * cos_theta).max(0.0));
    Vec3::new(sin_theta * cos(phi), sin_theta * sin(phi), cos_theta)
}

#[inline(always)]
fn reflect_vec(n: Vec3, h: Vec3) -> Vec3 {
    let voh = dot3(n.x, n.y, n.z, h.x, h.y, h.z);
    Vec3::new(
        h.x * voh * 2.0 - n.x,
        h.y * voh * 2.0 - n.y,
        h.z * voh * 2.0 - n.z,
    )
}

#[inline(always)]
fn world_from_local(n: Vec3, local: Vec3) -> Vec3 {
    let up = up_axis(n);
    let tangent = normalize_cross(up, n);
    let bitangent = cross_n(n, tangent);
    Vec3::new(
        tangent.x * local.x + bitangent.x * local.y + n.x * local.z,
        tangent.y * local.x + bitangent.y * local.y + n.y * local.z,
        tangent.z * local.x + bitangent.z * local.y + n.z * local.z,
    )
}

#[inline(always)]
fn up_axis(n: Vec3) -> Vec3 {
    if abs(n.z) >= UP_PARALLEL {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 0.0, 1.0)
    }
}

#[inline(always)]
fn normalize_cross(a: Vec3, b: Vec3) -> Vec3 {
    let c = cross_n(a, b);
    let len = length3(c.x, c.y, c.z).max(EPS);
    Vec3::new(c.x / len, c.y / len, c.z / len)
}

#[inline(always)]
fn cross_n(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

#[inline(always)]
fn hammersley_x(index: u32) -> f32 {
    index as f32 / SAMPLE_COUNT_F
}

#[inline(always)]
fn radical_inverse(bits: u32) -> f32 {
    let mut src = bits;
    let mut reversed = 0u32;
    let mut i = 0u32;
    while i < VDC_BITS {
        reversed = (reversed << 1) | (src & 1);
        src >>= 1;
        i += 1;
    }
    reversed as f32 * VDC_SCALE
}
