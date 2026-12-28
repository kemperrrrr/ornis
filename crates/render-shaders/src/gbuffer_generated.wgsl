struct FragmentOut {
    @location(0) o0_: vec4<f32>,
    @location(1) o1_: vec2<f32>,
    @location(2) o2_: u32,
    @location(3) o3_: vec2<f32>,
    @location(4) o4_: vec4<f32>,
    @location(5) o5_: vec2<f32>,
    @location(6) o6_: u32,
}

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

struct FragmentOut_1 {
    @location(3) o3_: vec2<f32>,
    @location(4) o4_: vec4<f32>,
}

struct FragmentOut_2 {
    @location(0) o0_: vec4<f32>,
    @location(1) o1_: vec2<f32>,
    @location(2) o2_: u32,
    @location(3) o3_: vec2<f32>,
    @location(4) o4_: vec4<f32>,
    @location(7) o7_: vec2<f32>,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec3<f32>,
    @location(1) o1_: vec3<f32>,
    @location(2) o2_: vec2<f32>,
    @location(3) o3_: vec3<f32>,
    @location(4) @interpolate(flat) o4_: u32,
    @location(5) o5_: vec4<f32>,
    @location(6) o6_: vec2<f32>,
}

struct UniformStruct2_ {
    f0_: u32,
}

@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(8)
var sampler_0_8_: sampler;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_2d<f32>;
@group(0) @binding(7)
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(9)
var<uniform> uniform_struct_0_9_: UniformStruct1_;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;
@group(1) @binding(0)
var<storage> storage_1_0_: array<u32>;
@group(1) @binding(3)
var<uniform> uniform_struct_1_3_: UniformStruct2_;
@group(1) @binding(1)
var<storage> storage_1_1_: array<u32>;
@group(1) @binding(2)
var<storage> storage_1_2_: array<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) in0_: vec3<f32>, @location(1) in1_: vec3<f32>, @location(4) @interpolate(flat) in4_: u32, @location(5) in5_: vec4<f32>) -> FragmentOut {
    var encoded_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var encoded_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: FragmentOut;
    var motion_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var motion_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var previous_depth_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e8 = ((in4_ & 4095u) * 80u);
    let _e13 = storage_0_2_[(_e8 | 4u)];
    let _e18 = storage_0_2_[(_e8 | 5u)];
    let _e23 = storage_0_2_[(_e8 | 6u)];
    let _e28 = storage_0_2_[(_e8 | 7u)];
    let _e33 = storage_0_2_[(_e8 | 9u)];
    let _e38 = storage_0_2_[(_e8 | 10u)];
    let _e43 = storage_0_2_[(_e8 | 2u)];
    let _e48 = storage_0_2_[(_e8 + 48u)];
    let _e61 = uniform_struct_0_0_.f0_.x;
    let _e66 = uniform_struct_0_0_.f1_.x;
    let _e72 = uniform_struct_0_0_.f2_.x;
    let _e78 = uniform_struct_0_0_.f3_.x;
    let _e83 = uniform_struct_0_0_.f0_.y;
    let _e88 = uniform_struct_0_0_.f1_.y;
    let _e94 = uniform_struct_0_0_.f2_.y;
    let _e100 = uniform_struct_0_0_.f3_.y;
    let _e105 = uniform_struct_0_0_.f0_.w;
    let _e110 = uniform_struct_0_0_.f1_.w;
    let _e116 = uniform_struct_0_0_.f2_.w;
    let _e122 = uniform_struct_0_0_.f3_.w;
    let _e123 = (_e122 + (((in0_.x * _e105) + (in0_.y * _e110)) + (in0_.z * _e116)));
    let _e127 = uniform_struct_0_0_.f9_.x;
    let _e132 = uniform_struct_0_0_.f10_.x;
    let _e138 = uniform_struct_0_0_.f11_.x;
    let _e144 = uniform_struct_0_0_.f12_.x;
    let _e149 = uniform_struct_0_0_.f9_.y;
    let _e154 = uniform_struct_0_0_.f10_.y;
    let _e160 = uniform_struct_0_0_.f11_.y;
    let _e166 = uniform_struct_0_0_.f12_.y;
    let _e171 = uniform_struct_0_0_.f9_.z;
    let _e176 = uniform_struct_0_0_.f10_.z;
    let _e182 = uniform_struct_0_0_.f11_.z;
    let _e188 = uniform_struct_0_0_.f12_.z;
    let _e193 = uniform_struct_0_0_.f9_.w;
    let _e198 = uniform_struct_0_0_.f10_.w;
    let _e204 = uniform_struct_0_0_.f11_.w;
    let _e210 = uniform_struct_0_0_.f12_.w;
    let _e211 = (_e210 + (((in5_.x * _e193) + (in5_.y * _e198)) + (in5_.z * _e204)));
    let _e218 = (1f / ((abs(in1_.x) + abs(in1_.y)) + abs(in1_.z)));
    let _e219 = (in1_.x * _e218);
    let _e220 = (in1_.y * _e218);
    if (in1_.z < 0f) {
        let _e226 = sign(_e219);
        let _e235 = sign(_e220);
        encoded_y_u002e_sroa_u002e_0_u002e_0_ = ((1f - abs(_e219)) * select(_e235, 1f, (_e235 == 0f)));
        encoded_x_u002e_sroa_u002e_0_u002e_0_ = ((1f - abs(_e220)) * select(_e226, 1f, (_e226 == 0f)));
    } else {
        encoded_y_u002e_sroa_u002e_0_u002e_0_ = _e220;
        encoded_x_u002e_sroa_u002e_0_u002e_0_ = _e219;
    }
    let _e246 = encoded_y_u002e_sroa_u002e_0_u002e_0_;
    let _e248 = encoded_x_u002e_sroa_u002e_0_u002e_0_;
    if ((_e123 > 0f) & (_e211 > 0f)) {
    } else {
        previous_depth_u002e_sroa_u002e_0_u002e_0_ = 65535u;
        motion_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
        motion_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e261 = previous_depth_u002e_sroa_u002e_0_u002e_0_;
        let _e263 = motion_y_u002e_sroa_u002e_0_u002e_0_;
        let _e265 = motion_x_u002e_sroa_u002e_0_u002e_0_;
        fragment_out.o0_ = vec4<f32>(_e13, _e18, _e23, _e28);
        fragment_out.o1_ = vec2<f32>(_e248, _e246);
        fragment_out.o2_ = in4_;
        fragment_out.o3_ = vec2<f32>(in0_.x, in0_.y);
        fragment_out.o4_ = vec4<f32>(_e33, _e43, _e38, _e48);
        fragment_out.o5_ = vec2<f32>(_e265, _e263);
        fragment_out.o6_ = _e261;
        let _e286 = fragment_out;
        return _e286;
    }
    if (in5_.w > 0.5f) {
    } else {
        previous_depth_u002e_sroa_u002e_0_u002e_0_ = 65535u;
        motion_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
        motion_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e297 = previous_depth_u002e_sroa_u002e_0_u002e_0_;
        let _e299 = motion_y_u002e_sroa_u002e_0_u002e_0_;
        let _e301 = motion_x_u002e_sroa_u002e_0_u002e_0_;
        fragment_out.o0_ = vec4<f32>(_e13, _e18, _e23, _e28);
        fragment_out.o1_ = vec2<f32>(_e248, _e246);
        fragment_out.o2_ = in4_;
        fragment_out.o3_ = vec2<f32>(in0_.x, in0_.y);
        fragment_out.o4_ = vec4<f32>(_e33, _e43, _e38, _e48);
        fragment_out.o5_ = vec2<f32>(_e301, _e299);
        fragment_out.o6_ = _e297;
        let _e322 = fragment_out;
        return _e322;
    }
    previous_depth_u002e_sroa_u002e_0_u002e_0_ = u32(((clamp(((_e188 + (((in5_.x * _e171) + (in5_.y * _e176)) + (in5_.z * _e182))) / _e211), 0f, 1f) * 65534f) + 0.5f));
    motion_y_u002e_sroa_u002e_0_u002e_0_ = ((0.5f - (((_e100 + (((in0_.x * _e83) + (in0_.y * _e88)) + (in0_.z * _e94))) / _e123) * 0.5f)) + ((((_e166 + (((in5_.x * _e149) + (in5_.y * _e154)) + (in5_.z * _e160))) / _e211) * 0.5f) + -0.5f));
    motion_x_u002e_sroa_u002e_0_u002e_0_ = (((((_e78 + (((in0_.x * _e61) + (in0_.y * _e66)) + (in0_.z * _e72))) / _e123) * 0.5f) + 0.5f) - ((((_e144 + (((in5_.x * _e127) + (in5_.y * _e132)) + (in5_.z * _e138))) / _e211) * 0.5f) + 0.5f));
    let _e358 = previous_depth_u002e_sroa_u002e_0_u002e_0_;
    let _e360 = motion_y_u002e_sroa_u002e_0_u002e_0_;
    let _e362 = motion_x_u002e_sroa_u002e_0_u002e_0_;
    fragment_out.o0_ = vec4<f32>(_e13, _e18, _e23, _e28);
    fragment_out.o1_ = vec2<f32>(_e248, _e246);
    fragment_out.o2_ = in4_;
    fragment_out.o3_ = vec2<f32>(in0_.x, in0_.y);
    fragment_out.o4_ = vec4<f32>(_e33, _e43, _e38, _e48);
    fragment_out.o5_ = vec2<f32>(_e362, _e360);
    fragment_out.o6_ = _e358;
    let _e383 = fragment_out;
    return _e383;
}

@fragment
fn fs_main_emissive_identity(@builtin(position) position_1: vec4<f32>) -> FragmentOut_1 {
    var fragment_out_1: FragmentOut_1;

    fragment_out_1.o3_ = vec2<f32>(1f, 1f);
    fragment_out_1.o4_ = vec4<f32>(1f, 1f, 1f, 1f);
    let _e14 = fragment_out_1;
    return _e14;
}

@fragment
fn fs_main_textured(@builtin(position) position_2: vec4<f32>, @location(1) in1_1: vec3<f32>, @location(2) in2_: vec2<f32>, @location(3) in3_: vec3<f32>, @location(4) @interpolate(flat) in4_1: u32, @location(6) in6_: vec2<f32>) -> FragmentOut_2 {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var encoded_x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var encoded_y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var fragment_out_2: FragmentOut_2;

    let _e8 = vec2<f32>(in2_.x, in2_.y);
    let _e11 = textureSample(tex_0_3_, sampler_0_8_, _e8);
    let _e16 = textureSample(tex_0_4_, sampler_0_8_, _e8);
    let _e20 = textureSample(tex_0_5_, sampler_0_8_, _e8);
    let _e25 = textureSample(tex_0_6_, sampler_0_8_, _e8);
    let _e30 = textureSample(tex_0_7_, sampler_0_8_, _e8);
    let _e35 = uniform_struct_0_9_.f0_.x;
    let _e39 = uniform_struct_0_9_.f0_.y;
    let _e43 = uniform_struct_0_9_.f0_.z;
    let _e48 = (((_e25.x * 2f) + -1f) * _e35);
    let _e53 = (((_e25.y * 2f) + -1f) * _e35);
    if (_e43 > 0f) {
        let _e60 = ((1f - (_e48 * _e48)) - (_e53 * _e53));
        _0_u002e_sroa_u002e_0_u002e_0_ = sqrt(select(0f, _e60, (_e60 > 0f)));
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_ = ((_e25.z * 2f) + -1f);
    }
    let _e73 = _0_u002e_sroa_u002e_0_u002e_0_;
    let _e127 = ((normalize(vec3<f32>(_e48, _e53, _e73)).z * normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).x) + ((normalize(vec3<f32>(_e48, _e53, _e73)).x * normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).x) + (normalize(vec3<f32>(_e48, _e53, _e73)).y * (in6_.x * cross(vec3<f32>(normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).x, normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).y, normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).z), vec3<f32>(normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).x, normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).y, normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).z)).x))));
    let _e132 = ((normalize(vec3<f32>(_e48, _e53, _e73)).z * normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).y) + ((normalize(vec3<f32>(_e48, _e53, _e73)).x * normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).y) + (normalize(vec3<f32>(_e48, _e53, _e73)).y * (in6_.x * cross(vec3<f32>(normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).x, normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).y, normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).z), vec3<f32>(normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).x, normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).y, normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).z)).y))));
    let _e137 = ((normalize(vec3<f32>(_e48, _e53, _e73)).z * normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).z) + ((normalize(vec3<f32>(_e48, _e53, _e73)).x * normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).z) + (normalize(vec3<f32>(_e48, _e53, _e73)).y * (in6_.x * cross(vec3<f32>(normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).x, normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).y, normalize(vec3<f32>(in1_1.x, in1_1.y, in1_1.z)).z), vec3<f32>(normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).x, normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).y, normalize(vec3<f32>(in3_.x, in3_.y, in3_.z)).z)).z))));
    let _e153 = (1f / ((abs(normalize(vec3<f32>(_e127, _e132, _e137)).x) + abs(normalize(vec3<f32>(_e127, _e132, _e137)).y)) + abs(normalize(vec3<f32>(_e127, _e132, _e137)).z)));
    let _e154 = (normalize(vec3<f32>(_e127, _e132, _e137)).x * _e153);
    let _e155 = (normalize(vec3<f32>(_e127, _e132, _e137)).y * _e153);
    if (normalize(vec3<f32>(_e127, _e132, _e137)).z < 0f) {
    } else {
        encoded_y_u002e_sroa_u002e_0_u002e_0_1 = _e155;
        encoded_x_u002e_sroa_u002e_0_u002e_0_1 = _e154;
        let _e161 = encoded_y_u002e_sroa_u002e_0_u002e_0_1;
        let _e163 = encoded_x_u002e_sroa_u002e_0_u002e_0_1;
        let _e167 = ((in4_1 & 4095u) * 80u);
        let _e172 = storage_0_2_[(_e167 | 4u)];
        let _e178 = storage_0_2_[(_e167 | 5u)];
        let _e184 = storage_0_2_[(_e167 | 6u)];
        let _e190 = storage_0_2_[(_e167 | 7u)];
        let _e195 = storage_0_2_[(_e167 | 9u)];
        let _e201 = storage_0_2_[(_e167 | 2u)];
        let _e207 = storage_0_2_[(_e167 + 48u)];
        let _e212 = (((_e30.x + -1f) * _e39) + 1f);
        fragment_out_2.o0_ = vec4<f32>((_e11.x * _e172), (_e11.y * _e178), (_e11.z * _e184), _e190);
        fragment_out_2.o1_ = vec2<f32>(_e163, _e161);
        fragment_out_2.o2_ = in4_1;
        fragment_out_2.o3_ = vec2<f32>(_e20.x, _e20.y);
        fragment_out_2.o4_ = vec4<f32>((_e16.y * _e195), (_e16.z * _e201), _e20.z, _e207);
        fragment_out_2.o7_ = vec2<f32>(_e212, _e212);
        let _e231 = fragment_out_2;
        return _e231;
    }
    let _e235 = sign(_e154);
    let _e244 = sign(_e155);
    encoded_y_u002e_sroa_u002e_0_u002e_0_1 = ((1f - abs(_e154)) * select(_e244, 1f, (_e244 == 0f)));
    encoded_x_u002e_sroa_u002e_0_u002e_0_1 = ((1f - abs(_e155)) * select(_e235, 1f, (_e235 == 0f)));
    let _e253 = encoded_y_u002e_sroa_u002e_0_u002e_0_1;
    let _e255 = encoded_x_u002e_sroa_u002e_0_u002e_0_1;
    let _e259 = ((in4_1 & 4095u) * 80u);
    let _e264 = storage_0_2_[(_e259 | 4u)];
    let _e270 = storage_0_2_[(_e259 | 5u)];
    let _e276 = storage_0_2_[(_e259 | 6u)];
    let _e282 = storage_0_2_[(_e259 | 7u)];
    let _e287 = storage_0_2_[(_e259 | 9u)];
    let _e293 = storage_0_2_[(_e259 | 2u)];
    let _e299 = storage_0_2_[(_e259 + 48u)];
    let _e304 = (((_e30.x + -1f) * _e39) + 1f);
    fragment_out_2.o0_ = vec4<f32>((_e11.x * _e264), (_e11.y * _e270), (_e11.z * _e276), _e282);
    fragment_out_2.o1_ = vec2<f32>(_e255, _e253);
    fragment_out_2.o2_ = in4_1;
    fragment_out_2.o3_ = vec2<f32>(_e20.x, _e20.y);
    fragment_out_2.o4_ = vec4<f32>((_e16.y * _e287), (_e16.z * _e293), _e20.z, _e299);
    fragment_out_2.o7_ = vec2<f32>(_e304, _e304);
    let _e323 = fragment_out_2;
    return _e323;
}

@vertex
fn vs_main(@builtin(instance_index) instance_index: u32, @location(0) in0_1: vec3<f32>, @location(1) in1_2: vec3<f32>, @location(2) in2_1: vec2<f32>, @location(3) in3_1: vec3<f32>, @location(6) in6_1: vec2<f32>) -> VertexOut {
    var previous_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e7 = (instance_index * 52u);
    let _e13 = storage_0_1_[_e7];
    let _e17 = (_e7 + 4u);
    let _e20 = storage_0_1_[_e17];
    let _e25 = (_e7 + 8u);
    let _e28 = storage_0_1_[_e25];
    let _e33 = (_e7 + 12u);
    let _e36 = storage_0_1_[_e33];
    let _e43 = (_e7 | 1u);
    let _e46 = storage_0_1_[_e43];
    let _e50 = (_e7 + 5u);
    let _e53 = storage_0_1_[_e50];
    let _e58 = (_e7 + 9u);
    let _e61 = storage_0_1_[_e58];
    let _e66 = (_e7 + 13u);
    let _e69 = storage_0_1_[_e66];
    let _e76 = (_e7 | 2u);
    let _e79 = storage_0_1_[_e76];
    let _e83 = (_e7 + 6u);
    let _e86 = storage_0_1_[_e83];
    let _e91 = (_e7 + 10u);
    let _e94 = storage_0_1_[_e91];
    let _e99 = (_e7 + 14u);
    let _e102 = storage_0_1_[_e99];
    vertex_out.o0_ = vec3<f32>(((((in0_1.x * bitcast<f32>(_e13)) + (in0_1.y * bitcast<f32>(_e20))) + (in0_1.z * bitcast<f32>(_e28))) + bitcast<f32>(_e36)), ((((in0_1.x * bitcast<f32>(_e46)) + (in0_1.y * bitcast<f32>(_e53))) + (in0_1.z * bitcast<f32>(_e61))) + bitcast<f32>(_e69)), ((((in0_1.x * bitcast<f32>(_e79)) + (in0_1.y * bitcast<f32>(_e86))) + (in0_1.z * bitcast<f32>(_e94))) + bitcast<f32>(_e102)));
    let _e115 = storage_0_1_[(_e7 + 16u)];
    let _e122 = storage_0_1_[(_e7 + 20u)];
    let _e130 = storage_0_1_[(_e7 + 24u)];
    let _e138 = storage_0_1_[(_e7 + 28u)];
    let _e142 = ((((in1_2.x * bitcast<f32>(_e115)) + (in1_2.y * bitcast<f32>(_e122))) + (in1_2.z * bitcast<f32>(_e130))) + (bitcast<f32>(_e138) * 0f));
    let _e150 = storage_0_1_[(_e7 + 17u)];
    let _e157 = storage_0_1_[(_e7 + 21u)];
    let _e165 = storage_0_1_[(_e7 + 25u)];
    let _e173 = storage_0_1_[(_e7 + 29u)];
    let _e177 = ((((in1_2.x * bitcast<f32>(_e150)) + (in1_2.y * bitcast<f32>(_e157))) + (in1_2.z * bitcast<f32>(_e165))) + (bitcast<f32>(_e173) * 0f));
    let _e185 = storage_0_1_[(_e7 + 18u)];
    let _e192 = storage_0_1_[(_e7 + 22u)];
    let _e200 = storage_0_1_[(_e7 + 26u)];
    let _e208 = storage_0_1_[(_e7 + 30u)];
    let _e212 = ((((in1_2.x * bitcast<f32>(_e185)) + (in1_2.y * bitcast<f32>(_e192))) + (in1_2.z * bitcast<f32>(_e200))) + (bitcast<f32>(_e208) * 0f));
    vertex_out.o1_ = vec3<f32>(normalize(vec3<f32>(_e142, _e177, _e212)).x, normalize(vec3<f32>(_e142, _e177, _e212)).y, normalize(vec3<f32>(_e142, _e177, _e212)).z);
    vertex_out.o2_ = vec2<f32>(in2_1.x, in2_1.y);
    let _e235 = storage_0_1_[_e7];
    let _e240 = storage_0_1_[_e17];
    let _e246 = storage_0_1_[_e25];
    let _e252 = storage_0_1_[_e33];
    let _e256 = ((((in3_1.x * bitcast<f32>(_e235)) + (in3_1.y * bitcast<f32>(_e240))) + (in3_1.z * bitcast<f32>(_e246))) + (bitcast<f32>(_e252) * 0f));
    let _e262 = storage_0_1_[_e43];
    let _e267 = storage_0_1_[_e50];
    let _e273 = storage_0_1_[_e58];
    let _e279 = storage_0_1_[_e66];
    let _e283 = ((((in3_1.x * bitcast<f32>(_e262)) + (in3_1.y * bitcast<f32>(_e267))) + (in3_1.z * bitcast<f32>(_e273))) + (bitcast<f32>(_e279) * 0f));
    let _e289 = storage_0_1_[_e76];
    let _e294 = storage_0_1_[_e83];
    let _e300 = storage_0_1_[_e91];
    let _e306 = storage_0_1_[_e99];
    let _e310 = ((((in3_1.x * bitcast<f32>(_e289)) + (in3_1.y * bitcast<f32>(_e294))) + (in3_1.z * bitcast<f32>(_e300))) + (bitcast<f32>(_e306) * 0f));
    vertex_out.o3_ = vec3<f32>(normalize(vec3<f32>(_e256, _e283, _e310)).x, normalize(vec3<f32>(_e256, _e283, _e310)).y, normalize(vec3<f32>(_e256, _e283, _e310)).z);
    vertex_out.o6_ = vec2<f32>(in6_1.x, in6_1.y);
    let _e332 = storage_0_1_[(_e7 + 48u)];
    vertex_out.o4_ = _e332;
    let _e339 = storage_0_1_[(_e7 + 49u)];
    if (_e339 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e345 = previous_w_u002e_sroa_u002e_0_u002e_0_;
        let _e353 = storage_0_1_[(_e7 + 32u)];
        let _e360 = storage_0_1_[(_e7 + 36u)];
        let _e368 = storage_0_1_[(_e7 + 40u)];
        let _e376 = storage_0_1_[(_e7 + 44u)];
        let _e386 = storage_0_1_[(_e7 + 33u)];
        let _e393 = storage_0_1_[(_e7 + 37u)];
        let _e401 = storage_0_1_[(_e7 + 41u)];
        let _e409 = storage_0_1_[(_e7 + 45u)];
        let _e419 = storage_0_1_[(_e7 + 34u)];
        let _e426 = storage_0_1_[(_e7 + 38u)];
        let _e434 = storage_0_1_[(_e7 + 42u)];
        let _e442 = storage_0_1_[(_e7 + 46u)];
        vertex_out.o5_ = vec4<f32>(((((in0_1.x * bitcast<f32>(_e353)) + (in0_1.y * bitcast<f32>(_e360))) + (in0_1.z * bitcast<f32>(_e368))) + bitcast<f32>(_e376)), ((((in0_1.x * bitcast<f32>(_e386)) + (in0_1.y * bitcast<f32>(_e393))) + (in0_1.z * bitcast<f32>(_e401))) + bitcast<f32>(_e409)), ((((in0_1.x * bitcast<f32>(_e419)) + (in0_1.y * bitcast<f32>(_e426))) + (in0_1.z * bitcast<f32>(_e434))) + bitcast<f32>(_e442)), _e345);
        let _e453 = storage_0_1_[_e7];
        let _e458 = storage_0_1_[_e17];
        let _e464 = storage_0_1_[_e25];
        let _e470 = storage_0_1_[_e33];
        let _e472 = ((((in0_1.x * bitcast<f32>(_e453)) + (in0_1.y * bitcast<f32>(_e458))) + (in0_1.z * bitcast<f32>(_e464))) + bitcast<f32>(_e470));
        let _e478 = storage_0_1_[_e43];
        let _e483 = storage_0_1_[_e50];
        let _e489 = storage_0_1_[_e58];
        let _e495 = storage_0_1_[_e66];
        let _e497 = ((((in0_1.x * bitcast<f32>(_e478)) + (in0_1.y * bitcast<f32>(_e483))) + (in0_1.z * bitcast<f32>(_e489))) + bitcast<f32>(_e495));
        let _e503 = storage_0_1_[_e76];
        let _e508 = storage_0_1_[_e83];
        let _e514 = storage_0_1_[_e91];
        let _e520 = storage_0_1_[_e99];
        let _e522 = ((((in0_1.x * bitcast<f32>(_e503)) + (in0_1.y * bitcast<f32>(_e508))) + (in0_1.z * bitcast<f32>(_e514))) + bitcast<f32>(_e520));
        let _e526 = uniform_struct_0_0_.f0_.x;
        let _e531 = uniform_struct_0_0_.f1_.x;
        let _e537 = uniform_struct_0_0_.f2_.x;
        let _e543 = uniform_struct_0_0_.f3_.x;
        let _e548 = uniform_struct_0_0_.f0_.y;
        let _e553 = uniform_struct_0_0_.f1_.y;
        let _e559 = uniform_struct_0_0_.f2_.y;
        let _e565 = uniform_struct_0_0_.f3_.y;
        let _e570 = uniform_struct_0_0_.f0_.z;
        let _e575 = uniform_struct_0_0_.f1_.z;
        let _e581 = uniform_struct_0_0_.f2_.z;
        let _e587 = uniform_struct_0_0_.f3_.z;
        let _e592 = uniform_struct_0_0_.f0_.w;
        let _e597 = uniform_struct_0_0_.f1_.w;
        let _e603 = uniform_struct_0_0_.f2_.w;
        let _e609 = uniform_struct_0_0_.f3_.w;
        vertex_out.position = vec4<f32>((_e543 + (((_e472 * _e526) + (_e497 * _e531)) + (_e537 * _e522))), (_e565 + (((_e472 * _e548) + (_e497 * _e553)) + (_e522 * _e559))), (_e587 + (((_e472 * _e570) + (_e497 * _e575)) + (_e522 * _e581))), (_e609 + (((_e472 * _e592) + (_e497 * _e597)) + (_e522 * _e603))));
        let _e615 = vertex_out;
        return _e615;
    }
    let _e623 = storage_0_1_[(_e7 + 35u)];
    let _e630 = storage_0_1_[(_e7 + 39u)];
    let _e638 = storage_0_1_[(_e7 + 43u)];
    let _e646 = storage_0_1_[(_e7 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_ = ((((in0_1.x * bitcast<f32>(_e623)) + (in0_1.y * bitcast<f32>(_e630))) + (in0_1.z * bitcast<f32>(_e638))) + bitcast<f32>(_e646));
    let _e651 = previous_w_u002e_sroa_u002e_0_u002e_0_;
    let _e659 = storage_0_1_[(_e7 + 32u)];
    let _e666 = storage_0_1_[(_e7 + 36u)];
    let _e674 = storage_0_1_[(_e7 + 40u)];
    let _e682 = storage_0_1_[(_e7 + 44u)];
    let _e692 = storage_0_1_[(_e7 + 33u)];
    let _e699 = storage_0_1_[(_e7 + 37u)];
    let _e707 = storage_0_1_[(_e7 + 41u)];
    let _e715 = storage_0_1_[(_e7 + 45u)];
    let _e725 = storage_0_1_[(_e7 + 34u)];
    let _e732 = storage_0_1_[(_e7 + 38u)];
    let _e740 = storage_0_1_[(_e7 + 42u)];
    let _e748 = storage_0_1_[(_e7 + 46u)];
    vertex_out.o5_ = vec4<f32>(((((in0_1.x * bitcast<f32>(_e659)) + (in0_1.y * bitcast<f32>(_e666))) + (in0_1.z * bitcast<f32>(_e674))) + bitcast<f32>(_e682)), ((((in0_1.x * bitcast<f32>(_e692)) + (in0_1.y * bitcast<f32>(_e699))) + (in0_1.z * bitcast<f32>(_e707))) + bitcast<f32>(_e715)), ((((in0_1.x * bitcast<f32>(_e725)) + (in0_1.y * bitcast<f32>(_e732))) + (in0_1.z * bitcast<f32>(_e740))) + bitcast<f32>(_e748)), _e651);
    let _e759 = storage_0_1_[_e7];
    let _e764 = storage_0_1_[_e17];
    let _e770 = storage_0_1_[_e25];
    let _e776 = storage_0_1_[_e33];
    let _e778 = ((((in0_1.x * bitcast<f32>(_e759)) + (in0_1.y * bitcast<f32>(_e764))) + (in0_1.z * bitcast<f32>(_e770))) + bitcast<f32>(_e776));
    let _e784 = storage_0_1_[_e43];
    let _e789 = storage_0_1_[_e50];
    let _e795 = storage_0_1_[_e58];
    let _e801 = storage_0_1_[_e66];
    let _e803 = ((((in0_1.x * bitcast<f32>(_e784)) + (in0_1.y * bitcast<f32>(_e789))) + (in0_1.z * bitcast<f32>(_e795))) + bitcast<f32>(_e801));
    let _e809 = storage_0_1_[_e76];
    let _e814 = storage_0_1_[_e83];
    let _e820 = storage_0_1_[_e91];
    let _e826 = storage_0_1_[_e99];
    let _e828 = ((((in0_1.x * bitcast<f32>(_e809)) + (in0_1.y * bitcast<f32>(_e814))) + (in0_1.z * bitcast<f32>(_e820))) + bitcast<f32>(_e826));
    let _e832 = uniform_struct_0_0_.f0_.x;
    let _e837 = uniform_struct_0_0_.f1_.x;
    let _e843 = uniform_struct_0_0_.f2_.x;
    let _e849 = uniform_struct_0_0_.f3_.x;
    let _e854 = uniform_struct_0_0_.f0_.y;
    let _e859 = uniform_struct_0_0_.f1_.y;
    let _e865 = uniform_struct_0_0_.f2_.y;
    let _e871 = uniform_struct_0_0_.f3_.y;
    let _e876 = uniform_struct_0_0_.f0_.z;
    let _e881 = uniform_struct_0_0_.f1_.z;
    let _e887 = uniform_struct_0_0_.f2_.z;
    let _e893 = uniform_struct_0_0_.f3_.z;
    let _e898 = uniform_struct_0_0_.f0_.w;
    let _e903 = uniform_struct_0_0_.f1_.w;
    let _e909 = uniform_struct_0_0_.f2_.w;
    let _e915 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e849 + (((_e778 * _e832) + (_e803 * _e837)) + (_e843 * _e828))), (_e871 + (((_e778 * _e854) + (_e803 * _e859)) + (_e828 * _e865))), (_e893 + (((_e778 * _e876) + (_e803 * _e881)) + (_e828 * _e887))), (_e915 + (((_e778 * _e898) + (_e803 * _e903)) + (_e828 * _e909))));
    let _e921 = vertex_out;
    return _e921;
}

@vertex
fn vs_main_indirect(@builtin(instance_index) instance_index_1: u32, @location(0) in0_2: vec3<f32>, @location(1) in1_3: vec3<f32>, @location(2) in2_2: vec2<f32>, @location(3) in3_2: vec3<f32>, @location(6) in6_2: vec2<f32>) -> VertexOut {
    var previous_w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var vertex_out_1: VertexOut;

    let _e8 = storage_1_0_[instance_index_1];
    let _e10 = (_e8 * 52u);
    let _e16 = storage_0_1_[_e10];
    let _e20 = (_e10 + 4u);
    let _e23 = storage_0_1_[_e20];
    let _e28 = (_e10 + 8u);
    let _e31 = storage_0_1_[_e28];
    let _e36 = (_e10 + 12u);
    let _e39 = storage_0_1_[_e36];
    let _e46 = (_e10 | 1u);
    let _e49 = storage_0_1_[_e46];
    let _e53 = (_e10 + 5u);
    let _e56 = storage_0_1_[_e53];
    let _e61 = (_e10 + 9u);
    let _e64 = storage_0_1_[_e61];
    let _e69 = (_e10 + 13u);
    let _e72 = storage_0_1_[_e69];
    let _e79 = (_e10 | 2u);
    let _e82 = storage_0_1_[_e79];
    let _e86 = (_e10 + 6u);
    let _e89 = storage_0_1_[_e86];
    let _e94 = (_e10 + 10u);
    let _e97 = storage_0_1_[_e94];
    let _e102 = (_e10 + 14u);
    let _e105 = storage_0_1_[_e102];
    vertex_out_1.o0_ = vec3<f32>(((((in0_2.x * bitcast<f32>(_e16)) + (in0_2.y * bitcast<f32>(_e23))) + (in0_2.z * bitcast<f32>(_e31))) + bitcast<f32>(_e39)), ((((in0_2.x * bitcast<f32>(_e49)) + (in0_2.y * bitcast<f32>(_e56))) + (in0_2.z * bitcast<f32>(_e64))) + bitcast<f32>(_e72)), ((((in0_2.x * bitcast<f32>(_e82)) + (in0_2.y * bitcast<f32>(_e89))) + (in0_2.z * bitcast<f32>(_e97))) + bitcast<f32>(_e105)));
    let _e118 = storage_0_1_[(_e10 + 16u)];
    let _e125 = storage_0_1_[(_e10 + 20u)];
    let _e133 = storage_0_1_[(_e10 + 24u)];
    let _e141 = storage_0_1_[(_e10 + 28u)];
    let _e145 = ((((in1_3.x * bitcast<f32>(_e118)) + (in1_3.y * bitcast<f32>(_e125))) + (in1_3.z * bitcast<f32>(_e133))) + (bitcast<f32>(_e141) * 0f));
    let _e153 = storage_0_1_[(_e10 + 17u)];
    let _e160 = storage_0_1_[(_e10 + 21u)];
    let _e168 = storage_0_1_[(_e10 + 25u)];
    let _e176 = storage_0_1_[(_e10 + 29u)];
    let _e180 = ((((in1_3.x * bitcast<f32>(_e153)) + (in1_3.y * bitcast<f32>(_e160))) + (in1_3.z * bitcast<f32>(_e168))) + (bitcast<f32>(_e176) * 0f));
    let _e188 = storage_0_1_[(_e10 + 18u)];
    let _e195 = storage_0_1_[(_e10 + 22u)];
    let _e203 = storage_0_1_[(_e10 + 26u)];
    let _e211 = storage_0_1_[(_e10 + 30u)];
    let _e215 = ((((in1_3.x * bitcast<f32>(_e188)) + (in1_3.y * bitcast<f32>(_e195))) + (in1_3.z * bitcast<f32>(_e203))) + (bitcast<f32>(_e211) * 0f));
    vertex_out_1.o1_ = vec3<f32>(normalize(vec3<f32>(_e145, _e180, _e215)).x, normalize(vec3<f32>(_e145, _e180, _e215)).y, normalize(vec3<f32>(_e145, _e180, _e215)).z);
    vertex_out_1.o2_ = vec2<f32>(in2_2.x, in2_2.y);
    let _e238 = storage_0_1_[_e10];
    let _e243 = storage_0_1_[_e20];
    let _e249 = storage_0_1_[_e28];
    let _e255 = storage_0_1_[_e36];
    let _e259 = ((((in3_2.x * bitcast<f32>(_e238)) + (in3_2.y * bitcast<f32>(_e243))) + (in3_2.z * bitcast<f32>(_e249))) + (bitcast<f32>(_e255) * 0f));
    let _e265 = storage_0_1_[_e46];
    let _e270 = storage_0_1_[_e53];
    let _e276 = storage_0_1_[_e61];
    let _e282 = storage_0_1_[_e69];
    let _e286 = ((((in3_2.x * bitcast<f32>(_e265)) + (in3_2.y * bitcast<f32>(_e270))) + (in3_2.z * bitcast<f32>(_e276))) + (bitcast<f32>(_e282) * 0f));
    let _e292 = storage_0_1_[_e79];
    let _e297 = storage_0_1_[_e86];
    let _e303 = storage_0_1_[_e94];
    let _e309 = storage_0_1_[_e102];
    let _e313 = ((((in3_2.x * bitcast<f32>(_e292)) + (in3_2.y * bitcast<f32>(_e297))) + (in3_2.z * bitcast<f32>(_e303))) + (bitcast<f32>(_e309) * 0f));
    vertex_out_1.o3_ = vec3<f32>(normalize(vec3<f32>(_e259, _e286, _e313)).x, normalize(vec3<f32>(_e259, _e286, _e313)).y, normalize(vec3<f32>(_e259, _e286, _e313)).z);
    vertex_out_1.o6_ = vec2<f32>(in6_2.x, in6_2.y);
    let _e335 = storage_0_1_[(_e10 + 48u)];
    vertex_out_1.o4_ = _e335;
    let _e342 = storage_0_1_[(_e10 + 49u)];
    if (_e342 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        let _e348 = previous_w_u002e_sroa_u002e_0_u002e_0_1;
        let _e356 = storage_0_1_[(_e10 + 32u)];
        let _e363 = storage_0_1_[(_e10 + 36u)];
        let _e371 = storage_0_1_[(_e10 + 40u)];
        let _e379 = storage_0_1_[(_e10 + 44u)];
        let _e389 = storage_0_1_[(_e10 + 33u)];
        let _e396 = storage_0_1_[(_e10 + 37u)];
        let _e404 = storage_0_1_[(_e10 + 41u)];
        let _e412 = storage_0_1_[(_e10 + 45u)];
        let _e422 = storage_0_1_[(_e10 + 34u)];
        let _e429 = storage_0_1_[(_e10 + 38u)];
        let _e437 = storage_0_1_[(_e10 + 42u)];
        let _e445 = storage_0_1_[(_e10 + 46u)];
        vertex_out_1.o5_ = vec4<f32>(((((in0_2.x * bitcast<f32>(_e356)) + (in0_2.y * bitcast<f32>(_e363))) + (in0_2.z * bitcast<f32>(_e371))) + bitcast<f32>(_e379)), ((((in0_2.x * bitcast<f32>(_e389)) + (in0_2.y * bitcast<f32>(_e396))) + (in0_2.z * bitcast<f32>(_e404))) + bitcast<f32>(_e412)), ((((in0_2.x * bitcast<f32>(_e422)) + (in0_2.y * bitcast<f32>(_e429))) + (in0_2.z * bitcast<f32>(_e437))) + bitcast<f32>(_e445)), _e348);
        let _e456 = storage_0_1_[_e10];
        let _e461 = storage_0_1_[_e20];
        let _e467 = storage_0_1_[_e28];
        let _e473 = storage_0_1_[_e36];
        let _e475 = ((((in0_2.x * bitcast<f32>(_e456)) + (in0_2.y * bitcast<f32>(_e461))) + (in0_2.z * bitcast<f32>(_e467))) + bitcast<f32>(_e473));
        let _e481 = storage_0_1_[_e46];
        let _e486 = storage_0_1_[_e53];
        let _e492 = storage_0_1_[_e61];
        let _e498 = storage_0_1_[_e69];
        let _e500 = ((((in0_2.x * bitcast<f32>(_e481)) + (in0_2.y * bitcast<f32>(_e486))) + (in0_2.z * bitcast<f32>(_e492))) + bitcast<f32>(_e498));
        let _e506 = storage_0_1_[_e79];
        let _e511 = storage_0_1_[_e86];
        let _e517 = storage_0_1_[_e94];
        let _e523 = storage_0_1_[_e102];
        let _e525 = ((((in0_2.x * bitcast<f32>(_e506)) + (in0_2.y * bitcast<f32>(_e511))) + (in0_2.z * bitcast<f32>(_e517))) + bitcast<f32>(_e523));
        let _e529 = uniform_struct_0_0_.f0_.x;
        let _e534 = uniform_struct_0_0_.f1_.x;
        let _e540 = uniform_struct_0_0_.f2_.x;
        let _e546 = uniform_struct_0_0_.f3_.x;
        let _e551 = uniform_struct_0_0_.f0_.y;
        let _e556 = uniform_struct_0_0_.f1_.y;
        let _e562 = uniform_struct_0_0_.f2_.y;
        let _e568 = uniform_struct_0_0_.f3_.y;
        let _e573 = uniform_struct_0_0_.f0_.z;
        let _e578 = uniform_struct_0_0_.f1_.z;
        let _e584 = uniform_struct_0_0_.f2_.z;
        let _e590 = uniform_struct_0_0_.f3_.z;
        let _e595 = uniform_struct_0_0_.f0_.w;
        let _e600 = uniform_struct_0_0_.f1_.w;
        let _e606 = uniform_struct_0_0_.f2_.w;
        let _e612 = uniform_struct_0_0_.f3_.w;
        vertex_out_1.position = vec4<f32>((_e546 + (((_e475 * _e529) + (_e500 * _e534)) + (_e540 * _e525))), (_e568 + (((_e475 * _e551) + (_e500 * _e556)) + (_e525 * _e562))), (_e590 + (((_e475 * _e573) + (_e500 * _e578)) + (_e525 * _e584))), (_e612 + (((_e475 * _e595) + (_e500 * _e600)) + (_e525 * _e606))));
        let _e618 = vertex_out_1;
        return _e618;
    }
    let _e626 = storage_0_1_[(_e10 + 35u)];
    let _e633 = storage_0_1_[(_e10 + 39u)];
    let _e641 = storage_0_1_[(_e10 + 43u)];
    let _e649 = storage_0_1_[(_e10 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_1 = ((((in0_2.x * bitcast<f32>(_e626)) + (in0_2.y * bitcast<f32>(_e633))) + (in0_2.z * bitcast<f32>(_e641))) + bitcast<f32>(_e649));
    let _e654 = previous_w_u002e_sroa_u002e_0_u002e_0_1;
    let _e662 = storage_0_1_[(_e10 + 32u)];
    let _e669 = storage_0_1_[(_e10 + 36u)];
    let _e677 = storage_0_1_[(_e10 + 40u)];
    let _e685 = storage_0_1_[(_e10 + 44u)];
    let _e695 = storage_0_1_[(_e10 + 33u)];
    let _e702 = storage_0_1_[(_e10 + 37u)];
    let _e710 = storage_0_1_[(_e10 + 41u)];
    let _e718 = storage_0_1_[(_e10 + 45u)];
    let _e728 = storage_0_1_[(_e10 + 34u)];
    let _e735 = storage_0_1_[(_e10 + 38u)];
    let _e743 = storage_0_1_[(_e10 + 42u)];
    let _e751 = storage_0_1_[(_e10 + 46u)];
    vertex_out_1.o5_ = vec4<f32>(((((in0_2.x * bitcast<f32>(_e662)) + (in0_2.y * bitcast<f32>(_e669))) + (in0_2.z * bitcast<f32>(_e677))) + bitcast<f32>(_e685)), ((((in0_2.x * bitcast<f32>(_e695)) + (in0_2.y * bitcast<f32>(_e702))) + (in0_2.z * bitcast<f32>(_e710))) + bitcast<f32>(_e718)), ((((in0_2.x * bitcast<f32>(_e728)) + (in0_2.y * bitcast<f32>(_e735))) + (in0_2.z * bitcast<f32>(_e743))) + bitcast<f32>(_e751)), _e654);
    let _e762 = storage_0_1_[_e10];
    let _e767 = storage_0_1_[_e20];
    let _e773 = storage_0_1_[_e28];
    let _e779 = storage_0_1_[_e36];
    let _e781 = ((((in0_2.x * bitcast<f32>(_e762)) + (in0_2.y * bitcast<f32>(_e767))) + (in0_2.z * bitcast<f32>(_e773))) + bitcast<f32>(_e779));
    let _e787 = storage_0_1_[_e46];
    let _e792 = storage_0_1_[_e53];
    let _e798 = storage_0_1_[_e61];
    let _e804 = storage_0_1_[_e69];
    let _e806 = ((((in0_2.x * bitcast<f32>(_e787)) + (in0_2.y * bitcast<f32>(_e792))) + (in0_2.z * bitcast<f32>(_e798))) + bitcast<f32>(_e804));
    let _e812 = storage_0_1_[_e79];
    let _e817 = storage_0_1_[_e86];
    let _e823 = storage_0_1_[_e94];
    let _e829 = storage_0_1_[_e102];
    let _e831 = ((((in0_2.x * bitcast<f32>(_e812)) + (in0_2.y * bitcast<f32>(_e817))) + (in0_2.z * bitcast<f32>(_e823))) + bitcast<f32>(_e829));
    let _e835 = uniform_struct_0_0_.f0_.x;
    let _e840 = uniform_struct_0_0_.f1_.x;
    let _e846 = uniform_struct_0_0_.f2_.x;
    let _e852 = uniform_struct_0_0_.f3_.x;
    let _e857 = uniform_struct_0_0_.f0_.y;
    let _e862 = uniform_struct_0_0_.f1_.y;
    let _e868 = uniform_struct_0_0_.f2_.y;
    let _e874 = uniform_struct_0_0_.f3_.y;
    let _e879 = uniform_struct_0_0_.f0_.z;
    let _e884 = uniform_struct_0_0_.f1_.z;
    let _e890 = uniform_struct_0_0_.f2_.z;
    let _e896 = uniform_struct_0_0_.f3_.z;
    let _e901 = uniform_struct_0_0_.f0_.w;
    let _e906 = uniform_struct_0_0_.f1_.w;
    let _e912 = uniform_struct_0_0_.f2_.w;
    let _e918 = uniform_struct_0_0_.f3_.w;
    vertex_out_1.position = vec4<f32>((_e852 + (((_e781 * _e835) + (_e806 * _e840)) + (_e846 * _e831))), (_e874 + (((_e781 * _e857) + (_e806 * _e862)) + (_e831 * _e868))), (_e896 + (((_e781 * _e879) + (_e806 * _e884)) + (_e831 * _e890))), (_e918 + (((_e781 * _e901) + (_e806 * _e906)) + (_e831 * _e912))));
    let _e924 = vertex_out_1;
    return _e924;
}

@vertex
fn vs_main_stream(@builtin(vertex_index) vertex_index: u32) -> VertexOut {
    var previous_w_u002e_sroa_u002e_0_u002e_0_2: f32;
    var vertex_out_2: VertexOut;

    let _e3 = uniform_struct_1_3_.f0_;
    let _e7 = (vertex_index >> 5u);
    let _e12 = storage_1_0_[(_e7 & 134217726u)];
    let _e17 = storage_1_0_[(_e7 | 1u)];
    let _e22 = storage_1_1_[(_e17 * 3u)];
    let _e27 = storage_1_1_[(((vertex_index & 63u) + _e3) + _e22)];
    let _e29 = (_e27 * 13u);
    let _e31 = (_e12 * 52u);
    let _e34 = storage_1_2_[_e29];
    let _e36 = (_e29 + 1u);
    let _e39 = storage_1_2_[_e36];
    let _e41 = (_e29 + 2u);
    let _e44 = storage_1_2_[_e41];
    let _e47 = storage_0_1_[_e31];
    let _e51 = (_e31 + 4u);
    let _e54 = storage_0_1_[_e51];
    let _e59 = (_e31 + 8u);
    let _e62 = storage_0_1_[_e59];
    let _e67 = (_e31 + 12u);
    let _e70 = storage_0_1_[_e67];
    let _e75 = storage_1_2_[_e29];
    let _e78 = storage_1_2_[_e36];
    let _e81 = storage_1_2_[_e41];
    let _e83 = (_e31 | 1u);
    let _e86 = storage_0_1_[_e83];
    let _e90 = (_e31 + 5u);
    let _e93 = storage_0_1_[_e90];
    let _e98 = (_e31 + 9u);
    let _e101 = storage_0_1_[_e98];
    let _e106 = (_e31 + 13u);
    let _e109 = storage_0_1_[_e106];
    let _e114 = storage_1_2_[_e29];
    let _e117 = storage_1_2_[_e36];
    let _e120 = storage_1_2_[_e41];
    let _e122 = (_e31 | 2u);
    let _e125 = storage_0_1_[_e122];
    let _e129 = (_e31 + 6u);
    let _e132 = storage_0_1_[_e129];
    let _e137 = (_e31 + 10u);
    let _e140 = storage_0_1_[_e137];
    let _e145 = (_e31 + 14u);
    let _e148 = storage_0_1_[_e145];
    vertex_out_2.o0_ = vec3<f32>(((((_e34 * bitcast<f32>(_e47)) + (_e39 * bitcast<f32>(_e54))) + (_e44 * bitcast<f32>(_e62))) + bitcast<f32>(_e70)), ((((_e75 * bitcast<f32>(_e86)) + (_e78 * bitcast<f32>(_e93))) + (_e81 * bitcast<f32>(_e101))) + bitcast<f32>(_e109)), ((((_e114 * bitcast<f32>(_e125)) + (_e117 * bitcast<f32>(_e132))) + (_e120 * bitcast<f32>(_e140))) + bitcast<f32>(_e148)));
    let _e157 = (_e29 + 3u);
    let _e160 = storage_1_2_[_e157];
    let _e162 = (_e29 + 4u);
    let _e165 = storage_1_2_[_e162];
    let _e167 = (_e29 + 5u);
    let _e170 = storage_1_2_[_e167];
    let _e173 = storage_0_1_[(_e31 + 16u)];
    let _e180 = storage_0_1_[(_e31 + 20u)];
    let _e188 = storage_0_1_[(_e31 + 24u)];
    let _e196 = storage_0_1_[(_e31 + 28u)];
    let _e200 = ((((_e160 * bitcast<f32>(_e173)) + (_e165 * bitcast<f32>(_e180))) + (_e170 * bitcast<f32>(_e188))) + (bitcast<f32>(_e196) * 0f));
    let _e203 = storage_1_2_[_e157];
    let _e206 = storage_1_2_[_e162];
    let _e209 = storage_1_2_[_e167];
    let _e214 = storage_0_1_[(_e31 + 17u)];
    let _e221 = storage_0_1_[(_e31 + 21u)];
    let _e229 = storage_0_1_[(_e31 + 25u)];
    let _e237 = storage_0_1_[(_e31 + 29u)];
    let _e241 = ((((_e203 * bitcast<f32>(_e214)) + (_e206 * bitcast<f32>(_e221))) + (_e209 * bitcast<f32>(_e229))) + (bitcast<f32>(_e237) * 0f));
    let _e244 = storage_1_2_[_e157];
    let _e247 = storage_1_2_[_e162];
    let _e250 = storage_1_2_[_e167];
    let _e255 = storage_0_1_[(_e31 + 18u)];
    let _e262 = storage_0_1_[(_e31 + 22u)];
    let _e270 = storage_0_1_[(_e31 + 26u)];
    let _e278 = storage_0_1_[(_e31 + 30u)];
    let _e282 = ((((_e244 * bitcast<f32>(_e255)) + (_e247 * bitcast<f32>(_e262))) + (_e250 * bitcast<f32>(_e270))) + (bitcast<f32>(_e278) * 0f));
    vertex_out_2.o1_ = vec3<f32>(normalize(vec3<f32>(_e200, _e241, _e282)).x, normalize(vec3<f32>(_e200, _e241, _e282)).y, normalize(vec3<f32>(_e200, _e241, _e282)).z);
    let _e299 = storage_1_2_[(_e29 + 6u)];
    let _e304 = storage_1_2_[(_e29 + 7u)];
    vertex_out_2.o2_ = vec2<f32>(_e299, _e304);
    let _e309 = (_e29 + 8u);
    let _e312 = storage_1_2_[_e309];
    let _e314 = (_e29 + 9u);
    let _e317 = storage_1_2_[_e314];
    let _e319 = (_e29 + 10u);
    let _e322 = storage_1_2_[_e319];
    let _e325 = storage_0_1_[_e31];
    let _e330 = storage_0_1_[_e51];
    let _e336 = storage_0_1_[_e59];
    let _e342 = storage_0_1_[_e67];
    let _e346 = ((((_e312 * bitcast<f32>(_e325)) + (_e317 * bitcast<f32>(_e330))) + (_e322 * bitcast<f32>(_e336))) + (bitcast<f32>(_e342) * 0f));
    let _e349 = storage_1_2_[_e309];
    let _e352 = storage_1_2_[_e314];
    let _e355 = storage_1_2_[_e319];
    let _e358 = storage_0_1_[_e83];
    let _e363 = storage_0_1_[_e90];
    let _e369 = storage_0_1_[_e98];
    let _e375 = storage_0_1_[_e106];
    let _e379 = ((((_e349 * bitcast<f32>(_e358)) + (_e352 * bitcast<f32>(_e363))) + (_e355 * bitcast<f32>(_e369))) + (bitcast<f32>(_e375) * 0f));
    let _e382 = storage_1_2_[_e309];
    let _e385 = storage_1_2_[_e314];
    let _e388 = storage_1_2_[_e319];
    let _e391 = storage_0_1_[_e122];
    let _e396 = storage_0_1_[_e129];
    let _e402 = storage_0_1_[_e137];
    let _e408 = storage_0_1_[_e145];
    let _e412 = ((((_e382 * bitcast<f32>(_e391)) + (_e385 * bitcast<f32>(_e396))) + (_e388 * bitcast<f32>(_e402))) + (bitcast<f32>(_e408) * 0f));
    vertex_out_2.o3_ = vec3<f32>(normalize(vec3<f32>(_e346, _e379, _e412)).x, normalize(vec3<f32>(_e346, _e379, _e412)).y, normalize(vec3<f32>(_e346, _e379, _e412)).z);
    let _e429 = storage_1_2_[(_e29 + 11u)];
    let _e434 = storage_1_2_[(_e29 + 12u)];
    vertex_out_2.o6_ = vec2<f32>(_e429, _e434);
    let _e442 = storage_0_1_[(_e31 + 48u)];
    vertex_out_2.o4_ = _e442;
    let _e449 = storage_0_1_[(_e31 + 49u)];
    if (_e449 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        let _e455 = previous_w_u002e_sroa_u002e_0_u002e_0_2;
        let _e460 = storage_1_2_[_e29];
        let _e463 = storage_1_2_[_e36];
        let _e466 = storage_1_2_[_e41];
        let _e469 = storage_0_1_[(_e31 + 32u)];
        let _e476 = storage_0_1_[(_e31 + 36u)];
        let _e484 = storage_0_1_[(_e31 + 40u)];
        let _e492 = storage_0_1_[(_e31 + 44u)];
        let _e497 = storage_1_2_[_e29];
        let _e500 = storage_1_2_[_e36];
        let _e503 = storage_1_2_[_e41];
        let _e508 = storage_0_1_[(_e31 + 33u)];
        let _e515 = storage_0_1_[(_e31 + 37u)];
        let _e523 = storage_0_1_[(_e31 + 41u)];
        let _e531 = storage_0_1_[(_e31 + 45u)];
        let _e536 = storage_1_2_[_e29];
        let _e539 = storage_1_2_[_e36];
        let _e542 = storage_1_2_[_e41];
        let _e547 = storage_0_1_[(_e31 + 34u)];
        let _e554 = storage_0_1_[(_e31 + 38u)];
        let _e562 = storage_0_1_[(_e31 + 42u)];
        let _e570 = storage_0_1_[(_e31 + 46u)];
        vertex_out_2.o5_ = vec4<f32>(((((_e460 * bitcast<f32>(_e469)) + (_e463 * bitcast<f32>(_e476))) + (_e466 * bitcast<f32>(_e484))) + bitcast<f32>(_e492)), ((((_e497 * bitcast<f32>(_e508)) + (_e500 * bitcast<f32>(_e515))) + (_e503 * bitcast<f32>(_e523))) + bitcast<f32>(_e531)), ((((_e536 * bitcast<f32>(_e547)) + (_e539 * bitcast<f32>(_e554))) + (_e542 * bitcast<f32>(_e562))) + bitcast<f32>(_e570)), _e455);
        let _e578 = storage_1_2_[_e29];
        let _e581 = storage_1_2_[_e36];
        let _e584 = storage_1_2_[_e41];
        let _e587 = storage_0_1_[_e31];
        let _e592 = storage_0_1_[_e51];
        let _e598 = storage_0_1_[_e59];
        let _e604 = storage_0_1_[_e67];
        let _e606 = ((((_e578 * bitcast<f32>(_e587)) + (_e581 * bitcast<f32>(_e592))) + (_e584 * bitcast<f32>(_e598))) + bitcast<f32>(_e604));
        let _e609 = storage_1_2_[_e29];
        let _e612 = storage_1_2_[_e36];
        let _e615 = storage_1_2_[_e41];
        let _e618 = storage_0_1_[_e83];
        let _e623 = storage_0_1_[_e90];
        let _e629 = storage_0_1_[_e98];
        let _e635 = storage_0_1_[_e106];
        let _e637 = ((((_e609 * bitcast<f32>(_e618)) + (_e612 * bitcast<f32>(_e623))) + (_e615 * bitcast<f32>(_e629))) + bitcast<f32>(_e635));
        let _e640 = storage_1_2_[_e29];
        let _e643 = storage_1_2_[_e36];
        let _e646 = storage_1_2_[_e41];
        let _e649 = storage_0_1_[_e122];
        let _e654 = storage_0_1_[_e129];
        let _e660 = storage_0_1_[_e137];
        let _e666 = storage_0_1_[_e145];
        let _e668 = ((((_e640 * bitcast<f32>(_e649)) + (_e643 * bitcast<f32>(_e654))) + (_e646 * bitcast<f32>(_e660))) + bitcast<f32>(_e666));
        let _e672 = uniform_struct_0_0_.f0_.x;
        let _e677 = uniform_struct_0_0_.f1_.x;
        let _e683 = uniform_struct_0_0_.f2_.x;
        let _e689 = uniform_struct_0_0_.f3_.x;
        let _e694 = uniform_struct_0_0_.f0_.y;
        let _e699 = uniform_struct_0_0_.f1_.y;
        let _e705 = uniform_struct_0_0_.f2_.y;
        let _e711 = uniform_struct_0_0_.f3_.y;
        let _e716 = uniform_struct_0_0_.f0_.z;
        let _e721 = uniform_struct_0_0_.f1_.z;
        let _e727 = uniform_struct_0_0_.f2_.z;
        let _e733 = uniform_struct_0_0_.f3_.z;
        let _e738 = uniform_struct_0_0_.f0_.w;
        let _e743 = uniform_struct_0_0_.f1_.w;
        let _e749 = uniform_struct_0_0_.f2_.w;
        let _e755 = uniform_struct_0_0_.f3_.w;
        vertex_out_2.position = vec4<f32>((_e689 + (((_e606 * _e672) + (_e637 * _e677)) + (_e683 * _e668))), (_e711 + (((_e606 * _e694) + (_e637 * _e699)) + (_e668 * _e705))), (_e733 + (((_e606 * _e716) + (_e637 * _e721)) + (_e668 * _e727))), (_e755 + (((_e606 * _e738) + (_e637 * _e743)) + (_e668 * _e749))));
        let _e761 = vertex_out_2;
        return _e761;
    }
    let _e764 = storage_1_2_[_e29];
    let _e767 = storage_1_2_[_e36];
    let _e770 = storage_1_2_[_e41];
    let _e775 = storage_0_1_[(_e31 + 35u)];
    let _e782 = storage_0_1_[(_e31 + 39u)];
    let _e790 = storage_0_1_[(_e31 + 43u)];
    let _e798 = storage_0_1_[(_e31 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_2 = ((((_e764 * bitcast<f32>(_e775)) + (_e767 * bitcast<f32>(_e782))) + (_e770 * bitcast<f32>(_e790))) + bitcast<f32>(_e798));
    let _e803 = previous_w_u002e_sroa_u002e_0_u002e_0_2;
    let _e808 = storage_1_2_[_e29];
    let _e811 = storage_1_2_[_e36];
    let _e814 = storage_1_2_[_e41];
    let _e817 = storage_0_1_[(_e31 + 32u)];
    let _e824 = storage_0_1_[(_e31 + 36u)];
    let _e832 = storage_0_1_[(_e31 + 40u)];
    let _e840 = storage_0_1_[(_e31 + 44u)];
    let _e845 = storage_1_2_[_e29];
    let _e848 = storage_1_2_[_e36];
    let _e851 = storage_1_2_[_e41];
    let _e856 = storage_0_1_[(_e31 + 33u)];
    let _e863 = storage_0_1_[(_e31 + 37u)];
    let _e871 = storage_0_1_[(_e31 + 41u)];
    let _e879 = storage_0_1_[(_e31 + 45u)];
    let _e884 = storage_1_2_[_e29];
    let _e887 = storage_1_2_[_e36];
    let _e890 = storage_1_2_[_e41];
    let _e895 = storage_0_1_[(_e31 + 34u)];
    let _e902 = storage_0_1_[(_e31 + 38u)];
    let _e910 = storage_0_1_[(_e31 + 42u)];
    let _e918 = storage_0_1_[(_e31 + 46u)];
    vertex_out_2.o5_ = vec4<f32>(((((_e808 * bitcast<f32>(_e817)) + (_e811 * bitcast<f32>(_e824))) + (_e814 * bitcast<f32>(_e832))) + bitcast<f32>(_e840)), ((((_e845 * bitcast<f32>(_e856)) + (_e848 * bitcast<f32>(_e863))) + (_e851 * bitcast<f32>(_e871))) + bitcast<f32>(_e879)), ((((_e884 * bitcast<f32>(_e895)) + (_e887 * bitcast<f32>(_e902))) + (_e890 * bitcast<f32>(_e910))) + bitcast<f32>(_e918)), _e803);
    let _e926 = storage_1_2_[_e29];
    let _e929 = storage_1_2_[_e36];
    let _e932 = storage_1_2_[_e41];
    let _e935 = storage_0_1_[_e31];
    let _e940 = storage_0_1_[_e51];
    let _e946 = storage_0_1_[_e59];
    let _e952 = storage_0_1_[_e67];
    let _e954 = ((((_e926 * bitcast<f32>(_e935)) + (_e929 * bitcast<f32>(_e940))) + (_e932 * bitcast<f32>(_e946))) + bitcast<f32>(_e952));
    let _e957 = storage_1_2_[_e29];
    let _e960 = storage_1_2_[_e36];
    let _e963 = storage_1_2_[_e41];
    let _e966 = storage_0_1_[_e83];
    let _e971 = storage_0_1_[_e90];
    let _e977 = storage_0_1_[_e98];
    let _e983 = storage_0_1_[_e106];
    let _e985 = ((((_e957 * bitcast<f32>(_e966)) + (_e960 * bitcast<f32>(_e971))) + (_e963 * bitcast<f32>(_e977))) + bitcast<f32>(_e983));
    let _e988 = storage_1_2_[_e29];
    let _e991 = storage_1_2_[_e36];
    let _e994 = storage_1_2_[_e41];
    let _e997 = storage_0_1_[_e122];
    let _e1002 = storage_0_1_[_e129];
    let _e1008 = storage_0_1_[_e137];
    let _e1014 = storage_0_1_[_e145];
    let _e1016 = ((((_e988 * bitcast<f32>(_e997)) + (_e991 * bitcast<f32>(_e1002))) + (_e994 * bitcast<f32>(_e1008))) + bitcast<f32>(_e1014));
    let _e1020 = uniform_struct_0_0_.f0_.x;
    let _e1025 = uniform_struct_0_0_.f1_.x;
    let _e1031 = uniform_struct_0_0_.f2_.x;
    let _e1037 = uniform_struct_0_0_.f3_.x;
    let _e1042 = uniform_struct_0_0_.f0_.y;
    let _e1047 = uniform_struct_0_0_.f1_.y;
    let _e1053 = uniform_struct_0_0_.f2_.y;
    let _e1059 = uniform_struct_0_0_.f3_.y;
    let _e1064 = uniform_struct_0_0_.f0_.z;
    let _e1069 = uniform_struct_0_0_.f1_.z;
    let _e1075 = uniform_struct_0_0_.f2_.z;
    let _e1081 = uniform_struct_0_0_.f3_.z;
    let _e1086 = uniform_struct_0_0_.f0_.w;
    let _e1091 = uniform_struct_0_0_.f1_.w;
    let _e1097 = uniform_struct_0_0_.f2_.w;
    let _e1103 = uniform_struct_0_0_.f3_.w;
    vertex_out_2.position = vec4<f32>((_e1037 + (((_e954 * _e1020) + (_e985 * _e1025)) + (_e1031 * _e1016))), (_e1059 + (((_e954 * _e1042) + (_e985 * _e1047)) + (_e1016 * _e1053))), (_e1081 + (((_e954 * _e1064) + (_e985 * _e1069)) + (_e1016 * _e1075))), (_e1103 + (((_e954 * _e1086) + (_e985 * _e1091)) + (_e1016 * _e1097))));
    let _e1109 = vertex_out_2;
    return _e1109;
}
