struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
    f9_: vec4<f32>,
    f10_: vec4<f32>,
    f11_: vec4<f32>,
    f12_: vec4<f32>,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
}

@group(0) @binding(2)
var tex_0_2_: texture_depth_multisampled_2d;
@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct0_;
@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct1_;
@group(0) @binding(4)
var tex_0_4_: texture_cube<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var fragment_out: vec4<f32>;

    let _e5 = textureDimensions(tex_0_2_);
    let _e20 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(u32((uv.x * f32(bitcast<i32>(_e5.x))))), bitcast<i32>(u32((uv.y * f32(bitcast<i32>(_e5.y)))))), 0u);
    let _e25 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, uv.y), 0f);
    let _e34 = uniform_struct_0_3_.f8_.w;
    let _e38 = (_e20 <= 0f);
    if select((_e20 >= 1f), _e38, (_e34 < 0.5f)) {
        let _e45 = uniform_struct_0_3_.f8_.w;
        let _e50 = select(_e20, 0.0001f, (_e38 & (_e45 < 0.5f)));
        let _e54 = ((uv.x * 2f) + -1f);
        let _e58 = (1f - (uv.y * 2f));
        let _e62 = uniform_struct_0_3_.f4_.w;
        let _e67 = uniform_struct_0_3_.f5_.w;
        let _e73 = uniform_struct_0_3_.f6_.w;
        let _e79 = uniform_struct_0_3_.f7_.w;
        let _e80 = (_e79 + (((_e54 * _e62) + (_e58 * _e67)) + (_e73 * _e50)));
        let _e84 = uniform_struct_0_3_.f4_.x;
        let _e89 = uniform_struct_0_3_.f5_.x;
        let _e95 = uniform_struct_0_3_.f6_.x;
        let _e101 = uniform_struct_0_3_.f7_.x;
        let _e107 = uniform_struct_0_3_.f4_.y;
        let _e112 = uniform_struct_0_3_.f5_.y;
        let _e118 = uniform_struct_0_3_.f6_.y;
        let _e124 = uniform_struct_0_3_.f7_.y;
        let _e130 = uniform_struct_0_3_.f4_.z;
        let _e135 = uniform_struct_0_3_.f5_.z;
        let _e141 = uniform_struct_0_3_.f6_.z;
        let _e147 = uniform_struct_0_3_.f7_.z;
        let _e153 = uniform_struct_0_3_.f8_.x;
        let _e157 = uniform_struct_0_3_.f8_.y;
        let _e161 = uniform_struct_0_3_.f8_.z;
        let _e162 = (((_e101 + (((_e54 * _e84) + (_e58 * _e89)) + (_e50 * _e95))) / _e80) - _e153);
        let _e163 = (((_e124 + (((_e54 * _e107) + (_e58 * _e112)) + (_e50 * _e118))) / _e80) - _e157);
        let _e164 = (((_e147 + (((_e54 * _e130) + (_e58 * _e135)) + (_e50 * _e141))) / _e80) - _e161);
        let _e177 = uniform_struct_0_5_.f0_.x;
        let _e178 = vec3<f32>(normalize(vec3<f32>(_e162, _e163, _e164)).x, normalize(vec3<f32>(_e162, _e163, _e164)).y, normalize(vec3<f32>(_e162, _e163, _e164)).z);
        let _e182 = textureSampleLevel(tex_0_4_, sampler_0_1_, _e178, 0f);
        let _e186 = textureSampleLevel(tex_0_4_, sampler_0_1_, _e178, 0f);
        let _e190 = textureSampleLevel(tex_0_4_, sampler_0_1_, _e178, 0f);
        fragment_out = vec4<f32>((_e177 * _e182.x), (_e177 * _e186.y), (_e177 * _e190.z), 1f);
    } else {
        fragment_out = vec4<f32>(_e25.x, _e25.y, _e25.z, 1f);
    }
    let _e200 = fragment_out;
    return _e200;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOut {
    var _10_u002e_sroa_u002e_0_u002e_2_: f32;
    var _11_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e6 = ((vertex_index & 2u) == 0u);
    if ((vertex_index & 1u) == 0u) {
        if _e6 {
            vertex_out.position = vec4<f32>(-1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        } else {
            vertex_out.position = vec4<f32>(-1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        }
    } else {
        if _e6 {
            vertex_out.position = vec4<f32>(1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        } else {
            vertex_out.position = vec4<f32>(1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        }
    }
    let _e54 = _11_u002e_sroa_u002e_0_u002e_0_;
    let _e56 = _10_u002e_sroa_u002e_0_u002e_2_;
    vertex_out.o0_ = vec2<f32>(_e56, _e54);
    let _e61 = vertex_out;
    return _e61;
}
