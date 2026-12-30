//! Curl noise for the turbulence force field.
//!
//! A vector potential is built from three hash-lattice 3D Perlin noises
//! (`channel 0..3`), each returned with its analytic gradient. The
//! turbulence acceleration is the curl of that potential, so its divergence
//! is zero by construction (up to floating-point roundoff). The lattice hash
//! is a pure integer mix of the lattice coordinates instead of a small
//! repeating permutation table, so the field has no short period along the
//! axes.

// qual:allow(srp, max_independent_clusters=3) reason: "one curl-noise field: the gradient-noise primitives, the potential/curl pair and the octave sum are one mirror of the kernel; the call graph sees the nested helpers separately"
use ornis_gpu_abi::particles::MAX_TURBULENCE_OCTAVES;
use ornis_gpu_abi::particles::MIN_TURBULENCE_OCTAVES;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::floor;

/// Mixing constants of the three lattice axes and of the potential channel.
const LATTICE_X: u32 = 0x9E37_79B1;
const LATTICE_Y: u32 = 0x85EB_CA77;
const LATTICE_Z: u32 = 0xC2B2_AE3D;
const CHANNEL: u32 = 0x27D4_EB2F;

/// Extra seed so the noise is not the spawn hash of the zero vector.
const NOISE_SEED: u32 = 0x6A09_E667;

/// Scale of the diagonal gradient components: `(0, ±1, ±1)` becomes unit
/// length, which keeps the noise value and gradient bounded.
const DIAGONAL: f32 = 0.707_106_77;

/// Output scale mapping the unit-potential curl into the field strength
/// budget (`|lane| <= strength`).
pub(crate) const CURL_SCALE: f32 = 0.25;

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

/// Quintic fade `6t^5 - 15t^4 + 10t^3` and its derivative
/// `30t^2 (1 - t)^2`.
#[inline(always)]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * FADE_QUINTIC - FADE_QUARTIC) + FADE_CUBIC)
}

/// Derivative of [`fade`] at `t`.
#[inline(always)]
fn fade_derivative(t: f32) -> f32 {
    let one_minus = 1.0 - t;
    FADE_DERIVATIVE * t * t * one_minus * one_minus
}

/// Hash of lattice point `(x, y, z)` for one potential `channel`.
#[inline(always)]
fn lattice_hash(x: i32, y: i32, z: i32, channel: u32) -> u32 {
    let mixed = (x as u32).wrapping_mul(LATTICE_X)
        ^ (y as u32).wrapping_mul(LATTICE_Y)
        ^ (z as u32).wrapping_mul(LATTICE_Z)
        ^ channel.wrapping_mul(CHANNEL)
        ^ NOISE_SEED;
    crate::rng::hash_u32(mixed)
}

/// Number of axes a gradient can have its zero lane on.
const GRADIENT_AXES: u32 = 3;

/// Axis (`0`, `1` or `2`) whose lane the gradient of `hash` zeroes.
///
/// The remainder of the hash above its three sign bits by three. The two
/// bits at [`GRADIENT_AXIS_SHIFT`] alone would be skewed: their value `3`
/// would repeat one axis, so that axis came up twice as often.
#[inline(always)]
fn gradient_axis(hash: u32) -> u32 {
    (hash >> GRADIENT_AXIS_SHIFT) % GRADIENT_AXES
}

/// Unit gradient of hash `hash`: one zero lane and two diagonal `±1/√2`
/// lanes (twelve directions, one per zero lane and sign pair, picked uniformly).
#[inline(always)]
fn gradient(hash: u32) -> Vec3 {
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

/// 3D gradient noise at `(x, y, z)` for one `channel`, plus its partial
/// derivatives `(value, d/dx, d/dy, d/dz)`.
#[inline(always)]
fn noise_with_gradient(x: f32, y: f32, z: f32, channel: u32, z_cell: u32) -> (f32, f32, f32, f32) {
    let x0 = floor(x) as i32;
    let y0 = floor(y) as i32;
    let z0 = floor(z) as i32;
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

/// Vector potential `(N0, N1, N2)` and its curl `∇ × (N0, N1, N2)` at
/// `(x, y, z)`.
///
/// Each `Nk` is the gradient noise of channel `k` at the same point, so the
/// curl is the exact derivative field of that potential: its divergence is
/// analytically zero.
#[inline(always)]
fn potential_and_curl(x: f32, y: f32, z: f32, z_cell: u32) -> (Vec3, Vec3) {
    let (n0, _, n0_dy, n0_dz) = noise_with_gradient(x, y, z, 0, z_cell);
    let (n1, n1_dx, _, n1_dz) = noise_with_gradient(x, y, z, 1, z_cell);
    let (n2, n2_dx, n2_dy, _) = noise_with_gradient(x, y, z, 2, z_cell);
    let potential = Vec3::new(n0, n1, n2);
    let curl = Vec3::new(n2_dy - n1_dz, n0_dz - n2_dx, n1_dx - n0_dy);
    (potential, curl)
}

/// Fractal curl noise at `offset`, damped by distance so the field is local
/// (`1 / (1 + d²·frequency²)`).
///
/// The falloff multiplies the vector potential *before* the curl, so the
/// acceleration stays the curl of a potential (and therefore divergence-free)
/// instead of a damped curl with a nonzero divergence from the falloff
/// gradient. `octaves` layers double the frequency and halve the amplitude
/// each step, normalized by their weight sum so `strength` remains the
/// amplitude budget. `evolution` scrolls the potential along its z axis by
/// `evolution · time`; `time` is the simulation time in seconds (the sum of
/// the frame steps recorded so far), so the whole field evolves as the
/// simulation advances and every particle sees the same field at one instant.
///
/// The host splits that shift into whole lattice cells `z_cell` and the
/// fractional part `fraction` in `0..1`, because the noise is not periodic
/// in time. Whole cells move only the lattice index, so when the fractional
/// part crosses from `1` back to `0` the next cell is selected and the field
/// stays continuous, while neither part loses f32 precision after a long run.
#[inline(always)]
// qual:allow(srp, max_parameters=6) reason: "one parameter per field uniform lane plus the two parts of the evolution shift"
pub(crate) fn turbulence(
    offset: Vec3,
    strength: f32,
    frequency: f32,
    octaves: u32,
    fraction: f32,
    z_cell: u32,
) -> Vec3 {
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
    let mut amplitude = 1.0;
    let mut index = 0u32;
    while index < count {
        let (potential, c) = potential_and_curl(
            offset.x * frequency_octave,
            offset.y * frequency_octave,
            offset.z * frequency_octave + fraction,
            z_cell,
        );
        let potential_weight = amplitude / frequency_octave;
        potential_x += potential.x * potential_weight;
        potential_y += potential.y * potential_weight;
        potential_z += potential.z * potential_weight;
        curl_x += c.x * amplitude;
        curl_y += c.y * amplitude;
        curl_z += c.z * amplitude;
        weight_sum += amplitude;
        amplitude *= OCTAVE_GAIN;
        frequency_octave *= 2.0;
        index += 1;
    }
    // curl(falloff · potential) = falloff · curl(potential)
    //                             + ∇falloff × potential
    let cross_x = envelope_scale * (offset.y * potential_z - offset.z * potential_y);
    let cross_y = envelope_scale * (offset.z * potential_x - offset.x * potential_z);
    let cross_z = envelope_scale * (offset.x * potential_y - offset.y * potential_x);
    let falloff_scaled = falloff * CURL_SCALE;
    let scale = strength / weight_sum;
    Vec3::new(
        (falloff_scaled * curl_x + cross_x) * scale,
        (falloff_scaled * curl_y + cross_y) * scale,
        (falloff_scaled * curl_z + cross_z) * scale,
    )
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::DIAGONAL;
    use super::gradient;
    use super::lattice_hash;

    /// Lattice points per axis of the distribution sample.
    const SIDE: i32 = 58;
    /// Largest relative deviation of one direction's share from `1/12`.
    const MAX_SHARE_DEVIATION: f64 = 0.05;

    /// Index `0..12` of a gradient: the zero lane times four plus the two
    /// sign bits of the other lanes.
    fn direction_index(g: super::Vec3) -> usize {
        let zero = if g.x == 0.0 {
            0
        } else if g.y == 0.0 {
            1
        } else {
            2
        };
        let lanes = [g.x, g.y, g.z];
        let mut signs = 0usize;
        let mut seen = 0usize;
        for (lane, value) in lanes.iter().enumerate() {
            if lane == zero {
                continue;
            }
            if *value == DIAGONAL {
                signs |= 1 << seen;
            }
            seen += 1;
        }
        zero * 4 + signs
    }

    #[test]
    fn gradient_directions_are_evenly_distributed() {
        let mut counts = [0u64; 12];
        let mut total = 0u64;
        for channel in 0..3u32 {
            for z in 0..SIDE {
                for y in 0..SIDE {
                    for x in 0..SIDE {
                        let index = direction_index(gradient(lattice_hash(x, y, z, channel)));
                        counts[index] += 1;
                        total += 1;
                    }
                }
            }
        }
        let expected = total as f64 / 12.0;
        let worst = counts
            .iter()
            .map(|count| (*count as f64 / expected - 1.0).abs())
            .fold(0.0_f64, f64::max);
        let mut shares = [0.0f64; 12];
        for (share, count) in shares.iter_mut().zip(counts.iter()) {
            *share = *count as f64 / total as f64;
        }
        std::println!("kernel gradient shares: {shares:?}, worst deviation {worst}");
        assert!(
            worst < MAX_SHARE_DEVIATION,
            "gradient directions are skewed: {shares:?}"
        );
    }
}
