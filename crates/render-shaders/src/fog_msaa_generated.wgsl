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
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct0_;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct1_;
@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var fragment_out: vec4<f32>;

    let _e5 = textureDimensions(tex_0_2_);
    let _e20 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(u32((uv.x * f32(bitcast<i32>(_e5.x))))), bitcast<i32>(u32((uv.y * f32(bitcast<i32>(_e5.y)))))), 0u);
    let _e24 = uniform_struct_0_3_.f8_.w;
    let _e31 = select(_e20, 0.0001f, ((_e20 <= 0f) & (_e24 < 0.5f)));
    let _e35 = ((uv.x * 2f) + -1f);
    let _e39 = (1f - (uv.y * 2f));
    let _e43 = uniform_struct_0_3_.f4_.w;
    let _e48 = uniform_struct_0_3_.f5_.w;
    let _e54 = uniform_struct_0_3_.f6_.w;
    let _e60 = uniform_struct_0_3_.f7_.w;
    let _e61 = (_e60 + (((_e35 * _e43) + (_e39 * _e48)) + (_e54 * _e31)));
    let _e65 = uniform_struct_0_3_.f4_.x;
    let _e70 = uniform_struct_0_3_.f5_.x;
    let _e76 = uniform_struct_0_3_.f6_.x;
    let _e82 = uniform_struct_0_3_.f7_.x;
    let _e88 = uniform_struct_0_3_.f4_.y;
    let _e93 = uniform_struct_0_3_.f5_.y;
    let _e99 = uniform_struct_0_3_.f6_.y;
    let _e105 = uniform_struct_0_3_.f7_.y;
    let _e111 = uniform_struct_0_3_.f4_.z;
    let _e116 = uniform_struct_0_3_.f5_.z;
    let _e122 = uniform_struct_0_3_.f6_.z;
    let _e128 = uniform_struct_0_3_.f7_.z;
    let _e134 = uniform_struct_0_3_.f8_.x;
    let _e139 = uniform_struct_0_3_.f8_.y;
    let _e144 = uniform_struct_0_3_.f8_.z;
    let _e151 = uniform_struct_0_4_.f0_.w;
    let _e157 = (1f - exp((0f - (length(vec3<f32>((_e134 - ((_e82 + (((_e35 * _e65) + (_e39 * _e70)) + (_e31 * _e76))) / _e61)), (_e139 - ((_e105 + (((_e35 * _e88) + (_e39 * _e93)) + (_e31 * _e99))) / _e61)), (_e144 - ((_e128 + (((_e35 * _e111) + (_e39 * _e116)) + (_e31 * _e122))) / _e61)))) * _e151))));
    let _e161 = uniform_struct_0_4_.f0_.x;
    let _e165 = uniform_struct_0_4_.f0_.y;
    let _e169 = uniform_struct_0_4_.f0_.z;
    let _e174 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, uv.y), 0f);
    let _e182 = (_e174.x + (_e157 * (_e161 - _e174.x)));
    let _e198 = (_e174.y + (_e157 * (_e165 - _e174.y)));
    let _e214 = (_e174.z + (_e157 * (_e169 - _e174.z)));
    fragment_out = vec4<f32>(((_e182 * ((_e182 * 2.51f) + 0.03f)) / ((_e182 * ((_e182 * 2.43f) + 0.59f)) + 0.14f)), ((_e198 * ((_e198 * 2.51f) + 0.03f)) / ((_e198 * ((_e198 * 2.43f) + 0.59f)) + 0.14f)), ((_e214 * ((_e214 * 2.51f) + 0.03f)) / ((_e214 * ((_e214 * 2.43f) + 0.59f)) + 0.14f)), 1f);
    let _e232 = fragment_out;
    return _e232;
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
