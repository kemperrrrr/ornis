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

struct UniformStruct5_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
}

struct UniformStruct2_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

struct UniformStruct3_ {
    f0_: array<UniformStruct2_, 4>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: f32,
}

struct UniformStruct4_ {
    f0_: vec4<f32>,
    f1_: array<UniformStruct1_, 8>,
    f2_: u32,
    f3_: f32,
    f4_: f32,
    f5_: u32,
    f6_: UniformStruct3_,
}

@group(0) @binding(8)
var tex_0_8_: texture_depth_2d;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(9)
var sampler_0_9_: sampler;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;
@group(0) @binding(5)
var tex_0_5_: texture_2d<u32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(19)
var<uniform> uniform_struct_0_19_: UniformStruct5_;
@group(0) @binding(17)
var tex_0_17_: texture_2d<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_2d<f32>;
@group(0) @binding(7)
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct4_;
@group(0) @binding(22)
var<storage> storage_0_22_: array<u32>;
@group(0) @binding(21)
var<storage> storage_0_21_: array<u32>;
@group(0) @binding(20)
var<storage> storage_0_20_: array<u32>;
@group(0) @binding(18)
var tex_0_18_: texture_depth_2d_array;
@group(0) @binding(11)
var sampler_0_11_: sampler_comparison;
@group(0) @binding(10)
var tex_0_10_: texture_depth_2d_array;
@group(0) @binding(12)
var tex_0_12_: texture_depth_cube_array;
@group(0) @binding(24)
var tex_0_24_: texture_2d<f32>;
@group(0) @binding(13)
var tex_0_13_: texture_cube<f32>;
@group(0) @binding(16)
var sampler_0_16_: sampler;
@group(0) @binding(14)
var tex_0_14_: texture_cube<f32>;
@group(0) @binding(15)
var tex_0_15_: texture_2d<f32>;

@fragment
fn fs_main_lighting(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_5: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _15_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_5_u002e_0_: f32;
    var _15_u002e_sroa_u002e_8_u002e_0_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var _33_u002e_sroa_u002e_0_u002e_0_: f32;
    var _33_u002e_sroa_u002e_0_u002e_1_: f32;
    var _33_u002e_sroa_u002e_0_u002e_2_: f32;
    var _33_u002e_sroa_u002e_10_u002e_0_: f32;
    var _33_u002e_sroa_u002e_10_u002e_1_: f32;
    var _33_u002e_sroa_u002e_10_u002e_2_: f32;
    var _33_u002e_sroa_u002e_18_u002e_0_: f32;
    var _33_u002e_sroa_u002e_18_u002e_1_: f32;
    var _33_u002e_sroa_u002e_18_u002e_2_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var _4_u002e_sroa_u002e_0_u002e_0_: f32;
    var _5_u002e_sroa_u002e_0_u002e_0_: f32;
    var _5_u002e_sroa_u002e_6_u002e_0_: f32;
    var _5_u002e_sroa_u002e_9_u002e_0_: f32;
    var _6_u002e_sroa_u002e_0_u002e_0_: f32;
    var _6_u002e_sroa_u002e_6_u002e_0_: f32;
    var _6_u002e_sroa_u002e_9_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var diff_acc_u002e_sroa_u002e_0_: f32;
    var diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var diff_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var diff_acc_u002e_sroa_u002e_0_u002e_2_: f32;
    var diff_acc_u002e_sroa_u002e_6_: f32;
    var diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var diff_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var diff_acc_u002e_sroa_u002e_6_u002e_2_: f32;
    var diff_acc_u002e_sroa_u002e_9_: f32;
    var diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var diff_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var diff_acc_u002e_sroa_u002e_9_u002e_2_: f32;
    var emission_u002e_sroa_u002e_0_u002e_1_: f32;
    var emission_u002e_sroa_u002e_11_u002e_1_: f32;
    var emission_u002e_sroa_u002e_8_u002e_1_: f32;
    var extinction_u002e_sroa_u002e_0_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_5_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_8_u002e_0_: f32;
    var face_u002e_sroa_u002e_0_u002e_0_: f32;
    var face_u002e_sroa_u002e_0_u002e_0_1: f32;
    var fragment_out: vec4<f32>;
    var fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: u32;
    var layer_u002e_sroa_u002e_0_u002e_0_: u32;
    var layer_u002e_sroa_u002e_0_u002e_0_1: u32;
    var lo_u002e_sroa_u002e_0_: f32;
    var lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var lo_u002e_sroa_u002e_6_: f32;
    var lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var lo_u002e_sroa_u002e_9_: f32;
    var lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_9_u002e_1_: f32;
    var out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_9_u002e_1_: f32;
    var out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_2: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_1_: f32;
    var spec_acc_u002e_sroa_u002e_0_: f32;
    var spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var spec_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var spec_acc_u002e_sroa_u002e_0_u002e_2_: f32;
    var spec_acc_u002e_sroa_u002e_6_: f32;
    var spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var spec_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var spec_acc_u002e_sroa_u002e_6_u002e_2_: f32;
    var spec_acc_u002e_sroa_u002e_9_: f32;
    var spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var spec_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var spec_acc_u002e_sroa_u002e_9_u002e_2_: f32;
    var ss_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var ss_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var ss_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var surface_u002e_sroa_u002e_0_u002e_0_: f32;
    var surface_u002e_sroa_u002e_6_u002e_0_: f32;
    var surface_u002e_sroa_u002e_9_u002e_0_: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var trans_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var trans_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var trans_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var u_u002e_sroa_u002e_0_u002e_0_: f32;
    var u_u002e_sroa_u002e_0_u002e_0_1: f32;
    var v_u002e_sroa_u002e_0_u002e_0_: f32;
    var v_u002e_sroa_u002e_0_u002e_0_1: f32;
    var vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var x_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var y_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var z_bad_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e5 = textureDimensions(tex_0_8_);
    let _e11 = u32((uv.x * f32(bitcast<i32>(_e5.x))));
    let _e15 = u32((uv.y * f32(bitcast<i32>(_e5.y))));
    let _e20 = textureLoad(tex_0_8_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), 0i);
    let _e24 = uniform_struct_0_0_.f8_.w;
    let _e31 = select(_e20, 0.0001f, ((_e20 <= 0f) & (_e24 < 0.5f)));
    let _e32 = vec2<f32>(uv.x, uv.y);
    let _e36 = textureSampleLevel(tex_0_3_, sampler_0_9_, _e32, 0f);
    let _e40 = textureSampleLevel(tex_0_4_, sampler_0_9_, _e32, 0f);
    let _e47 = ((uv.x * 2f) + -1f);
    let _e51 = (1f - (uv.y * 2f));
    let _e55 = uniform_struct_0_0_.f4_.w;
    let _e59 = uniform_struct_0_0_.f5_.w;
    let _e63 = uniform_struct_0_0_.f6_.w;
    let _e67 = uniform_struct_0_0_.f7_.w;
    let _e73 = (_e67 + (((_e47 * _e55) + (_e51 * _e59)) + (_e31 * _e63)));
    let _e77 = uniform_struct_0_0_.f4_.x;
    let _e81 = uniform_struct_0_0_.f5_.x;
    let _e85 = uniform_struct_0_0_.f6_.x;
    let _e89 = uniform_struct_0_0_.f7_.x;
    let _e99 = uniform_struct_0_0_.f4_.y;
    let _e103 = uniform_struct_0_0_.f5_.y;
    let _e107 = uniform_struct_0_0_.f6_.y;
    let _e111 = uniform_struct_0_0_.f7_.y;
    let _e121 = uniform_struct_0_0_.f4_.z;
    let _e125 = uniform_struct_0_0_.f5_.z;
    let _e129 = uniform_struct_0_0_.f6_.z;
    let _e133 = uniform_struct_0_0_.f7_.z;
    let _e140 = ((_e89 + (((_e47 * _e77) + (_e51 * _e81)) + (_e31 * _e85))) / _e73);
    let _e141 = ((_e111 + (((_e47 * _e99) + (_e51 * _e103)) + (_e31 * _e107))) / _e73);
    let _e142 = ((_e133 + (((_e47 * _e121) + (_e51 * _e125)) + (_e31 * _e129))) / _e73);
    let _e148 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), 0i);
    let _e156 = ((1f - abs(_e40.x)) - abs(_e40.y));
    let _e161 = select(0f, -(_e156), (_e156 < 0f));
    let _e165 = -(_e161);
    let _e171 = (_e40.x + select(_e165, _e161, !((_e40.x >= 0f))));
    let _e172 = (_e40.y + select(_e165, _e161, !((_e40.y >= 0f))));
    let _e176 = (1f / length(vec3<f32>(_e171, _e172, _e156)));
    let _e177 = (_e176 * _e171);
    let _e178 = (_e176 * _e172);
    let _e179 = (_e156 * _e176);
    let _e183 = uniform_struct_0_0_.f8_.x;
    let _e187 = uniform_struct_0_0_.f8_.y;
    let _e191 = uniform_struct_0_0_.f8_.z;
    let _e192 = (_e183 - _e140);
    let _e193 = (_e187 - _e141);
    let _e194 = (_e191 - _e142);
    let _e198 = (1f / length(vec3<f32>(_e192, _e193, _e194)));
    let _e199 = (_e192 * _e198);
    let _e200 = (_e193 * _e198);
    let _e201 = (_e194 * _e198);
    let _e204 = dot(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e199, _e200, _e201));
    let _e206 = (_e204 > 0.000001f);
    let _e208 = select(0.000001f, _e204, _e206);
    let _e210 = ((_e148.x & 4095u) * 80u);
    let _e213 = storage_0_2_[_e210];
    let _e218 = storage_0_2_[(_e210 | 1u)];
    let _e223 = storage_0_2_[(_e210 | 2u)];
    let _e228 = storage_0_2_[(_e210 | 4u)];
    let _e233 = storage_0_2_[(_e210 | 5u)];
    let _e238 = storage_0_2_[(_e210 | 6u)];
    let _e243 = storage_0_2_[(_e210 | 8u)];
    let _e245 = (_e210 | 9u);
    let _e248 = storage_0_2_[_e245];
    let _e249 = bitcast<f32>(_e248);
    let _e250 = dpdx(_e177);
    let _e251 = dpdx(_e178);
    let _e252 = dpdx(_e179);
    let _e253 = dpdy(_e177);
    let _e254 = dpdy(_e178);
    let _e255 = dpdy(_e179);
    let _e266 = (((dot(vec3<f32>(_e250, _e251, _e252), vec3<f32>(_e250, _e251, _e252)) + dot(vec3<f32>(_e253, _e254, _e255), vec3<f32>(_e253, _e254, _e255))) * 0.15f) * 2f);
    let _e271 = (_e249 * _e249);
    let _e273 = ((_e271 * _e271) + select(0.2f, _e266, (_e266 < 0.2f)));
    let _e277 = select(_e273, 0f, (_e273 < 0f));
    let _e281 = select(_e277, 1f, (_e277 > 1f));
    let _e287 = sqrt(sqrt(select(0f, _e281, (_e281 > 0f))));
    let _e295 = storage_0_2_[(_e210 | 10u)];
    let _e300 = storage_0_2_[(_e210 | 11u)];
    let _e305 = storage_0_2_[(_e210 | 12u)];
    let _e310 = storage_0_2_[(_e210 | 13u)];
    let _e315 = storage_0_2_[(_e210 | 14u)];
    let _e320 = storage_0_2_[(_e210 + 16u)];
    let _e325 = storage_0_2_[(_e210 + 17u)];
    let _e340 = storage_0_2_[(_e210 + 20u)];
    let _e345 = storage_0_2_[(_e210 + 21u)];
    let _e350 = storage_0_2_[(_e210 + 22u)];
    let _e375 = storage_0_2_[(_e210 + 28u)];
    let _e380 = storage_0_2_[(_e210 + 29u)];
    let _e385 = storage_0_2_[(_e210 + 30u)];
    let _e390 = storage_0_2_[(_e210 + 31u)];
    let _e395 = storage_0_2_[(_e210 + 32u)];
    let _e400 = storage_0_2_[(_e210 + 33u)];
    let _e405 = storage_0_2_[(_e210 + 34u)];
    let _e410 = storage_0_2_[(_e210 + 36u)];
    let _e415 = storage_0_2_[(_e210 + 37u)];
    let _e420 = storage_0_2_[(_e210 + 40u)];
    let _e425 = storage_0_2_[(_e210 + 41u)];
    let _e430 = storage_0_2_[(_e210 + 44u)];
    let _e435 = storage_0_2_[(_e210 + 45u)];
    let _e440 = storage_0_2_[(_e210 + 46u)];
    let _e445 = storage_0_2_[(_e210 + 48u)];
    let _e450 = storage_0_2_[(_e210 + 49u)];
    let _e455 = storage_0_2_[(_e210 + 50u)];
    let _e460 = storage_0_2_[(_e210 + 51u)];
    let _e465 = storage_0_2_[(_e210 + 52u)];
    let _e470 = storage_0_2_[(_e210 + 53u)];
    let _e475 = storage_0_2_[(_e210 + 54u)];
    let _e480 = storage_0_2_[(_e210 + 56u)];
    let _e485 = storage_0_2_[(_e210 + 60u)];
    let _e490 = storage_0_2_[(_e210 + 61u)];
    let _e495 = storage_0_2_[(_e210 + 62u)];
    let _e500 = storage_0_2_[(_e210 + 64u)];
    let _e505 = storage_0_2_[(_e210 + 68u)];
    let _e510 = storage_0_2_[(_e210 + 69u)];
    let _e515 = storage_0_2_[(_e210 + 70u)];
    let _e520 = storage_0_2_[(_e210 + 72u)];
    let _e530 = storage_0_2_[(_e210 + 74u)];
    let _e553 = (cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(0f, 1f, 0f)).x + 0f);
    let _e555 = (cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(0f, 1f, 0f)).y + 0f);
    let _e557 = (cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
    let _e561 = (1f / length(vec3<f32>(_e553, _e555, _e557)));
    let _e562 = (_e553 * _e561);
    let _e563 = (_e555 * _e561);
    let _e564 = (_e557 * _e561);
    let _e580 = uniform_struct_0_0_.f0_.x;
    let _e584 = uniform_struct_0_0_.f1_.x;
    let _e588 = uniform_struct_0_0_.f2_.x;
    let _e592 = uniform_struct_0_0_.f3_.x;
    let _e602 = uniform_struct_0_0_.f0_.y;
    let _e606 = uniform_struct_0_0_.f1_.y;
    let _e610 = uniform_struct_0_0_.f2_.y;
    let _e614 = uniform_struct_0_0_.f3_.y;
    let _e624 = uniform_struct_0_0_.f0_.w;
    let _e628 = uniform_struct_0_0_.f1_.w;
    let _e632 = uniform_struct_0_0_.f2_.w;
    let _e636 = uniform_struct_0_0_.f3_.w;
    let _e642 = (_e636 + (((_e140 * _e624) + (_e141 * _e628)) + (_e142 * _e632)));
    let _e646 = select(0.5f, _e642, (_e642 > 0.5f));
    let _e687 = ((((min(u32(floor((((((_e614 + (((_e140 * _e602) + (_e141 * _e606)) + (_e142 * _e610))) / _e646) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e592 + (((_e140 * _e580) + (_e141 * _e584)) + (_e142 * _e588))) / _e646) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e646 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e690 = uniform_struct_0_19_.f2_;
    let _e693 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e32, 0f);
    let _e697 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e32, 0f);
    let _e701 = textureSampleLevel(tex_0_7_, sampler_0_9_, _e32, 0f);
    let _e704 = bitcast<f32>(_e495);
    let _e708 = (_e208 * _e208);
    let _e712 = max((1f - _e708), 0f);
    let _e714 = (sqrt(_e712) / _e704);
    let _e725 = ((_e704 + -1f) / (_e704 + 1f));
    let _e727 = (_e725 * _e725);
    let _e731 = (((bitcast<f32>(_e490) * 1000f) * (_e704 * 12.566371f)) * sqrt(max((1f - (_e714 * _e714)), 0f)));
    let _e742 = (_e727 * 2f);
    let _e748 = (1f - (_e727 * _e727));
    let _e760 = clamp(bitcast<f32>(_e485), 0f, 1f);
    let _e765 = ((_e760 * ((((_e742 * cos((_e731 / 650f))) / _e748) + 1f) + -1f)) + 1f);
    let _e770 = ((_e760 * ((((_e742 * cos((_e731 / 550f))) / _e748) + 1f) + -1f)) + 1f);
    let _e775 = ((_e760 * ((((_e742 * cos((_e731 / 450f))) / _e748) + 1f) + -1f)) + 1f);
    let _e776 = bitcast<f32>(_e445);
    let _e777 = bitcast<f32>(_e480);
    let _e778 = bitcast<f32>(_e223);
    let _e779 = bitcast<f32>(_e213);
    let _e780 = bitcast<f32>(_e243);
    let _e781 = bitcast<f32>(_e375);
    let _e786 = ((_e777 + -1f) / (_e777 + 1f));
    let _e789 = bitcast<f32>(_e228);
    let _e790 = bitcast<f32>(_e233);
    let _e791 = bitcast<f32>(_e238);
    let _e792 = (_e779 * _e789);
    let _e793 = (_e779 * _e790);
    let _e794 = (_e779 * _e791);
    let _e795 = bitcast<f32>(_e395);
    let _e796 = bitcast<f32>(_e400);
    let _e797 = bitcast<f32>(_e405);
    let _e800 = !((_e776 <= 0f));
    if _e800 {
        let _e806 = (1f - ((1f - (_e786 * _e786)) / (_e777 * _e777)));
        let _e808 = (1f - _e806);
        let _e809 = (_e794 * _e780);
        let _e822 = (_e793 * _e780);
        let _e835 = (_e792 * _e780);
        let _e849 = (_e776 * bitcast<f32>(_e460));
        _15_u002e_sroa_u002e_0_u002e_0_ = ((_e849 * ((_e808 / max((1f - ((_e835 + (((((_e789 - _e795) * _e781) + _e795) - _e835) * _e778)) * _e806)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_5_u002e_0_ = ((_e849 * ((_e808 / max((1f - ((_e822 + (((((_e790 - _e796) * _e781) + _e796) - _e822) * _e778)) * _e806)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_8_u002e_0_ = ((_e849 * ((_e808 / max((1f - ((_e809 + (((((_e791 - _e797) * _e781) + _e797) - _e809) * _e778)) * _e806)), 0.000001f)) + -1f)) + 1f);
    } else {
        _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e875 = _15_u002e_sroa_u002e_0_u002e_0_;
    let _e877 = _15_u002e_sroa_u002e_5_u002e_0_;
    let _e879 = _15_u002e_sroa_u002e_8_u002e_0_;
    let _e882 = uniform_struct_0_1_.f5_;
    let _e885 = uniform_struct_0_1_.f2_;
    let _e888 = storage_0_22_[_e687];
    let _e894 = storage_0_22_[(_e687 | 1u)];
    let _e895 = (_e894 * _e690);
    if (_e36.w < 0.001f) {
        discard;
    }
    let _e898 = (_e895 + _e885);
    if (_e898 == 0u) {
        lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = 0f;
        spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
        spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = 0f;
        diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
        diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = 0f;
        shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 1f;
    } else {
        let _e930 = bitcast<f32>(_e218);
        let _e931 = bitcast<f32>(_e295);
        let _e937 = ((_e931 + -1f) / (_e931 + 1f));
        let _e938 = (_e937 * _e937);
        let _e939 = bitcast<f32>(_e305);
        let _e940 = bitcast<f32>(_e310);
        let _e941 = bitcast<f32>(_e315);
        let _e943 = (1f - bitcast<f32>(_e300));
        let _e948 = (2f / ((_e943 * _e943) + 1f));
        let _e952 = (_e199 - (_e177 * _e208));
        let _e953 = (_e200 - (_e178 * _e208));
        let _e954 = (_e201 - (_e179 * _e208));
        let _e956 = (1f - _e778);
        let _e965 = bitcast<f32>(_e450);
        let _e966 = (_e786 * _e786);
        let _e969 = (_e965 * _e965);
        let _e971 = (1f - bitcast<f32>(_e455));
        let _e976 = (2f / ((_e971 * _e971) + 1f));
        let _e980 = bitcast<f32>(_e420);
        let _e984 = bitcast<f32>(_e425);
        let _e985 = (_e984 * _e984);
        let _e995 = bitcast<f32>(_e320);
        let _e996 = bitcast<f32>(_e325);
        let _e1018 = select(0.999999f, (1f - _e204), _e206);
        let _e1029 = bitcast<f32>(_e380);
        shadow_vis_u002e_sroa_u002e_0_u002e_0_ = 1f;
        k_u002e_sroa_u002e_0_u002e_0_ = 0u;
        diff_acc_u002e_sroa_u002e_9_ = 0f;
        diff_acc_u002e_sroa_u002e_6_ = 0f;
        diff_acc_u002e_sroa_u002e_0_ = 0f;
        spec_acc_u002e_sroa_u002e_9_ = 0f;
        spec_acc_u002e_sroa_u002e_6_ = 0f;
        spec_acc_u002e_sroa_u002e_0_ = 0f;
        lo_u002e_sroa_u002e_9_ = 0f;
        lo_u002e_sroa_u002e_6_ = 0f;
        lo_u002e_sroa_u002e_0_ = 0f;
        loop {
            let _e1068 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1070 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1072 = diff_acc_u002e_sroa_u002e_9_;
            let _e1074 = diff_acc_u002e_sroa_u002e_6_;
            let _e1076 = diff_acc_u002e_sroa_u002e_0_;
            let _e1078 = spec_acc_u002e_sroa_u002e_9_;
            let _e1080 = spec_acc_u002e_sroa_u002e_6_;
            let _e1082 = spec_acc_u002e_sroa_u002e_0_;
            let _e1084 = lo_u002e_sroa_u002e_9_;
            let _e1086 = lo_u002e_sroa_u002e_6_;
            let _e1088 = lo_u002e_sroa_u002e_0_;
            if (_e1070 < _e885) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1070;
            } else {
                let _e1094 = storage_0_21_[(((_e888 * _e690) - _e885) + _e1070)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1094;
            }
            let _e1097 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1099 = (_e1097 * 36u);
            let _e1102 = storage_0_20_[_e1099];
            let _e1103 = bitcast<f32>(_e1102);
            let _e1106 = storage_0_20_[_e1099];
            let _e1107 = bitcast<f32>(_e1106);
            let _e1109 = (_e1099 + 8u);
            let _e1112 = storage_0_20_[_e1109];
            let _e1114 = (_e1099 + 9u);
            let _e1117 = storage_0_20_[_e1114];
            let _e1119 = (_e1099 + 10u);
            let _e1122 = storage_0_20_[_e1119];
            if (_e1107 < 2.5f) {
                surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1112);
                surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1117);
                surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1122);
            } else {
                let _e1135 = storage_0_20_[(_e1099 | 1u)];
                let _e1136 = bitcast<f32>(_e1135);
                let _e1141 = storage_0_20_[(_e1099 | 2u)];
                let _e1142 = bitcast<f32>(_e1141);
                let _e1147 = storage_0_20_[(_e1099 | 3u)];
                let _e1148 = bitcast<f32>(_e1147);
                if (_e1107 < 4f) {
                    let _e1155 = storage_0_20_[(_e1099 + 4u)];
                    let _e1160 = storage_0_20_[(_e1099 + 5u)];
                    let _e1165 = storage_0_20_[(_e1099 + 6u)];
                    let _e1166 = bitcast<f32>(_e1155);
                    let _e1167 = bitcast<f32>(_e1160);
                    let _e1168 = bitcast<f32>(_e1165);
                    let _e1172 = (1f / length(vec3<f32>(_e1166, _e1167, _e1168)));
                    let _e1173 = (_e1172 * _e1166);
                    let _e1174 = (_e1172 * _e1167);
                    let _e1175 = (_e1172 * _e1168);
                    let _e1180 = storage_0_20_[(_e1099 + 17u)];
                    let _e1181 = bitcast<f32>(_e1180);
                    let _e1186 = storage_0_20_[(_e1099 + 18u)];
                    let _e1187 = bitcast<f32>(_e1186);
                    let _e1188 = bitcast<f32>(_e1112);
                    let _e1189 = bitcast<f32>(_e1117);
                    let _e1190 = bitcast<f32>(_e1122);
                    let _e1191 = (_e140 - _e1188);
                    let _e1192 = (_e141 - _e1189);
                    let _e1193 = (_e142 - _e1190);
                    let _e1197 = (1f / length(vec3<f32>(_e1136, _e1142, _e1148)));
                    let _e1198 = (_e1197 * _e1136);
                    let _e1199 = (_e1197 * _e1142);
                    let _e1200 = (_e1197 * _e1148);
                    let _e1205 = clamp(dot(vec3<f32>(_e1191, _e1192, _e1193), vec3<f32>(_e1173, _e1174, _e1175)), -(_e1181), _e1181);
                    let _e1210 = clamp(dot(vec3<f32>(_e1191, _e1192, _e1193), vec3<f32>(_e1198, _e1199, _e1200)), -(_e1187), _e1187);
                    surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1173 * _e1205) + (_e1198 * _e1210)) + _e1188);
                    surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1174 * _e1205) + (_e1199 * _e1210)) + _e1189);
                    surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1175 * _e1205) + (_e1200 * _e1210)) + _e1190);
                } else {
                    let _e1230 = storage_0_20_[(_e1099 + 17u)];
                    let _e1234 = (1f / length(vec3<f32>(_e1136, _e1142, _e1148)));
                    let _e1235 = (_e1234 * _e1136);
                    let _e1236 = (_e1234 * _e1142);
                    let _e1237 = (_e1234 * _e1148);
                    let _e1238 = bitcast<f32>(_e1112);
                    let _e1239 = bitcast<f32>(_e1117);
                    let _e1240 = bitcast<f32>(_e1122);
                    let _e1241 = (_e140 - _e1238);
                    let _e1242 = (_e141 - _e1239);
                    let _e1243 = (_e142 - _e1240);
                    let _e1246 = dot(vec3<f32>(_e1241, _e1242, _e1243), vec3<f32>(_e1235, _e1236, _e1237));
                    let _e1250 = (_e1241 - (_e1246 * _e1235));
                    let _e1251 = (_e1242 - (_e1246 * _e1236));
                    let _e1252 = (_e1243 - (_e1246 * _e1237));
                    let _e1254 = length(vec3<f32>(_e1250, _e1251, _e1252));
                    if (_e1254 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1230) / _e1254), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    }
                    let _e1265 = pull_u002e_sroa_u002e_0_u002e_0_2;
                    surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1250 * _e1265) + _e1238);
                    surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1251 * _e1265) + _e1239);
                    surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1252 * _e1265) + _e1240);
                }
            }
            let _e1276 = surface_u002e_sroa_u002e_0_u002e_0_;
            let _e1278 = surface_u002e_sroa_u002e_6_u002e_0_;
            let _e1280 = surface_u002e_sroa_u002e_9_u002e_0_;
            let _e1285 = length(vec3<f32>((_e1276 - _e140), (_e1278 - _e141), (_e1280 - _e142)));
            let _e1287 = (_e1103 < 0.5f);
            let _e1290 = select(1f, 0f, _e1287);
            let _e1292 = (_e1099 + 16u);
            let _e1295 = storage_0_20_[_e1292];
            let _e1296 = bitcast<f32>(_e1295);
            let _e1308 = storage_0_20_[(_e1099 + 12u)];
            let _e1313 = storage_0_20_[(_e1099 + 13u)];
            let _e1318 = storage_0_20_[(_e1099 + 14u)];
            let _e1323 = storage_0_20_[(_e1099 + 15u)];
            let _e1324 = bitcast<f32>(_e1323);
            let _e1327 = storage_0_20_[_e1109];
            let _e1330 = storage_0_20_[_e1114];
            let _e1333 = storage_0_20_[_e1119];
            let _e1335 = (_e140 - bitcast<f32>(_e1327));
            let _e1337 = (_e141 - bitcast<f32>(_e1330));
            let _e1339 = (_e142 - bitcast<f32>(_e1333));
            let _e1343 = (1f / length(vec3<f32>(_e1335, _e1337, _e1339)));
            let _e1348 = (_e1099 + 4u);
            let _e1351 = storage_0_20_[_e1348];
            let _e1353 = (_e1099 + 5u);
            let _e1356 = storage_0_20_[_e1353];
            let _e1358 = (_e1099 + 6u);
            let _e1361 = storage_0_20_[_e1358];
            let _e1362 = bitcast<f32>(_e1351);
            let _e1363 = bitcast<f32>(_e1356);
            let _e1364 = bitcast<f32>(_e1361);
            let _e1368 = (1f / length(vec3<f32>(_e1362, _e1363, _e1364)));
            let _e1379 = select(1f, 0f, (_e1103 < 1.5f));
            let _e1385 = (_e1099 + 18u);
            let _e1388 = storage_0_20_[_e1385];
            let _e1391 = (_e1099 + 17u);
            let _e1394 = storage_0_20_[_e1391];
            let _e1398 = mix(1f, smoothstep(bitcast<f32>(_e1388), bitcast<f32>(_e1394), dot(vec3<f32>((_e1368 * _e1362), (_e1368 * _e1363), (_e1368 * _e1364)), vec3<f32>((_e1335 * _e1343), (_e1337 * _e1343), (_e1339 * _e1343)))), select(0f, _e1379, (_e1103 < 2.5f)));
            let _e1399 = (_e1285 * _e1285);
            let _e1414 = (mix(1f, (1f - smoothstep((_e1296 * 0.99f), _e1296, _e1285)), _e1290) * mix(1f, (1f / select(_e1399, 0.000001f, (_e1399 < 0.000001f))), _e1290));
            let _e1418 = (_e1398 * ((bitcast<f32>(_e1308) * _e1324) * _e1414));
            let _e1419 = (_e1398 * ((bitcast<f32>(_e1313) * _e1324) * _e1414));
            let _e1420 = (_e1398 * ((bitcast<f32>(_e1318) * _e1324) * _e1414));
            let _e1424 = select((1f - _e1379), 0f, _e1287);
            if (((1f - _e1290) * select(1f, 0f, (_e1296 < 0.5f))) > 0.5f) {
                let _e1439 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1444 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1449 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1452 = dot(vec3<f32>((_e140 - _e183), (_e141 - _e187), (_e142 - _e191)), vec3<f32>(_e1439, _e1444, _e1449));
                let _e1457 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1462 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1467 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1472 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1476 = uniform_struct_0_1_.f6_.f3_;
                let _e1480 = select(1f, 0f, (_e1452 < _e1462));
                let _e1484 = select(1f, 0f, (_e1452 < _e1467));
                let _e1488 = select(1f, 0f, (_e1452 < _e1472));
                let _e1491 = u32(((_e1480 + _e1484) + _e1488));
                let _e1494 = mix(mix(mix(_e1462, _e1467, _e1480), _e1472, _e1484), _e1476, _e1488);
                let _e1504 = uniform_struct_0_1_.f6_.f0_[_e1491].f0_.x;
                let _e1511 = uniform_struct_0_1_.f6_.f0_[_e1491].f1_.x;
                let _e1518 = uniform_struct_0_1_.f6_.f0_[_e1491].f2_.x;
                let _e1525 = uniform_struct_0_1_.f6_.f0_[_e1491].f3_.x;
                let _e1538 = uniform_struct_0_1_.f6_.f0_[_e1491].f0_.y;
                let _e1545 = uniform_struct_0_1_.f6_.f0_[_e1491].f1_.y;
                let _e1552 = uniform_struct_0_1_.f6_.f0_[_e1491].f2_.y;
                let _e1559 = uniform_struct_0_1_.f6_.f0_[_e1491].f3_.y;
                let _e1572 = uniform_struct_0_1_.f6_.f0_[_e1491].f0_.z;
                let _e1579 = uniform_struct_0_1_.f6_.f0_[_e1491].f1_.z;
                let _e1586 = uniform_struct_0_1_.f6_.f0_[_e1491].f2_.z;
                let _e1593 = uniform_struct_0_1_.f6_.f0_[_e1491].f3_.z;
                let _e1606 = uniform_struct_0_1_.f6_.f0_[_e1491].f0_.w;
                let _e1613 = uniform_struct_0_1_.f6_.f0_[_e1491].f1_.w;
                let _e1620 = uniform_struct_0_1_.f6_.f0_[_e1491].f2_.w;
                let _e1627 = uniform_struct_0_1_.f6_.f0_[_e1491].f3_.w;
                let _e1633 = (_e1627 + (((_e140 * _e1606) + (_e141 * _e1613)) + (_e142 * _e1620)));
                let _e1650 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1525 + (((_e140 * _e1504) + (_e141 * _e1511)) + (_e142 * _e1518))) / _e1633) * 0.5f) + 0.5f), (0.5f - (((_e1559 + (((_e140 * _e1538) + (_e141 * _e1545)) + (_e142 * _e1552))) / _e1633) * 0.5f))), _e1491, (((_e1593 + (((_e140 * _e1572) + (_e141 * _e1579)) + (_e142 * _e1586))) / _e1633) + -0.001f));
                if (_e1491 < 3u) {
                    let _e1655 = ((_e1494 - mix(mix(mix(_e1457, _e1462, _e1480), _e1467, _e1484), _e1472, _e1488)) * 0.08f);
                    let _e1661 = ((_e1494 - _e1452) / select(_e1655, 0.000001f, (_e1655 < 0.000001f)));
                    let _e1665 = select(_e1661, 0f, (_e1661 < 0f));
                    let _e1671 = (_e1491 + 1u);
                    let _e1678 = uniform_struct_0_1_.f6_.f0_[_e1671].f0_.x;
                    let _e1685 = uniform_struct_0_1_.f6_.f0_[_e1671].f1_.x;
                    let _e1692 = uniform_struct_0_1_.f6_.f0_[_e1671].f2_.x;
                    let _e1699 = uniform_struct_0_1_.f6_.f0_[_e1671].f3_.x;
                    let _e1712 = uniform_struct_0_1_.f6_.f0_[_e1671].f0_.y;
                    let _e1719 = uniform_struct_0_1_.f6_.f0_[_e1671].f1_.y;
                    let _e1726 = uniform_struct_0_1_.f6_.f0_[_e1671].f2_.y;
                    let _e1733 = uniform_struct_0_1_.f6_.f0_[_e1671].f3_.y;
                    let _e1746 = uniform_struct_0_1_.f6_.f0_[_e1671].f0_.z;
                    let _e1753 = uniform_struct_0_1_.f6_.f0_[_e1671].f1_.z;
                    let _e1760 = uniform_struct_0_1_.f6_.f0_[_e1671].f2_.z;
                    let _e1767 = uniform_struct_0_1_.f6_.f0_[_e1671].f3_.z;
                    let _e1780 = uniform_struct_0_1_.f6_.f0_[_e1671].f0_.w;
                    let _e1787 = uniform_struct_0_1_.f6_.f0_[_e1671].f1_.w;
                    let _e1794 = uniform_struct_0_1_.f6_.f0_[_e1671].f2_.w;
                    let _e1801 = uniform_struct_0_1_.f6_.f0_[_e1671].f3_.w;
                    let _e1807 = (_e1801 + (((_e140 * _e1780) + (_e141 * _e1787)) + (_e142 * _e1794)));
                    let _e1824 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1699 + (((_e140 * _e1678) + (_e141 * _e1685)) + (_e142 * _e1692))) / _e1807) * 0.5f) + 0.5f), (0.5f - (((_e1733 + (((_e140 * _e1712) + (_e141 * _e1719)) + (_e142 * _e1726))) / _e1807) * 0.5f))), _e1671, (((_e1767 + (((_e140 * _e1746) + (_e141 * _e1753)) + (_e142 * _e1760))) / _e1807) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1824, _e1650, select(_e1665, 1f, (_e1665 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1650;
                }
                let _e1829 = vis_u002e_sroa_u002e_0_u002e_0_;
                _33_u002e_sroa_u002e_0_u002e_0_ = (_e1418 * _e1829);
                _33_u002e_sroa_u002e_10_u002e_0_ = (_e1419 * _e1829);
                _33_u002e_sroa_u002e_18_u002e_0_ = (_e1420 * _e1829);
            } else {
                _33_u002e_sroa_u002e_0_u002e_0_ = _e1418;
                _33_u002e_sroa_u002e_10_u002e_0_ = _e1419;
                _33_u002e_sroa_u002e_18_u002e_0_ = _e1420;
            }
            let _e1840 = _33_u002e_sroa_u002e_0_u002e_0_;
            let _e1842 = _33_u002e_sroa_u002e_10_u002e_0_;
            let _e1844 = _33_u002e_sroa_u002e_18_u002e_0_;
            let _e1846 = (_e1099 + 19u);
            let _e1849 = storage_0_20_[_e1846];
            if !((bitcast<f32>(_e1849) >= 0f)) {
                _33_u002e_sroa_u002e_0_u002e_2_ = _e1840;
                _33_u002e_sroa_u002e_10_u002e_2_ = _e1842;
                _33_u002e_sroa_u002e_18_u002e_2_ = _e1844;
            } else {
                if !((_e1424 <= 0.5f)) {
                    _33_u002e_sroa_u002e_0_u002e_1_ = _e1840;
                    _33_u002e_sroa_u002e_10_u002e_1_ = _e1842;
                    _33_u002e_sroa_u002e_18_u002e_1_ = _e1844;
                } else {
                    let _e1867 = storage_0_20_[(_e1099 + 20u)];
                    let _e1873 = storage_0_20_[(_e1099 + 24u)];
                    let _e1879 = storage_0_20_[(_e1099 + 28u)];
                    let _e1885 = storage_0_20_[(_e1099 + 32u)];
                    let _e1897 = storage_0_20_[(_e1099 + 21u)];
                    let _e1903 = storage_0_20_[(_e1099 + 25u)];
                    let _e1909 = storage_0_20_[(_e1099 + 29u)];
                    let _e1915 = storage_0_20_[(_e1099 + 33u)];
                    let _e1927 = storage_0_20_[(_e1099 + 22u)];
                    let _e1933 = storage_0_20_[(_e1099 + 26u)];
                    let _e1939 = storage_0_20_[(_e1099 + 30u)];
                    let _e1945 = storage_0_20_[(_e1099 + 34u)];
                    let _e1957 = storage_0_20_[(_e1099 + 23u)];
                    let _e1963 = storage_0_20_[(_e1099 + 27u)];
                    let _e1969 = storage_0_20_[(_e1099 + 31u)];
                    let _e1975 = storage_0_20_[(_e1099 + 35u)];
                    let _e1982 = ((((_e140 * bitcast<f32>(_e1957)) + (_e141 * bitcast<f32>(_e1963))) + (_e142 * bitcast<f32>(_e1969))) + bitcast<f32>(_e1975));
                    let _e1987 = (((((((_e140 * bitcast<f32>(_e1867)) + (_e141 * bitcast<f32>(_e1873))) + (_e142 * bitcast<f32>(_e1879))) + bitcast<f32>(_e1885)) / _e1982) * 0.5f) + 0.5f);
                    let _e1992 = (0.5f - ((((((_e140 * bitcast<f32>(_e1897)) + (_e141 * bitcast<f32>(_e1903))) + (_e142 * bitcast<f32>(_e1909))) + bitcast<f32>(_e1915)) / _e1982) * 0.5f));
                    let _e1997 = storage_0_20_[(_e1099 | 3u)];
                    let _e1998 = bitcast<f32>(_e1997);
                    let _e2001 = storage_0_20_[_e1846];
                    if (_e1998 > 0f) {
                        let _e2010 = storage_0_20_[(_e1099 | 1u)];
                        let _e2016 = storage_0_20_[(_e1099 | 2u)];
                        let _e2020 = storage_0_20_[_e1846];
                        let _e2025 = (((bitcast<f32>(_e2020) - _e1998) * 0.25f) / _e1998);
                        let _e2027 = (1f - _e2025);
                        let _e2029 = select(_e1987, _e2025, (_e1987 < _e2025));
                        let _e2033 = select(_e1992, _e2025, (_e1992 < _e2025));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2033, _e2027, (_e2033 > _e2027)) * _e1998) + bitcast<f32>(_e2016));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2029, _e2027, (_e2029 > _e2027)) * _e1998) + bitcast<f32>(_e2010));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2001));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1992;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1987;
                    }
                    let _e2048 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e2050 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e2052 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e2059 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2052, _e2050), _e2048, ((((((_e140 * bitcast<f32>(_e1927)) + (_e141 * bitcast<f32>(_e1933))) + (_e142 * bitcast<f32>(_e1939))) + bitcast<f32>(_e1945)) / _e1982) + -0.001f));
                    _33_u002e_sroa_u002e_0_u002e_1_ = (_e1840 * _e2059);
                    _33_u002e_sroa_u002e_10_u002e_1_ = (_e1842 * _e2059);
                    _33_u002e_sroa_u002e_18_u002e_1_ = (_e1844 * _e2059);
                }
                let _e2067 = _33_u002e_sroa_u002e_0_u002e_1_;
                let _e2069 = _33_u002e_sroa_u002e_10_u002e_1_;
                let _e2071 = _33_u002e_sroa_u002e_18_u002e_1_;
                if (_e1424 > 0.5f) {
                    let _e2076 = storage_0_20_[_e1109];
                    let _e2079 = storage_0_20_[_e1114];
                    let _e2082 = storage_0_20_[_e1119];
                    let _e2084 = (_e140 - bitcast<f32>(_e2076));
                    let _e2086 = (_e141 - bitcast<f32>(_e2079));
                    let _e2088 = (_e142 - bitcast<f32>(_e2082));
                    let _e2089 = abs(_e2084);
                    let _e2090 = abs(_e2086);
                    let _e2092 = select(_e2089, _e2090, (_e2090 > _e2089));
                    let _e2093 = abs(_e2088);
                    let _e2098 = storage_0_20_[_e1292];
                    let _e2104 = select(bitcast<f32>(_e2098), 1f, (bitcast<f32>(_e2098) < 1f));
                    let _e2106 = (_e2104 + -0.1f);
                    let _e2114 = (((_e2104 / _e2106) - ((_e2104 * 0.1f) / (select(_e2092, _e2093, (_e2093 > _e2092)) * _e2106))) + -0.001f);
                    let _e2119 = storage_0_20_[(_e1099 | 3u)];
                    let _e2120 = bitcast<f32>(_e2119);
                    if (_e2120 > 0f) {
                        let _e2123 = abs(_e2084);
                        let _e2124 = abs(_e2086);
                        let _e2125 = abs(_e2088);
                        let _e2127 = select(_e2124, _e2125, (_e2125 > _e2124));
                        let _e2129 = select(_e2123, _e2127, (_e2127 > _e2123));
                        let _e2130 = -(_e2088);
                        let _e2131 = -(_e2086);
                        if ((_e2123 >= _e2124) & (_e2123 >= _e2125)) {
                            if (_e2084 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2131;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2088;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2131;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2130;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e2124 >= _e2125)) {
                                if (_e2088 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2131;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2084);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2131;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2084;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e2086 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2130;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2084;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2088;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2084;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2169 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2171 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2173 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2178 = (((_e2171 / _e2129) * 0.5f) + 0.5f);
                        let _e2183 = (((_e2169 / _e2129) * 0.5f) + 0.5f);
                        let _e2188 = storage_0_20_[(_e1099 | 1u)];
                        let _e2194 = storage_0_20_[(_e1099 | 2u)];
                        let _e2198 = storage_0_20_[_e1846];
                        let _e2199 = bitcast<f32>(_e2198);
                        let _e2203 = (((_e2199 - _e2120) * 0.25f) / _e2120);
                        let _e2205 = (1f - _e2203);
                        let _e2207 = select(_e2178, _e2203, (_e2178 < _e2203));
                        let _e2211 = select(_e2183, _e2203, (_e2183 < _e2203));
                        let _e2224 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2173 * _e2199) + bitcast<f32>(_e2188)) + (select(_e2207, _e2205, (_e2207 > _e2205)) * _e2120)), ((select(_e2211, _e2205, (_e2211 > _e2205)) * _e2120) + bitcast<f32>(_e2194))), 0u, _e2114);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2224;
                    } else {
                        let _e2228 = storage_0_20_[_e1846];
                        let _e2234 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2084, _e2086, _e2088), u32(bitcast<f32>(_e2228)), _e2114);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2234;
                    }
                    let _e2237 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    _33_u002e_sroa_u002e_0_u002e_2_ = (_e2067 * _e2237);
                    _33_u002e_sroa_u002e_10_u002e_2_ = (_e2069 * _e2237);
                    _33_u002e_sroa_u002e_18_u002e_2_ = (_e2071 * _e2237);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2067;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2069;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2071;
                }
            }
            let _e2248 = _33_u002e_sroa_u002e_0_u002e_2_;
            let _e2250 = _33_u002e_sroa_u002e_10_u002e_2_;
            let _e2252 = _33_u002e_sroa_u002e_18_u002e_2_;
            let _e2257 = storage_0_20_[(_e1099 + 7u)];
            let _e2258 = bitcast<f32>(_e2257);
            if (_e2258 < 0.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
            } else {
                let _e2265 = storage_0_20_[_e1099];
                let _e2266 = bitcast<f32>(_e2265);
                if ((_e2266 < 0.5f) | !((_e2266 < 2.5f))) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2277 = storage_0_20_[_e1348];
                    let _e2280 = storage_0_20_[_e1353];
                    let _e2283 = storage_0_20_[_e1358];
                    let _e2284 = bitcast<f32>(_e2277);
                    let _e2285 = bitcast<f32>(_e2280);
                    let _e2286 = bitcast<f32>(_e2283);
                    let _e2290 = (1f / length(vec3<f32>(_e2284, _e2285, _e2286)));
                    let _e2291 = (_e2290 * _e2284);
                    let _e2292 = (_e2290 * _e2285);
                    let _e2293 = (_e2290 * _e2286);
                    let _e2296 = storage_0_20_[_e1109];
                    let _e2299 = storage_0_20_[_e1114];
                    let _e2302 = storage_0_20_[_e1119];
                    let _e2304 = (_e140 - bitcast<f32>(_e2296));
                    let _e2306 = (_e141 - bitcast<f32>(_e2299));
                    let _e2308 = (_e142 - bitcast<f32>(_e2302));
                    let _e2310 = length(vec3<f32>(_e2304, _e2306, _e2308));
                    let _e2316 = (1f / select(_e2310, 0.000001f, (_e2310 < 0.000001f)));
                    let _e2317 = (_e2304 * _e2316);
                    let _e2318 = (_e2306 * _e2316);
                    let _e2319 = (_e2308 * _e2316);
                    let _e2325 = select(1f, 0f, (abs(_e2292) < 0.99f));
                    let _e2328 = mix(0f, 1f, _e2325);
                    let _e2331 = mix(1f, 0f, _e2325);
                    let _e2334 = mix(0f, 0f, _e2325);
                    let _e2350 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2328, _e2331, _e2334), vec3<f32>(_e2291, _e2292, _e2293)).x, cross(vec3<f32>(_e2328, _e2331, _e2334), vec3<f32>(_e2291, _e2292, _e2293)).y, cross(vec3<f32>(_e2328, _e2331, _e2334), vec3<f32>(_e2291, _e2292, _e2293)).z)));
                    let _e2351 = (cross(vec3<f32>(_e2328, _e2331, _e2334), vec3<f32>(_e2291, _e2292, _e2293)).x * _e2350);
                    let _e2352 = (cross(vec3<f32>(_e2328, _e2331, _e2334), vec3<f32>(_e2291, _e2292, _e2293)).y * _e2350);
                    let _e2353 = (cross(vec3<f32>(_e2328, _e2331, _e2334), vec3<f32>(_e2291, _e2292, _e2293)).z * _e2350);
                    let _e2383 = (atan2(dot(vec3<f32>(_e2317, _e2318, _e2319), vec3<f32>(cross(vec3<f32>(_e2291, _e2292, _e2293), vec3<f32>(_e2351, _e2352, _e2353)).x, cross(vec3<f32>(_e2291, _e2292, _e2293), vec3<f32>(_e2351, _e2352, _e2353)).y, cross(vec3<f32>(_e2291, _e2292, _e2293), vec3<f32>(_e2351, _e2352, _e2353)).z)), dot(vec3<f32>(_e2317, _e2318, _e2319), vec3<f32>(_e2351, _e2352, _e2353))) * 57.295776f);
                    let _e2389 = u32(_e2258);
                    let _e2423 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2383, (_e2383 + 360f), (_e2383 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2389 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2291, _e2292, _e2293), vec3<f32>(_e2317, _e2318, _e2319)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2389 << 4u) & 4294967168u)))), 0i);
                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e2423.x;
                }
            }
            let _e2427 = _0_u002e_sroa_u002e_0_u002e_0_4;
            let _e2428 = (_e2248 * _e2427);
            let _e2429 = (_e2250 * _e2427);
            let _e2430 = (_e2252 * _e2427);
            if (_e882 == 6u) {
                let _e2433 = storage_0_20_[_e1099];
                let _e2434 = bitcast<f32>(_e2433);
                let _e2437 = storage_0_20_[_e1292];
                let _e2441 = storage_0_20_[_e1846];
                let _e2446 = select(1f, 0f, (_e2434 < 0.5f));
                if (((1f - _e2446) * select(1f, 0f, (bitcast<f32>(_e2437) < 0.5f))) > 0.5f) {
                    let _e2463 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2468 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2473 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2476 = dot(vec3<f32>((_e140 - _e183), (_e141 - _e187), (_e142 - _e191)), vec3<f32>(_e2463, _e2468, _e2473));
                    let _e2481 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2486 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2491 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2496 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2500 = uniform_struct_0_1_.f6_.f3_;
                    let _e2504 = select(1f, 0f, (_e2476 < _e2486));
                    let _e2508 = select(1f, 0f, (_e2476 < _e2491));
                    let _e2512 = select(1f, 0f, (_e2476 < _e2496));
                    let _e2515 = u32(((_e2504 + _e2508) + _e2512));
                    let _e2518 = mix(mix(mix(_e2486, _e2491, _e2504), _e2496, _e2508), _e2500, _e2512);
                    let _e2528 = uniform_struct_0_1_.f6_.f0_[_e2515].f0_.x;
                    let _e2535 = uniform_struct_0_1_.f6_.f0_[_e2515].f1_.x;
                    let _e2542 = uniform_struct_0_1_.f6_.f0_[_e2515].f2_.x;
                    let _e2549 = uniform_struct_0_1_.f6_.f0_[_e2515].f3_.x;
                    let _e2562 = uniform_struct_0_1_.f6_.f0_[_e2515].f0_.y;
                    let _e2569 = uniform_struct_0_1_.f6_.f0_[_e2515].f1_.y;
                    let _e2576 = uniform_struct_0_1_.f6_.f0_[_e2515].f2_.y;
                    let _e2583 = uniform_struct_0_1_.f6_.f0_[_e2515].f3_.y;
                    let _e2596 = uniform_struct_0_1_.f6_.f0_[_e2515].f0_.z;
                    let _e2603 = uniform_struct_0_1_.f6_.f0_[_e2515].f1_.z;
                    let _e2610 = uniform_struct_0_1_.f6_.f0_[_e2515].f2_.z;
                    let _e2617 = uniform_struct_0_1_.f6_.f0_[_e2515].f3_.z;
                    let _e2630 = uniform_struct_0_1_.f6_.f0_[_e2515].f0_.w;
                    let _e2637 = uniform_struct_0_1_.f6_.f0_[_e2515].f1_.w;
                    let _e2644 = uniform_struct_0_1_.f6_.f0_[_e2515].f2_.w;
                    let _e2651 = uniform_struct_0_1_.f6_.f0_[_e2515].f3_.w;
                    let _e2657 = (_e2651 + (((_e140 * _e2630) + (_e141 * _e2637)) + (_e142 * _e2644)));
                    let _e2674 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2549 + (((_e140 * _e2528) + (_e141 * _e2535)) + (_e142 * _e2542))) / _e2657) * 0.5f) + 0.5f), (0.5f - (((_e2583 + (((_e140 * _e2562) + (_e141 * _e2569)) + (_e142 * _e2576))) / _e2657) * 0.5f))), _e2515, (((_e2617 + (((_e140 * _e2596) + (_e141 * _e2603)) + (_e142 * _e2610))) / _e2657) + -0.001f));
                    if (_e2515 < 3u) {
                        let _e2679 = ((_e2518 - mix(mix(mix(_e2481, _e2486, _e2504), _e2491, _e2508), _e2496, _e2512)) * 0.08f);
                        let _e2685 = ((_e2518 - _e2476) / select(_e2679, 0.000001f, (_e2679 < 0.000001f)));
                        let _e2689 = select(_e2685, 0f, (_e2685 < 0f));
                        let _e2695 = (_e2515 + 1u);
                        let _e2702 = uniform_struct_0_1_.f6_.f0_[_e2695].f0_.x;
                        let _e2709 = uniform_struct_0_1_.f6_.f0_[_e2695].f1_.x;
                        let _e2716 = uniform_struct_0_1_.f6_.f0_[_e2695].f2_.x;
                        let _e2723 = uniform_struct_0_1_.f6_.f0_[_e2695].f3_.x;
                        let _e2736 = uniform_struct_0_1_.f6_.f0_[_e2695].f0_.y;
                        let _e2743 = uniform_struct_0_1_.f6_.f0_[_e2695].f1_.y;
                        let _e2750 = uniform_struct_0_1_.f6_.f0_[_e2695].f2_.y;
                        let _e2757 = uniform_struct_0_1_.f6_.f0_[_e2695].f3_.y;
                        let _e2770 = uniform_struct_0_1_.f6_.f0_[_e2695].f0_.z;
                        let _e2777 = uniform_struct_0_1_.f6_.f0_[_e2695].f1_.z;
                        let _e2784 = uniform_struct_0_1_.f6_.f0_[_e2695].f2_.z;
                        let _e2791 = uniform_struct_0_1_.f6_.f0_[_e2695].f3_.z;
                        let _e2804 = uniform_struct_0_1_.f6_.f0_[_e2695].f0_.w;
                        let _e2811 = uniform_struct_0_1_.f6_.f0_[_e2695].f1_.w;
                        let _e2818 = uniform_struct_0_1_.f6_.f0_[_e2695].f2_.w;
                        let _e2825 = uniform_struct_0_1_.f6_.f0_[_e2695].f3_.w;
                        let _e2831 = (_e2825 + (((_e140 * _e2804) + (_e141 * _e2811)) + (_e142 * _e2818)));
                        let _e2848 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2723 + (((_e140 * _e2702) + (_e141 * _e2709)) + (_e142 * _e2716))) / _e2831) * 0.5f) + 0.5f), (0.5f - (((_e2757 + (((_e140 * _e2736) + (_e141 * _e2743)) + (_e142 * _e2750))) / _e2831) * 0.5f))), _e2695, (((_e2791 + (((_e140 * _e2770) + (_e141 * _e2777)) + (_e142 * _e2784))) / _e2831) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e2848, _e2674, select(_e2689, 1f, (_e2689 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = _e2674;
                    }
                } else {
                    if (bitcast<f32>(_e2441) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                    } else {
                        if ((_e2434 < 1.5f) & (_e2446 > 0.5f)) {
                            let _e2862 = storage_0_20_[_e1109];
                            let _e2865 = storage_0_20_[_e1114];
                            let _e2868 = storage_0_20_[_e1119];
                            let _e2870 = (_e140 - bitcast<f32>(_e2862));
                            let _e2872 = (_e141 - bitcast<f32>(_e2865));
                            let _e2874 = (_e142 - bitcast<f32>(_e2868));
                            let _e2875 = abs(_e2870);
                            let _e2876 = abs(_e2872);
                            let _e2878 = select(_e2875, _e2876, (_e2876 > _e2875));
                            let _e2879 = abs(_e2874);
                            let _e2884 = storage_0_20_[_e1292];
                            let _e2890 = select(bitcast<f32>(_e2884), 1f, (bitcast<f32>(_e2884) < 1f));
                            let _e2892 = (_e2890 + -0.1f);
                            let _e2900 = (((_e2890 / _e2892) - ((_e2890 * 0.1f) / (select(_e2878, _e2879, (_e2879 > _e2878)) * _e2892))) + -0.001f);
                            let _e2905 = storage_0_20_[(_e1099 | 3u)];
                            let _e2906 = bitcast<f32>(_e2905);
                            if (_e2906 > 0f) {
                                let _e2909 = abs(_e2870);
                                let _e2910 = abs(_e2872);
                                let _e2911 = abs(_e2874);
                                let _e2913 = select(_e2910, _e2911, (_e2911 > _e2910));
                                let _e2915 = select(_e2909, _e2913, (_e2913 > _e2909));
                                let _e2916 = -(_e2874);
                                let _e2917 = -(_e2872);
                                if ((_e2909 >= _e2910) & (_e2909 >= _e2911)) {
                                    if (_e2870 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2917;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2874;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2917;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2916;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2910 >= _e2911)) {
                                        if (_e2874 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2917;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2870);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2917;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2870;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2872 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2916;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2870;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2874;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2870;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2955 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2957 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2959 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2964 = (((_e2957 / _e2915) * 0.5f) + 0.5f);
                                let _e2969 = (((_e2955 / _e2915) * 0.5f) + 0.5f);
                                let _e2974 = storage_0_20_[(_e1099 | 1u)];
                                let _e2980 = storage_0_20_[(_e1099 | 2u)];
                                let _e2984 = storage_0_20_[_e1846];
                                let _e2985 = bitcast<f32>(_e2984);
                                let _e2989 = (((_e2985 - _e2906) * 0.25f) / _e2906);
                                let _e2991 = (1f - _e2989);
                                let _e2993 = select(_e2964, _e2989, (_e2964 < _e2989));
                                let _e2997 = select(_e2969, _e2989, (_e2969 < _e2989));
                                let _e3010 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2959 * _e2985) + bitcast<f32>(_e2974)) + (select(_e2993, _e2991, (_e2993 > _e2991)) * _e2906)), ((select(_e2997, _e2991, (_e2997 > _e2991)) * _e2906) + bitcast<f32>(_e2980))), 0u, _e2900);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3010;
                            } else {
                                let _e3014 = storage_0_20_[_e1846];
                                let _e3020 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2870, _e2872, _e2874), u32(bitcast<f32>(_e3014)), _e2900);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3020;
                            }
                        } else {
                            let _e3026 = storage_0_20_[(_e1099 + 20u)];
                            let _e3032 = storage_0_20_[(_e1099 + 24u)];
                            let _e3038 = storage_0_20_[(_e1099 + 28u)];
                            let _e3044 = storage_0_20_[(_e1099 + 32u)];
                            let _e3056 = storage_0_20_[(_e1099 + 21u)];
                            let _e3062 = storage_0_20_[(_e1099 + 25u)];
                            let _e3068 = storage_0_20_[(_e1099 + 29u)];
                            let _e3074 = storage_0_20_[(_e1099 + 33u)];
                            let _e3086 = storage_0_20_[(_e1099 + 22u)];
                            let _e3092 = storage_0_20_[(_e1099 + 26u)];
                            let _e3098 = storage_0_20_[(_e1099 + 30u)];
                            let _e3104 = storage_0_20_[(_e1099 + 34u)];
                            let _e3116 = storage_0_20_[(_e1099 + 23u)];
                            let _e3122 = storage_0_20_[(_e1099 + 27u)];
                            let _e3128 = storage_0_20_[(_e1099 + 31u)];
                            let _e3134 = storage_0_20_[(_e1099 + 35u)];
                            let _e3141 = ((((_e140 * bitcast<f32>(_e3116)) + (_e141 * bitcast<f32>(_e3122))) + (_e142 * bitcast<f32>(_e3128))) + bitcast<f32>(_e3134));
                            let _e3146 = (((((((_e140 * bitcast<f32>(_e3026)) + (_e141 * bitcast<f32>(_e3032))) + (_e142 * bitcast<f32>(_e3038))) + bitcast<f32>(_e3044)) / _e3141) * 0.5f) + 0.5f);
                            let _e3151 = (0.5f - ((((((_e140 * bitcast<f32>(_e3056)) + (_e141 * bitcast<f32>(_e3062))) + (_e142 * bitcast<f32>(_e3068))) + bitcast<f32>(_e3074)) / _e3141) * 0.5f));
                            let _e3156 = storage_0_20_[(_e1099 | 3u)];
                            let _e3157 = bitcast<f32>(_e3156);
                            let _e3160 = storage_0_20_[_e1846];
                            if (_e3157 > 0f) {
                                let _e3169 = storage_0_20_[(_e1099 | 1u)];
                                let _e3175 = storage_0_20_[(_e1099 | 2u)];
                                let _e3179 = storage_0_20_[_e1846];
                                let _e3184 = (((bitcast<f32>(_e3179) - _e3157) * 0.25f) / _e3157);
                                let _e3186 = (1f - _e3184);
                                let _e3188 = select(_e3146, _e3184, (_e3146 < _e3184));
                                let _e3192 = select(_e3151, _e3184, (_e3151 < _e3184));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3192, _e3186, (_e3192 > _e3186)) * _e3157) + bitcast<f32>(_e3175));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3188, _e3186, (_e3188 > _e3186)) * _e3157) + bitcast<f32>(_e3169));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3160));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e3151;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e3146;
                            }
                            let _e3207 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3209 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3211 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3218 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3211, _e3209), _e3207, ((((((_e140 * bitcast<f32>(_e3086)) + (_e141 * bitcast<f32>(_e3092))) + (_e142 * bitcast<f32>(_e3098))) + bitcast<f32>(_e3104)) / _e3141) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e3218;
                        }
                    }
                }
                let _e3221 = _0_u002e_sroa_u002e_0_u002e_0_5;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3221, _e1068, (_e1068 < _e3221));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1068;
            }
            let _e3227 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3227;
            let _e3231 = storage_0_20_[_e1099];
            let _e3232 = bitcast<f32>(_e3231);
            let _e3235 = storage_0_20_[_e1099];
            let _e3236 = bitcast<f32>(_e3235);
            let _e3239 = storage_0_20_[_e1109];
            let _e3242 = storage_0_20_[_e1114];
            let _e3245 = storage_0_20_[_e1119];
            if (_e3236 < 2.5f) {
                _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3239);
                _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3242);
                _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3245);
            } else {
                let _e3258 = storage_0_20_[(_e1099 | 1u)];
                let _e3259 = bitcast<f32>(_e3258);
                let _e3264 = storage_0_20_[(_e1099 | 2u)];
                let _e3265 = bitcast<f32>(_e3264);
                let _e3270 = storage_0_20_[(_e1099 | 3u)];
                let _e3271 = bitcast<f32>(_e3270);
                if (_e3236 < 4f) {
                    let _e3276 = storage_0_20_[_e1348];
                    let _e3279 = storage_0_20_[_e1353];
                    let _e3282 = storage_0_20_[_e1358];
                    let _e3283 = bitcast<f32>(_e3276);
                    let _e3284 = bitcast<f32>(_e3279);
                    let _e3285 = bitcast<f32>(_e3282);
                    let _e3289 = (1f / length(vec3<f32>(_e3283, _e3284, _e3285)));
                    let _e3290 = (_e3289 * _e3283);
                    let _e3291 = (_e3289 * _e3284);
                    let _e3292 = (_e3289 * _e3285);
                    let _e3295 = storage_0_20_[_e1391];
                    let _e3296 = bitcast<f32>(_e3295);
                    let _e3299 = storage_0_20_[_e1385];
                    let _e3300 = bitcast<f32>(_e3299);
                    let _e3301 = bitcast<f32>(_e3239);
                    let _e3302 = bitcast<f32>(_e3242);
                    let _e3303 = bitcast<f32>(_e3245);
                    let _e3304 = (_e140 - _e3301);
                    let _e3305 = (_e141 - _e3302);
                    let _e3306 = (_e142 - _e3303);
                    let _e3310 = (1f / length(vec3<f32>(_e3259, _e3265, _e3271)));
                    let _e3311 = (_e3310 * _e3259);
                    let _e3312 = (_e3310 * _e3265);
                    let _e3313 = (_e3310 * _e3271);
                    let _e3318 = clamp(dot(vec3<f32>(_e3304, _e3305, _e3306), vec3<f32>(_e3290, _e3291, _e3292)), -(_e3296), _e3296);
                    let _e3323 = clamp(dot(vec3<f32>(_e3304, _e3305, _e3306), vec3<f32>(_e3311, _e3312, _e3313)), -(_e3300), _e3300);
                    _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3290 * _e3318) + (_e3311 * _e3323)) + _e3301);
                    _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3291 * _e3318) + (_e3312 * _e3323)) + _e3302);
                    _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3292 * _e3318) + (_e3313 * _e3323)) + _e3303);
                } else {
                    let _e3341 = storage_0_20_[_e1391];
                    let _e3345 = (1f / length(vec3<f32>(_e3259, _e3265, _e3271)));
                    let _e3346 = (_e3345 * _e3259);
                    let _e3347 = (_e3345 * _e3265);
                    let _e3348 = (_e3345 * _e3271);
                    let _e3349 = bitcast<f32>(_e3239);
                    let _e3350 = bitcast<f32>(_e3242);
                    let _e3351 = bitcast<f32>(_e3245);
                    let _e3352 = (_e140 - _e3349);
                    let _e3353 = (_e141 - _e3350);
                    let _e3354 = (_e142 - _e3351);
                    let _e3357 = dot(vec3<f32>(_e3352, _e3353, _e3354), vec3<f32>(_e3346, _e3347, _e3348));
                    let _e3361 = (_e3352 - (_e3357 * _e3346));
                    let _e3362 = (_e3353 - (_e3357 * _e3347));
                    let _e3363 = (_e3354 - (_e3357 * _e3348));
                    let _e3365 = length(vec3<f32>(_e3361, _e3362, _e3363));
                    if (_e3365 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3341) / _e3365), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e3376 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3361 * _e3376) + _e3349);
                    _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3362 * _e3376) + _e3350);
                    _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3363 * _e3376) + _e3351);
                }
            }
            let _e3387 = _5_u002e_sroa_u002e_0_u002e_0_;
            let _e3389 = _5_u002e_sroa_u002e_6_u002e_0_;
            let _e3391 = _5_u002e_sroa_u002e_9_u002e_0_;
            let _e3392 = (_e3387 - _e140);
            let _e3393 = (_e3389 - _e141);
            let _e3394 = (_e3391 - _e142);
            let _e3396 = length(vec3<f32>(_e3392, _e3393, _e3394));
            let _e3402 = (1f / select(_e3396, 0.000001f, (_e3396 < 0.000001f)));
            let _e3410 = select(1f, 0f, (_e3232 < 0.5f));
            let _e3413 = storage_0_20_[_e1348];
            let _e3416 = storage_0_20_[_e1353];
            let _e3419 = storage_0_20_[_e1358];
            let _e3420 = bitcast<f32>(_e3413);
            let _e3421 = bitcast<f32>(_e3416);
            let _e3422 = bitcast<f32>(_e3419);
            let _e3426 = (1f / length(vec3<f32>(_e3420, _e3421, _e3422)));
            let _e3435 = storage_0_20_[_e1099];
            let _e3436 = bitcast<f32>(_e3435);
            if (_e3436 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e3445 = storage_0_20_[_e1391];
                let _e3446 = bitcast<f32>(_e3445);
                if (_e3436 < 4f) {
                    let _e3449 = storage_0_20_[_e1385];
                    let _e3450 = bitcast<f32>(_e3449);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3446 * _e3446) + (_e3450 * _e3450)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e3446;
                }
            }
            let _e3458 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e3461 = (!((_e3232 < 2.5f)) & (_e3458 < 0.000001f));
            let _e3468 = mix(select((_e3426 * _e3420), 0f, _e3461), (_e3392 * _e3402), _e3410);
            let _e3469 = mix(select((_e3426 * _e3421), 0f, _e3461), (_e3393 * _e3402), _e3410);
            let _e3470 = mix(select((_e3426 * _e3422), 1f, _e3461), (_e3394 * _e3402), _e3410);
            let _e3474 = (1f / length(vec3<f32>(_e3468, _e3469, _e3470)));
            let _e3475 = (_e3468 * _e3474);
            let _e3476 = (_e3469 * _e3474);
            let _e3477 = (_e3470 * _e3474);
            let _e3480 = storage_0_20_[_e1099];
            let _e3481 = bitcast<f32>(_e3480);
            if (_e3481 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e3490 = storage_0_20_[_e1391];
                let _e3491 = bitcast<f32>(_e3490);
                if (_e3481 < 4f) {
                    let _e3494 = storage_0_20_[_e1385];
                    let _e3495 = bitcast<f32>(_e3494);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3491 * _e3491) + (_e3495 * _e3495)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e3491;
                }
            }
            let _e3503 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e3503 <= 0f)) {
                let _e3509 = storage_0_20_[_e1099];
                let _e3510 = bitcast<f32>(_e3509);
                let _e3513 = storage_0_20_[_e1109];
                let _e3516 = storage_0_20_[_e1114];
                let _e3519 = storage_0_20_[_e1119];
                if (_e3510 < 2.5f) {
                    _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3513);
                    _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3516);
                    _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3519);
                } else {
                    let _e3532 = storage_0_20_[(_e1099 | 1u)];
                    let _e3533 = bitcast<f32>(_e3532);
                    let _e3538 = storage_0_20_[(_e1099 | 2u)];
                    let _e3539 = bitcast<f32>(_e3538);
                    let _e3544 = storage_0_20_[(_e1099 | 3u)];
                    let _e3545 = bitcast<f32>(_e3544);
                    if (_e3510 < 4f) {
                        let _e3550 = storage_0_20_[_e1348];
                        let _e3553 = storage_0_20_[_e1353];
                        let _e3556 = storage_0_20_[_e1358];
                        let _e3557 = bitcast<f32>(_e3550);
                        let _e3558 = bitcast<f32>(_e3553);
                        let _e3559 = bitcast<f32>(_e3556);
                        let _e3563 = (1f / length(vec3<f32>(_e3557, _e3558, _e3559)));
                        let _e3564 = (_e3563 * _e3557);
                        let _e3565 = (_e3563 * _e3558);
                        let _e3566 = (_e3563 * _e3559);
                        let _e3569 = storage_0_20_[_e1391];
                        let _e3570 = bitcast<f32>(_e3569);
                        let _e3573 = storage_0_20_[_e1385];
                        let _e3574 = bitcast<f32>(_e3573);
                        let _e3575 = bitcast<f32>(_e3513);
                        let _e3576 = bitcast<f32>(_e3516);
                        let _e3577 = bitcast<f32>(_e3519);
                        let _e3578 = (_e140 - _e3575);
                        let _e3579 = (_e141 - _e3576);
                        let _e3580 = (_e142 - _e3577);
                        let _e3584 = (1f / length(vec3<f32>(_e3533, _e3539, _e3545)));
                        let _e3585 = (_e3584 * _e3533);
                        let _e3586 = (_e3584 * _e3539);
                        let _e3587 = (_e3584 * _e3545);
                        let _e3592 = clamp(dot(vec3<f32>(_e3578, _e3579, _e3580), vec3<f32>(_e3564, _e3565, _e3566)), -(_e3570), _e3570);
                        let _e3597 = clamp(dot(vec3<f32>(_e3578, _e3579, _e3580), vec3<f32>(_e3585, _e3586, _e3587)), -(_e3574), _e3574);
                        _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3564 * _e3592) + (_e3585 * _e3597)) + _e3575);
                        _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3565 * _e3592) + (_e3586 * _e3597)) + _e3576);
                        _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3566 * _e3592) + (_e3587 * _e3597)) + _e3577);
                    } else {
                        let _e3615 = storage_0_20_[_e1391];
                        let _e3619 = (1f / length(vec3<f32>(_e3533, _e3539, _e3545)));
                        let _e3620 = (_e3619 * _e3533);
                        let _e3621 = (_e3619 * _e3539);
                        let _e3622 = (_e3619 * _e3545);
                        let _e3623 = bitcast<f32>(_e3513);
                        let _e3624 = bitcast<f32>(_e3516);
                        let _e3625 = bitcast<f32>(_e3519);
                        let _e3626 = (_e140 - _e3623);
                        let _e3627 = (_e141 - _e3624);
                        let _e3628 = (_e142 - _e3625);
                        let _e3631 = dot(vec3<f32>(_e3626, _e3627, _e3628), vec3<f32>(_e3620, _e3621, _e3622));
                        let _e3635 = (_e3626 - (_e3631 * _e3620));
                        let _e3636 = (_e3627 - (_e3631 * _e3621));
                        let _e3637 = (_e3628 - (_e3631 * _e3622));
                        let _e3639 = length(vec3<f32>(_e3635, _e3636, _e3637));
                        if (_e3639 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3615) / _e3639), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e3650 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3635 * _e3650) + _e3623);
                        _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3636 * _e3650) + _e3624);
                        _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3637 * _e3650) + _e3625);
                    }
                }
                let _e3661 = _6_u002e_sroa_u002e_0_u002e_0_;
                let _e3663 = _6_u002e_sroa_u002e_6_u002e_0_;
                let _e3665 = _6_u002e_sroa_u002e_9_u002e_0_;
                let _e3670 = length(vec3<f32>((_e3661 - _e140), (_e3663 - _e141), (_e3665 - _e142)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3503 / select(_e3670, 0.000001f, (_e3670 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e3683 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e3688 = ((_e199 + _e3475) + 0f);
            let _e3690 = ((_e200 + _e3476) + 0f);
            let _e3692 = ((_e201 + _e3477) + 0.000001f);
            let _e3696 = (1f / length(vec3<f32>(_e3688, _e3690, _e3692)));
            let _e3697 = (_e3688 * _e3696);
            let _e3698 = (_e3690 * _e3696);
            let _e3699 = (_e3692 * _e3696);
            let _e3702 = dot(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e3475, _e3476, _e3477));
            let _e3706 = select(_e3702, 0.000001f, (_e3702 < 0.000001f));
            if (_e3706 > 0.000001f) {
                let _e3709 = (_e287 + _e3683);
                let _e3713 = select(1f, _e3709, (_e3709 < 1f));
                let _e3716 = dot(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e3697, _e3698, _e3699));
                let _e3720 = select(_e3716, 0.000001f, (_e3716 < 0.000001f));
                let _e3723 = dot(vec3<f32>(_e199, _e200, _e201), vec3<f32>(_e3697, _e3698, _e3699));
                let _e3727 = select(_e3723, 0.000001f, (_e3723 < 0.000001f));
                let _e3728 = mix(_e938, _e792, _e778);
                let _e3729 = mix(_e938, _e793, _e778);
                let _e3730 = mix(_e938, _e794, _e778);
                let _e3734 = pow(abs(0.85714287f), 5f);
                let _e3738 = select(_e3734, -(_e3734), (0.85714287f < 0f));
                let _e3740 = (1f - _e3728);
                let _e3742 = (_e3728 + (_e3740 * _e3738));
                let _e3744 = (1f - _e3729);
                let _e3746 = (_e3729 + (_e3744 * _e3738));
                let _e3748 = (1f - _e3730);
                let _e3750 = (_e3730 + (_e3748 * _e3738));
                let _e3755 = (1f - _e3727);
                let _e3766 = ((_e3727 * pow(abs(_e3755), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3769 = pow(abs(_e3755), 5f);
                let _e3773 = select(_e3769, -(_e3769), (_e3755 < 0f));
                let _e3795 = mix(_e938, _e792, _e778);
                let _e3796 = mix(_e938, _e793, _e778);
                let _e3797 = mix(_e938, _e794, _e778);
                let _e3801 = pow(abs(0.85714287f), 5f);
                let _e3805 = select(_e3801, -(_e3801), (0.85714287f < 0f));
                let _e3807 = (1f - _e3795);
                let _e3809 = (_e3795 + (_e3807 * _e3805));
                let _e3811 = (1f - _e3796);
                let _e3813 = (_e3796 + (_e3811 * _e3805));
                let _e3815 = (1f - _e3797);
                let _e3817 = (_e3797 + (_e3815 * _e3805));
                let _e3831 = ((_e3727 * pow(abs(_e3755), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3834 = pow(abs(_e3755), 5f);
                let _e3838 = select(_e3834, -(_e3834), (_e3755 < 0f));
                let _e3860 = (_e3713 * _e3713);
                let _e3862 = (_e3860 * sqrt(_e948));
                let _e3865 = (_e943 * (_e3860 * sqrt(_e948)));
                let _e3868 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(_e562, _e563, _e564));
                let _e3871 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                let _e3873 = (_e3862 * _e3862);
                let _e3876 = (_e3865 * _e3865);
                let _e3879 = (_e3720 * _e3720);
                let _e3880 = (_e3879 + (((_e3868 * _e3868) / _e3873) + ((_e3871 * _e3871) / _e3876)));
                let _e3887 = (1f / (_e3880 * (((_e3862 * 3.1415927f) * _e3865) * _e3880)));
                let _e3890 = dot(vec3<f32>(_e199, _e200, _e201), vec3<f32>(_e562, _e563, _e564));
                let _e3893 = dot(vec3<f32>(_e199, _e200, _e201), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                let _e3896 = dot(vec3<f32>(_e3475, _e3476, _e3477), vec3<f32>(_e562, _e563, _e564));
                let _e3899 = dot(vec3<f32>(_e3475, _e3476, _e3477), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                let _e3905 = (_e3706 * _e3706);
                let _e3925 = (0.5f / max(((_e208 * sqrt(max((_e3905 + ((_e3873 * (_e3896 * _e3896)) + (_e3876 * (_e3899 * _e3899)))), 0.000001f))) + (_e3706 * sqrt(max((_e708 + ((_e3873 * (_e3890 * _e3890)) + (_e3876 * (_e3893 * _e3893)))), 0.000001f)))), 0.000001f));
                let _e3942 = select(_e3713, _e930, (_e3713 < _e930));
                let _e3946 = (1f / length(vec3<f32>(_e952, _e953, _e954)));
                let _e3953 = (_e3475 - (_e177 * _e3706));
                let _e3954 = (_e3476 - (_e178 * _e3706));
                let _e3955 = (_e3477 - (_e179 * _e3706));
                let _e3959 = (1f / length(vec3<f32>(_e3953, _e3954, _e3955)));
                let _e3965 = dot(vec3<f32>((_e952 * _e3946), (_e953 * _e3946), (_e954 * _e3946)), vec3<f32>((_e3953 * _e3959), (_e3954 * _e3959), (_e3955 * _e3959)));
                let _e3972 = max((_e3942 * _e3942), 0.000001f);
                let _e3973 = (_e3972 * _e3972);
                let _e3986 = acos(max(_e208, 0f));
                let _e3989 = acos(max(_e3706, 0f));
                let _e4013 = (max((1f - dot(vec3<f32>((max(((_e3728 + (_e3740 * _e3773)) - ((_e3742 - (_e3742 * _e939)) * _e3766)), 0f) * _e780), (max(((_e3729 + (_e3744 * _e3773)) - ((_e3746 - (_e3746 * _e940)) * _e3766)), 0f) * _e780), (max(((_e3730 + (_e3748 * _e3773)) - ((_e3750 - (_e3750 * _e941)) * _e3766)), 0f) * _e780)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e3973 * 0.5f) / (_e3973 + 0.57f))) + (tan(min(_e3986, _e3989)) * ((((_e3973 * 0.45f) / (_e3973 + 0.09f)) * select(0f, _e3965, (_e3965 > 0f))) * sin(max(_e3986, _e3989))))) * 0.31830987f));
                let _e4026 = (_e875 * ((_e765 * ((((max(((_e3795 + (_e3807 * _e3838)) - ((_e3809 - (_e3809 * _e939)) * _e3831)), 0f) * _e780) * _e3887) * _e3925) * _e779)) + (_e765 * (((_e956 * _e789) * _e4013) * _e779))));
                let _e4027 = (_e877 * ((_e770 * ((((max(((_e3796 + (_e3811 * _e3838)) - ((_e3813 - (_e3813 * _e940)) * _e3831)), 0f) * _e780) * _e3887) * _e3925) * _e779)) + (_e770 * (((_e956 * _e790) * _e4013) * _e779))));
                let _e4028 = (_e879 * ((_e775 * ((((max(((_e3797 + (_e3815 * _e3838)) - ((_e3817 - (_e3817 * _e941)) * _e3831)), 0f) * _e780) * _e3887) * _e3925) * _e779)) + (_e775 * (((_e956 * _e791) * _e4013) * _e779))));
                if (_e882 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1082;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1080;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1078;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1076;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1074;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1072;
                } else {
                    let _e4035 = mix(_e938, _e792, _e778);
                    let _e4036 = mix(_e938, _e793, _e778);
                    let _e4037 = mix(_e938, _e794, _e778);
                    let _e4041 = pow(abs(0.85714287f), 5f);
                    let _e4045 = select(_e4041, -(_e4041), (0.85714287f < 0f));
                    let _e4047 = (1f - _e4035);
                    let _e4049 = (_e4035 + (_e4047 * _e4045));
                    let _e4051 = (1f - _e4036);
                    let _e4053 = (_e4036 + (_e4051 * _e4045));
                    let _e4055 = (1f - _e4037);
                    let _e4057 = (_e4037 + (_e4055 * _e4045));
                    let _e4071 = ((_e3727 * pow(abs(_e3755), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4074 = pow(abs(_e3755), 5f);
                    let _e4078 = select(_e4074, -(_e4074), (_e3755 < 0f));
                    let _e4101 = (_e3860 * sqrt(_e948));
                    let _e4104 = (_e943 * (_e3860 * sqrt(_e948)));
                    let _e4107 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(_e562, _e563, _e564));
                    let _e4110 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                    let _e4112 = (_e4101 * _e4101);
                    let _e4115 = (_e4104 * _e4104);
                    let _e4118 = (_e3879 + (((_e4107 * _e4107) / _e4112) + ((_e4110 * _e4110) / _e4115)));
                    let _e4125 = (1f / (_e4118 * (((_e4101 * 3.1415927f) * _e4104) * _e4118)));
                    let _e4128 = dot(vec3<f32>(_e199, _e200, _e201), vec3<f32>(_e562, _e563, _e564));
                    let _e4131 = dot(vec3<f32>(_e199, _e200, _e201), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                    let _e4134 = dot(vec3<f32>(_e3475, _e3476, _e3477), vec3<f32>(_e562, _e563, _e564));
                    let _e4137 = dot(vec3<f32>(_e3475, _e3476, _e3477), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                    let _e4162 = (0.5f / max(((_e208 * sqrt(max((_e3905 + ((_e4112 * (_e4134 * _e4134)) + (_e4115 * (_e4137 * _e4137)))), 0.000001f))) + (_e3706 * sqrt(max((_e708 + ((_e4112 * (_e4128 * _e4128)) + (_e4115 * (_e4131 * _e4131)))), 0.000001f)))), 0.000001f));
                    let _e4178 = (_e875 * (_e765 * ((((max(((_e4035 + (_e4047 * _e4078)) - ((_e4049 - (_e4049 * _e939)) * _e4071)), 0f) * _e780) * _e4125) * _e4162) * _e779)));
                    let _e4179 = (_e877 * (_e770 * ((((max(((_e4036 + (_e4051 * _e4078)) - ((_e4053 - (_e4053 * _e940)) * _e4071)), 0f) * _e780) * _e4125) * _e4162) * _e779)));
                    let _e4180 = (_e879 * (_e775 * ((((max(((_e4037 + (_e4055 * _e4078)) - ((_e4057 - (_e4057 * _e941)) * _e4071)), 0f) * _e780) * _e4125) * _e4162) * _e779)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1082 + (_e2428 * (_e3706 * _e4178)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1080 + (_e2429 * (_e3706 * _e4179)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1078 + (_e2430 * (_e3706 * _e4180)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1076 + (_e2428 * (_e3706 * (_e4026 - _e4178))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1074 + (_e2429 * (_e3706 * (_e4027 - _e4179))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1072 + (_e2430 * (_e3706 * (_e4028 - _e4180))));
                }
                let _e4209 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4211 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4213 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e4215 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4217 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4219 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e800 {
                    let _e4222 = pow(abs(_e3755), 5f);
                    let _e4230 = (_e969 * sqrt(_e976));
                    let _e4233 = (_e971 * (_e969 * sqrt(_e976)));
                    let _e4236 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(_e562, _e563, _e564));
                    let _e4239 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                    let _e4241 = (_e4230 * _e4230);
                    let _e4244 = (_e4233 * _e4233);
                    let _e4247 = (_e3879 + (((_e4236 * _e4236) / _e4241) + ((_e4239 * _e4239) / _e4244)));
                    let _e4257 = dot(vec3<f32>(_e199, _e200, _e201), vec3<f32>(_e562, _e563, _e564));
                    let _e4260 = dot(vec3<f32>(_e199, _e200, _e201), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                    let _e4263 = dot(vec3<f32>(_e3475, _e3476, _e3477), vec3<f32>(_e562, _e563, _e564));
                    let _e4266 = dot(vec3<f32>(_e3475, _e3476, _e3477), vec3<f32>(cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).x, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).y, cross(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e562, _e563, _e564)).z));
                    let _e4293 = ((_e966 + ((1f - _e966) * select(_e4222, -(_e4222), (_e3755 < 0f)))) * ((1f / (_e4247 * (((_e4230 * 3.1415927f) * _e4233) * _e4247))) * (0.5f / max(((_e208 * sqrt(max((_e3905 + ((_e4241 * (_e4263 * _e4263)) + (_e4244 * (_e4266 * _e4266)))), 0.000001f))) + (_e3706 * sqrt(max((_e708 + ((_e4241 * (_e4257 * _e4257)) + (_e4244 * (_e4260 * _e4260)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4293 * bitcast<f32>(_e465)) * _e776);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4293 * bitcast<f32>(_e470)) * _e776);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4293 * bitcast<f32>(_e475)) * _e776);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4310 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4312 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4314 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e980 <= 0f)) {
                    let _e4317 = (((_e985 + -1f) * _e3879) + 1f);
                    let _e4338 = ((_e3727 * ((1f / ((_e985 * (((1f / _e208) + (1f / _e3706)) + -2f)) + 1f)) * (_e985 / ((_e4317 * _e4317) * 3.1415927f)))) / max(((_e208 * 4f) * _e3706), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4338 * bitcast<f32>(_e430)) * _e980);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4338 * bitcast<f32>(_e435)) * _e980);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4338 * bitcast<f32>(_e440)) * _e980);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4355 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4357 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4359 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e995 <= 0f)) {
                    let _e4361 = ((_e287 * _e287) * sqrt(_e948));
                    if !((_e996 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e340), 0.000001f))) / _e996);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e345), 0.000001f))) / _e996);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e350), 0.000001f))) / _e996);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4381 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e4383 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e4385 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e4388 = pow(abs(_e1018), 5f);
                    let _e4397 = (_e4361 * _e4361);
                    let _e4402 = ((_e3879 * (_e4397 + -1f)) + 1f);
                    let _e4408 = (1f - _e4397);
                    let _e4427 = ((1f - (_e938 + ((1f - _e938) * select(_e4388, -(_e4388), (_e1018 < 0f))))) * ((_e4397 / (_e4402 * (_e4402 * 3.1415927f))) * (0.5f / max(((_e208 * sqrt(max((_e4397 + (_e3905 * _e4408)), 0.000001f))) + (_e3706 * sqrt(max((_e4397 + (_e708 * _e4408)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e996 * -(_e4381))) * _e4427) * bitcast<f32>(_e340)) * _e995);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e996 * -(_e4383))) * _e4427) * bitcast<f32>(_e345)) * _e995);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e996 * -(_e4385))) * _e4427) * bitcast<f32>(_e350)) * _e995);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4456 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4458 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4460 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e781 <= 0f)) {
                    let _e4465 = length(vec3<f32>((_e952 - _e3953), (_e953 - _e3954), (_e954 - _e3955)));
                    let _e4467 = sqrt(3f);
                    let _e4490 = -(_e4465);
                    let _e4498 = (max(((clamp(((_e208 * _e3706) + (((_e712 + max((1f - _e3905), 0f)) - (_e4465 * _e4465)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e390)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1029 * bitcast<f32>(_e385)), 0.000001f)) * _e4467) * _e4490)) * _e4498) * _e795) * _e781);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1029 * bitcast<f32>(_e410)), 0.000001f)) * _e4467) * _e4490)) * _e4498) * _e796) * _e781);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1029 * bitcast<f32>(_e415)), 0.000001f)) * _e4467) * _e4490)) * _e4498) * _e797) * _e781);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4518 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4520 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4522 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1088 + (_e2428 * (_e3706 * (((_e4026 + _e4310) + (_e4355 + _e4456)) + _e4518))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1086 + (_e2429 * (_e3706 * (((_e4027 + _e4312) + (_e4357 + _e4458)) + _e4520))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1084 + (_e2430 * (_e3706 * (((_e4028 + _e4314) + (_e4359 + _e4460)) + _e4522))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4209;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4211;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4213;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4215;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4217;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4219;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1088;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1086;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1084;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1082;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1080;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1078;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1076;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1074;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1072;
            }
            let _e4563 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4563;
            let _e4566 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4566;
            let _e4569 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4569;
            let _e4572 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4572;
            let _e4575 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4575;
            let _e4578 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4578;
            let _e4581 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4581;
            let _e4584 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4584;
            let _e4587 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4587;
            let _e4590 = (_e1070 + 1u);
            if (_e4590 == _e898) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4563;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4566;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4569;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4572;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4575;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4578;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4581;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4584;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4587;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3227;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3227;
                k_u002e_sroa_u002e_0_u002e_0_ = _e4590;
                diff_acc_u002e_sroa_u002e_9_ = _e4587;
                diff_acc_u002e_sroa_u002e_6_ = _e4584;
                diff_acc_u002e_sroa_u002e_0_ = _e4581;
                spec_acc_u002e_sroa_u002e_9_ = _e4578;
                spec_acc_u002e_sroa_u002e_6_ = _e4575;
                spec_acc_u002e_sroa_u002e_0_ = _e4572;
                lo_u002e_sroa_u002e_9_ = _e4569;
                lo_u002e_sroa_u002e_6_ = _e4566;
                lo_u002e_sroa_u002e_0_ = _e4563;
                continue;
            }
        }
    }
    let _e4634 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4636 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4638 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4640 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4642 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4644 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4646 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4648 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4650 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4652 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4662 = uniform_struct_0_1_.f0_.x;
    let _e4666 = uniform_struct_0_1_.f0_.y;
    let _e4670 = uniform_struct_0_1_.f0_.z;
    let _e4674 = (_e693.x * (mix(_e789, (_e789 * _e780), _e778) * _e4662));
    let _e4675 = (_e693.x * (mix(_e790, (_e790 * _e780), _e778) * _e4666));
    let _e4676 = (_e693.x * (mix(_e791, (_e791 * _e780), _e778) * _e4670));
    let _e4677 = bitcast<f32>(_e500);
    if !((_e4677 <= 0f)) {
        let _e4684 = (_e4677 * bitcast<f32>(_e505));
        let _e4685 = (_e4677 * bitcast<f32>(_e510));
        let _e4686 = (_e4677 * bitcast<f32>(_e515));
        let _e4688 = (1f - _e208);
        let _e4691 = pow(abs(_e4688), 5f);
        let _e4701 = ((1f - _e776) + ((1f - select(_e4691, -(_e4691), (_e4688 < 0f))) * _e776));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e4684 + ((((_e4684 * bitcast<f32>(_e465)) * _e4701) - _e4684) * _e776));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e4685 + ((((_e4685 * bitcast<f32>(_e470)) * _e4701) - _e4685) * _e776));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e4686 + ((((_e4686 * bitcast<f32>(_e475)) * _e4701) - _e4686) * _e776));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4730 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4732 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4734 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4735 = bitcast<f32>(_e295);
    let _e4740 = ((_e4735 + -1f) / (_e4735 + 1f));
    let _e4741 = (_e4740 * _e4740);
    let _e4749 = (dot(vec3<f32>(_e177, _e178, _e179), vec3<f32>(_e199, _e200, _e201)) * 2f);
    let _e4758 = uniform_struct_0_1_.f4_;
    let _e4763 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e177 * _e4749) - _e199), ((_e178 * _e4749) - _e200), ((_e179 * _e4749) - _e201)), (_e287 * _e4758));
    let _e4769 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e177, _e178, _e179));
    let _e4775 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e208, _e287));
    let _e4780 = uniform_struct_0_1_.f3_;
    let _e4782 = (1f - _e778);
    let _e4792 = (_e4763.x * ((mix(_e4741, _e792, _e778) * _e4775.x) + _e4775.y));
    let _e4793 = (_e4763.y * ((mix(_e4741, _e793, _e778) * _e4775.x) + _e4775.y));
    let _e4794 = (_e4763.z * ((mix(_e4741, _e794, _e778) * _e4775.x) + _e4775.y));
    let _e4798 = max((1f - _e4775.y), 0f);
    let _e4811 = (_e693.x * (_e4780 * (_e4792 + (((_e4782 * _e789) * _e4769.x) * _e4798))));
    let _e4812 = (_e693.x * (_e4780 * (_e4793 + (((_e4782 * _e790) * _e4769.y) * _e4798))));
    let _e4813 = (_e693.x * (_e4780 * (_e4794 + (((_e4782 * _e791) * _e4769.z) * _e4798))));
    let _e4826 = !((bitcast<f32>(_e530) >= 0.5f));
    let _e4827 = select(_e4730, (((_e4634 + _e4674) + _e4730) + _e4811), _e4826);
    let _e4828 = select(_e4732, (((_e4636 + _e4675) + _e4732) + _e4812), _e4826);
    let _e4829 = select(_e4734, (((_e4638 + _e4676) + _e4734) + _e4813), _e4826);
    let _e4833 = ((_e4827 <= _e4827) && (0f <= 0f));
    if _e4833 {
        if (abs(_e4827) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4827;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4843 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4847 = ((_e4828 <= _e4828) && (0f <= 0f));
    if _e4847 {
        if (abs(_e4828) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4828;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4857 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4861 = ((_e4829 <= _e4829) && (0f <= 0f));
    if _e4861 {
        if (abs(_e4829) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4829;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4871 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4833 {
        if !((abs(_e4827) < 1e20f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4883 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4847 {
        if !((abs(_e4828) < 1e20f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4895 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4861 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4899 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4904 = select(0f, 1f, (_e882 == 8u));
        let _e4909 = select(0f, 1f, (_e882 == 7u));
        let _e4929 = select(0f, 1f, (_e882 == 3u));
        let _e4934 = select(0f, 1f, (_e882 == 2u));
        let _e4939 = select(0f, 1f, (_e882 == 1u));
        let _e4944 = select(0f, 1f, (_e882 == 0u));
        let _e4946 = (_e4780 * _e4794);
        let _e4950 = (_e4780 * _e4793);
        let _e4954 = (_e4780 * _e4792);
        let _e4959 = select(_e4899, _e4895, (_e4895 > _e4899));
        let _e4961 = select(_e4959, _e4883, (_e4883 > _e4959));
        let _e4972 = select(0f, 1f, (dot(vec3<f32>(_e4843, _e4857, _e4871), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5006 = (_e287 * select(0f, 1f, (_e882 == 4u)));
        let _e5010 = (select(0f, 1f, (_e882 == 5u)) * _e778);
        let _e5014 = (select(0f, 1f, (_e882 == 6u)) * _e4652);
        let _e5026 = (f32(_e895) * 0.125f);
        let _e5032 = (select(1f, _e5026, (_e5026 < 1f)) * 3f);
        let _e5036 = select(1f, _e5032, (_e5032 < 1f));
        let _e5038 = (_e5032 + -1f);
        let _e5042 = select(0f, _e5038, (_e5038 > 0f));
        let _e5046 = select(1f, _e5042, (_e5042 < 1f));
        let _e5048 = (_e5032 + -2f);
        let _e5052 = select(0f, _e5048, (_e5048 > 0f));
        let _e5056 = select(1f, _e5052, (_e5052 < 1f));
        fragment_out = vec4<f32>((((_e5014 + (_e5010 + (_e5006 + ((_e4929 * ((_e4646 + _e4674) + (_e4811 - _e4954))) + ((_e4934 * _e4954) + ((_e4939 * _e4640) + (_e4944 * _e4843))))))) + (_e4909 * mix(mix(_e4843, 1f, _e4972), 1f, _e4961))) + (_e4904 * mix(mix(mix(0f, 0f, _e5036), 1f, _e5046), 1f, _e5056))), (((_e5014 + (_e5010 + (_e5006 + ((_e4929 * ((_e4648 + _e4675) + (_e4812 - _e4950))) + ((_e4934 * _e4950) + ((_e4939 * _e4642) + (_e4944 * _e4857))))))) + (_e4909 * mix(mix(_e4857, 0f, _e4972), 0f, _e4961))) + (_e4904 * mix(mix(mix(0f, 1f, _e5036), 1f, _e5046), 0f, _e5056))), (((_e5014 + (_e5010 + (_e5006 + ((_e4929 * ((_e4650 + _e4676) + (_e4813 - _e4946))) + ((_e4934 * _e4946) + ((_e4939 * _e4644) + (_e4944 * _e4871))))))) + (_e4909 * mix(mix(_e4871, 0f, _e4972), 1f, _e4961))) + (_e4904 * mix(mix(mix(1f, 0f, _e5036), 0f, _e5046), 0f, _e5056))), bitcast<f32>(_e520));
        let _e5087 = fragment_out;
        return _e5087;
    }
    if !((abs(_e4829) < 1e20f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e5095 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5100 = select(0f, 1f, (_e882 == 8u));
        let _e5105 = select(0f, 1f, (_e882 == 7u));
        let _e5125 = select(0f, 1f, (_e882 == 3u));
        let _e5130 = select(0f, 1f, (_e882 == 2u));
        let _e5135 = select(0f, 1f, (_e882 == 1u));
        let _e5140 = select(0f, 1f, (_e882 == 0u));
        let _e5142 = (_e4780 * _e4794);
        let _e5146 = (_e4780 * _e4793);
        let _e5150 = (_e4780 * _e4792);
        let _e5155 = select(_e5095, _e4895, (_e4895 > _e5095));
        let _e5157 = select(_e5155, _e4883, (_e4883 > _e5155));
        let _e5168 = select(0f, 1f, (dot(vec3<f32>(_e4843, _e4857, _e4871), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5202 = (_e287 * select(0f, 1f, (_e882 == 4u)));
        let _e5206 = (select(0f, 1f, (_e882 == 5u)) * _e778);
        let _e5210 = (select(0f, 1f, (_e882 == 6u)) * _e4652);
        let _e5222 = (f32(_e895) * 0.125f);
        let _e5228 = (select(1f, _e5222, (_e5222 < 1f)) * 3f);
        let _e5232 = select(1f, _e5228, (_e5228 < 1f));
        let _e5234 = (_e5228 + -1f);
        let _e5238 = select(0f, _e5234, (_e5234 > 0f));
        let _e5242 = select(1f, _e5238, (_e5238 < 1f));
        let _e5244 = (_e5228 + -2f);
        let _e5248 = select(0f, _e5244, (_e5244 > 0f));
        let _e5252 = select(1f, _e5248, (_e5248 < 1f));
        fragment_out = vec4<f32>((((_e5210 + (_e5206 + (_e5202 + ((_e5125 * ((_e4646 + _e4674) + (_e4811 - _e5150))) + ((_e5130 * _e5150) + ((_e5135 * _e4640) + (_e5140 * _e4843))))))) + (_e5105 * mix(mix(_e4843, 1f, _e5168), 1f, _e5157))) + (_e5100 * mix(mix(mix(0f, 0f, _e5232), 1f, _e5242), 1f, _e5252))), (((_e5210 + (_e5206 + (_e5202 + ((_e5125 * ((_e4648 + _e4675) + (_e4812 - _e5146))) + ((_e5130 * _e5146) + ((_e5135 * _e4642) + (_e5140 * _e4857))))))) + (_e5105 * mix(mix(_e4857, 0f, _e5168), 0f, _e5157))) + (_e5100 * mix(mix(mix(0f, 1f, _e5232), 1f, _e5242), 0f, _e5252))), (((_e5210 + (_e5206 + (_e5202 + ((_e5125 * ((_e4650 + _e4676) + (_e4813 - _e5142))) + ((_e5130 * _e5142) + ((_e5135 * _e4644) + (_e5140 * _e4871))))))) + (_e5105 * mix(mix(_e4871, 0f, _e5168), 1f, _e5157))) + (_e5100 * mix(mix(mix(1f, 0f, _e5232), 0f, _e5242), 0f, _e5252))), bitcast<f32>(_e520));
        let _e5283 = fragment_out;
        return _e5283;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e5287 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e5292 = select(0f, 1f, (_e882 == 8u));
    let _e5297 = select(0f, 1f, (_e882 == 7u));
    let _e5317 = select(0f, 1f, (_e882 == 3u));
    let _e5322 = select(0f, 1f, (_e882 == 2u));
    let _e5327 = select(0f, 1f, (_e882 == 1u));
    let _e5332 = select(0f, 1f, (_e882 == 0u));
    let _e5334 = (_e4780 * _e4794);
    let _e5338 = (_e4780 * _e4793);
    let _e5342 = (_e4780 * _e4792);
    let _e5347 = select(_e5287, _e4895, (_e4895 > _e5287));
    let _e5349 = select(_e5347, _e4883, (_e4883 > _e5347));
    let _e5360 = select(0f, 1f, (dot(vec3<f32>(_e4843, _e4857, _e4871), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e5394 = (_e287 * select(0f, 1f, (_e882 == 4u)));
    let _e5398 = (select(0f, 1f, (_e882 == 5u)) * _e778);
    let _e5402 = (select(0f, 1f, (_e882 == 6u)) * _e4652);
    let _e5414 = (f32(_e895) * 0.125f);
    let _e5420 = (select(1f, _e5414, (_e5414 < 1f)) * 3f);
    let _e5424 = select(1f, _e5420, (_e5420 < 1f));
    let _e5426 = (_e5420 + -1f);
    let _e5430 = select(0f, _e5426, (_e5426 > 0f));
    let _e5434 = select(1f, _e5430, (_e5430 < 1f));
    let _e5436 = (_e5420 + -2f);
    let _e5440 = select(0f, _e5436, (_e5436 > 0f));
    let _e5444 = select(1f, _e5440, (_e5440 < 1f));
    fragment_out = vec4<f32>((((_e5402 + (_e5398 + (_e5394 + ((_e5317 * ((_e4646 + _e4674) + (_e4811 - _e5342))) + ((_e5322 * _e5342) + ((_e5327 * _e4640) + (_e5332 * _e4843))))))) + (_e5297 * mix(mix(_e4843, 1f, _e5360), 1f, _e5349))) + (_e5292 * mix(mix(mix(0f, 0f, _e5424), 1f, _e5434), 1f, _e5444))), (((_e5402 + (_e5398 + (_e5394 + ((_e5317 * ((_e4648 + _e4675) + (_e4812 - _e5338))) + ((_e5322 * _e5338) + ((_e5327 * _e4642) + (_e5332 * _e4857))))))) + (_e5297 * mix(mix(_e4857, 0f, _e5360), 0f, _e5349))) + (_e5292 * mix(mix(mix(0f, 1f, _e5424), 1f, _e5434), 0f, _e5444))), (((_e5402 + (_e5398 + (_e5394 + ((_e5317 * ((_e4650 + _e4676) + (_e4813 - _e5334))) + ((_e5322 * _e5334) + ((_e5327 * _e4644) + (_e5332 * _e4871))))))) + (_e5297 * mix(mix(_e4871, 0f, _e5360), 1f, _e5349))) + (_e5292 * mix(mix(mix(1f, 0f, _e5424), 0f, _e5434), 0f, _e5444))), bitcast<f32>(_e520));
    let _e5475 = fragment_out;
    return _e5475;
}
