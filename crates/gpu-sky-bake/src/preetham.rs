//! GPU Preetham sky evaluation for the procedural bake entry.
//!
//! Same 1999 tables as the CPU model in `ornis-render`.

use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::acos;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::cos;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::exp;
use ornis_gpu_shader::tan;

use crate::ProceduralParams;
use crate::{FOUR_NINTHS, GROUND_BASE, MIN_TURBIDITY, PEREZ_EPS, PI, ZENITH_T_DIV};

/// Sun `x` lane of the procedural uniform.
const SUN_X: usize = 0;
/// Sun `y` lane.
const SUN_Y: usize = 1;
/// Sun `z` lane.
const SUN_Z: usize = 2;
/// Turbidity lane of the first procedural `vec4`.
const TURBIDITY_LANE: usize = 3;
/// Intensity slot of the second procedural `vec4`.
const INTENSITY_SLOT: usize = 1;
/// Intensity lane.
const INTENSITY_LANE: usize = 0;

const PEREZ_Y_A0: f32 = 0.1787;
const PEREZ_Y_A1: f32 = -1.4630;
const PEREZ_Y_B0: f32 = -0.3554;
const PEREZ_Y_B1: f32 = 0.4275;
const PEREZ_Y_C0: f32 = -0.0227;
const PEREZ_Y_C1: f32 = 5.3251;
const PEREZ_Y_D0: f32 = 0.1206;
const PEREZ_Y_D1: f32 = -2.5771;
const PEREZ_Y_E0: f32 = -0.0670;
const PEREZ_Y_E1: f32 = 0.3703;

const PEREZ_X_A0: f32 = -0.0193;
const PEREZ_X_A1: f32 = -0.2592;
const PEREZ_X_B0: f32 = -0.0665;
const PEREZ_X_B1: f32 = 0.0008;
const PEREZ_X_C0: f32 = -0.0004;
const PEREZ_X_C1: f32 = 0.2125;
const PEREZ_X_D0: f32 = -0.0641;
const PEREZ_X_D1: f32 = -0.8989;
const PEREZ_X_E0: f32 = -0.0033;
const PEREZ_X_E1: f32 = 0.0452;

const PEREZ_YC_A0: f32 = -0.0167;
const PEREZ_YC_A1: f32 = -0.2608;
const PEREZ_YC_B0: f32 = -0.0950;
const PEREZ_YC_B1: f32 = 0.0092;
const PEREZ_YC_C0: f32 = -0.0079;
const PEREZ_YC_C1: f32 = 0.2102;
const PEREZ_YC_D0: f32 = -0.0441;
const PEREZ_YC_D1: f32 = -1.6537;
const PEREZ_YC_E0: f32 = -0.0109;
const PEREZ_YC_E1: f32 = 0.0529;

const ZENITH_Y_T: f32 = 4.0453;
const ZENITH_Y_BIAS: f32 = -4.9710;
const ZENITH_Y_LIN: f32 = -0.2155;
const ZENITH_Y_ADD: f32 = 2.4192;

const ZENITH_X_T2_0: f32 = 0.00166;
const ZENITH_X_T2_1: f32 = -0.00375;
const ZENITH_X_T2_2: f32 = 0.00209;
const ZENITH_X_T1_0: f32 = -0.02903;
const ZENITH_X_T1_1: f32 = 0.06377;
const ZENITH_X_T1_2: f32 = -0.03202;
const ZENITH_X_T1_3: f32 = 0.00394;
const ZENITH_X_T0_0: f32 = 0.11693;
const ZENITH_X_T0_1: f32 = -0.21196;
const ZENITH_X_T0_2: f32 = 0.06052;
const ZENITH_X_T0_3: f32 = 0.25886;

const ZENITH_YC_T2_0: f32 = 0.00275;
const ZENITH_YC_T2_1: f32 = -0.00610;
const ZENITH_YC_T2_2: f32 = 0.00317;
const ZENITH_YC_T1_0: f32 = -0.04214;
const ZENITH_YC_T1_1: f32 = 0.08970;
const ZENITH_YC_T1_2: f32 = -0.04153;
const ZENITH_YC_T1_3: f32 = 0.00516;
const ZENITH_YC_T0_0: f32 = 0.15346;
const ZENITH_YC_T0_1: f32 = -0.26756;
const ZENITH_YC_T0_2: f32 = 0.06670;
const ZENITH_YC_T0_3: f32 = 0.26688;

const XYZ_RX: f32 = 3.2406;
const XYZ_RY: f32 = -1.5372;
const XYZ_RZ: f32 = -0.4986;
const XYZ_GX: f32 = -0.9689;
const XYZ_GY: f32 = 1.8758;
const XYZ_GZ: f32 = 0.0415;
const XYZ_BX: f32 = 0.0557;
const XYZ_BY: f32 = -0.2040;
const XYZ_BZ: f32 = 1.0570;

struct PerezCoeff {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
}

struct ZenithChroma {
    t2_0: f32,
    t2_1: f32,
    t2_2: f32,
    t1_0: f32,
    t1_1: f32,
    t1_2: f32,
    t1_3: f32,
    t0_0: f32,
    t0_1: f32,
    t0_2: f32,
    t0_3: f32,
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
pub(crate) fn procedural_rgb(dir: Vec3, params: Uniform<ProceduralParams, 0, 4>) -> Vec3 {
    let sun = Vec3::new(
        params.vec4_lane::<0, { SUN_X }>(),
        params.vec4_lane::<0, { SUN_Y }>(),
        params.vec4_lane::<0, { SUN_Z }>(),
    );
    let turbidity = params
        .vec4_lane::<0, { TURBIDITY_LANE }>()
        .max(MIN_TURBIDITY);
    let intensity = params
        .vec4_lane::<{ INTENSITY_SLOT }, { INTENSITY_LANE }>()
        .max(0.0);
    if dir.y < 0.0 {
        let shade = GROUND_BASE / turbidity * intensity;
        return Vec3::new(shade, shade, shade);
    }
    let theta = acos(clamp(dir.y, -1.0, 1.0));
    let theta_s = acos(clamp(sun.y, -1.0, 1.0));
    let gamma = acos(clamp(
        dot3(dir.x, dir.y, dir.z, sun.x, sun.y, sun.z),
        -1.0,
        1.0,
    ));
    let y = perez_y(theta, gamma, theta_s, turbidity);
    let x = perez_x(theta, gamma, theta_s, turbidity);
    let yc = perez_yc(theta, gamma, theta_s, turbidity);
    let rgb = xy_y_to_rgb(x, yc, y);
    Vec3::new(rgb.x * intensity, rgb.y * intensity, rgb.z * intensity)
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
#[inline(always)]
fn perez_y(theta: f32, gamma: f32, theta_s: f32, t: f32) -> f32 {
    perez_channel(
        theta,
        gamma,
        theta_s,
        PerezCoeff {
            a: PEREZ_Y_A0 * t + PEREZ_Y_A1,
            b: PEREZ_Y_B0 * t + PEREZ_Y_B1,
            c: PEREZ_Y_C0 * t + PEREZ_Y_C1,
            d: PEREZ_Y_D0 * t + PEREZ_Y_D1,
            e: PEREZ_Y_E0 * t + PEREZ_Y_E1,
        },
        zenith_y(theta_s, t),
    )
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
#[inline(always)]
fn perez_x(theta: f32, gamma: f32, theta_s: f32, t: f32) -> f32 {
    perez_channel(
        theta,
        gamma,
        theta_s,
        PerezCoeff {
            a: PEREZ_X_A0 * t + PEREZ_X_A1,
            b: PEREZ_X_B0 * t + PEREZ_X_B1,
            c: PEREZ_X_C0 * t + PEREZ_X_C1,
            d: PEREZ_X_D0 * t + PEREZ_X_D1,
            e: PEREZ_X_E0 * t + PEREZ_X_E1,
        },
        zenith_x(theta_s, t),
    )
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
#[inline(always)]
fn perez_yc(theta: f32, gamma: f32, theta_s: f32, t: f32) -> f32 {
    perez_channel(
        theta,
        gamma,
        theta_s,
        PerezCoeff {
            a: PEREZ_YC_A0 * t + PEREZ_YC_A1,
            b: PEREZ_YC_B0 * t + PEREZ_YC_B1,
            c: PEREZ_YC_C0 * t + PEREZ_YC_C1,
            d: PEREZ_YC_D0 * t + PEREZ_YC_D1,
            e: PEREZ_YC_E0 * t + PEREZ_YC_E1,
        },
        zenith_yc(theta_s, t),
    )
}

#[inline(always)]
fn perez_channel(theta: f32, gamma: f32, theta_s: f32, coeff: PerezCoeff, zenith: f32) -> f32 {
    let num = perez(theta, gamma, &coeff);
    let den = perez(0.0, theta_s, &coeff).max(PEREZ_EPS);
    zenith * num / den
}

#[inline(always)]
fn perez(theta: f32, gamma: f32, c: &PerezCoeff) -> f32 {
    let cos_theta = cos(theta).max(PEREZ_EPS);
    let cos_gamma = cos(gamma);
    (1.0 + c.a * exp(c.b / cos_theta))
        * (1.0 + c.c * exp(c.d * gamma) + c.e * cos_gamma * cos_gamma)
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
#[inline(always)]
fn zenith_y(theta_s: f32, t: f32) -> f32 {
    let chi = (FOUR_NINTHS - t / ZENITH_T_DIV) * (PI - 2.0 * theta_s);
    ((ZENITH_Y_T * t + ZENITH_Y_BIAS) * tan(chi) + ZENITH_Y_LIN * t + ZENITH_Y_ADD).max(0.0)
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
#[inline(always)]
fn zenith_x(theta_s: f32, t: f32) -> f32 {
    chroma(
        theta_s,
        t,
        ZenithChroma {
            t2_0: ZENITH_X_T2_0,
            t2_1: ZENITH_X_T2_1,
            t2_2: ZENITH_X_T2_2,
            t1_0: ZENITH_X_T1_0,
            t1_1: ZENITH_X_T1_1,
            t1_2: ZENITH_X_T1_2,
            t1_3: ZENITH_X_T1_3,
            t0_0: ZENITH_X_T0_0,
            t0_1: ZENITH_X_T0_1,
            t0_2: ZENITH_X_T0_2,
            t0_3: ZENITH_X_T0_3,
        },
    )
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
#[inline(always)]
fn zenith_yc(theta_s: f32, t: f32) -> f32 {
    chroma(
        theta_s,
        t,
        ZenithChroma {
            t2_0: ZENITH_YC_T2_0,
            t2_1: ZENITH_YC_T2_1,
            t2_2: ZENITH_YC_T2_2,
            t1_0: ZENITH_YC_T1_0,
            t1_1: ZENITH_YC_T1_1,
            t1_2: ZENITH_YC_T1_2,
            t1_3: ZENITH_YC_T1_3,
            t0_0: ZENITH_YC_T0_0,
            t0_1: ZENITH_YC_T0_1,
            t0_2: ZENITH_YC_T0_2,
            t0_3: ZENITH_YC_T0_3,
        },
    )
}

// qual:allow(test_quality, untested) reason: "llvm2gpu Preetham; GPU procedural tests compare zenith and ground"
#[inline(always)]
fn chroma(theta: f32, t: f32, c: ZenithChroma) -> f32 {
    let t2 = t * t;
    let th2 = theta * theta;
    let th3 = th2 * theta;
    (c.t2_0 * th3 + c.t2_1 * th2 + c.t2_2 * theta) * t2
        + (c.t1_0 * th3 + c.t1_1 * th2 + c.t1_2 * theta + c.t1_3) * t
        + (c.t0_0 * th3 + c.t0_1 * th2 + c.t0_2 * theta + c.t0_3)
}

#[inline(always)]
fn xy_y_to_rgb(x: f32, y: f32, big_y: f32) -> Vec3 {
    if abs(y) < PEREZ_EPS {
        return Vec3::new(0.0, 0.0, 0.0);
    }
    let yy = big_y.max(0.0);
    let big_x = x * yy / y;
    let big_z = (1.0 - x - y) * yy / y;
    Vec3::new(
        (XYZ_RX * big_x + XYZ_RY * yy + XYZ_RZ * big_z).max(0.0),
        (XYZ_GX * big_x + XYZ_GY * yy + XYZ_GZ * big_z).max(0.0),
        (XYZ_BX * big_x + XYZ_BY * yy + XYZ_BZ * big_z).max(0.0),
    )
}
