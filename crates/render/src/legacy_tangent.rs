//! Preserves the pre-texture tangent calculation for legacy untextured meshes.

const DEGENERATE_DET: f32 = 1e-8;
const DEGENERATE_LEN2: f32 = 1e-12;
const TRIANGLE_CORNERS: usize = 3;

pub(crate) fn tangents(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> Vec<[f32; 4]> {
    let count = positions.len();
    if normals.len() != count || uvs.len() != count {
        return (0..count)
            .map(|index| fallback(normals.get(index).copied().unwrap_or([0.0, 1.0, 0.0])))
            .collect();
    }
    let mut tan1 = vec![[0.0; 3]; count];
    let mut tan2 = vec![[0.0; 3]; count];
    for tri in indices.chunks_exact(TRIANGLE_CORNERS) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= count || i1 >= count || i2 >= count {
            continue;
        }
        let e1 = sub(positions[i1], positions[i0]);
        let e2 = sub(positions[i2], positions[i0]);
        let duv1 = [uvs[i1][0] - uvs[i0][0], uvs[i1][1] - uvs[i0][1]];
        let duv2 = [uvs[i2][0] - uvs[i0][0], uvs[i2][1] - uvs[i0][1]];
        let det = duv1[0] * duv2[1] - duv2[0] * duv1[1];
        if det.abs() <= DEGENERATE_DET {
            continue;
        }
        let r = 1.0 / det;
        let sdir = scale(sub(scale(e1, duv2[1]), scale(e2, duv1[1])), r);
        let tdir = scale(sub(scale(e2, duv1[0]), scale(e1, duv2[0])), r);
        for index in [i0, i1, i2] {
            tan1[index] = add(tan1[index], sdir);
            tan2[index] = add(tan2[index], tdir);
        }
    }
    tan1.into_iter()
        .zip(tan2)
        .zip(normals)
        .map(|((tangent, bitangent), &normal)| {
            let n = normalize(normal);
            let projected = sub(tangent, scale(n, dot(n, tangent)));
            let t = if dot(projected, projected) <= DEGENERATE_LEN2 {
                orthogonal(n)
            } else {
                normalize(projected)
            };
            let w = if dot(ornis_texture::cross(n, t), bitangent) < 0.0 {
                -1.0
            } else {
                1.0
            };
            [t[0], t[1], t[2], w]
        })
        .collect()
}

fn fallback(normal: [f32; 3]) -> [f32; 4] {
    let t = orthogonal(normal);
    [t[0], t[1], t[2], 1.0]
}

fn orthogonal(normal: [f32; 3]) -> [f32; 3] {
    if dot(normal, normal) <= DEGENERATE_LEN2 {
        return [1.0, 0.0, 0.0];
    }
    let n = normalize(normal);
    let axis = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() {
        [1.0, 0.0, 0.0]
    } else if n[1].abs() <= n[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    normalize(ornis_texture::cross(n, axis))
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(v: [f32; 3], s: f32) -> [f32; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length2 = dot(v, v);
    if length2 <= DEGENERATE_LEN2 {
        [0.0, 0.0, 1.0]
    } else {
        scale(v, 1.0 / length2.sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_plane_and_mirrored_plane_are_stable() {
        let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let normals = [[0.0, 0.0, 1.0]; 3];
        let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let mirrored = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0]];
        assert_eq!(
            tangents(&positions, &normals, &uvs, &[0, 1, 2]),
            vec![[1.0, 0.0, 0.0, 1.0]; 3]
        );
        assert_eq!(
            tangents(&positions, &normals, &mirrored, &[0, 1, 2]),
            vec![[1.0, 0.0, 0.0, -1.0]; 3]
        );
    }

    #[test]
    fn malformed_attributes_keep_legacy_fallback() {
        let positions = [[0.0, 0.0, 0.0]; 2];
        assert_eq!(
            tangents(&positions, &[[0.0; 3]], &[], &[]),
            [[1.0, 0.0, 0.0, 1.0], [0.0, 0.0, -1.0, 1.0]]
        );
    }
}
