//! CPU mirror of the cluster heat debug ramp (#306).
//!
//! Test-only, like the assignment reference in [`super::cpu`]: the shader
//! side lives in `ornis-gpu-openpbr` (`layers::cluster_heat_color`), and
//! the pin test below keeps the two copies bit-identical so the GPU probe
//! can trust this one as its expected colour.

/// Lights in one cluster at which the ramp saturates (red).
pub(crate) const HEAT_FULL: f32 = 8.0;

/// Segments between the four ramp stops.
const HEAT_SEGMENTS: f32 = 3.0;

/// One linear RGB stop of the ramp.
type Rgb = [f32; 3];

/// Blue, the zero-light stop.
const STOP_BLUE: Rgb = [0.0, 0.0, 1.0];
/// Green, the first third.
const STOP_GREEN: Rgb = [0.0, 1.0, 0.0];
/// Yellow, the second third.
const STOP_YELLOW: Rgb = [1.0, 1.0, 0.0];
/// Red, the saturated end.
const STOP_RED: Rgb = [1.0, 0.0, 0.0];

/// `mix(a, b, t)` lane by lane, spelled exactly like
/// [`ornis_gpu_shader::mix`]: `a + (b - a) * t`.
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Cluster-occupancy heat colour: `clamp(count / HEAT_FULL, 0, 1)`
/// through the fixed four-stop ramp blue → green → yellow → red.
pub(crate) fn cluster_heat_color(count: u32) -> Rgb {
    let heat = (count as f32 / HEAT_FULL).clamp(0.0, 1.0);
    let at = heat * HEAT_SEGMENTS;
    let to_green = at.min(1.0);
    let to_yellow = (at - 1.0).clamp(0.0, 1.0);
    let to_red = (at - 2.0).clamp(0.0, 1.0);
    let color = mix(STOP_BLUE, STOP_GREEN, to_green);
    let color = mix(color, STOP_YELLOW, to_yellow);
    mix(color, STOP_RED, to_red)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mirror cannot drift from the shader: same stops, same arithmetic
    /// order, same bits.
    #[test]
    fn the_cpu_ramp_matches_the_shader_bit_for_bit() {
        for count in 0..=64u32 {
            let cpu = cluster_heat_color(count);
            let gpu = ornis_gpu_openpbr::layers::cluster_heat_color(count);
            assert_eq!(cpu[0].to_bits(), gpu.x.to_bits(), "red at {count}");
            assert_eq!(cpu[1].to_bits(), gpu.y.to_bits(), "green at {count}");
            assert_eq!(cpu[2].to_bits(), gpu.z.to_bits(), "blue at {count}");
        }
    }

    #[test]
    fn the_ramp_hits_blue_and_red_at_its_ends() {
        assert_eq!(cluster_heat_color(0), STOP_BLUE);
        assert_eq!(cluster_heat_color(8), STOP_RED);
        assert_eq!(cluster_heat_color(u32::MAX), STOP_RED);
        // Halfway between green and yellow is the 4-light colour.
        assert_eq!(cluster_heat_color(4), [0.5, 1.0, 0.0]);
    }
}
