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
@group(1) @binding(1)
var<storage> storage_1_1_: array<u32>;
@group(1) @binding(2)
var<storage> storage_1_2_: array<u32>;
@group(1) @binding(3)
var<storage> storage_1_3_: array<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) in0_: vec3<f32>, @location(1) in1_: vec3<f32>, @location(4) @interpolate(flat) in4_: u32, @location(5) in5_: vec4<f32>) -> FragmentOut {
    var encoded_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var encoded_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: FragmentOut;
    var motion_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var motion_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var previous_depth_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e6 = (in4_ * 80u);
    let _e11 = storage_0_2_[(_e6 | 4u)];
    let _e16 = storage_0_2_[(_e6 | 5u)];
    let _e21 = storage_0_2_[(_e6 | 6u)];
    let _e26 = storage_0_2_[(_e6 | 7u)];
    let _e31 = storage_0_2_[(_e6 | 9u)];
    let _e36 = storage_0_2_[(_e6 | 10u)];
    let _e41 = storage_0_2_[(_e6 | 2u)];
    let _e46 = storage_0_2_[(_e6 + 48u)];
    let _e59 = uniform_struct_0_0_.f0_.x;
    let _e64 = uniform_struct_0_0_.f1_.x;
    let _e70 = uniform_struct_0_0_.f2_.x;
    let _e76 = uniform_struct_0_0_.f3_.x;
    let _e81 = uniform_struct_0_0_.f0_.y;
    let _e86 = uniform_struct_0_0_.f1_.y;
    let _e92 = uniform_struct_0_0_.f2_.y;
    let _e98 = uniform_struct_0_0_.f3_.y;
    let _e103 = uniform_struct_0_0_.f0_.w;
    let _e108 = uniform_struct_0_0_.f1_.w;
    let _e114 = uniform_struct_0_0_.f2_.w;
    let _e120 = uniform_struct_0_0_.f3_.w;
    let _e121 = (_e120 + (((in0_.x * _e103) + (in0_.y * _e108)) + (in0_.z * _e114)));
    let _e125 = uniform_struct_0_0_.f9_.x;
    let _e130 = uniform_struct_0_0_.f10_.x;
    let _e136 = uniform_struct_0_0_.f11_.x;
    let _e142 = uniform_struct_0_0_.f12_.x;
    let _e147 = uniform_struct_0_0_.f9_.y;
    let _e152 = uniform_struct_0_0_.f10_.y;
    let _e158 = uniform_struct_0_0_.f11_.y;
    let _e164 = uniform_struct_0_0_.f12_.y;
    let _e169 = uniform_struct_0_0_.f9_.z;
    let _e174 = uniform_struct_0_0_.f10_.z;
    let _e180 = uniform_struct_0_0_.f11_.z;
    let _e186 = uniform_struct_0_0_.f12_.z;
    let _e191 = uniform_struct_0_0_.f9_.w;
    let _e196 = uniform_struct_0_0_.f10_.w;
    let _e202 = uniform_struct_0_0_.f11_.w;
    let _e208 = uniform_struct_0_0_.f12_.w;
    let _e209 = (_e208 + (((in5_.x * _e191) + (in5_.y * _e196)) + (in5_.z * _e202)));
    let _e216 = (1f / ((abs(in1_.x) + abs(in1_.y)) + abs(in1_.z)));
    let _e217 = (in1_.x * _e216);
    let _e218 = (in1_.y * _e216);
    if (in1_.z < 0f) {
        let _e224 = sign(_e217);
        let _e233 = sign(_e218);
        encoded_y_u002e_sroa_u002e_0_u002e_0_ = ((1f - abs(_e217)) * select(_e233, 1f, (_e233 == 0f)));
        encoded_x_u002e_sroa_u002e_0_u002e_0_ = ((1f - abs(_e218)) * select(_e224, 1f, (_e224 == 0f)));
    } else {
        encoded_y_u002e_sroa_u002e_0_u002e_0_ = _e218;
        encoded_x_u002e_sroa_u002e_0_u002e_0_ = _e217;
    }
    let _e244 = encoded_y_u002e_sroa_u002e_0_u002e_0_;
    let _e246 = encoded_x_u002e_sroa_u002e_0_u002e_0_;
    if ((_e121 > 0f) & (_e209 > 0f)) {
    } else {
        previous_depth_u002e_sroa_u002e_0_u002e_0_ = 65535u;
        motion_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
        motion_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e259 = previous_depth_u002e_sroa_u002e_0_u002e_0_;
        let _e261 = motion_y_u002e_sroa_u002e_0_u002e_0_;
        let _e263 = motion_x_u002e_sroa_u002e_0_u002e_0_;
        fragment_out.o0_ = vec4<f32>(_e11, _e16, _e21, _e26);
        fragment_out.o1_ = vec2<f32>(_e246, _e244);
        fragment_out.o2_ = in4_;
        fragment_out.o3_ = vec2<f32>(in0_.x, in0_.y);
        fragment_out.o4_ = vec4<f32>(_e31, _e41, _e36, _e46);
        fragment_out.o5_ = vec2<f32>(_e263, _e261);
        fragment_out.o6_ = _e259;
        let _e284 = fragment_out;
        return _e284;
    }
    if (in5_.w > 0.5f) {
    } else {
        previous_depth_u002e_sroa_u002e_0_u002e_0_ = 65535u;
        motion_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
        motion_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e295 = previous_depth_u002e_sroa_u002e_0_u002e_0_;
        let _e297 = motion_y_u002e_sroa_u002e_0_u002e_0_;
        let _e299 = motion_x_u002e_sroa_u002e_0_u002e_0_;
        fragment_out.o0_ = vec4<f32>(_e11, _e16, _e21, _e26);
        fragment_out.o1_ = vec2<f32>(_e246, _e244);
        fragment_out.o2_ = in4_;
        fragment_out.o3_ = vec2<f32>(in0_.x, in0_.y);
        fragment_out.o4_ = vec4<f32>(_e31, _e41, _e36, _e46);
        fragment_out.o5_ = vec2<f32>(_e299, _e297);
        fragment_out.o6_ = _e295;
        let _e320 = fragment_out;
        return _e320;
    }
    previous_depth_u002e_sroa_u002e_0_u002e_0_ = u32(((clamp(((_e186 + (((in5_.x * _e169) + (in5_.y * _e174)) + (in5_.z * _e180))) / _e209), 0f, 1f) * 65534f) + 0.5f));
    motion_y_u002e_sroa_u002e_0_u002e_0_ = ((0.5f - (((_e98 + (((in0_.x * _e81) + (in0_.y * _e86)) + (in0_.z * _e92))) / _e121) * 0.5f)) + ((((_e164 + (((in5_.x * _e147) + (in5_.y * _e152)) + (in5_.z * _e158))) / _e209) * 0.5f) + -0.5f));
    motion_x_u002e_sroa_u002e_0_u002e_0_ = (((((_e76 + (((in0_.x * _e59) + (in0_.y * _e64)) + (in0_.z * _e70))) / _e121) * 0.5f) + 0.5f) - ((((_e142 + (((in5_.x * _e125) + (in5_.y * _e130)) + (in5_.z * _e136))) / _e209) * 0.5f) + 0.5f));
    let _e356 = previous_depth_u002e_sroa_u002e_0_u002e_0_;
    let _e358 = motion_y_u002e_sroa_u002e_0_u002e_0_;
    let _e360 = motion_x_u002e_sroa_u002e_0_u002e_0_;
    fragment_out.o0_ = vec4<f32>(_e11, _e16, _e21, _e26);
    fragment_out.o1_ = vec2<f32>(_e246, _e244);
    fragment_out.o2_ = in4_;
    fragment_out.o3_ = vec2<f32>(in0_.x, in0_.y);
    fragment_out.o4_ = vec4<f32>(_e31, _e41, _e36, _e46);
    fragment_out.o5_ = vec2<f32>(_e360, _e358);
    fragment_out.o6_ = _e356;
    let _e381 = fragment_out;
    return _e381;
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
        let _e165 = (in4_1 * 80u);
        let _e170 = storage_0_2_[(_e165 | 4u)];
        let _e176 = storage_0_2_[(_e165 | 5u)];
        let _e182 = storage_0_2_[(_e165 | 6u)];
        let _e188 = storage_0_2_[(_e165 | 7u)];
        let _e193 = storage_0_2_[(_e165 | 9u)];
        let _e199 = storage_0_2_[(_e165 | 2u)];
        let _e205 = storage_0_2_[(_e165 + 48u)];
        let _e210 = (((_e30.x + -1f) * _e39) + 1f);
        fragment_out_2.o0_ = vec4<f32>((_e11.x * _e170), (_e11.y * _e176), (_e11.z * _e182), _e188);
        fragment_out_2.o1_ = vec2<f32>(_e163, _e161);
        fragment_out_2.o2_ = in4_1;
        fragment_out_2.o3_ = vec2<f32>(_e20.x, _e20.y);
        fragment_out_2.o4_ = vec4<f32>((_e16.y * _e193), (_e16.z * _e199), _e20.z, _e205);
        fragment_out_2.o7_ = vec2<f32>(_e210, _e210);
        let _e229 = fragment_out_2;
        return _e229;
    }
    let _e233 = sign(_e154);
    let _e242 = sign(_e155);
    encoded_y_u002e_sroa_u002e_0_u002e_0_1 = ((1f - abs(_e154)) * select(_e242, 1f, (_e242 == 0f)));
    encoded_x_u002e_sroa_u002e_0_u002e_0_1 = ((1f - abs(_e155)) * select(_e233, 1f, (_e233 == 0f)));
    let _e251 = encoded_y_u002e_sroa_u002e_0_u002e_0_1;
    let _e253 = encoded_x_u002e_sroa_u002e_0_u002e_0_1;
    let _e255 = (in4_1 * 80u);
    let _e260 = storage_0_2_[(_e255 | 4u)];
    let _e266 = storage_0_2_[(_e255 | 5u)];
    let _e272 = storage_0_2_[(_e255 | 6u)];
    let _e278 = storage_0_2_[(_e255 | 7u)];
    let _e283 = storage_0_2_[(_e255 | 9u)];
    let _e289 = storage_0_2_[(_e255 | 2u)];
    let _e295 = storage_0_2_[(_e255 + 48u)];
    let _e300 = (((_e30.x + -1f) * _e39) + 1f);
    fragment_out_2.o0_ = vec4<f32>((_e11.x * _e260), (_e11.y * _e266), (_e11.z * _e272), _e278);
    fragment_out_2.o1_ = vec2<f32>(_e253, _e251);
    fragment_out_2.o2_ = in4_1;
    fragment_out_2.o3_ = vec2<f32>(_e20.x, _e20.y);
    fragment_out_2.o4_ = vec4<f32>((_e16.y * _e283), (_e16.z * _e289), _e20.z, _e295);
    fragment_out_2.o7_ = vec2<f32>(_e300, _e300);
    let _e319 = fragment_out_2;
    return _e319;
}

@vertex
fn vs_main(@builtin(instance_index) instance_index: u32, @location(0) in0_1: vec3<f32>, @location(1) in1_2: vec3<f32>, @location(2) in2_1: vec2<f32>, @location(3) in3_1: vec3<f32>, @location(6) in6_1: vec2<f32>) -> VertexOut {
    var previous_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e20 = (instance_index * 52u);
    let _e23 = storage_0_1_[_e20];
    let _e27 = (_e20 + 4u);
    let _e30 = storage_0_1_[_e27];
    let _e35 = (_e20 + 8u);
    let _e38 = storage_0_1_[_e35];
    let _e43 = (_e20 + 12u);
    let _e46 = storage_0_1_[_e43];
    let _e50 = (_e20 | 1u);
    let _e53 = storage_0_1_[_e50];
    let _e57 = (_e20 + 5u);
    let _e60 = storage_0_1_[_e57];
    let _e65 = (_e20 + 9u);
    let _e68 = storage_0_1_[_e65];
    let _e73 = (_e20 + 13u);
    let _e76 = storage_0_1_[_e73];
    let _e80 = (_e20 | 2u);
    let _e83 = storage_0_1_[_e80];
    let _e87 = (_e20 + 6u);
    let _e90 = storage_0_1_[_e87];
    let _e95 = (_e20 + 10u);
    let _e98 = storage_0_1_[_e95];
    let _e103 = (_e20 + 14u);
    let _e106 = storage_0_1_[_e103];
    vertex_out.o0_ = vec3<f32>(((((in0_1.x * bitcast<f32>(_e23)) + (in0_1.y * bitcast<f32>(_e30))) + (in0_1.z * bitcast<f32>(_e38))) + bitcast<f32>(_e46)), ((((in0_1.x * bitcast<f32>(_e53)) + (in0_1.y * bitcast<f32>(_e60))) + (in0_1.z * bitcast<f32>(_e68))) + bitcast<f32>(_e76)), ((((in0_1.x * bitcast<f32>(_e83)) + (in0_1.y * bitcast<f32>(_e90))) + (in0_1.z * bitcast<f32>(_e98))) + bitcast<f32>(_e106)));
    let _e116 = storage_0_1_[(_e20 + 16u)];
    let _e123 = storage_0_1_[(_e20 + 20u)];
    let _e131 = storage_0_1_[(_e20 + 24u)];
    let _e139 = storage_0_1_[(_e20 + 28u)];
    let _e143 = ((((in1_2.x * bitcast<f32>(_e116)) + (in1_2.y * bitcast<f32>(_e123))) + (in1_2.z * bitcast<f32>(_e131))) + (bitcast<f32>(_e139) * 0f));
    let _e148 = storage_0_1_[(_e20 + 17u)];
    let _e155 = storage_0_1_[(_e20 + 21u)];
    let _e163 = storage_0_1_[(_e20 + 25u)];
    let _e171 = storage_0_1_[(_e20 + 29u)];
    let _e175 = ((((in1_2.x * bitcast<f32>(_e148)) + (in1_2.y * bitcast<f32>(_e155))) + (in1_2.z * bitcast<f32>(_e163))) + (bitcast<f32>(_e171) * 0f));
    let _e180 = storage_0_1_[(_e20 + 18u)];
    let _e187 = storage_0_1_[(_e20 + 22u)];
    let _e195 = storage_0_1_[(_e20 + 26u)];
    let _e203 = storage_0_1_[(_e20 + 30u)];
    let _e207 = ((((in1_2.x * bitcast<f32>(_e180)) + (in1_2.y * bitcast<f32>(_e187))) + (in1_2.z * bitcast<f32>(_e195))) + (bitcast<f32>(_e203) * 0f));
    vertex_out.o1_ = vec3<f32>(normalize(vec3<f32>(_e143, _e175, _e207)).x, normalize(vec3<f32>(_e143, _e175, _e207)).y, normalize(vec3<f32>(_e143, _e175, _e207)).z);
    vertex_out.o2_ = vec2<f32>(in2_1.x, in2_1.y);
    let _e225 = storage_0_1_[_e20];
    let _e230 = storage_0_1_[_e27];
    let _e236 = storage_0_1_[_e35];
    let _e242 = storage_0_1_[_e43];
    let _e246 = ((((in3_1.x * bitcast<f32>(_e225)) + (in3_1.y * bitcast<f32>(_e230))) + (in3_1.z * bitcast<f32>(_e236))) + (bitcast<f32>(_e242) * 0f));
    let _e249 = storage_0_1_[_e50];
    let _e254 = storage_0_1_[_e57];
    let _e260 = storage_0_1_[_e65];
    let _e266 = storage_0_1_[_e73];
    let _e270 = ((((in3_1.x * bitcast<f32>(_e249)) + (in3_1.y * bitcast<f32>(_e254))) + (in3_1.z * bitcast<f32>(_e260))) + (bitcast<f32>(_e266) * 0f));
    let _e273 = storage_0_1_[_e80];
    let _e278 = storage_0_1_[_e87];
    let _e284 = storage_0_1_[_e95];
    let _e290 = storage_0_1_[_e103];
    let _e294 = ((((in3_1.x * bitcast<f32>(_e273)) + (in3_1.y * bitcast<f32>(_e278))) + (in3_1.z * bitcast<f32>(_e284))) + (bitcast<f32>(_e290) * 0f));
    vertex_out.o3_ = vec3<f32>(normalize(vec3<f32>(_e246, _e270, _e294)).x, normalize(vec3<f32>(_e246, _e270, _e294)).y, normalize(vec3<f32>(_e246, _e270, _e294)).z);
    vertex_out.o6_ = vec2<f32>(in6_1.x, in6_1.y);
    let _e314 = storage_0_1_[(_e20 + 48u)];
    vertex_out.o4_ = _e314;
    let _e321 = storage_0_1_[(_e20 + 49u)];
    if (_e321 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e327 = previous_w_u002e_sroa_u002e_0_u002e_0_;
        let _e332 = storage_0_1_[(_e20 + 32u)];
        let _e339 = storage_0_1_[(_e20 + 36u)];
        let _e347 = storage_0_1_[(_e20 + 40u)];
        let _e355 = storage_0_1_[(_e20 + 44u)];
        let _e362 = storage_0_1_[(_e20 + 33u)];
        let _e369 = storage_0_1_[(_e20 + 37u)];
        let _e377 = storage_0_1_[(_e20 + 41u)];
        let _e385 = storage_0_1_[(_e20 + 45u)];
        let _e392 = storage_0_1_[(_e20 + 34u)];
        let _e399 = storage_0_1_[(_e20 + 38u)];
        let _e407 = storage_0_1_[(_e20 + 42u)];
        let _e415 = storage_0_1_[(_e20 + 46u)];
        vertex_out.o5_ = vec4<f32>(((((in0_1.x * bitcast<f32>(_e332)) + (in0_1.y * bitcast<f32>(_e339))) + (in0_1.z * bitcast<f32>(_e347))) + bitcast<f32>(_e355)), ((((in0_1.x * bitcast<f32>(_e362)) + (in0_1.y * bitcast<f32>(_e369))) + (in0_1.z * bitcast<f32>(_e377))) + bitcast<f32>(_e385)), ((((in0_1.x * bitcast<f32>(_e392)) + (in0_1.y * bitcast<f32>(_e399))) + (in0_1.z * bitcast<f32>(_e407))) + bitcast<f32>(_e415)), _e327);
        let _e423 = storage_0_1_[_e20];
        let _e428 = storage_0_1_[_e27];
        let _e434 = storage_0_1_[_e35];
        let _e440 = storage_0_1_[_e43];
        let _e442 = ((((in0_1.x * bitcast<f32>(_e423)) + (in0_1.y * bitcast<f32>(_e428))) + (in0_1.z * bitcast<f32>(_e434))) + bitcast<f32>(_e440));
        let _e445 = storage_0_1_[_e50];
        let _e450 = storage_0_1_[_e57];
        let _e456 = storage_0_1_[_e65];
        let _e462 = storage_0_1_[_e73];
        let _e464 = ((((in0_1.x * bitcast<f32>(_e445)) + (in0_1.y * bitcast<f32>(_e450))) + (in0_1.z * bitcast<f32>(_e456))) + bitcast<f32>(_e462));
        let _e467 = storage_0_1_[_e80];
        let _e472 = storage_0_1_[_e87];
        let _e478 = storage_0_1_[_e95];
        let _e484 = storage_0_1_[_e103];
        let _e486 = ((((in0_1.x * bitcast<f32>(_e467)) + (in0_1.y * bitcast<f32>(_e472))) + (in0_1.z * bitcast<f32>(_e478))) + bitcast<f32>(_e484));
        let _e490 = uniform_struct_0_0_.f0_.x;
        let _e495 = uniform_struct_0_0_.f1_.x;
        let _e501 = uniform_struct_0_0_.f2_.x;
        let _e507 = uniform_struct_0_0_.f3_.x;
        let _e512 = uniform_struct_0_0_.f0_.y;
        let _e517 = uniform_struct_0_0_.f1_.y;
        let _e523 = uniform_struct_0_0_.f2_.y;
        let _e529 = uniform_struct_0_0_.f3_.y;
        let _e534 = uniform_struct_0_0_.f0_.z;
        let _e539 = uniform_struct_0_0_.f1_.z;
        let _e545 = uniform_struct_0_0_.f2_.z;
        let _e551 = uniform_struct_0_0_.f3_.z;
        let _e556 = uniform_struct_0_0_.f0_.w;
        let _e561 = uniform_struct_0_0_.f1_.w;
        let _e567 = uniform_struct_0_0_.f2_.w;
        let _e573 = uniform_struct_0_0_.f3_.w;
        vertex_out.position = vec4<f32>((_e507 + (((_e442 * _e490) + (_e464 * _e495)) + (_e501 * _e486))), (_e529 + (((_e442 * _e512) + (_e464 * _e517)) + (_e486 * _e523))), (_e551 + (((_e442 * _e534) + (_e464 * _e539)) + (_e486 * _e545))), (_e573 + (((_e442 * _e556) + (_e464 * _e561)) + (_e486 * _e567))));
        let _e579 = vertex_out;
        return _e579;
    }
    let _e584 = storage_0_1_[(_e20 + 35u)];
    let _e591 = storage_0_1_[(_e20 + 39u)];
    let _e599 = storage_0_1_[(_e20 + 43u)];
    let _e607 = storage_0_1_[(_e20 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_ = ((((in0_1.x * bitcast<f32>(_e584)) + (in0_1.y * bitcast<f32>(_e591))) + (in0_1.z * bitcast<f32>(_e599))) + bitcast<f32>(_e607));
    let _e612 = previous_w_u002e_sroa_u002e_0_u002e_0_;
    let _e617 = storage_0_1_[(_e20 + 32u)];
    let _e624 = storage_0_1_[(_e20 + 36u)];
    let _e632 = storage_0_1_[(_e20 + 40u)];
    let _e640 = storage_0_1_[(_e20 + 44u)];
    let _e647 = storage_0_1_[(_e20 + 33u)];
    let _e654 = storage_0_1_[(_e20 + 37u)];
    let _e662 = storage_0_1_[(_e20 + 41u)];
    let _e670 = storage_0_1_[(_e20 + 45u)];
    let _e677 = storage_0_1_[(_e20 + 34u)];
    let _e684 = storage_0_1_[(_e20 + 38u)];
    let _e692 = storage_0_1_[(_e20 + 42u)];
    let _e700 = storage_0_1_[(_e20 + 46u)];
    vertex_out.o5_ = vec4<f32>(((((in0_1.x * bitcast<f32>(_e617)) + (in0_1.y * bitcast<f32>(_e624))) + (in0_1.z * bitcast<f32>(_e632))) + bitcast<f32>(_e640)), ((((in0_1.x * bitcast<f32>(_e647)) + (in0_1.y * bitcast<f32>(_e654))) + (in0_1.z * bitcast<f32>(_e662))) + bitcast<f32>(_e670)), ((((in0_1.x * bitcast<f32>(_e677)) + (in0_1.y * bitcast<f32>(_e684))) + (in0_1.z * bitcast<f32>(_e692))) + bitcast<f32>(_e700)), _e612);
    let _e708 = storage_0_1_[_e20];
    let _e713 = storage_0_1_[_e27];
    let _e719 = storage_0_1_[_e35];
    let _e725 = storage_0_1_[_e43];
    let _e727 = ((((in0_1.x * bitcast<f32>(_e708)) + (in0_1.y * bitcast<f32>(_e713))) + (in0_1.z * bitcast<f32>(_e719))) + bitcast<f32>(_e725));
    let _e730 = storage_0_1_[_e50];
    let _e735 = storage_0_1_[_e57];
    let _e741 = storage_0_1_[_e65];
    let _e747 = storage_0_1_[_e73];
    let _e749 = ((((in0_1.x * bitcast<f32>(_e730)) + (in0_1.y * bitcast<f32>(_e735))) + (in0_1.z * bitcast<f32>(_e741))) + bitcast<f32>(_e747));
    let _e752 = storage_0_1_[_e80];
    let _e757 = storage_0_1_[_e87];
    let _e763 = storage_0_1_[_e95];
    let _e769 = storage_0_1_[_e103];
    let _e771 = ((((in0_1.x * bitcast<f32>(_e752)) + (in0_1.y * bitcast<f32>(_e757))) + (in0_1.z * bitcast<f32>(_e763))) + bitcast<f32>(_e769));
    let _e775 = uniform_struct_0_0_.f0_.x;
    let _e780 = uniform_struct_0_0_.f1_.x;
    let _e786 = uniform_struct_0_0_.f2_.x;
    let _e792 = uniform_struct_0_0_.f3_.x;
    let _e797 = uniform_struct_0_0_.f0_.y;
    let _e802 = uniform_struct_0_0_.f1_.y;
    let _e808 = uniform_struct_0_0_.f2_.y;
    let _e814 = uniform_struct_0_0_.f3_.y;
    let _e819 = uniform_struct_0_0_.f0_.z;
    let _e824 = uniform_struct_0_0_.f1_.z;
    let _e830 = uniform_struct_0_0_.f2_.z;
    let _e836 = uniform_struct_0_0_.f3_.z;
    let _e841 = uniform_struct_0_0_.f0_.w;
    let _e846 = uniform_struct_0_0_.f1_.w;
    let _e852 = uniform_struct_0_0_.f2_.w;
    let _e858 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e792 + (((_e727 * _e775) + (_e749 * _e780)) + (_e786 * _e771))), (_e814 + (((_e727 * _e797) + (_e749 * _e802)) + (_e771 * _e808))), (_e836 + (((_e727 * _e819) + (_e749 * _e824)) + (_e771 * _e830))), (_e858 + (((_e727 * _e841) + (_e749 * _e846)) + (_e771 * _e852))));
    let _e864 = vertex_out;
    return _e864;
}

@vertex
fn vs_main_indirect(@builtin(instance_index) instance_index_1: u32, @location(0) in0_2: vec3<f32>, @location(1) in1_3: vec3<f32>, @location(2) in2_2: vec2<f32>, @location(3) in3_2: vec3<f32>, @location(6) in6_2: vec2<f32>) -> VertexOut {
    var previous_w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var vertex_out_1: VertexOut;

    let _e8 = storage_1_0_[instance_index_1];
    let _e23 = (_e8 * 52u);
    let _e26 = storage_0_1_[_e23];
    let _e30 = (_e23 + 4u);
    let _e33 = storage_0_1_[_e30];
    let _e38 = (_e23 + 8u);
    let _e41 = storage_0_1_[_e38];
    let _e46 = (_e23 + 12u);
    let _e49 = storage_0_1_[_e46];
    let _e53 = (_e23 | 1u);
    let _e56 = storage_0_1_[_e53];
    let _e60 = (_e23 + 5u);
    let _e63 = storage_0_1_[_e60];
    let _e68 = (_e23 + 9u);
    let _e71 = storage_0_1_[_e68];
    let _e76 = (_e23 + 13u);
    let _e79 = storage_0_1_[_e76];
    let _e83 = (_e23 | 2u);
    let _e86 = storage_0_1_[_e83];
    let _e90 = (_e23 + 6u);
    let _e93 = storage_0_1_[_e90];
    let _e98 = (_e23 + 10u);
    let _e101 = storage_0_1_[_e98];
    let _e106 = (_e23 + 14u);
    let _e109 = storage_0_1_[_e106];
    vertex_out_1.o0_ = vec3<f32>(((((in0_2.x * bitcast<f32>(_e26)) + (in0_2.y * bitcast<f32>(_e33))) + (in0_2.z * bitcast<f32>(_e41))) + bitcast<f32>(_e49)), ((((in0_2.x * bitcast<f32>(_e56)) + (in0_2.y * bitcast<f32>(_e63))) + (in0_2.z * bitcast<f32>(_e71))) + bitcast<f32>(_e79)), ((((in0_2.x * bitcast<f32>(_e86)) + (in0_2.y * bitcast<f32>(_e93))) + (in0_2.z * bitcast<f32>(_e101))) + bitcast<f32>(_e109)));
    let _e119 = storage_0_1_[(_e23 + 16u)];
    let _e126 = storage_0_1_[(_e23 + 20u)];
    let _e134 = storage_0_1_[(_e23 + 24u)];
    let _e142 = storage_0_1_[(_e23 + 28u)];
    let _e146 = ((((in1_3.x * bitcast<f32>(_e119)) + (in1_3.y * bitcast<f32>(_e126))) + (in1_3.z * bitcast<f32>(_e134))) + (bitcast<f32>(_e142) * 0f));
    let _e151 = storage_0_1_[(_e23 + 17u)];
    let _e158 = storage_0_1_[(_e23 + 21u)];
    let _e166 = storage_0_1_[(_e23 + 25u)];
    let _e174 = storage_0_1_[(_e23 + 29u)];
    let _e178 = ((((in1_3.x * bitcast<f32>(_e151)) + (in1_3.y * bitcast<f32>(_e158))) + (in1_3.z * bitcast<f32>(_e166))) + (bitcast<f32>(_e174) * 0f));
    let _e183 = storage_0_1_[(_e23 + 18u)];
    let _e190 = storage_0_1_[(_e23 + 22u)];
    let _e198 = storage_0_1_[(_e23 + 26u)];
    let _e206 = storage_0_1_[(_e23 + 30u)];
    let _e210 = ((((in1_3.x * bitcast<f32>(_e183)) + (in1_3.y * bitcast<f32>(_e190))) + (in1_3.z * bitcast<f32>(_e198))) + (bitcast<f32>(_e206) * 0f));
    vertex_out_1.o1_ = vec3<f32>(normalize(vec3<f32>(_e146, _e178, _e210)).x, normalize(vec3<f32>(_e146, _e178, _e210)).y, normalize(vec3<f32>(_e146, _e178, _e210)).z);
    vertex_out_1.o2_ = vec2<f32>(in2_2.x, in2_2.y);
    let _e228 = storage_0_1_[_e23];
    let _e233 = storage_0_1_[_e30];
    let _e239 = storage_0_1_[_e38];
    let _e245 = storage_0_1_[_e46];
    let _e249 = ((((in3_2.x * bitcast<f32>(_e228)) + (in3_2.y * bitcast<f32>(_e233))) + (in3_2.z * bitcast<f32>(_e239))) + (bitcast<f32>(_e245) * 0f));
    let _e252 = storage_0_1_[_e53];
    let _e257 = storage_0_1_[_e60];
    let _e263 = storage_0_1_[_e68];
    let _e269 = storage_0_1_[_e76];
    let _e273 = ((((in3_2.x * bitcast<f32>(_e252)) + (in3_2.y * bitcast<f32>(_e257))) + (in3_2.z * bitcast<f32>(_e263))) + (bitcast<f32>(_e269) * 0f));
    let _e276 = storage_0_1_[_e83];
    let _e281 = storage_0_1_[_e90];
    let _e287 = storage_0_1_[_e98];
    let _e293 = storage_0_1_[_e106];
    let _e297 = ((((in3_2.x * bitcast<f32>(_e276)) + (in3_2.y * bitcast<f32>(_e281))) + (in3_2.z * bitcast<f32>(_e287))) + (bitcast<f32>(_e293) * 0f));
    vertex_out_1.o3_ = vec3<f32>(normalize(vec3<f32>(_e249, _e273, _e297)).x, normalize(vec3<f32>(_e249, _e273, _e297)).y, normalize(vec3<f32>(_e249, _e273, _e297)).z);
    vertex_out_1.o6_ = vec2<f32>(in6_2.x, in6_2.y);
    let _e317 = storage_0_1_[(_e23 + 48u)];
    vertex_out_1.o4_ = _e317;
    let _e324 = storage_0_1_[(_e23 + 49u)];
    if (_e324 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        let _e330 = previous_w_u002e_sroa_u002e_0_u002e_0_1;
        let _e335 = storage_0_1_[(_e23 + 32u)];
        let _e342 = storage_0_1_[(_e23 + 36u)];
        let _e350 = storage_0_1_[(_e23 + 40u)];
        let _e358 = storage_0_1_[(_e23 + 44u)];
        let _e365 = storage_0_1_[(_e23 + 33u)];
        let _e372 = storage_0_1_[(_e23 + 37u)];
        let _e380 = storage_0_1_[(_e23 + 41u)];
        let _e388 = storage_0_1_[(_e23 + 45u)];
        let _e395 = storage_0_1_[(_e23 + 34u)];
        let _e402 = storage_0_1_[(_e23 + 38u)];
        let _e410 = storage_0_1_[(_e23 + 42u)];
        let _e418 = storage_0_1_[(_e23 + 46u)];
        vertex_out_1.o5_ = vec4<f32>(((((in0_2.x * bitcast<f32>(_e335)) + (in0_2.y * bitcast<f32>(_e342))) + (in0_2.z * bitcast<f32>(_e350))) + bitcast<f32>(_e358)), ((((in0_2.x * bitcast<f32>(_e365)) + (in0_2.y * bitcast<f32>(_e372))) + (in0_2.z * bitcast<f32>(_e380))) + bitcast<f32>(_e388)), ((((in0_2.x * bitcast<f32>(_e395)) + (in0_2.y * bitcast<f32>(_e402))) + (in0_2.z * bitcast<f32>(_e410))) + bitcast<f32>(_e418)), _e330);
        let _e426 = storage_0_1_[_e23];
        let _e431 = storage_0_1_[_e30];
        let _e437 = storage_0_1_[_e38];
        let _e443 = storage_0_1_[_e46];
        let _e445 = ((((in0_2.x * bitcast<f32>(_e426)) + (in0_2.y * bitcast<f32>(_e431))) + (in0_2.z * bitcast<f32>(_e437))) + bitcast<f32>(_e443));
        let _e448 = storage_0_1_[_e53];
        let _e453 = storage_0_1_[_e60];
        let _e459 = storage_0_1_[_e68];
        let _e465 = storage_0_1_[_e76];
        let _e467 = ((((in0_2.x * bitcast<f32>(_e448)) + (in0_2.y * bitcast<f32>(_e453))) + (in0_2.z * bitcast<f32>(_e459))) + bitcast<f32>(_e465));
        let _e470 = storage_0_1_[_e83];
        let _e475 = storage_0_1_[_e90];
        let _e481 = storage_0_1_[_e98];
        let _e487 = storage_0_1_[_e106];
        let _e489 = ((((in0_2.x * bitcast<f32>(_e470)) + (in0_2.y * bitcast<f32>(_e475))) + (in0_2.z * bitcast<f32>(_e481))) + bitcast<f32>(_e487));
        let _e493 = uniform_struct_0_0_.f0_.x;
        let _e498 = uniform_struct_0_0_.f1_.x;
        let _e504 = uniform_struct_0_0_.f2_.x;
        let _e510 = uniform_struct_0_0_.f3_.x;
        let _e515 = uniform_struct_0_0_.f0_.y;
        let _e520 = uniform_struct_0_0_.f1_.y;
        let _e526 = uniform_struct_0_0_.f2_.y;
        let _e532 = uniform_struct_0_0_.f3_.y;
        let _e537 = uniform_struct_0_0_.f0_.z;
        let _e542 = uniform_struct_0_0_.f1_.z;
        let _e548 = uniform_struct_0_0_.f2_.z;
        let _e554 = uniform_struct_0_0_.f3_.z;
        let _e559 = uniform_struct_0_0_.f0_.w;
        let _e564 = uniform_struct_0_0_.f1_.w;
        let _e570 = uniform_struct_0_0_.f2_.w;
        let _e576 = uniform_struct_0_0_.f3_.w;
        vertex_out_1.position = vec4<f32>((_e510 + (((_e445 * _e493) + (_e467 * _e498)) + (_e504 * _e489))), (_e532 + (((_e445 * _e515) + (_e467 * _e520)) + (_e489 * _e526))), (_e554 + (((_e445 * _e537) + (_e467 * _e542)) + (_e489 * _e548))), (_e576 + (((_e445 * _e559) + (_e467 * _e564)) + (_e489 * _e570))));
        let _e582 = vertex_out_1;
        return _e582;
    }
    let _e587 = storage_0_1_[(_e23 + 35u)];
    let _e594 = storage_0_1_[(_e23 + 39u)];
    let _e602 = storage_0_1_[(_e23 + 43u)];
    let _e610 = storage_0_1_[(_e23 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_1 = ((((in0_2.x * bitcast<f32>(_e587)) + (in0_2.y * bitcast<f32>(_e594))) + (in0_2.z * bitcast<f32>(_e602))) + bitcast<f32>(_e610));
    let _e615 = previous_w_u002e_sroa_u002e_0_u002e_0_1;
    let _e620 = storage_0_1_[(_e23 + 32u)];
    let _e627 = storage_0_1_[(_e23 + 36u)];
    let _e635 = storage_0_1_[(_e23 + 40u)];
    let _e643 = storage_0_1_[(_e23 + 44u)];
    let _e650 = storage_0_1_[(_e23 + 33u)];
    let _e657 = storage_0_1_[(_e23 + 37u)];
    let _e665 = storage_0_1_[(_e23 + 41u)];
    let _e673 = storage_0_1_[(_e23 + 45u)];
    let _e680 = storage_0_1_[(_e23 + 34u)];
    let _e687 = storage_0_1_[(_e23 + 38u)];
    let _e695 = storage_0_1_[(_e23 + 42u)];
    let _e703 = storage_0_1_[(_e23 + 46u)];
    vertex_out_1.o5_ = vec4<f32>(((((in0_2.x * bitcast<f32>(_e620)) + (in0_2.y * bitcast<f32>(_e627))) + (in0_2.z * bitcast<f32>(_e635))) + bitcast<f32>(_e643)), ((((in0_2.x * bitcast<f32>(_e650)) + (in0_2.y * bitcast<f32>(_e657))) + (in0_2.z * bitcast<f32>(_e665))) + bitcast<f32>(_e673)), ((((in0_2.x * bitcast<f32>(_e680)) + (in0_2.y * bitcast<f32>(_e687))) + (in0_2.z * bitcast<f32>(_e695))) + bitcast<f32>(_e703)), _e615);
    let _e711 = storage_0_1_[_e23];
    let _e716 = storage_0_1_[_e30];
    let _e722 = storage_0_1_[_e38];
    let _e728 = storage_0_1_[_e46];
    let _e730 = ((((in0_2.x * bitcast<f32>(_e711)) + (in0_2.y * bitcast<f32>(_e716))) + (in0_2.z * bitcast<f32>(_e722))) + bitcast<f32>(_e728));
    let _e733 = storage_0_1_[_e53];
    let _e738 = storage_0_1_[_e60];
    let _e744 = storage_0_1_[_e68];
    let _e750 = storage_0_1_[_e76];
    let _e752 = ((((in0_2.x * bitcast<f32>(_e733)) + (in0_2.y * bitcast<f32>(_e738))) + (in0_2.z * bitcast<f32>(_e744))) + bitcast<f32>(_e750));
    let _e755 = storage_0_1_[_e83];
    let _e760 = storage_0_1_[_e90];
    let _e766 = storage_0_1_[_e98];
    let _e772 = storage_0_1_[_e106];
    let _e774 = ((((in0_2.x * bitcast<f32>(_e755)) + (in0_2.y * bitcast<f32>(_e760))) + (in0_2.z * bitcast<f32>(_e766))) + bitcast<f32>(_e772));
    let _e778 = uniform_struct_0_0_.f0_.x;
    let _e783 = uniform_struct_0_0_.f1_.x;
    let _e789 = uniform_struct_0_0_.f2_.x;
    let _e795 = uniform_struct_0_0_.f3_.x;
    let _e800 = uniform_struct_0_0_.f0_.y;
    let _e805 = uniform_struct_0_0_.f1_.y;
    let _e811 = uniform_struct_0_0_.f2_.y;
    let _e817 = uniform_struct_0_0_.f3_.y;
    let _e822 = uniform_struct_0_0_.f0_.z;
    let _e827 = uniform_struct_0_0_.f1_.z;
    let _e833 = uniform_struct_0_0_.f2_.z;
    let _e839 = uniform_struct_0_0_.f3_.z;
    let _e844 = uniform_struct_0_0_.f0_.w;
    let _e849 = uniform_struct_0_0_.f1_.w;
    let _e855 = uniform_struct_0_0_.f2_.w;
    let _e861 = uniform_struct_0_0_.f3_.w;
    vertex_out_1.position = vec4<f32>((_e795 + (((_e730 * _e778) + (_e752 * _e783)) + (_e789 * _e774))), (_e817 + (((_e730 * _e800) + (_e752 * _e805)) + (_e774 * _e811))), (_e839 + (((_e730 * _e822) + (_e752 * _e827)) + (_e774 * _e833))), (_e861 + (((_e730 * _e844) + (_e752 * _e849)) + (_e774 * _e855))));
    let _e867 = vertex_out_1;
    return _e867;
}

@vertex
fn vs_main_meshlet(@builtin(vertex_index) vertex_index: u32) -> VertexOut {
    var previous_w_u002e_sroa_u002e_0_u002e_0_2: f32;
    var vertex_out_2: VertexOut;

    let _e4 = (vertex_index >> 5u);
    let _e9 = storage_1_1_[(_e4 & 134217726u)];
    let _e14 = storage_1_1_[(_e4 | 1u)];
    let _e19 = storage_1_2_[(_e14 << 2u)];
    let _e23 = storage_1_2_[(_e19 + (vertex_index & 63u))];
    let _e25 = (_e23 * 13u);
    let _e28 = storage_1_3_[_e25];
    let _e33 = storage_1_3_[(_e25 + 1u)];
    let _e38 = storage_1_3_[(_e25 + 2u)];
    let _e43 = storage_1_3_[(_e25 + 3u)];
    let _e48 = storage_1_3_[(_e25 + 4u)];
    let _e53 = storage_1_3_[(_e25 + 5u)];
    let _e58 = storage_1_3_[(_e25 + 6u)];
    let _e63 = storage_1_3_[(_e25 + 7u)];
    let _e68 = storage_1_3_[(_e25 + 8u)];
    let _e73 = storage_1_3_[(_e25 + 9u)];
    let _e78 = storage_1_3_[(_e25 + 10u)];
    let _e83 = storage_1_3_[(_e25 + 11u)];
    let _e88 = storage_1_3_[(_e25 + 12u)];
    let _e90 = (_e9 * 52u);
    let _e93 = storage_0_1_[_e90];
    let _e97 = (_e90 + 4u);
    let _e100 = storage_0_1_[_e97];
    let _e105 = (_e90 + 8u);
    let _e108 = storage_0_1_[_e105];
    let _e113 = (_e90 + 12u);
    let _e116 = storage_0_1_[_e113];
    let _e120 = (_e90 | 1u);
    let _e123 = storage_0_1_[_e120];
    let _e127 = (_e90 + 5u);
    let _e130 = storage_0_1_[_e127];
    let _e135 = (_e90 + 9u);
    let _e138 = storage_0_1_[_e135];
    let _e143 = (_e90 + 13u);
    let _e146 = storage_0_1_[_e143];
    let _e150 = (_e90 | 2u);
    let _e153 = storage_0_1_[_e150];
    let _e157 = (_e90 + 6u);
    let _e160 = storage_0_1_[_e157];
    let _e165 = (_e90 + 10u);
    let _e168 = storage_0_1_[_e165];
    let _e173 = (_e90 + 14u);
    let _e176 = storage_0_1_[_e173];
    vertex_out_2.o0_ = vec3<f32>(((((_e28 * bitcast<f32>(_e93)) + (_e33 * bitcast<f32>(_e100))) + (_e38 * bitcast<f32>(_e108))) + bitcast<f32>(_e116)), ((((_e28 * bitcast<f32>(_e123)) + (_e33 * bitcast<f32>(_e130))) + (_e38 * bitcast<f32>(_e138))) + bitcast<f32>(_e146)), ((((_e28 * bitcast<f32>(_e153)) + (_e33 * bitcast<f32>(_e160))) + (_e38 * bitcast<f32>(_e168))) + bitcast<f32>(_e176)));
    let _e186 = storage_0_1_[(_e90 + 16u)];
    let _e193 = storage_0_1_[(_e90 + 20u)];
    let _e201 = storage_0_1_[(_e90 + 24u)];
    let _e209 = storage_0_1_[(_e90 + 28u)];
    let _e213 = ((((_e43 * bitcast<f32>(_e186)) + (_e48 * bitcast<f32>(_e193))) + (_e53 * bitcast<f32>(_e201))) + (bitcast<f32>(_e209) * 0f));
    let _e218 = storage_0_1_[(_e90 + 17u)];
    let _e225 = storage_0_1_[(_e90 + 21u)];
    let _e233 = storage_0_1_[(_e90 + 25u)];
    let _e241 = storage_0_1_[(_e90 + 29u)];
    let _e245 = ((((_e43 * bitcast<f32>(_e218)) + (_e48 * bitcast<f32>(_e225))) + (_e53 * bitcast<f32>(_e233))) + (bitcast<f32>(_e241) * 0f));
    let _e250 = storage_0_1_[(_e90 + 18u)];
    let _e257 = storage_0_1_[(_e90 + 22u)];
    let _e265 = storage_0_1_[(_e90 + 26u)];
    let _e273 = storage_0_1_[(_e90 + 30u)];
    let _e277 = ((((_e43 * bitcast<f32>(_e250)) + (_e48 * bitcast<f32>(_e257))) + (_e53 * bitcast<f32>(_e265))) + (bitcast<f32>(_e273) * 0f));
    vertex_out_2.o1_ = vec3<f32>(normalize(vec3<f32>(_e213, _e245, _e277)).x, normalize(vec3<f32>(_e213, _e245, _e277)).y, normalize(vec3<f32>(_e213, _e245, _e277)).z);
    vertex_out_2.o2_ = vec2<f32>(_e58, _e63);
    let _e295 = storage_0_1_[_e90];
    let _e300 = storage_0_1_[_e97];
    let _e306 = storage_0_1_[_e105];
    let _e312 = storage_0_1_[_e113];
    let _e316 = ((((_e68 * bitcast<f32>(_e295)) + (_e73 * bitcast<f32>(_e300))) + (_e78 * bitcast<f32>(_e306))) + (bitcast<f32>(_e312) * 0f));
    let _e319 = storage_0_1_[_e120];
    let _e324 = storage_0_1_[_e127];
    let _e330 = storage_0_1_[_e135];
    let _e336 = storage_0_1_[_e143];
    let _e340 = ((((_e68 * bitcast<f32>(_e319)) + (_e73 * bitcast<f32>(_e324))) + (_e78 * bitcast<f32>(_e330))) + (bitcast<f32>(_e336) * 0f));
    let _e343 = storage_0_1_[_e150];
    let _e348 = storage_0_1_[_e157];
    let _e354 = storage_0_1_[_e165];
    let _e360 = storage_0_1_[_e173];
    let _e364 = ((((_e68 * bitcast<f32>(_e343)) + (_e73 * bitcast<f32>(_e348))) + (_e78 * bitcast<f32>(_e354))) + (bitcast<f32>(_e360) * 0f));
    vertex_out_2.o3_ = vec3<f32>(normalize(vec3<f32>(_e316, _e340, _e364)).x, normalize(vec3<f32>(_e316, _e340, _e364)).y, normalize(vec3<f32>(_e316, _e340, _e364)).z);
    vertex_out_2.o6_ = vec2<f32>(_e83, _e88);
    let _e384 = storage_0_1_[(_e90 + 48u)];
    vertex_out_2.o4_ = _e384;
    let _e391 = storage_0_1_[(_e90 + 49u)];
    if (_e391 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        let _e397 = previous_w_u002e_sroa_u002e_0_u002e_0_2;
        let _e402 = storage_0_1_[(_e90 + 32u)];
        let _e409 = storage_0_1_[(_e90 + 36u)];
        let _e417 = storage_0_1_[(_e90 + 40u)];
        let _e425 = storage_0_1_[(_e90 + 44u)];
        let _e432 = storage_0_1_[(_e90 + 33u)];
        let _e439 = storage_0_1_[(_e90 + 37u)];
        let _e447 = storage_0_1_[(_e90 + 41u)];
        let _e455 = storage_0_1_[(_e90 + 45u)];
        let _e462 = storage_0_1_[(_e90 + 34u)];
        let _e469 = storage_0_1_[(_e90 + 38u)];
        let _e477 = storage_0_1_[(_e90 + 42u)];
        let _e485 = storage_0_1_[(_e90 + 46u)];
        vertex_out_2.o5_ = vec4<f32>(((((_e28 * bitcast<f32>(_e402)) + (_e33 * bitcast<f32>(_e409))) + (_e38 * bitcast<f32>(_e417))) + bitcast<f32>(_e425)), ((((_e28 * bitcast<f32>(_e432)) + (_e33 * bitcast<f32>(_e439))) + (_e38 * bitcast<f32>(_e447))) + bitcast<f32>(_e455)), ((((_e28 * bitcast<f32>(_e462)) + (_e33 * bitcast<f32>(_e469))) + (_e38 * bitcast<f32>(_e477))) + bitcast<f32>(_e485)), _e397);
        let _e493 = storage_0_1_[_e90];
        let _e498 = storage_0_1_[_e97];
        let _e504 = storage_0_1_[_e105];
        let _e510 = storage_0_1_[_e113];
        let _e512 = ((((_e28 * bitcast<f32>(_e493)) + (_e33 * bitcast<f32>(_e498))) + (_e38 * bitcast<f32>(_e504))) + bitcast<f32>(_e510));
        let _e515 = storage_0_1_[_e120];
        let _e520 = storage_0_1_[_e127];
        let _e526 = storage_0_1_[_e135];
        let _e532 = storage_0_1_[_e143];
        let _e534 = ((((_e28 * bitcast<f32>(_e515)) + (_e33 * bitcast<f32>(_e520))) + (_e38 * bitcast<f32>(_e526))) + bitcast<f32>(_e532));
        let _e537 = storage_0_1_[_e150];
        let _e542 = storage_0_1_[_e157];
        let _e548 = storage_0_1_[_e165];
        let _e554 = storage_0_1_[_e173];
        let _e556 = ((((_e28 * bitcast<f32>(_e537)) + (_e33 * bitcast<f32>(_e542))) + (_e38 * bitcast<f32>(_e548))) + bitcast<f32>(_e554));
        let _e560 = uniform_struct_0_0_.f0_.x;
        let _e565 = uniform_struct_0_0_.f1_.x;
        let _e571 = uniform_struct_0_0_.f2_.x;
        let _e577 = uniform_struct_0_0_.f3_.x;
        let _e582 = uniform_struct_0_0_.f0_.y;
        let _e587 = uniform_struct_0_0_.f1_.y;
        let _e593 = uniform_struct_0_0_.f2_.y;
        let _e599 = uniform_struct_0_0_.f3_.y;
        let _e604 = uniform_struct_0_0_.f0_.z;
        let _e609 = uniform_struct_0_0_.f1_.z;
        let _e615 = uniform_struct_0_0_.f2_.z;
        let _e621 = uniform_struct_0_0_.f3_.z;
        let _e626 = uniform_struct_0_0_.f0_.w;
        let _e631 = uniform_struct_0_0_.f1_.w;
        let _e637 = uniform_struct_0_0_.f2_.w;
        let _e643 = uniform_struct_0_0_.f3_.w;
        vertex_out_2.position = vec4<f32>((_e577 + (((_e512 * _e560) + (_e534 * _e565)) + (_e571 * _e556))), (_e599 + (((_e512 * _e582) + (_e534 * _e587)) + (_e556 * _e593))), (_e621 + (((_e512 * _e604) + (_e534 * _e609)) + (_e556 * _e615))), (_e643 + (((_e512 * _e626) + (_e534 * _e631)) + (_e556 * _e637))));
        let _e649 = vertex_out_2;
        return _e649;
    }
    let _e654 = storage_0_1_[(_e90 + 35u)];
    let _e661 = storage_0_1_[(_e90 + 39u)];
    let _e669 = storage_0_1_[(_e90 + 43u)];
    let _e677 = storage_0_1_[(_e90 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_2 = ((((_e28 * bitcast<f32>(_e654)) + (_e33 * bitcast<f32>(_e661))) + (_e38 * bitcast<f32>(_e669))) + bitcast<f32>(_e677));
    let _e682 = previous_w_u002e_sroa_u002e_0_u002e_0_2;
    let _e687 = storage_0_1_[(_e90 + 32u)];
    let _e694 = storage_0_1_[(_e90 + 36u)];
    let _e702 = storage_0_1_[(_e90 + 40u)];
    let _e710 = storage_0_1_[(_e90 + 44u)];
    let _e717 = storage_0_1_[(_e90 + 33u)];
    let _e724 = storage_0_1_[(_e90 + 37u)];
    let _e732 = storage_0_1_[(_e90 + 41u)];
    let _e740 = storage_0_1_[(_e90 + 45u)];
    let _e747 = storage_0_1_[(_e90 + 34u)];
    let _e754 = storage_0_1_[(_e90 + 38u)];
    let _e762 = storage_0_1_[(_e90 + 42u)];
    let _e770 = storage_0_1_[(_e90 + 46u)];
    vertex_out_2.o5_ = vec4<f32>(((((_e28 * bitcast<f32>(_e687)) + (_e33 * bitcast<f32>(_e694))) + (_e38 * bitcast<f32>(_e702))) + bitcast<f32>(_e710)), ((((_e28 * bitcast<f32>(_e717)) + (_e33 * bitcast<f32>(_e724))) + (_e38 * bitcast<f32>(_e732))) + bitcast<f32>(_e740)), ((((_e28 * bitcast<f32>(_e747)) + (_e33 * bitcast<f32>(_e754))) + (_e38 * bitcast<f32>(_e762))) + bitcast<f32>(_e770)), _e682);
    let _e778 = storage_0_1_[_e90];
    let _e783 = storage_0_1_[_e97];
    let _e789 = storage_0_1_[_e105];
    let _e795 = storage_0_1_[_e113];
    let _e797 = ((((_e28 * bitcast<f32>(_e778)) + (_e33 * bitcast<f32>(_e783))) + (_e38 * bitcast<f32>(_e789))) + bitcast<f32>(_e795));
    let _e800 = storage_0_1_[_e120];
    let _e805 = storage_0_1_[_e127];
    let _e811 = storage_0_1_[_e135];
    let _e817 = storage_0_1_[_e143];
    let _e819 = ((((_e28 * bitcast<f32>(_e800)) + (_e33 * bitcast<f32>(_e805))) + (_e38 * bitcast<f32>(_e811))) + bitcast<f32>(_e817));
    let _e822 = storage_0_1_[_e150];
    let _e827 = storage_0_1_[_e157];
    let _e833 = storage_0_1_[_e165];
    let _e839 = storage_0_1_[_e173];
    let _e841 = ((((_e28 * bitcast<f32>(_e822)) + (_e33 * bitcast<f32>(_e827))) + (_e38 * bitcast<f32>(_e833))) + bitcast<f32>(_e839));
    let _e845 = uniform_struct_0_0_.f0_.x;
    let _e850 = uniform_struct_0_0_.f1_.x;
    let _e856 = uniform_struct_0_0_.f2_.x;
    let _e862 = uniform_struct_0_0_.f3_.x;
    let _e867 = uniform_struct_0_0_.f0_.y;
    let _e872 = uniform_struct_0_0_.f1_.y;
    let _e878 = uniform_struct_0_0_.f2_.y;
    let _e884 = uniform_struct_0_0_.f3_.y;
    let _e889 = uniform_struct_0_0_.f0_.z;
    let _e894 = uniform_struct_0_0_.f1_.z;
    let _e900 = uniform_struct_0_0_.f2_.z;
    let _e906 = uniform_struct_0_0_.f3_.z;
    let _e911 = uniform_struct_0_0_.f0_.w;
    let _e916 = uniform_struct_0_0_.f1_.w;
    let _e922 = uniform_struct_0_0_.f2_.w;
    let _e928 = uniform_struct_0_0_.f3_.w;
    vertex_out_2.position = vec4<f32>((_e862 + (((_e797 * _e845) + (_e819 * _e850)) + (_e856 * _e841))), (_e884 + (((_e797 * _e867) + (_e819 * _e872)) + (_e841 * _e878))), (_e906 + (((_e797 * _e889) + (_e819 * _e894)) + (_e841 * _e900))), (_e928 + (((_e797 * _e911) + (_e819 * _e916)) + (_e841 * _e922))));
    let _e934 = vertex_out_2;
    return _e934;
}
