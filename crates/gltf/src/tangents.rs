//! MikkTSpace tangents for glTF primitives that omit `TANGENT`.
//!
//! Same Gram-Schmidt generator as `ornis_render::normal_map`: per-triangle
//! Lengyel derivatives, then orthogonalize against the shading normal. `w`
//! is the bitangent sign. Vertices are not welded.

/// Below this UV-area the triangle does not contribute a tangent.
const DEGENERATE_DET: f32 = 1e-8;
/// Below this squared length a vector is treated as zero.
const DEGENERATE_LEN2: f32 = 1e-12;

/// Per-vertex tangents `[tx, ty, tz, w]` for one indexed triangle mesh.
///
/// `w` is `+1` when `cross(n, t)` agrees with the accumulated bitangent and
/// `-1` when the UV island is mirrored. A vertex no triangle covers, or a
/// mesh with mismatched attribute lengths, gets a unit tangent orthogonal to
/// its normal and `w = +1` (the untextured frame's handedness).
pub(crate) fn mikktspace_tangents(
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
    for tri in indices.chunks_exact(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= count || i1 >= count || i2 >= count {
            continue;
        }
        let (Some(sdir), Some(tdir)) = face_derivatives(
            positions[i0],
            positions[i1],
            positions[i2],
            uvs[i0],
            uvs[i1],
            uvs[i2],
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

/// Partial derivatives of one triangle, or `None` when the UV area vanishes.
fn face_derivatives(
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    uv0: [f32; 2],
    uv1: [f32; 2],
    uv2: [f32; 2],
) -> (Option<[f32; 3]>, Option<[f32; 3]>) {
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
    use super::mikktspace_tangents;

    fn plane(uvs: [[f32; 2]; 3]) -> Vec<[f32; 4]> {
        mikktspace_tangents(
            &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            &[[0.0, 0.0, 1.0]; 3],
            &uvs,
            &[0, 1, 2],
        )
    }

    #[test]
    fn mirrored_v_flips_handedness() {
        for tangent in plane([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]) {
            assert!((tangent[0] - 1.0).abs() < 1e-5);
            assert_eq!(tangent[3], 1.0);
        }
        for tangent in plane([[0.0, 1.0], [1.0, 1.0], [0.0, 0.0]]) {
            assert!((tangent[0] - 1.0).abs() < 1e-5);
            assert_eq!(tangent[3], -1.0);
        }
    }
}
