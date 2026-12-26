//! CPU Preetham / Perez sky model used by the procedural environment.
//!
//! Coefficients are the 1999 Preetham tables. The GPU bake kernel carries
//! the same numbers so a host sample and a baked cube stay aligned.

pub(crate) fn preetham_rgb(dir: glam::Vec3, sun: glam::Vec3, turbidity: f32) -> [f32; 3] {
    let d = dir.normalize_or_zero();
    if d.y < HORIZON_EPS {
        return ground_rgb(turbidity);
    }
    let s = sun.normalize_or_zero();
    let theta = d.y.clamp(-1.0, 1.0).acos();
    let theta_s = s.y.clamp(-1.0, 1.0).acos();
    let gamma = d.dot(s).clamp(-1.0, 1.0).acos();
    let xy_y = preetham_xyy(theta, gamma, theta_s, turbidity);
    xy_y_to_rgb(xy_y)
}

fn ground_rgb(turbidity: f32) -> [f32; 3] {
    let shade = GROUND_BASE / turbidity.max(MIN_TURBIDITY);
    [shade, shade, shade]
}

fn preetham_xyy(theta: f32, gamma: f32, theta_s: f32, turbidity: f32) -> [f32; 3] {
    let y = perez_channel(theta, gamma, theta_s, turbidity, PEREZ_Y);
    let x = perez_channel(theta, gamma, theta_s, turbidity, PEREZ_X);
    let yc = perez_channel(theta, gamma, theta_s, turbidity, PEREZ_YC);
    [x, yc, y]
}

fn perez_channel(theta: f32, gamma: f32, theta_s: f32, turbidity: f32, table: PerezTable) -> f32 {
    let coeff = perez_coeff(turbidity, table);
    let zenith = zenith_value(theta_s, turbidity, table);
    let num = perez(theta, gamma, coeff);
    let den = perez(0.0, theta_s, coeff).max(PEREZ_EPS);
    zenith * num / den
}

#[derive(Clone, Copy)]
struct PerezTable {
    a: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
    d: [f32; 2],
    e: [f32; 2],
}

#[derive(Clone, Copy)]
struct PerezCoeff {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
}

fn perez_coeff(turbidity: f32, table: PerezTable) -> PerezCoeff {
    PerezCoeff {
        a: table.a[0] * turbidity + table.a[1],
        b: table.b[0] * turbidity + table.b[1],
        c: table.c[0] * turbidity + table.c[1],
        d: table.d[0] * turbidity + table.d[1],
        e: table.e[0] * turbidity + table.e[1],
    }
}

fn perez(theta: f32, gamma: f32, c: PerezCoeff) -> f32 {
    let cos_theta = theta.cos().max(PEREZ_EPS);
    let cos_gamma = gamma.cos();
    (1.0 + c.a * (c.b / cos_theta).exp())
        * (1.0 + c.c * (c.d * gamma).exp() + c.e * cos_gamma * cos_gamma)
}

fn zenith_value(theta_s: f32, turbidity: f32, table: PerezTable) -> f32 {
    if is_luminance_table(table) {
        zenith_luminance(theta_s, turbidity)
    } else if is_x_table(table) {
        zenith_chroma(theta_s, turbidity, ZENITH_X)
    } else {
        zenith_chroma(theta_s, turbidity, ZENITH_YC)
    }
}

fn is_luminance_table(table: PerezTable) -> bool {
    (table.a[0] - PEREZ_Y.a[0]).abs() < ZENITH_MATCH
}

fn is_x_table(table: PerezTable) -> bool {
    (table.a[0] - PEREZ_X.a[0]).abs() < ZENITH_MATCH
}

fn zenith_luminance(theta_s: f32, turbidity: f32) -> f32 {
    let chi = (FOUR_NINTHS - turbidity / ZENITH_T_DIV) * (PI - 2.0 * theta_s);
    let tan_chi = chi.tan();
    ((ZENITH_Y_T * turbidity + ZENITH_Y_BIAS) * tan_chi + ZENITH_Y_LIN * turbidity + ZENITH_Y_ADD)
        .max(0.0)
}

fn zenith_chroma(theta_s: f32, turbidity: f32, coeff: ZenithChroma) -> f32 {
    let t2 = turbidity * turbidity;
    let th2 = theta_s * theta_s;
    let th3 = th2 * theta_s;
    poly3(coeff.t2, th3, th2, theta_s) * t2
        + poly3(coeff.t1, th3, th2, theta_s) * turbidity
        + poly3(coeff.t0, th3, th2, theta_s)
}

fn poly3(c: [f32; 4], th3: f32, th2: f32, theta: f32) -> f32 {
    c[0] * th3 + c[1] * th2 + c[2] * theta + c[3]
}

fn xy_y_to_rgb(xy_y: [f32; 3]) -> [f32; 3] {
    let x = xy_y[0];
    let y = xy_y[1];
    let big_y = xy_y[2].max(0.0);
    if y.abs() < PEREZ_EPS {
        return [0.0, 0.0, 0.0];
    }
    let big_x = x * big_y / y;
    let big_z = (1.0 - x - y) * big_y / y;
    xyz_to_rgb(big_x, big_y, big_z)
}

fn xyz_to_rgb(x: f32, y: f32, z: f32) -> [f32; 3] {
    [
        (XYZ_R[0] * x + XYZ_R[1] * y + XYZ_R[2] * z).max(0.0),
        (XYZ_G[0] * x + XYZ_G[1] * y + XYZ_G[2] * z).max(0.0),
        (XYZ_B[0] * x + XYZ_B[1] * y + XYZ_B[2] * z).max(0.0),
    ]
}

const PI: f32 = std::f32::consts::PI;
const MIN_TURBIDITY: f32 = 1.0;
const HORIZON_EPS: f32 = 0.0;
const GROUND_BASE: f32 = 0.04;
const PEREZ_EPS: f32 = 1.0e-4;
const FOUR_NINTHS: f32 = 4.0 / 9.0;
const ZENITH_T_DIV: f32 = 120.0;
const ZENITH_MATCH: f32 = 1.0e-5;

const PEREZ_Y: PerezTable = PerezTable {
    a: [0.1787, -1.4630],
    b: [-0.3554, 0.4275],
    c: [-0.0227, 5.3251],
    d: [0.1206, -2.5771],
    e: [-0.0670, 0.3703],
};
const PEREZ_X: PerezTable = PerezTable {
    a: [-0.0193, -0.2592],
    b: [-0.0665, 0.0008],
    c: [-0.0004, 0.2125],
    d: [-0.0641, -0.8989],
    e: [-0.0033, 0.0452],
};
const PEREZ_YC: PerezTable = PerezTable {
    a: [-0.0167, -0.2608],
    b: [-0.0950, 0.0092],
    c: [-0.0079, 0.2102],
    d: [-0.0441, -1.6537],
    e: [-0.0109, 0.0529],
};

/// Preetham zenith luminance: `(4.0453 T − 4.9710) tan χ − 0.2155 T + 2.4192`.
const ZENITH_Y_T: f32 = 4.0453;
/// See [`ZENITH_Y_T`].
const ZENITH_Y_BIAS: f32 = -4.9710;
/// See [`ZENITH_Y_T`].
const ZENITH_Y_LIN: f32 = -0.2155;
/// See [`ZENITH_Y_T`].
const ZENITH_Y_ADD: f32 = 2.4192;

#[derive(Clone, Copy)]
struct ZenithChroma {
    t2: [f32; 4],
    t1: [f32; 4],
    t0: [f32; 4],
}

/// Preetham zenith x chromaticity, cubic in θs.
const ZENITH_X: ZenithChroma = ZenithChroma {
    t2: [0.00166, -0.00375, 0.00209, 0.0],
    t1: [-0.02903, 0.06377, -0.03202, 0.00394],
    t0: [0.11693, -0.21196, 0.06052, 0.25886],
};
/// Preetham zenith y chromaticity, cubic in θs.
const ZENITH_YC: ZenithChroma = ZenithChroma {
    t2: [0.00275, -0.00610, 0.00317, 0.0],
    t1: [-0.04214, 0.08970, -0.04153, 0.00516],
    t0: [0.15346, -0.26756, 0.06670, 0.26688],
};

const XYZ_R: [f32; 3] = [3.2406, -1.5372, -0.4986];
const XYZ_G: [f32; 3] = [-0.9689, 1.8758, 0.0415];
const XYZ_B: [f32; 3] = [0.0557, -0.2040, 1.0570];
