// qual:allow(srp, max_independent_clusters=3) reason: "one curl-noise field: the gradient-noise primitives, the hash finalizer, the potential/curl pair and the octave sum are one mirror of the kernel; the call graph sees the nested helpers separately"
//! CPU reference of the curl-noise turbulence field.
//!
//! This mirrors the shader kernel's hash-lattice gradient noise and its
//! analytic curl without sharing the implementation, so the GPU parity gate
//! compares two independent pieces of math. The parity test runs the same
//! frame sequence on the GPU and through [`crate::reference`].

use glam::Vec3;
use ornis_gpu_abi::particles::HASH_MUL_A;
use ornis_gpu_abi::particles::HASH_MUL_B;
use ornis_gpu_abi::particles::HASH_SHIFT_A;
use ornis_gpu_abi::particles::HASH_SHIFT_B;
use ornis_gpu_abi::particles::HASH_SHIFT_C;
use ornis_gpu_abi::particles::MAX_TURBULENCE_OCTAVES;
use ornis_gpu_abi::particles::MIN_TURBULENCE_OCTAVES;

const LATTICE_X: u32 = 0x9E37_79B1;
const LATTICE_Y: u32 = 0x85EB_CA77;
const LATTICE_Z: u32 = 0xC2B2_AE3D;
const CHANNEL: u32 = 0x27D4_EB2F;
const NOISE_SEED: u32 = 0x6A09_E667;
pub(crate) const DIAGONAL: f32 = 0.707_106_77;
/// Same output scale as the kernel's `CURL_SCALE`.
const CURL_SCALE: f32 = 0.25;

/// Coefficients of the quintic fade `6t^5 - 15t^4 + 10t^3`.
const FADE_QUINTIC: f32 = 6.0;
const FADE_QUARTIC: f32 = 15.0;
const FADE_CUBIC: f32 = 10.0;
/// Coefficient of the fade derivative `30t^2 (1 - t)^2`.
const FADE_DERIVATIVE: f32 = 30.0;

/// Bit layout of a gradient hash: the three lowest bits (0, 1 and 2) give
/// the signs; the bits above them select the zero lane as (hash >> 3) % 3.
const GRADIENT_Z_BIT: u32 = 4;
const GRADIENT_AXIS_SHIFT: u32 = 3;

/// Number of lattice corners of one 3D gradient-noise cell.
const CORNER_COUNT: u32 = 8;

/// Slope of the `1 / (1 + d²·f²)` falloff gradient.
const FALLOFF_SLOPE: f32 = -2.0;
/// Amplitude ratio from one octave to the next.
const OCTAVE_GAIN: f32 = 0.5;

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * FADE_QUINTIC - FADE_QUARTIC) + FADE_CUBIC)
}

fn fade_derivative(t: f32) -> f32 {
    let one_minus = 1.0 - t;
    FADE_DERIVATIVE * t * t * one_minus * one_minus
}

pub(crate) fn lattice_hash(x: i32, y: i32, z: i32, channel: u32) -> u32 {
    let mixed = (x as u32).wrapping_mul(LATTICE_X)
        ^ (y as u32).wrapping_mul(LATTICE_Y)
        ^ (z as u32).wrapping_mul(LATTICE_Z)
        ^ channel.wrapping_mul(CHANNEL)
        ^ NOISE_SEED;
    rng_hash_u32(mixed)
}

// qual:allow(dry, duplicate) reason: "the host mirror keeps its own hash finalizer so the GPU parity gate does not share the code it checks"
fn rng_hash_u32(value: u32) -> u32 {
    let mut x = value;
    x ^= x >> HASH_SHIFT_A;
    x = x.wrapping_mul(HASH_MUL_A);
    x ^= x >> HASH_SHIFT_B;
    x = x.wrapping_mul(HASH_MUL_B);
    x ^= x >> HASH_SHIFT_C;
    x
}

/// Number of axes a gradient can have its zero lane on.
const GRADIENT_AXES: u32 = 3;

/// Axis (`0`, `1` or `2`) whose lane the gradient of `hash` zeroes,
/// mirroring the kernel's `gradient_axis`: the remainder of the hash above
/// its three sign bits by three.
fn gradient_axis(hash: u32) -> u32 {
    (hash >> GRADIENT_AXIS_SHIFT) % GRADIENT_AXES
}

// qual:allow(dry, duplicate) reason: "the host mirror keeps its own gradient so the GPU parity gate compares independent implementations"
// qual:allow(dry, fragment) reason: "the host mirror keeps its own gradient so the GPU parity gate compares independent implementations"
pub(crate) fn gradient(hash: u32) -> Vec3 {
    let sx = if hash & 1 != 0 { DIAGONAL } else { -DIAGONAL };
    let sy = if hash & 2 != 0 { DIAGONAL } else { -DIAGONAL };
    let sz = if hash & GRADIENT_Z_BIT != 0 {
        DIAGONAL
    } else {
        -DIAGONAL
    };
    let axis = gradient_axis(hash);
    // Zero masks chosen by `if` on one comparison each. Matching on the
    // axis itself turns into a switch whose default is `unreachable` (the
    // axis is known to be `0..3`), and `bool as f32` into `uitofp i1`;
    // the shader lowering accepts neither.
    let gx = sx * if axis == 0 { 0.0 } else { 1.0 };
    let gy = sy * if axis == 1 { 0.0 } else { 1.0 };
    let gz = sz * if axis == GRADIENT_AXES - 1 { 0.0 } else { 1.0 };
    Vec3::new(gx, gy, gz)
}

// qual:allow(dry, duplicate) reason: "the host mirror keeps its own gradient noise so the GPU parity gate compares independent implementations"
fn noise_with_gradient(x: f32, y: f32, z: f32, channel: u32, z_cell: u32) -> (f32, f32, f32, f32) {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let z0 = z.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let fz = z - z0 as f32;
    let ux = fade(fx);
    let uy = fade(fy);
    let uz = fade(fz);
    let dux = fade_derivative(fx);
    let duy = fade_derivative(fy);
    let duz = fade_derivative(fz);
    let mut value = 0.0;
    let mut der_x = 0.0;
    let mut der_y = 0.0;
    // qual:allow(dry, fragment) reason: "the host mirror keeps its own gradient noise so the GPU parity gate compares independent implementations"
    let mut der_z = 0.0;
    let mut corner = 0u32;
    while corner < CORNER_COUNT {
        let dx = (corner & 1) as i32;
        let dy = ((corner >> 1) & 1) as i32;
        let dz = ((corner >> 2) & 1) as i32;
        let wx = if dx == 0 { 1.0 - ux } else { ux };
        let wy = if dy == 0 { 1.0 - uy } else { uy };
        let wz = if dz == 0 { 1.0 - uz } else { uz };
        let dwx = if dx == 0 { -dux } else { dux };
        let dwy = if dy == 0 { -duy } else { duy };
        let dwz = if dz == 0 { -duz } else { duz };
        let g = gradient(lattice_hash(
            x0 + dx,
            y0 + dy,
            (z0 + dz).wrapping_add(z_cell as i32),
            channel,
        ));
        let rx = fx - dx as f32;
        let ry = fy - dy as f32;
        let rz = fz - dz as f32;
        let project = g.x * rx + g.y * ry + g.z * rz;
        let weight = wx * wy * wz;
        value += weight * project;
        der_x += dwx * wy * wz * project + weight * g.x;
        der_y += wx * dwy * wz * project + weight * g.y;
        der_z += wx * wy * dwz * project + weight * g.z;
        corner += 1;
    }
    (value, der_x, der_y, der_z)
}

// qual:allow(dry, duplicate) reason: "the host mirror keeps its own potential/curl pair so the GPU parity gate compares independent implementations"
// qual:allow(dry, fragment) reason: "the host mirror keeps its own potential/curl pair so the GPU parity gate compares independent implementations"
fn potential_and_curl(x: f32, y: f32, z: f32, z_cell: u32) -> (Vec3, Vec3) {
    let (n0, _, n0_dy, n0_dz) = noise_with_gradient(x, y, z, 0, z_cell);
    let (n1, n1_dx, _, n1_dz) = noise_with_gradient(x, y, z, 1, z_cell);
    let (n2, n2_dx, n2_dy, _) = noise_with_gradient(x, y, z, 2, z_cell);
    let potential = Vec3::new(n0, n1, n2);
    let curl = Vec3::new(n2_dy - n1_dz, n0_dz - n2_dx, n1_dx - n0_dy);
    (potential, curl)
}

/// Fractal curl noise at `offset`, mirroring the kernel's `turbulence`.
///
/// `fraction` and `z_cell` are the split evolution shift: the host adds whole
/// lattice cells to the integer index and only the fraction to the float
/// coordinate, so the non-periodic field stays continuous and precise after
/// long runs.
// qual:allow(dry, duplicate) reason: "the host mirror keeps its own octave sum so the GPU parity gate compares independent implementations"
// qual:allow(srp, max_parameters=6) reason: "one parameter per field uniform lane plus the two parts of the evolution shift"
pub(crate) fn turbulence(
    offset: Vec3,
    strength: f32,
    frequency: f32,
    octaves: u32,
    fraction: f32,
    z_cell: u32,
) -> Vec3 {
    // qual:allow(dry, fragment) reason: "the host mirror keeps its own falloff and octave sum so the GPU parity gate compares independent implementations"
    let distance2 = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
    let f2 = frequency * frequency;
    let denominator = 1.0 + distance2 * f2;
    let falloff = 1.0 / denominator;
    let envelope_scale = FALLOFF_SLOPE * f2 / (denominator * denominator) * CURL_SCALE;
    let count = octaves.clamp(MIN_TURBULENCE_OCTAVES, MAX_TURBULENCE_OCTAVES);
    let mut potential_x = 0.0;
    let mut potential_y = 0.0;
    let mut potential_z = 0.0;
    let mut curl_x = 0.0;
    let mut curl_y = 0.0;
    let mut curl_z = 0.0;
    let mut weight_sum = 0.0;
    let mut frequency_octave = frequency;
    // qual:allow(dry, fragment) reason: "the host mirror keeps its own octave sum so the GPU parity gate compares independent implementations"
    let mut amplitude = 1.0;
    let mut index = 0u32;
    while index < count {
        let (potential, curl) = potential_and_curl(
            offset.x * frequency_octave,
            offset.y * frequency_octave,
            offset.z * frequency_octave + fraction,
            z_cell,
        );
        let potential_weight = amplitude / frequency_octave;
        potential_x += potential.x * potential_weight;
        potential_y += potential.y * potential_weight;
        potential_z += potential.z * potential_weight;
        curl_x += curl.x * amplitude;
        curl_y += curl.y * amplitude;
        curl_z += curl.z * amplitude;
        weight_sum += amplitude;
        amplitude *= OCTAVE_GAIN;
        frequency_octave *= 2.0;
        index += 1;
    }
    let cross_x = envelope_scale * (offset.y * potential_z - offset.z * potential_y);
    let cross_y = envelope_scale * (offset.z * potential_x - offset.x * potential_z);
    let cross_z = envelope_scale * (offset.x * potential_y - offset.y * potential_x);
    // qual:allow(dry, fragment) reason: "the host mirror keeps its own envelope cross product so the GPU parity gate compares independent implementations"
    let falloff_scaled = falloff * CURL_SCALE;
    let scale = strength / weight_sum;
    Vec3::new(
        (falloff_scaled * curl_x + cross_x) * scale,
        (falloff_scaled * curl_y + cross_y) * scale,
        (falloff_scaled * curl_z + cross_z) * scale,
    )
}
