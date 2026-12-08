//! Tangent-space normals: MikkTSpace tangents, glTF normal-map decode, and
//! occlusion.
//!
//! Tangents are generated when a mesh has no `TANGENT` attribute. The
//! bitangent is not stored: `w` is its sign, and the shader builds
//! `b = cross(n, t) * w`. A mirrored UV island gets `w = -1`.
//!
//! MikkTSpace works on face corners and internally welds matching attributes.
//! An indexed vertex can therefore require several different tangent frames.
//! Callers that can split vertices should use the per-corner API.
//!
//! Occlusion darkens ambient and image-based light only. It is combined with
//! screen-space AO by a product: the two measures are different scales
//! (authored creases versus view-dependent cones), and `min` would drop the
//! authored map wherever screen-space AO is darker.

/// Vertices in one triangle.
const TRIANGLE: usize = 3;
/// Below this squared length a vector is treated as zero.
const DEGENERATE_LEN2: f32 = 1e-12;
/// How far a shading normal may drift from unit length.
const UNIT_NORMAL_EPSILON: f32 = 1e-3;
/// Why an indexed mesh cannot be converted to MikkTSpace tangents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TangentError {
    /// Attribute lengths, indices, normals, or floating-point values are invalid.
    #[error("invalid tangent mesh attributes or indices")]
    InvalidMesh,
    /// A vertex has distinct corner frames and must be split.
    #[error("vertex {vertex} needs distinct MikkTSpace corner tangents")]
    ConflictingCorners {
        /// Index of the vertex that needs splitting.
        vertex: usize,
    },
}

/// Per-vertex MikkTSpace tangents `[tx, ty, tz, w]`.
///
/// Unused vertices receive an arbitrary orthogonal frame.
///
/// # Panics
///
/// Panics on invalid input or when a vertex needs multiple corner frames.
/// Use [`try_mikktspace_tangents`] to handle these cases.
// qual:allow(complexity, error_handling) reason: "documented panic wrapper; try_mikktspace_tangents is the fallible path"
pub fn mikktspace_tangents(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> Vec<[f32; 4]> {
    try_mikktspace_tangents(positions, normals, uvs, indices).expect("MikkTSpace generation failed")
}

/// Generates a tangent per index, in triangle-corner order.
///
/// Normals must be finite unit vectors. Isolated degenerate corners for which
/// MikkTSpace produces no frame use an arbitrary orthogonal frame with `w = 1`.
/// `w` encodes `bitangent = cross(normal, tangent) * w`.
///
/// # Errors
///
/// Returns [`TangentError::InvalidMesh`] on mismatched lengths, non-finite
/// attributes, non-unit normals, incomplete triangles or out-of-range indices.
pub fn mikktspace_corner_tangents(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> Result<Vec<[f32; 4]>, TangentError> {
    if normals.len() != positions.len()
        || uvs.len() != positions.len()
        || !indices.len().is_multiple_of(TRIANGLE)
        || indices.iter().any(|&i| i as usize >= positions.len())
        || positions.iter().flatten().any(|x| !x.is_finite())
        || uvs.iter().flatten().any(|x| !x.is_finite())
        || normals.iter().any(|n| {
            n.iter().any(|x| !x.is_finite()) || (len2(*n) - 1.0).abs() > UNIT_NORMAL_EPSILON
        })
    {
        return Err(TangentError::InvalidMesh);
    }
    if indices.is_empty() {
        return Ok(Vec::new());
    }
    let mut mesh = TangentMesh {
        positions,
        normals,
        uvs,
        indices,
        tangents: vec![None; indices.len()],
    };
    // The dependency's error enum is currently uninhabited.
    bevy_mikktspace::generate_tangents(&mut mesh).map_err(|_| TangentError::InvalidMesh)?;
    mesh.tangents
        .into_iter()
        .zip(indices)
        .map(|(tangent, &index)| {
            let tangent = tangent.unwrap_or_else(|| fallback_tangent(normals[index as usize]));
            if tangent.iter().all(|v| v.is_finite()) {
                Ok(tangent)
            } else {
                Err(TangentError::InvalidMesh)
            }
        })
        .collect()
}

/// Generates per-vertex tangents only if all corners of each vertex agree.
///
/// # Errors
///
/// Returns [`TangentError::InvalidMesh`] for invalid input or
/// [`TangentError::ConflictingCorners`] if the vertex must be split.
pub fn try_mikktspace_tangents(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> Result<Vec<[f32; 4]>, TangentError> {
    let corners = mikktspace_corner_tangents(positions, normals, uvs, indices)?;
    let mut tangents = vec![None; positions.len()];
    for (&index, tangent) in indices.iter().zip(corners) {
        let vertex = index as usize;
        if tangents[vertex].is_some_and(|existing| existing != tangent) {
            return Err(TangentError::ConflictingCorners { vertex });
        }
        tangents[vertex] = Some(tangent);
    }
    Ok(tangents
        .into_iter()
        .zip(normals)
        .map(|(tangent, &normal)| tangent.unwrap_or_else(|| fallback_tangent(normal)))
        .collect())
}

struct TangentMesh<'a> {
    positions: &'a [[f32; 3]],
    normals: &'a [[f32; 3]],
    uvs: &'a [[f32; 2]],
    indices: &'a [u32],
    tangents: Vec<Option<[f32; 4]>>,
}

impl bevy_mikktspace::Geometry for TangentMesh<'_> {
    fn num_faces(&self) -> usize {
        self.indices.len() / TRIANGLE
    }
    fn num_vertices_of_face(&self, _: usize) -> usize {
        TRIANGLE
    }
    fn position(&self, face: usize, vert: usize) -> [f32; 3] {
        self.positions[self.indices[face * TRIANGLE + vert] as usize]
    }
    fn normal(&self, face: usize, vert: usize) -> [f32; 3] {
        self.normals[self.indices[face * TRIANGLE + vert] as usize]
    }
    fn tex_coord(&self, face: usize, vert: usize) -> [f32; 2] {
        self.uvs[self.indices[face * TRIANGLE + vert] as usize]
    }
    fn set_tangent(
        &mut self,
        tangent: Option<bevy_mikktspace::TangentSpace>,
        face: usize,
        vert: usize,
    ) {
        self.tangents[face * TRIANGLE + vert] = tangent.map(|t| t.tangent_encoded());
    }
}

fn fallback_tangent(normal: [f32; 3]) -> [f32; 4] {
    let t = orthogonal_to(normal);
    [t[0], t[1], t[2], 1.0]
}

/// Decode one normal-map texel into a tangent-space vector.
///
/// `texel` is linear `[0, 1]` (the hardware `unorm` sample). `normal_scale`
/// is glTF `normalScale`: it scales X and Y after the `2c - 1` decode, and a
/// scale of `0` removes the XY components. All three channels are decoded,
/// including a zero blue channel, as required for glTF RGB normal maps.
pub fn decode_normal_map(texel: [f32; 3], normal_scale: f32) -> [f32; 3] {
    let x = (texel[0] * 2.0 - 1.0) * normal_scale;
    let y = (texel[1] * 2.0 - 1.0) * normal_scale;
    let z = texel[2] * 2.0 - 1.0;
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

fn scale3(v: [f32; 3], s: f32) -> [f32; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Right-handed cross product of two 3-vectors.
#[must_use]
pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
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
    fn asymmetric_fan_matches_original_c_reference_per_corner() {
        // Generated with genTangSpaceDefault from mmikk/MikkTSpace, via
        // mikktspace-sys 0.1.1's bundled C source. The nonuniform angles and
        // UV derivatives distinguish Mikk's weighting from a derivative sum.
        let positions = [
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
        ];
        let normals = [[0.0, 0.0, 1.0]; 4];
        let uvs = [[0.0, 0.0], [2.0, 0.0], [0.0, 1.0], [-1.0, -1.0]];
        let expected = [
            [0.92387945, -0.38268343, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.94847924, -0.31683907, 0.0, 1.0],
            [0.92387945, -0.38268343, 0.0, 1.0],
            [0.94847924, -0.31683907, 0.0, 1.0],
            [0.70710677, -0.70710677, 0.0, 1.0],
        ];
        let actual =
            mikktspace_corner_tangents(&positions, &normals, &uvs, &[0, 1, 2, 0, 2, 3]).unwrap();
        for (actual, expected) in actual.iter().zip(expected) {
            for (a, e) in actual.iter().zip(expected) {
                assert!((a - e).abs() < 1e-5, "{actual:?} != {expected:?}");
            }
        }
        // The reference welds identical position/normal/UV triples even when
        // the input indices differ.
        let unwelded_positions = [
            positions[0],
            positions[1],
            positions[2],
            positions[3],
            positions[0],
            positions[2],
        ];
        let unwelded_uvs = [uvs[0], uvs[1], uvs[2], uvs[3], uvs[0], uvs[2]];
        let unwelded = mikktspace_corner_tangents(
            &unwelded_positions,
            &[[0.0, 0.0, 1.0]; 6],
            &unwelded_uvs,
            &[0, 1, 2, 4, 5, 3],
        )
        .unwrap();
        for (frame, expected) in unwelded.iter().zip(expected) {
            for (a, e) in frame.iter().zip(expected) {
                assert!((a - e).abs() < 1e-5, "{frame:?} != {expected:?}");
            }
        }
    }

    #[test]
    fn mirrored_shared_vertices_require_split() {
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
        ];
        let normals = [[0.0, 0.0, 1.0]; 4];
        let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0]];
        let indices = [0, 1, 2, 0, 2, 3];
        let corners = mikktspace_corner_tangents(&positions, &normals, &uvs, &indices).unwrap();
        for tangent in &corners[..3] {
            assert_eq!(*tangent, [1.0, 0.0, 0.0, 1.0]);
        }
        for tangent in &corners[3..] {
            assert_eq!(*tangent, [-1.0, 0.0, 0.0, -1.0]);
        }
        assert_eq!(
            try_mikktspace_tangents(&positions, &normals, &uvs, &indices),
            Err(TangentError::ConflictingCorners { vertex: 0 })
        );
    }

    #[test]
    fn validates_input_and_handles_unused_and_degenerate_vertices() {
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [3.0, 0.0, 0.0],
        ];
        let normals = [[0.0, 0.0, 1.0]; 4];
        let uvs = [[0.0, 0.0]; 4];
        let frames = try_mikktspace_tangents(&positions, &normals, &uvs, &[0, 1, 2]).unwrap();
        for frame in frames {
            assert_unit_orthogonal([0.0, 0.0, 1.0], frame);
        }
        for bad in [&[0, 1][..], &[0, 1, 4][..]] {
            assert_eq!(
                mikktspace_corner_tangents(&positions, &normals, &uvs, bad),
                Err(TangentError::InvalidMesh)
            );
        }
        assert_eq!(
            mikktspace_corner_tangents(&positions, &normals[..3], &uvs, &[]),
            Err(TangentError::InvalidMesh)
        );
        let mut bad_normals = normals;
        bad_normals[0] = [0.0; 3];
        assert_eq!(
            mikktspace_corner_tangents(&positions, &bad_normals, &uvs, &[]),
            Err(TangentError::InvalidMesh)
        );
    }

    #[test]
    fn cube_tangents_are_unit_orthogonal_and_signed() {
        let mesh = ornis_mesh_editor::MeshData::unit_box();
        let tangents =
            mikktspace_corner_tangents(&mesh.positions, &mesh.normals, &mesh.uvs, &mesh.indices)
                .unwrap();
        assert_eq!(tangents.len(), mesh.indices.len());
        for (tangent, &index) in tangents.iter().zip(&mesh.indices) {
            assert_unit_orthogonal(mesh.normals[index as usize], *tangent);
        }
    }

    #[test]
    fn sphere_tangents_stay_on_the_surface() {
        let (positions, normals, uvs, indices) = uv_sphere(8, 4);
        let tangents = mikktspace_corner_tangents(&positions, &normals, &uvs, &indices).unwrap();
        assert_eq!(tangents.len(), indices.len());
        for (tangent, &index) in tangents.iter().zip(&indices) {
            assert_unit_orthogonal(normals[index as usize], *tangent);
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
        let negative_z = decode_normal_map([0.5, 0.5, 0.0], 1.0);
        assert_eq!(negative_z, [0.0, 0.0, -1.0]);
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
