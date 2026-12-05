//! Tangent-space normals: MikkTSpace tangents, glTF normal-map decode, and
//! occlusion.
//!
//! Tangents are generated when a mesh has no `TANGENT` attribute. The
//! bitangent is not stored: `w` is its sign, and the shader builds
//! `b = cross(n, t) * w`. A mirrored UV island gets `w = -1`.
//!
//! The generator accumulates Lengyel partial derivatives per triangle, then
//! Gram-Schmidt-orthogonalizes them against the shading normal. That is the
//! MikkTSpace result for a mesh whose vertices are already split on hard
//! edges — glTF's usual layout, and every primitive this engine builds. It
//! does not weld vertices the source kept apart.
//!
//! Occlusion darkens ambient and image-based light only. It is combined with
//! screen-space AO by a product: the two measures are different scales
//! (authored creases versus view-dependent cones), and `min` would drop the
//! authored map wherever screen-space AO is darker.

/// Vertices in one triangle.
const TRIANGLE: usize = 3;
/// Below this UV-area the triangle does not contribute a tangent.
const DEGENERATE_DET: f32 = 1e-8;
/// Below this squared length a vector is treated as zero.
const DEGENERATE_LEN2: f32 = 1e-12;
/// Encoded normal blue at or below this means a two-channel (BC5) map.
const TWO_CHANNEL_BLUE: f32 = 0.0;

/// Per-vertex tangents `[tx, ty, tz, w]` for one indexed triangle mesh.
///
/// `w` is `+1` when `cross(n, t)` agrees with the accumulated bitangent and
/// `-1` when the UV island is mirrored. A vertex no triangle covers, or a
/// mesh with mismatched attribute lengths, gets a unit tangent orthogonal to
/// its normal and `w = +1` (the untextured frame's handedness).
pub fn mikktspace_tangents(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> Vec<[f32; 4]> {
    let count = positions.len();
    if normals.len() != count || uvs.len() != count {
        return (0..count)
            .map(|index| {
                let normal = normals.get(index).copied().unwrap_or([0.0, 1.0, 0.0]);
                let tangent = orthogonal_to(normal);
                [tangent[0], tangent[1], tangent[2], 1.0]
            })
            .collect();
    }
    let mut tan1 = vec![[0.0f32; 3]; count];
    let mut tan2 = vec![[0.0f32; 3]; count];
    for tri in indices.chunks_exact(TRIANGLE) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= count || i1 >= count || i2 >= count {
            continue;
        }
        let (Some(sdir), Some(tdir)) = face_derivatives(
            [positions[i0], positions[i1], positions[i2]],
            [uvs[i0], uvs[i1], uvs[i2]],
        ) else {
            continue;
        };
        for index in [i0, i1, i2] {
            tan1[index] = add3(tan1[index], sdir);
            tan2[index] = add3(tan2[index], tdir);
        }
    }
    tan1.into_iter()
        .zip(tan2)
        .zip(normals)
        .map(|((tangent, bitangent), normal)| finish_tangent(*normal, tangent, bitangent))
        .collect()
}

/// Decode one normal-map texel into a tangent-space vector.
///
/// `texel` is linear `[0, 1]` (the hardware `unorm` sample). `normal_scale`
/// is glTF `normalScale`: it scales X and Y after the `2c - 1` decode, and a
/// scale of `0` leaves a flat `+Z` when the blue channel is present. A blue
/// channel of `0` is a two-channel map (BC5 / RG): Z is reconstructed as the
/// positive square root so the vector stays in the outward hemisphere.
pub fn decode_normal_map(texel: [f32; 3], normal_scale: f32) -> [f32; 3] {
    let x = (texel[0] * 2.0 - 1.0) * normal_scale;
    let y = (texel[1] * 2.0 - 1.0) * normal_scale;
    let z = if texel[2] <= TWO_CHANNEL_BLUE {
        (1.0 - x * x - y * y).max(0.0).sqrt()
    } else {
        texel[2] * 2.0 - 1.0
    };
    normalize3([x, y, z])
}

/// Rotate a tangent-space normal into the frame `(t, b, n)`.
///
/// `tangent` is `[tx, ty, tz, w]` from [`mikktspace_tangents`]. The bitangent
/// is `cross(n, t) * w`, so a mirrored island (`w = -1`) flips it. A
/// tangent-space `+Z` returns the geometric normal.
pub fn apply_tbn(normal: [f32; 3], tangent: [f32; 4], tangent_space: [f32; 3]) -> [f32; 3] {
    let n = normalize3(normal);
    let t = normalize3([tangent[0], tangent[1], tangent[2]]);
    let b = scale3(cross(n, t), tangent[3]);
    normalize3(add3(
        add3(scale3(t, tangent_space[0]), scale3(b, tangent_space[1])),
        scale3(n, tangent_space[2]),
    ))
}

/// glTF occlusion factor: `mix(1, texel.r, strength)`.
///
/// Strength `0` and a white texel are both exactly `1` (ambient unchanged).
pub fn occlusion_factor(texel_r: f32, strength: f32) -> f32 {
    1.0 + strength * (texel_r - 1.0)
}

/// Combine screen-space AO with the material occlusion map.
///
/// The product keeps both signals. `min` would discard the authored creases
/// wherever GTAO/SSAO is already darker, which is the common case in corners.
/// Neither term is applied to direct light.
pub fn combine_occlusion(screen_ao: f32, material_ao: f32) -> f32 {
    screen_ao * material_ao
}

/// Partial derivatives of one triangle, or `None` when the UV area vanishes.
fn face_derivatives(
    positions: [[f32; 3]; TRIANGLE],
    uvs: [[f32; 2]; TRIANGLE],
) -> (Option<[f32; 3]>, Option<[f32; 3]>) {
    let (p0, p1, p2) = (positions[0], positions[1], positions[2]);
    let (uv0, uv1, uv2) = (uvs[0], uvs[1], uvs[2]);
    let e1 = sub3(p1, p0);
    let e2 = sub3(p2, p0);
    let duv1 = [uv1[0] - uv0[0], uv1[1] - uv0[1]];
    let duv2 = [uv2[0] - uv0[0], uv2[1] - uv0[1]];
    let det = duv1[0] * duv2[1] - duv2[0] * duv1[1];
    if det.abs() <= DEGENERATE_DET {
        return (None, None);
    }
    let r = 1.0 / det;
    let sdir = scale3(sub3(scale3(e1, duv2[1]), scale3(e2, duv1[1])), r);
    let tdir = scale3(sub3(scale3(e2, duv1[0]), scale3(e1, duv2[0])), r);
    (Some(sdir), Some(tdir))
}

/// Gram-Schmidt tangent plus the bitangent sign.
fn finish_tangent(normal: [f32; 3], tangent: [f32; 3], bitangent: [f32; 3]) -> [f32; 4] {
    let n = normalize3(normal);
    let projected = sub3(tangent, scale3(n, dot3(n, tangent)));
    let t = if len2(projected) <= DEGENERATE_LEN2 {
        orthogonal_to(n)
    } else {
        normalize3(projected)
    };
    let w = if dot3(cross(n, t), bitangent) < 0.0 {
        -1.0
    } else {
        1.0
    };
    [t[0], t[1], t[2], w]
}

/// Any unit vector orthogonal to `normal` (`+X` when `normal` vanishes).
fn orthogonal_to(normal: [f32; 3]) -> [f32; 3] {
    if len2(normal) <= DEGENERATE_LEN2 {
        return [1.0, 0.0, 0.0];
    }
    let n = normalize3(normal);
    let axis = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() {
        [1.0, 0.0, 0.0]
    } else if n[1].abs() <= n[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    normalize3(cross(n, axis))
}

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(v: [f32; 3], s: f32) -> [f32; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn len2(v: [f32; 3]) -> f32 {
    dot3(v, v)
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let length2 = len2(v);
    if length2 <= DEGENERATE_LEN2 {
        [0.0, 0.0, 1.0]
    } else {
        scale3(v, 1.0 / length2.sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane(uvs: [[f32; 2]; 3]) -> Vec<[f32; 4]> {
        mikktspace_tangents(
            &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            &[[0.0, 0.0, 1.0]; 3],
            &uvs,
            &[0, 1, 2],
        )
    }

    fn assert_unit_orthogonal(normal: [f32; 3], tangent: [f32; 4]) {
        let n = normalize3(normal);
        let t = [tangent[0], tangent[1], tangent[2]];
        assert!((len2(t) - 1.0).abs() < 1e-5, "unit tangent {tangent:?}");
        assert!(dot3(n, t).abs() < 1e-5, "orthogonal {tangent:?} to {n:?}");
        assert!(
            (tangent[3].abs() - 1.0).abs() < 1e-6,
            "handedness ±1, got {}",
            tangent[3]
        );
    }

    #[test]
    fn plane_tangent_follows_u_with_positive_handedness() {
        let tangents = plane([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
        for tangent in tangents {
            assert!(
                (tangent[0] - 1.0).abs() < 1e-5
                    && tangent[1].abs() < 1e-5
                    && tangent[2].abs() < 1e-5,
                "expected +X, got {tangent:?}"
            );
            assert_eq!(tangent[3], 1.0);
        }
    }

    #[test]
    fn mirrored_v_flips_the_bitangent_sign() {
        let tangents = plane([[0.0, 1.0], [1.0, 1.0], [0.0, 0.0]]);
        for tangent in tangents {
            assert!(
                (tangent[0] - 1.0).abs() < 1e-5 && tangent[1].abs() < 1e-5,
                "mirrored V keeps +X, got {tangent:?}"
            );
            assert_eq!(tangent[3], -1.0);
        }
    }

    #[test]
    fn cube_tangents_are_unit_orthogonal_and_signed() {
        let mesh = ornis_mesh_editor::MeshData::unit_box();
        let tangents =
            mikktspace_tangents(&mesh.positions, &mesh.normals, &mesh.uvs, &mesh.indices);
        assert_eq!(tangents.len(), mesh.positions.len());
        for (tangent, normal) in tangents.iter().zip(&mesh.normals) {
            assert_unit_orthogonal(*normal, *tangent);
        }
    }

    #[test]
    fn sphere_tangents_stay_on_the_surface() {
        let (positions, normals, uvs, indices) = uv_sphere(8, 4);
        let tangents = mikktspace_tangents(&positions, &normals, &uvs, &indices);
        assert_eq!(tangents.len(), positions.len());
        for (tangent, normal) in tangents.iter().zip(&normals) {
            assert_unit_orthogonal(*normal, *tangent);
        }
    }

    #[test]
    fn decode_and_tbn_are_pure() {
        let flat = decode_normal_map([0.5, 0.5, 1.0], 1.0);
        assert!(flat[0].abs() < 1e-6 && flat[1].abs() < 1e-6);
        assert!((flat[2] - 1.0).abs() < 1e-6);
        let scaled = decode_normal_map([1.0, 0.5, 1.0], 0.0);
        assert!(scaled[0].abs() < 1e-6 && scaled[1].abs() < 1e-6);
        assert!((scaled[2] - 1.0).abs() < 1e-6);
        let reconstructed = decode_normal_map([0.5, 0.5, 0.0], 1.0);
        assert!((reconstructed[2] - 1.0).abs() < 1e-5, "{reconstructed:?}");
        let geometric = [0.0, 0.0, 1.0];
        let tangent = [1.0, 0.0, 0.0, 1.0];
        let unchanged = apply_tbn(geometric, tangent, [0.0, 0.0, 1.0]);
        assert!((unchanged[2] - 1.0).abs() < 1e-5);
        let along_t = apply_tbn(geometric, tangent, [1.0, 0.0, 0.0]);
        assert!((along_t[0] - 1.0).abs() < 1e-5);
        let flipped = apply_tbn(geometric, [1.0, 0.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
        assert!(
            (flipped[1] + 1.0).abs() < 1e-5,
            "w = -1 flips the bitangent, got {flipped:?}"
        );
    }

    #[test]
    fn occlusion_scales_only_through_strength_and_products() {
        assert_eq!(occlusion_factor(0.25, 0.0), 1.0);
        assert!((occlusion_factor(0.25, 0.5) - 0.625).abs() < 1e-6);
        assert_eq!(occlusion_factor(1.0, 4.0), 1.0);
        assert_eq!(combine_occlusion(0.5, 0.25), 0.125);
        assert_eq!(combine_occlusion(0.4, 1.0), 0.4);
    }

    /// Positions, normals, uvs and indices of one generated sphere.
    type SphereSoup = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<u32>);

    /// UV sphere, Z-up, `stacks` rings by `sectors` columns, poles included.
    fn uv_sphere(sectors: u32, stacks: u32) -> SphereSoup {
        let mut positions = Vec::new();
        let mut normals = Vec::new();
        let mut uvs = Vec::new();
        let sector_step = std::f32::consts::TAU / sectors as f32;
        let stack_step = std::f32::consts::PI / stacks as f32;
        for i in 0..=stacks {
            let stack_angle = std::f32::consts::FRAC_PI_2 - i as f32 * stack_step;
            let xy = stack_angle.cos();
            let z = stack_angle.sin();
            for j in 0..=sectors {
                let sector_angle = j as f32 * sector_step;
                let x = xy * sector_angle.cos();
                let y = xy * sector_angle.sin();
                positions.push([x, y, z]);
                normals.push([x, y, z]);
                uvs.push([j as f32 / sectors as f32, i as f32 / stacks as f32]);
            }
        }
        let mut indices = Vec::new();
        let stride = sectors + 1;
        for i in 0..stacks {
            for j in 0..sectors {
                let a = i * stride + j;
                let b = a + stride;
                indices.extend([a, b, a + 1, b, b + 1, a + 1]);
            }
        }
        (positions, normals, uvs, indices)
    }
}
