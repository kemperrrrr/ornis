// Skinned morph compute pre-pass (production). Base `SkinnedVertex` storage + `morph` -> morphed `SkinnedVertex`.
// `SkinnedVertex` is read/written as `array<u32>` (positions/normals/uv/tangent bitcast; joints/weights copied).
struct Params { vertex_count: u32, rec: u32, _pad0: u32, _pad1: u32 };
@group(0) @binding(0) var<storage, read> base_vtx: array<u32>;
@group(0) @binding(1) var<storage, read> morph: array<f32>;
@group(0) @binding(2) var<storage, read_write> out_vtx: array<u32>;
@group(0) @binding(3) var<uniform> params: Params;

const MORPH_NONE: u32 = 0xFFFFFFFFu;
const HEADER_WORDS: u32 = 4u;
const TARGET_HEADER_WORDS: u32 = 1u;
const DELTA_WORDS_PER_VERTEX: u32 = 9u;
const SV_STRIDE: u32 = 21u; // SkinnedVertex: pos3 + norm3 + uv2 + tan3 + handedness2 + joints4 + weights4

fn f(base: u32, idx: u32) -> f32 { return bitcast<f32>(base_vtx[base + idx]); }
fn renorm_or(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let l2 = dot(v, v);
    if (l2 > 1e-12) { return v * inverseSqrt(l2); }
    return fallback;
}
fn store3(base: u32, idx: u32, v: vec3<f32>) {
    out_vtx[base + idx + 0u] = bitcast<u32>(v.x);
    out_vtx[base + idx + 1u] = bitcast<u32>(v.y);
    out_vtx[base + idx + 2u] = bitcast<u32>(v.z);
}

@compute @workgroup_size(64)
fn morph_apply_skinned(@builtin(global_invocation_id) gid: vec3<u32>) {
    let v = gid.x;
    if (v >= params.vertex_count) { return; }
    let base = v * SV_STRIDE;
    let pos = vec3<f32>(f(base, 0u), f(base, 1u), f(base, 2u));
    let nrm = vec3<f32>(f(base, 3u), f(base, 4u), f(base, 5u));
    let uvx = f(base, 6u); let uvy = f(base, 7u);
    let tan = vec3<f32>(f(base, 8u), f(base, 9u), f(base, 10u));

    var p = pos; var n = nrm; var t = tan;
    if (params.rec != MORPH_NONE) {
        let rec = params.rec;
        let active_count = u32(morph[rec + 0u]);
        let vertex_count = params.vertex_count;
        if (active_count > 0u) {
            let stride = TARGET_HEADER_WORDS + DELTA_WORDS_PER_VERTEX * vertex_count;
            var k: u32 = 0u;
            while (k < active_count) {
                let b = rec + HEADER_WORDS + k * stride;
                let w = morph[b];
                let pd = b + 1u + v * 3u;
                let nd = b + 1u + vertex_count * 3u + v * 3u;
                let td = b + 1u + vertex_count * 6u + v * 3u;
                p += w * vec3<f32>(morph[pd], morph[pd+1u], morph[pd+2u]);
                n += w * vec3<f32>(morph[nd], morph[nd+1u], morph[nd+2u]);
                t += w * vec3<f32>(morph[td], morph[td+1u], morph[td+2u]);
                k += 1u;
            }
            n = renorm_or(n, nrm);
            t = renorm_or(t, tan);
        }
    }
    store3(base, 0u, p);
    store3(base, 3u, n);
    out_vtx[base + 6u] = bitcast<u32>(uvx);
    out_vtx[base + 7u] = bitcast<u32>(uvy);
    store3(base, 8u, t);
    // handedness, then joints (u32) and influence weights (f32 bit patterns)
    out_vtx[base + 11u] = base_vtx[base + 11u];
    out_vtx[base + 12u] = base_vtx[base + 12u];
    out_vtx[base + 13u] = base_vtx[base + 13u];
    out_vtx[base + 14u] = base_vtx[base + 14u];
    out_vtx[base + 15u] = base_vtx[base + 15u];
    out_vtx[base + 16u] = base_vtx[base + 16u];
    out_vtx[base + 17u] = base_vtx[base + 17u];
    out_vtx[base + 18u] = base_vtx[base + 18u];
    out_vtx[base + 19u] = base_vtx[base + 19u];
    out_vtx[base + 20u] = base_vtx[base + 20u];
}
