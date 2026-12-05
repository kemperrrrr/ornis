// Morph compute pre-pass (production). Base `Vertex` storage + `morph` storage -> morphed `Vertex`.
struct Params { vertex_count: u32, rec: u32, _pad0: u32, _pad1: u32 };
@group(0) @binding(0) var<storage, read> base_vtx: array<f32>;
@group(0) @binding(1) var<storage, read> morph: array<f32>;
@group(0) @binding(2) var<storage, read_write> out_vtx: array<f32>;
@group(0) @binding(3) var<uniform> params: Params;

const MORPH_NONE: u32 = 0xFFFFFFFFu;
const HEADER_WORDS: u32 = 4u;
const TARGET_HEADER_WORDS: u32 = 1u;
const DELTA_WORDS_PER_VERTEX: u32 = 9u;
const VERTEX_WORDS: u32 = 13u;

fn renorm_or(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let l2 = dot(v, v);
    if (l2 > 1e-12) { return v * inverseSqrt(l2); }
    return fallback;
}

@compute @workgroup_size(64)
fn morph_apply(@builtin(global_invocation_id) gid: vec3<u32>) {
    let v = gid.x;
    if (v >= params.vertex_count) { return; }
    let base = v * VERTEX_WORDS;
    let pos = vec3<f32>(base_vtx[base + 0u], base_vtx[base + 1u], base_vtx[base + 2u]);
    let nrm = vec3<f32>(base_vtx[base + 3u], base_vtx[base + 4u], base_vtx[base + 5u]);
    let uv  = vec2<f32>(base_vtx[base + 6u], base_vtx[base + 7u]);
    let tan = vec3<f32>(base_vtx[base + 8u], base_vtx[base + 9u], base_vtx[base + 10u]);
    let hand_x = base_vtx[base + 11u];
    let hand_y = base_vtx[base + 12u];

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
    out_vtx[base + 0u] = p.x; out_vtx[base + 1u] = p.y; out_vtx[base + 2u] = p.z;
    out_vtx[base + 3u] = n.x; out_vtx[base + 4u] = n.y; out_vtx[base + 5u] = n.z;
    out_vtx[base + 6u] = uv.x; out_vtx[base + 7u] = uv.y;
    out_vtx[base + 8u] = t.x; out_vtx[base + 9u] = t.y; out_vtx[base + 10u] = t.z;
    out_vtx[base + 11u] = hand_x; out_vtx[base + 12u] = hand_y;
}
