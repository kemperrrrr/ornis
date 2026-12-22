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
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(9)
var sampler_0_9_: sampler;
@group(0) @binding(7)
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(23)
var tex_0_23_: texture_2d<f32>;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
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
fn fs_main_lighting_textured(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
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
    let _e21 = vec2<f32>(uv.x, uv.y);
    let _e25 = textureSampleLevel(tex_0_3_, sampler_0_9_, _e21, 0f);
    let _e35 = textureSampleLevel(tex_0_7_, sampler_0_9_, _e21, 0f);
    let _e41 = textureSampleLevel(tex_0_23_, sampler_0_9_, _e21, 0f);
    let _e49 = textureSampleLevel(tex_0_4_, sampler_0_9_, _e21, 0f);
    let _e56 = ((uv.x * 2f) + -1f);
    let _e60 = (1f - (uv.y * 2f));
    let _e64 = uniform_struct_0_0_.f4_.w;
    let _e68 = uniform_struct_0_0_.f5_.w;
    let _e72 = uniform_struct_0_0_.f6_.w;
    let _e76 = uniform_struct_0_0_.f7_.w;
    let _e82 = (_e76 + (((_e56 * _e64) + (_e60 * _e68)) + (_e20 * _e72)));
    let _e86 = uniform_struct_0_0_.f4_.x;
    let _e90 = uniform_struct_0_0_.f5_.x;
    let _e94 = uniform_struct_0_0_.f6_.x;
    let _e98 = uniform_struct_0_0_.f7_.x;
    let _e108 = uniform_struct_0_0_.f4_.y;
    let _e112 = uniform_struct_0_0_.f5_.y;
    let _e116 = uniform_struct_0_0_.f6_.y;
    let _e120 = uniform_struct_0_0_.f7_.y;
    let _e130 = uniform_struct_0_0_.f4_.z;
    let _e134 = uniform_struct_0_0_.f5_.z;
    let _e138 = uniform_struct_0_0_.f6_.z;
    let _e142 = uniform_struct_0_0_.f7_.z;
    let _e149 = ((_e98 + (((_e56 * _e86) + (_e60 * _e90)) + (_e20 * _e94))) / _e82);
    let _e150 = ((_e120 + (((_e56 * _e108) + (_e60 * _e112)) + (_e20 * _e116))) / _e82);
    let _e151 = ((_e142 + (((_e56 * _e130) + (_e60 * _e134)) + (_e20 * _e138))) / _e82);
    let _e157 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), 0i);
    let _e165 = ((1f - abs(_e49.x)) - abs(_e49.y));
    let _e170 = select(0f, -(_e165), (_e165 < 0f));
    let _e174 = -(_e170);
    let _e180 = (_e49.x + select(_e174, _e170, !((_e49.x >= 0f))));
    let _e181 = (_e49.y + select(_e174, _e170, !((_e49.y >= 0f))));
    let _e185 = (1f / length(vec3<f32>(_e180, _e181, _e165)));
    let _e186 = (_e185 * _e180);
    let _e187 = (_e185 * _e181);
    let _e188 = (_e165 * _e185);
    let _e192 = uniform_struct_0_0_.f8_.x;
    let _e196 = uniform_struct_0_0_.f8_.y;
    let _e200 = uniform_struct_0_0_.f8_.z;
    let _e201 = (_e192 - _e149);
    let _e202 = (_e196 - _e150);
    let _e203 = (_e200 - _e151);
    let _e207 = (1f / length(vec3<f32>(_e201, _e202, _e203)));
    let _e208 = (_e201 * _e207);
    let _e209 = (_e202 * _e207);
    let _e210 = (_e203 * _e207);
    let _e213 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e208, _e209, _e210));
    let _e215 = (_e213 > 0.000001f);
    let _e217 = select(0.000001f, _e213, _e215);
    let _e219 = ((_e157.x & 4095u) * 80u);
    let _e222 = storage_0_2_[_e219];
    let _e227 = storage_0_2_[(_e219 | 1u)];
    let _e252 = storage_0_2_[(_e219 | 8u)];
    let _e254 = (_e219 | 9u);
    let _e257 = storage_0_2_[_e254];
    let _e258 = bitcast<f32>(_e257);
    let _e259 = dpdx(_e186);
    let _e260 = dpdx(_e187);
    let _e261 = dpdx(_e188);
    let _e262 = dpdy(_e186);
    let _e263 = dpdy(_e187);
    let _e264 = dpdy(_e188);
    let _e275 = (((dot(vec3<f32>(_e259, _e260, _e261), vec3<f32>(_e259, _e260, _e261)) + dot(vec3<f32>(_e262, _e263, _e264), vec3<f32>(_e262, _e263, _e264))) * 0.15f) * 2f);
    let _e280 = (_e258 * _e258);
    let _e282 = ((_e280 * _e280) + select(0.2f, _e275, (_e275 < 0.2f)));
    let _e286 = select(_e282, 0f, (_e282 < 0f));
    let _e290 = select(_e286, 1f, (_e286 > 1f));
    let _e304 = storage_0_2_[(_e219 | 10u)];
    let _e309 = storage_0_2_[(_e219 | 11u)];
    let _e314 = storage_0_2_[(_e219 | 12u)];
    let _e319 = storage_0_2_[(_e219 | 13u)];
    let _e324 = storage_0_2_[(_e219 | 14u)];
    let _e329 = storage_0_2_[(_e219 + 16u)];
    let _e334 = storage_0_2_[(_e219 + 17u)];
    let _e349 = storage_0_2_[(_e219 + 20u)];
    let _e354 = storage_0_2_[(_e219 + 21u)];
    let _e359 = storage_0_2_[(_e219 + 22u)];
    let _e384 = storage_0_2_[(_e219 + 28u)];
    let _e389 = storage_0_2_[(_e219 + 29u)];
    let _e394 = storage_0_2_[(_e219 + 30u)];
    let _e399 = storage_0_2_[(_e219 + 31u)];
    let _e404 = storage_0_2_[(_e219 + 32u)];
    let _e409 = storage_0_2_[(_e219 + 33u)];
    let _e414 = storage_0_2_[(_e219 + 34u)];
    let _e419 = storage_0_2_[(_e219 + 36u)];
    let _e424 = storage_0_2_[(_e219 + 37u)];
    let _e429 = storage_0_2_[(_e219 + 40u)];
    let _e434 = storage_0_2_[(_e219 + 41u)];
    let _e439 = storage_0_2_[(_e219 + 44u)];
    let _e444 = storage_0_2_[(_e219 + 45u)];
    let _e449 = storage_0_2_[(_e219 + 46u)];
    let _e454 = storage_0_2_[(_e219 + 48u)];
    let _e459 = storage_0_2_[(_e219 + 49u)];
    let _e464 = storage_0_2_[(_e219 + 50u)];
    let _e469 = storage_0_2_[(_e219 + 51u)];
    let _e474 = storage_0_2_[(_e219 + 52u)];
    let _e479 = storage_0_2_[(_e219 + 53u)];
    let _e484 = storage_0_2_[(_e219 + 54u)];
    let _e489 = storage_0_2_[(_e219 + 56u)];
    let _e494 = storage_0_2_[(_e219 + 60u)];
    let _e499 = storage_0_2_[(_e219 + 61u)];
    let _e504 = storage_0_2_[(_e219 + 62u)];
    let _e509 = storage_0_2_[(_e219 + 64u)];
    let _e514 = storage_0_2_[(_e219 + 68u)];
    let _e519 = storage_0_2_[(_e219 + 69u)];
    let _e524 = storage_0_2_[(_e219 + 70u)];
    let _e529 = storage_0_2_[(_e219 + 72u)];
    let _e539 = storage_0_2_[(_e219 + 74u)];
    let _e546 = dpdx(_e186);
    let _e547 = dpdx(_e187);
    let _e548 = dpdx(_e188);
    let _e549 = dpdy(_e186);
    let _e550 = dpdy(_e187);
    let _e551 = dpdy(_e188);
    let _e562 = (((dot(vec3<f32>(_e546, _e547, _e548), vec3<f32>(_e546, _e547, _e548)) + dot(vec3<f32>(_e549, _e550, _e551), vec3<f32>(_e549, _e550, _e551))) * 0.15f) * 2f);
    let _e567 = (_e35.x * _e35.x);
    let _e569 = ((_e567 * _e567) + select(0.2f, _e562, (_e562 < 0.2f)));
    let _e573 = select(_e569, 0f, (_e569 < 0f));
    let _e577 = select(_e573, 1f, (_e573 > 1f));
    let _e583 = sqrt(sqrt(select(0f, _e577, (_e577 > 0f))));
    let _e606 = (cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(0f, 1f, 0f)).x + 0f);
    let _e608 = (cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(0f, 1f, 0f)).y + 0f);
    let _e610 = (cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
    let _e614 = (1f / length(vec3<f32>(_e606, _e608, _e610)));
    let _e615 = (_e606 * _e614);
    let _e616 = (_e608 * _e614);
    let _e617 = (_e610 * _e614);
    let _e633 = uniform_struct_0_0_.f0_.x;
    let _e637 = uniform_struct_0_0_.f1_.x;
    let _e641 = uniform_struct_0_0_.f2_.x;
    let _e645 = uniform_struct_0_0_.f3_.x;
    let _e655 = uniform_struct_0_0_.f0_.y;
    let _e659 = uniform_struct_0_0_.f1_.y;
    let _e663 = uniform_struct_0_0_.f2_.y;
    let _e667 = uniform_struct_0_0_.f3_.y;
    let _e677 = uniform_struct_0_0_.f0_.w;
    let _e681 = uniform_struct_0_0_.f1_.w;
    let _e685 = uniform_struct_0_0_.f2_.w;
    let _e689 = uniform_struct_0_0_.f3_.w;
    let _e695 = (_e689 + (((_e149 * _e677) + (_e150 * _e681)) + (_e151 * _e685)));
    let _e699 = select(0.5f, _e695, (_e695 > 0.5f));
    let _e740 = ((((min(u32(floor((((((_e667 + (((_e149 * _e655) + (_e150 * _e659)) + (_e151 * _e663))) / _e699) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e645 + (((_e149 * _e633) + (_e150 * _e637)) + (_e151 * _e641))) / _e699) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e699 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e743 = uniform_struct_0_19_.f2_;
    let _e746 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e21, 0f);
    let _e750 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e21, 0f);
    let _e752 = (_e746.x * _e750.x);
    let _e754 = bitcast<f32>(_e504);
    let _e758 = (_e217 * _e217);
    let _e762 = max((1f - _e758), 0f);
    let _e764 = (sqrt(_e762) / _e754);
    let _e775 = ((_e754 + -1f) / (_e754 + 1f));
    let _e777 = (_e775 * _e775);
    let _e781 = (((bitcast<f32>(_e499) * 1000f) * (_e754 * 12.566371f)) * sqrt(max((1f - (_e764 * _e764)), 0f)));
    let _e792 = (_e777 * 2f);
    let _e798 = (1f - (_e777 * _e777));
    let _e810 = clamp(bitcast<f32>(_e494), 0f, 1f);
    let _e815 = ((_e810 * ((((_e792 * cos((_e781 / 650f))) / _e798) + 1f) + -1f)) + 1f);
    let _e820 = ((_e810 * ((((_e792 * cos((_e781 / 550f))) / _e798) + 1f) + -1f)) + 1f);
    let _e825 = ((_e810 * ((((_e792 * cos((_e781 / 450f))) / _e798) + 1f) + -1f)) + 1f);
    let _e826 = bitcast<f32>(_e454);
    let _e827 = bitcast<f32>(_e489);
    let _e828 = bitcast<f32>(_e222);
    let _e829 = bitcast<f32>(_e252);
    let _e830 = bitcast<f32>(_e384);
    let _e835 = ((_e827 + -1f) / (_e827 + 1f));
    let _e838 = (_e25.x * _e828);
    let _e839 = (_e25.y * _e828);
    let _e840 = (_e25.z * _e828);
    let _e841 = bitcast<f32>(_e404);
    let _e842 = bitcast<f32>(_e409);
    let _e843 = bitcast<f32>(_e414);
    let _e846 = !((_e826 <= 0f));
    if _e846 {
        let _e852 = (1f - ((1f - (_e835 * _e835)) / (_e827 * _e827)));
        let _e854 = (1f - _e852);
        let _e855 = (_e840 * _e829);
        let _e868 = (_e839 * _e829);
        let _e881 = (_e838 * _e829);
        let _e895 = (_e826 * bitcast<f32>(_e469));
        _15_u002e_sroa_u002e_0_u002e_0_ = ((_e895 * ((_e854 / max((1f - ((_e881 + (_e35.y * ((((_e25.x - _e841) * _e830) + _e841) - _e881))) * _e852)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_5_u002e_0_ = ((_e895 * ((_e854 / max((1f - ((_e868 + (_e35.y * ((((_e25.y - _e842) * _e830) + _e842) - _e868))) * _e852)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_8_u002e_0_ = ((_e895 * ((_e854 / max((1f - ((_e855 + (_e35.y * ((((_e25.z - _e843) * _e830) + _e843) - _e855))) * _e852)), 0.000001f)) + -1f)) + 1f);
    } else {
        _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e921 = _15_u002e_sroa_u002e_0_u002e_0_;
    let _e923 = _15_u002e_sroa_u002e_5_u002e_0_;
    let _e925 = _15_u002e_sroa_u002e_8_u002e_0_;
    let _e928 = uniform_struct_0_1_.f5_;
    let _e931 = uniform_struct_0_1_.f2_;
    let _e934 = storage_0_22_[_e740];
    let _e940 = storage_0_22_[(_e740 | 1u)];
    let _e941 = (_e940 * _e743);
    if (_e25.w < 0.001f) {
        discard;
    }
    let _e944 = (_e941 + _e931);
    if (_e944 == 0u) {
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
        let _e976 = bitcast<f32>(_e227);
        let _e977 = bitcast<f32>(_e304);
        let _e983 = ((_e977 + -1f) / (_e977 + 1f));
        let _e984 = (_e983 * _e983);
        let _e985 = bitcast<f32>(_e314);
        let _e986 = bitcast<f32>(_e319);
        let _e987 = bitcast<f32>(_e324);
        let _e989 = (1f - bitcast<f32>(_e309));
        let _e994 = (2f / ((_e989 * _e989) + 1f));
        let _e998 = (_e208 - (_e186 * _e217));
        let _e999 = (_e209 - (_e187 * _e217));
        let _e1000 = (_e210 - (_e188 * _e217));
        let _e1002 = (1f - _e35.y);
        let _e1011 = bitcast<f32>(_e459);
        let _e1012 = (_e835 * _e835);
        let _e1015 = (_e1011 * _e1011);
        let _e1017 = (1f - bitcast<f32>(_e464));
        let _e1022 = (2f / ((_e1017 * _e1017) + 1f));
        let _e1026 = bitcast<f32>(_e429);
        let _e1030 = bitcast<f32>(_e434);
        let _e1031 = (_e1030 * _e1030);
        let _e1041 = bitcast<f32>(_e329);
        let _e1042 = bitcast<f32>(_e334);
        let _e1064 = select(0.999999f, (1f - _e213), _e215);
        let _e1075 = bitcast<f32>(_e389);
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
            let _e1114 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1116 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1118 = diff_acc_u002e_sroa_u002e_9_;
            let _e1120 = diff_acc_u002e_sroa_u002e_6_;
            let _e1122 = diff_acc_u002e_sroa_u002e_0_;
            let _e1124 = spec_acc_u002e_sroa_u002e_9_;
            let _e1126 = spec_acc_u002e_sroa_u002e_6_;
            let _e1128 = spec_acc_u002e_sroa_u002e_0_;
            let _e1130 = lo_u002e_sroa_u002e_9_;
            let _e1132 = lo_u002e_sroa_u002e_6_;
            let _e1134 = lo_u002e_sroa_u002e_0_;
            if (_e1116 < _e931) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1116;
            } else {
                let _e1140 = storage_0_21_[(((_e934 * _e743) - _e931) + _e1116)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1140;
            }
            let _e1143 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1145 = (_e1143 * 36u);
            let _e1148 = storage_0_20_[_e1145];
            let _e1149 = bitcast<f32>(_e1148);
            let _e1152 = storage_0_20_[_e1145];
            let _e1153 = bitcast<f32>(_e1152);
            let _e1155 = (_e1145 + 8u);
            let _e1158 = storage_0_20_[_e1155];
            let _e1160 = (_e1145 + 9u);
            let _e1163 = storage_0_20_[_e1160];
            let _e1165 = (_e1145 + 10u);
            let _e1168 = storage_0_20_[_e1165];
            if (_e1153 < 2.5f) {
                surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1158);
                surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1163);
                surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1168);
            } else {
                let _e1181 = storage_0_20_[(_e1145 | 1u)];
                let _e1182 = bitcast<f32>(_e1181);
                let _e1187 = storage_0_20_[(_e1145 | 2u)];
                let _e1188 = bitcast<f32>(_e1187);
                let _e1193 = storage_0_20_[(_e1145 | 3u)];
                let _e1194 = bitcast<f32>(_e1193);
                if (_e1153 < 4f) {
                    let _e1201 = storage_0_20_[(_e1145 + 4u)];
                    let _e1206 = storage_0_20_[(_e1145 + 5u)];
                    let _e1211 = storage_0_20_[(_e1145 + 6u)];
                    let _e1212 = bitcast<f32>(_e1201);
                    let _e1213 = bitcast<f32>(_e1206);
                    let _e1214 = bitcast<f32>(_e1211);
                    let _e1218 = (1f / length(vec3<f32>(_e1212, _e1213, _e1214)));
                    let _e1219 = (_e1218 * _e1212);
                    let _e1220 = (_e1218 * _e1213);
                    let _e1221 = (_e1218 * _e1214);
                    let _e1226 = storage_0_20_[(_e1145 + 17u)];
                    let _e1227 = bitcast<f32>(_e1226);
                    let _e1232 = storage_0_20_[(_e1145 + 18u)];
                    let _e1233 = bitcast<f32>(_e1232);
                    let _e1234 = bitcast<f32>(_e1158);
                    let _e1235 = bitcast<f32>(_e1163);
                    let _e1236 = bitcast<f32>(_e1168);
                    let _e1237 = (_e149 - _e1234);
                    let _e1238 = (_e150 - _e1235);
                    let _e1239 = (_e151 - _e1236);
                    let _e1243 = (1f / length(vec3<f32>(_e1182, _e1188, _e1194)));
                    let _e1244 = (_e1243 * _e1182);
                    let _e1245 = (_e1243 * _e1188);
                    let _e1246 = (_e1243 * _e1194);
                    let _e1251 = clamp(dot(vec3<f32>(_e1237, _e1238, _e1239), vec3<f32>(_e1219, _e1220, _e1221)), -(_e1227), _e1227);
                    let _e1256 = clamp(dot(vec3<f32>(_e1237, _e1238, _e1239), vec3<f32>(_e1244, _e1245, _e1246)), -(_e1233), _e1233);
                    surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1219 * _e1251) + (_e1244 * _e1256)) + _e1234);
                    surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1220 * _e1251) + (_e1245 * _e1256)) + _e1235);
                    surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1221 * _e1251) + (_e1246 * _e1256)) + _e1236);
                } else {
                    let _e1276 = storage_0_20_[(_e1145 + 17u)];
                    let _e1280 = (1f / length(vec3<f32>(_e1182, _e1188, _e1194)));
                    let _e1281 = (_e1280 * _e1182);
                    let _e1282 = (_e1280 * _e1188);
                    let _e1283 = (_e1280 * _e1194);
                    let _e1284 = bitcast<f32>(_e1158);
                    let _e1285 = bitcast<f32>(_e1163);
                    let _e1286 = bitcast<f32>(_e1168);
                    let _e1287 = (_e149 - _e1284);
                    let _e1288 = (_e150 - _e1285);
                    let _e1289 = (_e151 - _e1286);
                    let _e1292 = dot(vec3<f32>(_e1287, _e1288, _e1289), vec3<f32>(_e1281, _e1282, _e1283));
                    let _e1296 = (_e1287 - (_e1292 * _e1281));
                    let _e1297 = (_e1288 - (_e1292 * _e1282));
                    let _e1298 = (_e1289 - (_e1292 * _e1283));
                    let _e1300 = length(vec3<f32>(_e1296, _e1297, _e1298));
                    if (_e1300 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1276) / _e1300), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    }
                    let _e1311 = pull_u002e_sroa_u002e_0_u002e_0_2;
                    surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1296 * _e1311) + _e1284);
                    surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1297 * _e1311) + _e1285);
                    surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1298 * _e1311) + _e1286);
                }
            }
            let _e1322 = surface_u002e_sroa_u002e_0_u002e_0_;
            let _e1324 = surface_u002e_sroa_u002e_6_u002e_0_;
            let _e1326 = surface_u002e_sroa_u002e_9_u002e_0_;
            let _e1331 = length(vec3<f32>((_e1322 - _e149), (_e1324 - _e150), (_e1326 - _e151)));
            let _e1333 = (_e1149 < 0.5f);
            let _e1336 = select(1f, 0f, _e1333);
            let _e1338 = (_e1145 + 16u);
            let _e1341 = storage_0_20_[_e1338];
            let _e1342 = bitcast<f32>(_e1341);
            let _e1354 = storage_0_20_[(_e1145 + 12u)];
            let _e1359 = storage_0_20_[(_e1145 + 13u)];
            let _e1364 = storage_0_20_[(_e1145 + 14u)];
            let _e1369 = storage_0_20_[(_e1145 + 15u)];
            let _e1370 = bitcast<f32>(_e1369);
            let _e1373 = storage_0_20_[_e1155];
            let _e1376 = storage_0_20_[_e1160];
            let _e1379 = storage_0_20_[_e1165];
            let _e1381 = (_e149 - bitcast<f32>(_e1373));
            let _e1383 = (_e150 - bitcast<f32>(_e1376));
            let _e1385 = (_e151 - bitcast<f32>(_e1379));
            let _e1389 = (1f / length(vec3<f32>(_e1381, _e1383, _e1385)));
            let _e1394 = (_e1145 + 4u);
            let _e1397 = storage_0_20_[_e1394];
            let _e1399 = (_e1145 + 5u);
            let _e1402 = storage_0_20_[_e1399];
            let _e1404 = (_e1145 + 6u);
            let _e1407 = storage_0_20_[_e1404];
            let _e1408 = bitcast<f32>(_e1397);
            let _e1409 = bitcast<f32>(_e1402);
            let _e1410 = bitcast<f32>(_e1407);
            let _e1414 = (1f / length(vec3<f32>(_e1408, _e1409, _e1410)));
            let _e1425 = select(1f, 0f, (_e1149 < 1.5f));
            let _e1431 = (_e1145 + 18u);
            let _e1434 = storage_0_20_[_e1431];
            let _e1437 = (_e1145 + 17u);
            let _e1440 = storage_0_20_[_e1437];
            let _e1444 = mix(1f, smoothstep(bitcast<f32>(_e1434), bitcast<f32>(_e1440), dot(vec3<f32>((_e1414 * _e1408), (_e1414 * _e1409), (_e1414 * _e1410)), vec3<f32>((_e1381 * _e1389), (_e1383 * _e1389), (_e1385 * _e1389)))), select(0f, _e1425, (_e1149 < 2.5f)));
            let _e1445 = (_e1331 * _e1331);
            let _e1460 = (mix(1f, (1f - smoothstep((_e1342 * 0.99f), _e1342, _e1331)), _e1336) * mix(1f, (1f / select(_e1445, 0.000001f, (_e1445 < 0.000001f))), _e1336));
            let _e1464 = (_e1444 * ((bitcast<f32>(_e1354) * _e1370) * _e1460));
            let _e1465 = (_e1444 * ((bitcast<f32>(_e1359) * _e1370) * _e1460));
            let _e1466 = (_e1444 * ((bitcast<f32>(_e1364) * _e1370) * _e1460));
            let _e1470 = select((1f - _e1425), 0f, _e1333);
            if (((1f - _e1336) * select(1f, 0f, (_e1342 < 0.5f))) > 0.5f) {
                let _e1485 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1490 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1495 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1498 = dot(vec3<f32>((_e149 - _e192), (_e150 - _e196), (_e151 - _e200)), vec3<f32>(_e1485, _e1490, _e1495));
                let _e1503 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1508 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1513 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1518 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1522 = uniform_struct_0_1_.f6_.f3_;
                let _e1526 = select(1f, 0f, (_e1498 < _e1508));
                let _e1530 = select(1f, 0f, (_e1498 < _e1513));
                let _e1534 = select(1f, 0f, (_e1498 < _e1518));
                let _e1537 = u32(((_e1526 + _e1530) + _e1534));
                let _e1540 = mix(mix(mix(_e1508, _e1513, _e1526), _e1518, _e1530), _e1522, _e1534);
                let _e1550 = uniform_struct_0_1_.f6_.f0_[_e1537].f0_.x;
                let _e1557 = uniform_struct_0_1_.f6_.f0_[_e1537].f1_.x;
                let _e1564 = uniform_struct_0_1_.f6_.f0_[_e1537].f2_.x;
                let _e1571 = uniform_struct_0_1_.f6_.f0_[_e1537].f3_.x;
                let _e1584 = uniform_struct_0_1_.f6_.f0_[_e1537].f0_.y;
                let _e1591 = uniform_struct_0_1_.f6_.f0_[_e1537].f1_.y;
                let _e1598 = uniform_struct_0_1_.f6_.f0_[_e1537].f2_.y;
                let _e1605 = uniform_struct_0_1_.f6_.f0_[_e1537].f3_.y;
                let _e1618 = uniform_struct_0_1_.f6_.f0_[_e1537].f0_.z;
                let _e1625 = uniform_struct_0_1_.f6_.f0_[_e1537].f1_.z;
                let _e1632 = uniform_struct_0_1_.f6_.f0_[_e1537].f2_.z;
                let _e1639 = uniform_struct_0_1_.f6_.f0_[_e1537].f3_.z;
                let _e1652 = uniform_struct_0_1_.f6_.f0_[_e1537].f0_.w;
                let _e1659 = uniform_struct_0_1_.f6_.f0_[_e1537].f1_.w;
                let _e1666 = uniform_struct_0_1_.f6_.f0_[_e1537].f2_.w;
                let _e1673 = uniform_struct_0_1_.f6_.f0_[_e1537].f3_.w;
                let _e1679 = (_e1673 + (((_e149 * _e1652) + (_e150 * _e1659)) + (_e151 * _e1666)));
                let _e1696 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1571 + (((_e149 * _e1550) + (_e150 * _e1557)) + (_e151 * _e1564))) / _e1679) * 0.5f) + 0.5f), (0.5f - (((_e1605 + (((_e149 * _e1584) + (_e150 * _e1591)) + (_e151 * _e1598))) / _e1679) * 0.5f))), _e1537, (((_e1639 + (((_e149 * _e1618) + (_e150 * _e1625)) + (_e151 * _e1632))) / _e1679) + -0.001f));
                if (_e1537 < 3u) {
                    let _e1701 = ((_e1540 - mix(mix(mix(_e1503, _e1508, _e1526), _e1513, _e1530), _e1518, _e1534)) * 0.08f);
                    let _e1707 = ((_e1540 - _e1498) / select(_e1701, 0.000001f, (_e1701 < 0.000001f)));
                    let _e1711 = select(_e1707, 0f, (_e1707 < 0f));
                    let _e1717 = (_e1537 + 1u);
                    let _e1724 = uniform_struct_0_1_.f6_.f0_[_e1717].f0_.x;
                    let _e1731 = uniform_struct_0_1_.f6_.f0_[_e1717].f1_.x;
                    let _e1738 = uniform_struct_0_1_.f6_.f0_[_e1717].f2_.x;
                    let _e1745 = uniform_struct_0_1_.f6_.f0_[_e1717].f3_.x;
                    let _e1758 = uniform_struct_0_1_.f6_.f0_[_e1717].f0_.y;
                    let _e1765 = uniform_struct_0_1_.f6_.f0_[_e1717].f1_.y;
                    let _e1772 = uniform_struct_0_1_.f6_.f0_[_e1717].f2_.y;
                    let _e1779 = uniform_struct_0_1_.f6_.f0_[_e1717].f3_.y;
                    let _e1792 = uniform_struct_0_1_.f6_.f0_[_e1717].f0_.z;
                    let _e1799 = uniform_struct_0_1_.f6_.f0_[_e1717].f1_.z;
                    let _e1806 = uniform_struct_0_1_.f6_.f0_[_e1717].f2_.z;
                    let _e1813 = uniform_struct_0_1_.f6_.f0_[_e1717].f3_.z;
                    let _e1826 = uniform_struct_0_1_.f6_.f0_[_e1717].f0_.w;
                    let _e1833 = uniform_struct_0_1_.f6_.f0_[_e1717].f1_.w;
                    let _e1840 = uniform_struct_0_1_.f6_.f0_[_e1717].f2_.w;
                    let _e1847 = uniform_struct_0_1_.f6_.f0_[_e1717].f3_.w;
                    let _e1853 = (_e1847 + (((_e149 * _e1826) + (_e150 * _e1833)) + (_e151 * _e1840)));
                    let _e1870 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1745 + (((_e149 * _e1724) + (_e150 * _e1731)) + (_e151 * _e1738))) / _e1853) * 0.5f) + 0.5f), (0.5f - (((_e1779 + (((_e149 * _e1758) + (_e150 * _e1765)) + (_e151 * _e1772))) / _e1853) * 0.5f))), _e1717, (((_e1813 + (((_e149 * _e1792) + (_e150 * _e1799)) + (_e151 * _e1806))) / _e1853) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1870, _e1696, select(_e1711, 1f, (_e1711 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1696;
                }
                let _e1875 = vis_u002e_sroa_u002e_0_u002e_0_;
                _33_u002e_sroa_u002e_0_u002e_0_ = (_e1464 * _e1875);
                _33_u002e_sroa_u002e_10_u002e_0_ = (_e1465 * _e1875);
                _33_u002e_sroa_u002e_18_u002e_0_ = (_e1466 * _e1875);
            } else {
                _33_u002e_sroa_u002e_0_u002e_0_ = _e1464;
                _33_u002e_sroa_u002e_10_u002e_0_ = _e1465;
                _33_u002e_sroa_u002e_18_u002e_0_ = _e1466;
            }
            let _e1886 = _33_u002e_sroa_u002e_0_u002e_0_;
            let _e1888 = _33_u002e_sroa_u002e_10_u002e_0_;
            let _e1890 = _33_u002e_sroa_u002e_18_u002e_0_;
            let _e1892 = (_e1145 + 19u);
            let _e1895 = storage_0_20_[_e1892];
            if !((bitcast<f32>(_e1895) >= 0f)) {
                _33_u002e_sroa_u002e_0_u002e_2_ = _e1886;
                _33_u002e_sroa_u002e_10_u002e_2_ = _e1888;
                _33_u002e_sroa_u002e_18_u002e_2_ = _e1890;
            } else {
                if !((_e1470 <= 0.5f)) {
                    _33_u002e_sroa_u002e_0_u002e_1_ = _e1886;
                    _33_u002e_sroa_u002e_10_u002e_1_ = _e1888;
                    _33_u002e_sroa_u002e_18_u002e_1_ = _e1890;
                } else {
                    let _e1913 = storage_0_20_[(_e1145 + 20u)];
                    let _e1919 = storage_0_20_[(_e1145 + 24u)];
                    let _e1925 = storage_0_20_[(_e1145 + 28u)];
                    let _e1931 = storage_0_20_[(_e1145 + 32u)];
                    let _e1943 = storage_0_20_[(_e1145 + 21u)];
                    let _e1949 = storage_0_20_[(_e1145 + 25u)];
                    let _e1955 = storage_0_20_[(_e1145 + 29u)];
                    let _e1961 = storage_0_20_[(_e1145 + 33u)];
                    let _e1973 = storage_0_20_[(_e1145 + 22u)];
                    let _e1979 = storage_0_20_[(_e1145 + 26u)];
                    let _e1985 = storage_0_20_[(_e1145 + 30u)];
                    let _e1991 = storage_0_20_[(_e1145 + 34u)];
                    let _e2003 = storage_0_20_[(_e1145 + 23u)];
                    let _e2009 = storage_0_20_[(_e1145 + 27u)];
                    let _e2015 = storage_0_20_[(_e1145 + 31u)];
                    let _e2021 = storage_0_20_[(_e1145 + 35u)];
                    let _e2028 = ((((_e149 * bitcast<f32>(_e2003)) + (_e150 * bitcast<f32>(_e2009))) + (_e151 * bitcast<f32>(_e2015))) + bitcast<f32>(_e2021));
                    let _e2033 = (((((((_e149 * bitcast<f32>(_e1913)) + (_e150 * bitcast<f32>(_e1919))) + (_e151 * bitcast<f32>(_e1925))) + bitcast<f32>(_e1931)) / _e2028) * 0.5f) + 0.5f);
                    let _e2038 = (0.5f - ((((((_e149 * bitcast<f32>(_e1943)) + (_e150 * bitcast<f32>(_e1949))) + (_e151 * bitcast<f32>(_e1955))) + bitcast<f32>(_e1961)) / _e2028) * 0.5f));
                    let _e2043 = storage_0_20_[(_e1145 | 3u)];
                    let _e2044 = bitcast<f32>(_e2043);
                    let _e2047 = storage_0_20_[_e1892];
                    if (_e2044 > 0f) {
                        let _e2056 = storage_0_20_[(_e1145 | 1u)];
                        let _e2062 = storage_0_20_[(_e1145 | 2u)];
                        let _e2066 = storage_0_20_[_e1892];
                        let _e2071 = (((bitcast<f32>(_e2066) - _e2044) * 0.25f) / _e2044);
                        let _e2073 = (1f - _e2071);
                        let _e2075 = select(_e2033, _e2071, (_e2033 < _e2071));
                        let _e2079 = select(_e2038, _e2071, (_e2038 < _e2071));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2079, _e2073, (_e2079 > _e2073)) * _e2044) + bitcast<f32>(_e2062));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2075, _e2073, (_e2075 > _e2073)) * _e2044) + bitcast<f32>(_e2056));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2047));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e2038;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e2033;
                    }
                    let _e2094 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e2096 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e2098 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e2105 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2098, _e2096), _e2094, ((((((_e149 * bitcast<f32>(_e1973)) + (_e150 * bitcast<f32>(_e1979))) + (_e151 * bitcast<f32>(_e1985))) + bitcast<f32>(_e1991)) / _e2028) + -0.001f));
                    _33_u002e_sroa_u002e_0_u002e_1_ = (_e1886 * _e2105);
                    _33_u002e_sroa_u002e_10_u002e_1_ = (_e1888 * _e2105);
                    _33_u002e_sroa_u002e_18_u002e_1_ = (_e1890 * _e2105);
                }
                let _e2113 = _33_u002e_sroa_u002e_0_u002e_1_;
                let _e2115 = _33_u002e_sroa_u002e_10_u002e_1_;
                let _e2117 = _33_u002e_sroa_u002e_18_u002e_1_;
                if (_e1470 > 0.5f) {
                    let _e2122 = storage_0_20_[_e1155];
                    let _e2125 = storage_0_20_[_e1160];
                    let _e2128 = storage_0_20_[_e1165];
                    let _e2130 = (_e149 - bitcast<f32>(_e2122));
                    let _e2132 = (_e150 - bitcast<f32>(_e2125));
                    let _e2134 = (_e151 - bitcast<f32>(_e2128));
                    let _e2135 = abs(_e2130);
                    let _e2136 = abs(_e2132);
                    let _e2138 = select(_e2135, _e2136, (_e2136 > _e2135));
                    let _e2139 = abs(_e2134);
                    let _e2144 = storage_0_20_[_e1338];
                    let _e2150 = select(bitcast<f32>(_e2144), 1f, (bitcast<f32>(_e2144) < 1f));
                    let _e2152 = (_e2150 + -0.1f);
                    let _e2160 = (((_e2150 / _e2152) - ((_e2150 * 0.1f) / (select(_e2138, _e2139, (_e2139 > _e2138)) * _e2152))) + -0.001f);
                    let _e2165 = storage_0_20_[(_e1145 | 3u)];
                    let _e2166 = bitcast<f32>(_e2165);
                    if (_e2166 > 0f) {
                        let _e2169 = abs(_e2130);
                        let _e2170 = abs(_e2132);
                        let _e2171 = abs(_e2134);
                        let _e2173 = select(_e2170, _e2171, (_e2171 > _e2170));
                        let _e2175 = select(_e2169, _e2173, (_e2173 > _e2169));
                        let _e2176 = -(_e2134);
                        let _e2177 = -(_e2132);
                        if ((_e2169 >= _e2170) & (_e2169 >= _e2171)) {
                            if (_e2130 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2177;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2134;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2177;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2176;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e2170 >= _e2171)) {
                                if (_e2134 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2177;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2130);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2177;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2130;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e2132 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2176;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2130;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2134;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2130;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2215 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2217 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2219 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2224 = (((_e2217 / _e2175) * 0.5f) + 0.5f);
                        let _e2229 = (((_e2215 / _e2175) * 0.5f) + 0.5f);
                        let _e2234 = storage_0_20_[(_e1145 | 1u)];
                        let _e2240 = storage_0_20_[(_e1145 | 2u)];
                        let _e2244 = storage_0_20_[_e1892];
                        let _e2245 = bitcast<f32>(_e2244);
                        let _e2249 = (((_e2245 - _e2166) * 0.25f) / _e2166);
                        let _e2251 = (1f - _e2249);
                        let _e2253 = select(_e2224, _e2249, (_e2224 < _e2249));
                        let _e2257 = select(_e2229, _e2249, (_e2229 < _e2249));
                        let _e2270 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2219 * _e2245) + bitcast<f32>(_e2234)) + (select(_e2253, _e2251, (_e2253 > _e2251)) * _e2166)), ((select(_e2257, _e2251, (_e2257 > _e2251)) * _e2166) + bitcast<f32>(_e2240))), 0u, _e2160);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2270;
                    } else {
                        let _e2274 = storage_0_20_[_e1892];
                        let _e2280 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2130, _e2132, _e2134), u32(bitcast<f32>(_e2274)), _e2160);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2280;
                    }
                    let _e2283 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    _33_u002e_sroa_u002e_0_u002e_2_ = (_e2113 * _e2283);
                    _33_u002e_sroa_u002e_10_u002e_2_ = (_e2115 * _e2283);
                    _33_u002e_sroa_u002e_18_u002e_2_ = (_e2117 * _e2283);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2113;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2115;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2117;
                }
            }
            let _e2294 = _33_u002e_sroa_u002e_0_u002e_2_;
            let _e2296 = _33_u002e_sroa_u002e_10_u002e_2_;
            let _e2298 = _33_u002e_sroa_u002e_18_u002e_2_;
            let _e2303 = storage_0_20_[(_e1145 + 7u)];
            let _e2304 = bitcast<f32>(_e2303);
            if (_e2304 < 0.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
            } else {
                let _e2311 = storage_0_20_[_e1145];
                let _e2312 = bitcast<f32>(_e2311);
                if ((_e2312 < 0.5f) | !((_e2312 < 2.5f))) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2323 = storage_0_20_[_e1394];
                    let _e2326 = storage_0_20_[_e1399];
                    let _e2329 = storage_0_20_[_e1404];
                    let _e2330 = bitcast<f32>(_e2323);
                    let _e2331 = bitcast<f32>(_e2326);
                    let _e2332 = bitcast<f32>(_e2329);
                    let _e2336 = (1f / length(vec3<f32>(_e2330, _e2331, _e2332)));
                    let _e2337 = (_e2336 * _e2330);
                    let _e2338 = (_e2336 * _e2331);
                    let _e2339 = (_e2336 * _e2332);
                    let _e2342 = storage_0_20_[_e1155];
                    let _e2345 = storage_0_20_[_e1160];
                    let _e2348 = storage_0_20_[_e1165];
                    let _e2350 = (_e149 - bitcast<f32>(_e2342));
                    let _e2352 = (_e150 - bitcast<f32>(_e2345));
                    let _e2354 = (_e151 - bitcast<f32>(_e2348));
                    let _e2356 = length(vec3<f32>(_e2350, _e2352, _e2354));
                    let _e2362 = (1f / select(_e2356, 0.000001f, (_e2356 < 0.000001f)));
                    let _e2363 = (_e2350 * _e2362);
                    let _e2364 = (_e2352 * _e2362);
                    let _e2365 = (_e2354 * _e2362);
                    let _e2371 = select(1f, 0f, (abs(_e2338) < 0.99f));
                    let _e2374 = mix(0f, 1f, _e2371);
                    let _e2377 = mix(1f, 0f, _e2371);
                    let _e2380 = mix(0f, 0f, _e2371);
                    let _e2396 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2374, _e2377, _e2380), vec3<f32>(_e2337, _e2338, _e2339)).x, cross(vec3<f32>(_e2374, _e2377, _e2380), vec3<f32>(_e2337, _e2338, _e2339)).y, cross(vec3<f32>(_e2374, _e2377, _e2380), vec3<f32>(_e2337, _e2338, _e2339)).z)));
                    let _e2397 = (cross(vec3<f32>(_e2374, _e2377, _e2380), vec3<f32>(_e2337, _e2338, _e2339)).x * _e2396);
                    let _e2398 = (cross(vec3<f32>(_e2374, _e2377, _e2380), vec3<f32>(_e2337, _e2338, _e2339)).y * _e2396);
                    let _e2399 = (cross(vec3<f32>(_e2374, _e2377, _e2380), vec3<f32>(_e2337, _e2338, _e2339)).z * _e2396);
                    let _e2429 = (atan2(dot(vec3<f32>(_e2363, _e2364, _e2365), vec3<f32>(cross(vec3<f32>(_e2337, _e2338, _e2339), vec3<f32>(_e2397, _e2398, _e2399)).x, cross(vec3<f32>(_e2337, _e2338, _e2339), vec3<f32>(_e2397, _e2398, _e2399)).y, cross(vec3<f32>(_e2337, _e2338, _e2339), vec3<f32>(_e2397, _e2398, _e2399)).z)), dot(vec3<f32>(_e2363, _e2364, _e2365), vec3<f32>(_e2397, _e2398, _e2399))) * 57.295776f);
                    let _e2435 = u32(_e2304);
                    let _e2469 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2429, (_e2429 + 360f), (_e2429 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2435 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2337, _e2338, _e2339), vec3<f32>(_e2363, _e2364, _e2365)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2435 << 4u) & 4294967168u)))), 0i);
                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e2469.x;
                }
            }
            let _e2473 = _0_u002e_sroa_u002e_0_u002e_0_4;
            let _e2474 = (_e2294 * _e2473);
            let _e2475 = (_e2296 * _e2473);
            let _e2476 = (_e2298 * _e2473);
            if (_e928 == 6u) {
                let _e2479 = storage_0_20_[_e1145];
                let _e2480 = bitcast<f32>(_e2479);
                let _e2483 = storage_0_20_[_e1338];
                let _e2487 = storage_0_20_[_e1892];
                let _e2492 = select(1f, 0f, (_e2480 < 0.5f));
                if (((1f - _e2492) * select(1f, 0f, (bitcast<f32>(_e2483) < 0.5f))) > 0.5f) {
                    let _e2509 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2514 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2519 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2522 = dot(vec3<f32>((_e149 - _e192), (_e150 - _e196), (_e151 - _e200)), vec3<f32>(_e2509, _e2514, _e2519));
                    let _e2527 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2532 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2537 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2542 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2546 = uniform_struct_0_1_.f6_.f3_;
                    let _e2550 = select(1f, 0f, (_e2522 < _e2532));
                    let _e2554 = select(1f, 0f, (_e2522 < _e2537));
                    let _e2558 = select(1f, 0f, (_e2522 < _e2542));
                    let _e2561 = u32(((_e2550 + _e2554) + _e2558));
                    let _e2564 = mix(mix(mix(_e2532, _e2537, _e2550), _e2542, _e2554), _e2546, _e2558);
                    let _e2574 = uniform_struct_0_1_.f6_.f0_[_e2561].f0_.x;
                    let _e2581 = uniform_struct_0_1_.f6_.f0_[_e2561].f1_.x;
                    let _e2588 = uniform_struct_0_1_.f6_.f0_[_e2561].f2_.x;
                    let _e2595 = uniform_struct_0_1_.f6_.f0_[_e2561].f3_.x;
                    let _e2608 = uniform_struct_0_1_.f6_.f0_[_e2561].f0_.y;
                    let _e2615 = uniform_struct_0_1_.f6_.f0_[_e2561].f1_.y;
                    let _e2622 = uniform_struct_0_1_.f6_.f0_[_e2561].f2_.y;
                    let _e2629 = uniform_struct_0_1_.f6_.f0_[_e2561].f3_.y;
                    let _e2642 = uniform_struct_0_1_.f6_.f0_[_e2561].f0_.z;
                    let _e2649 = uniform_struct_0_1_.f6_.f0_[_e2561].f1_.z;
                    let _e2656 = uniform_struct_0_1_.f6_.f0_[_e2561].f2_.z;
                    let _e2663 = uniform_struct_0_1_.f6_.f0_[_e2561].f3_.z;
                    let _e2676 = uniform_struct_0_1_.f6_.f0_[_e2561].f0_.w;
                    let _e2683 = uniform_struct_0_1_.f6_.f0_[_e2561].f1_.w;
                    let _e2690 = uniform_struct_0_1_.f6_.f0_[_e2561].f2_.w;
                    let _e2697 = uniform_struct_0_1_.f6_.f0_[_e2561].f3_.w;
                    let _e2703 = (_e2697 + (((_e149 * _e2676) + (_e150 * _e2683)) + (_e151 * _e2690)));
                    let _e2720 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2595 + (((_e149 * _e2574) + (_e150 * _e2581)) + (_e151 * _e2588))) / _e2703) * 0.5f) + 0.5f), (0.5f - (((_e2629 + (((_e149 * _e2608) + (_e150 * _e2615)) + (_e151 * _e2622))) / _e2703) * 0.5f))), _e2561, (((_e2663 + (((_e149 * _e2642) + (_e150 * _e2649)) + (_e151 * _e2656))) / _e2703) + -0.001f));
                    if (_e2561 < 3u) {
                        let _e2725 = ((_e2564 - mix(mix(mix(_e2527, _e2532, _e2550), _e2537, _e2554), _e2542, _e2558)) * 0.08f);
                        let _e2731 = ((_e2564 - _e2522) / select(_e2725, 0.000001f, (_e2725 < 0.000001f)));
                        let _e2735 = select(_e2731, 0f, (_e2731 < 0f));
                        let _e2741 = (_e2561 + 1u);
                        let _e2748 = uniform_struct_0_1_.f6_.f0_[_e2741].f0_.x;
                        let _e2755 = uniform_struct_0_1_.f6_.f0_[_e2741].f1_.x;
                        let _e2762 = uniform_struct_0_1_.f6_.f0_[_e2741].f2_.x;
                        let _e2769 = uniform_struct_0_1_.f6_.f0_[_e2741].f3_.x;
                        let _e2782 = uniform_struct_0_1_.f6_.f0_[_e2741].f0_.y;
                        let _e2789 = uniform_struct_0_1_.f6_.f0_[_e2741].f1_.y;
                        let _e2796 = uniform_struct_0_1_.f6_.f0_[_e2741].f2_.y;
                        let _e2803 = uniform_struct_0_1_.f6_.f0_[_e2741].f3_.y;
                        let _e2816 = uniform_struct_0_1_.f6_.f0_[_e2741].f0_.z;
                        let _e2823 = uniform_struct_0_1_.f6_.f0_[_e2741].f1_.z;
                        let _e2830 = uniform_struct_0_1_.f6_.f0_[_e2741].f2_.z;
                        let _e2837 = uniform_struct_0_1_.f6_.f0_[_e2741].f3_.z;
                        let _e2850 = uniform_struct_0_1_.f6_.f0_[_e2741].f0_.w;
                        let _e2857 = uniform_struct_0_1_.f6_.f0_[_e2741].f1_.w;
                        let _e2864 = uniform_struct_0_1_.f6_.f0_[_e2741].f2_.w;
                        let _e2871 = uniform_struct_0_1_.f6_.f0_[_e2741].f3_.w;
                        let _e2877 = (_e2871 + (((_e149 * _e2850) + (_e150 * _e2857)) + (_e151 * _e2864)));
                        let _e2894 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2769 + (((_e149 * _e2748) + (_e150 * _e2755)) + (_e151 * _e2762))) / _e2877) * 0.5f) + 0.5f), (0.5f - (((_e2803 + (((_e149 * _e2782) + (_e150 * _e2789)) + (_e151 * _e2796))) / _e2877) * 0.5f))), _e2741, (((_e2837 + (((_e149 * _e2816) + (_e150 * _e2823)) + (_e151 * _e2830))) / _e2877) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e2894, _e2720, select(_e2735, 1f, (_e2735 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = _e2720;
                    }
                } else {
                    if (bitcast<f32>(_e2487) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                    } else {
                        if ((_e2480 < 1.5f) & (_e2492 > 0.5f)) {
                            let _e2908 = storage_0_20_[_e1155];
                            let _e2911 = storage_0_20_[_e1160];
                            let _e2914 = storage_0_20_[_e1165];
                            let _e2916 = (_e149 - bitcast<f32>(_e2908));
                            let _e2918 = (_e150 - bitcast<f32>(_e2911));
                            let _e2920 = (_e151 - bitcast<f32>(_e2914));
                            let _e2921 = abs(_e2916);
                            let _e2922 = abs(_e2918);
                            let _e2924 = select(_e2921, _e2922, (_e2922 > _e2921));
                            let _e2925 = abs(_e2920);
                            let _e2930 = storage_0_20_[_e1338];
                            let _e2936 = select(bitcast<f32>(_e2930), 1f, (bitcast<f32>(_e2930) < 1f));
                            let _e2938 = (_e2936 + -0.1f);
                            let _e2946 = (((_e2936 / _e2938) - ((_e2936 * 0.1f) / (select(_e2924, _e2925, (_e2925 > _e2924)) * _e2938))) + -0.001f);
                            let _e2951 = storage_0_20_[(_e1145 | 3u)];
                            let _e2952 = bitcast<f32>(_e2951);
                            if (_e2952 > 0f) {
                                let _e2955 = abs(_e2916);
                                let _e2956 = abs(_e2918);
                                let _e2957 = abs(_e2920);
                                let _e2959 = select(_e2956, _e2957, (_e2957 > _e2956));
                                let _e2961 = select(_e2955, _e2959, (_e2959 > _e2955));
                                let _e2962 = -(_e2920);
                                let _e2963 = -(_e2918);
                                if ((_e2955 >= _e2956) & (_e2955 >= _e2957)) {
                                    if (_e2916 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2963;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2920;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2963;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2962;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2956 >= _e2957)) {
                                        if (_e2920 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2963;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2916);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2963;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2916;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2918 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2962;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2916;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2920;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2916;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e3001 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3003 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3005 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3010 = (((_e3003 / _e2961) * 0.5f) + 0.5f);
                                let _e3015 = (((_e3001 / _e2961) * 0.5f) + 0.5f);
                                let _e3020 = storage_0_20_[(_e1145 | 1u)];
                                let _e3026 = storage_0_20_[(_e1145 | 2u)];
                                let _e3030 = storage_0_20_[_e1892];
                                let _e3031 = bitcast<f32>(_e3030);
                                let _e3035 = (((_e3031 - _e2952) * 0.25f) / _e2952);
                                let _e3037 = (1f - _e3035);
                                let _e3039 = select(_e3010, _e3035, (_e3010 < _e3035));
                                let _e3043 = select(_e3015, _e3035, (_e3015 < _e3035));
                                let _e3056 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3005 * _e3031) + bitcast<f32>(_e3020)) + (select(_e3039, _e3037, (_e3039 > _e3037)) * _e2952)), ((select(_e3043, _e3037, (_e3043 > _e3037)) * _e2952) + bitcast<f32>(_e3026))), 0u, _e2946);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3056;
                            } else {
                                let _e3060 = storage_0_20_[_e1892];
                                let _e3066 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2916, _e2918, _e2920), u32(bitcast<f32>(_e3060)), _e2946);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3066;
                            }
                        } else {
                            let _e3072 = storage_0_20_[(_e1145 + 20u)];
                            let _e3078 = storage_0_20_[(_e1145 + 24u)];
                            let _e3084 = storage_0_20_[(_e1145 + 28u)];
                            let _e3090 = storage_0_20_[(_e1145 + 32u)];
                            let _e3102 = storage_0_20_[(_e1145 + 21u)];
                            let _e3108 = storage_0_20_[(_e1145 + 25u)];
                            let _e3114 = storage_0_20_[(_e1145 + 29u)];
                            let _e3120 = storage_0_20_[(_e1145 + 33u)];
                            let _e3132 = storage_0_20_[(_e1145 + 22u)];
                            let _e3138 = storage_0_20_[(_e1145 + 26u)];
                            let _e3144 = storage_0_20_[(_e1145 + 30u)];
                            let _e3150 = storage_0_20_[(_e1145 + 34u)];
                            let _e3162 = storage_0_20_[(_e1145 + 23u)];
                            let _e3168 = storage_0_20_[(_e1145 + 27u)];
                            let _e3174 = storage_0_20_[(_e1145 + 31u)];
                            let _e3180 = storage_0_20_[(_e1145 + 35u)];
                            let _e3187 = ((((_e149 * bitcast<f32>(_e3162)) + (_e150 * bitcast<f32>(_e3168))) + (_e151 * bitcast<f32>(_e3174))) + bitcast<f32>(_e3180));
                            let _e3192 = (((((((_e149 * bitcast<f32>(_e3072)) + (_e150 * bitcast<f32>(_e3078))) + (_e151 * bitcast<f32>(_e3084))) + bitcast<f32>(_e3090)) / _e3187) * 0.5f) + 0.5f);
                            let _e3197 = (0.5f - ((((((_e149 * bitcast<f32>(_e3102)) + (_e150 * bitcast<f32>(_e3108))) + (_e151 * bitcast<f32>(_e3114))) + bitcast<f32>(_e3120)) / _e3187) * 0.5f));
                            let _e3202 = storage_0_20_[(_e1145 | 3u)];
                            let _e3203 = bitcast<f32>(_e3202);
                            let _e3206 = storage_0_20_[_e1892];
                            if (_e3203 > 0f) {
                                let _e3215 = storage_0_20_[(_e1145 | 1u)];
                                let _e3221 = storage_0_20_[(_e1145 | 2u)];
                                let _e3225 = storage_0_20_[_e1892];
                                let _e3230 = (((bitcast<f32>(_e3225) - _e3203) * 0.25f) / _e3203);
                                let _e3232 = (1f - _e3230);
                                let _e3234 = select(_e3192, _e3230, (_e3192 < _e3230));
                                let _e3238 = select(_e3197, _e3230, (_e3197 < _e3230));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3238, _e3232, (_e3238 > _e3232)) * _e3203) + bitcast<f32>(_e3221));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3234, _e3232, (_e3234 > _e3232)) * _e3203) + bitcast<f32>(_e3215));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3206));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e3197;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e3192;
                            }
                            let _e3253 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3255 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3257 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3264 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3257, _e3255), _e3253, ((((((_e149 * bitcast<f32>(_e3132)) + (_e150 * bitcast<f32>(_e3138))) + (_e151 * bitcast<f32>(_e3144))) + bitcast<f32>(_e3150)) / _e3187) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e3264;
                        }
                    }
                }
                let _e3267 = _0_u002e_sroa_u002e_0_u002e_0_5;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3267, _e1114, (_e1114 < _e3267));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1114;
            }
            let _e3273 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3273;
            let _e3277 = storage_0_20_[_e1145];
            let _e3278 = bitcast<f32>(_e3277);
            let _e3281 = storage_0_20_[_e1145];
            let _e3282 = bitcast<f32>(_e3281);
            let _e3285 = storage_0_20_[_e1155];
            let _e3288 = storage_0_20_[_e1160];
            let _e3291 = storage_0_20_[_e1165];
            if (_e3282 < 2.5f) {
                _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3285);
                _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3288);
                _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3291);
            } else {
                let _e3304 = storage_0_20_[(_e1145 | 1u)];
                let _e3305 = bitcast<f32>(_e3304);
                let _e3310 = storage_0_20_[(_e1145 | 2u)];
                let _e3311 = bitcast<f32>(_e3310);
                let _e3316 = storage_0_20_[(_e1145 | 3u)];
                let _e3317 = bitcast<f32>(_e3316);
                if (_e3282 < 4f) {
                    let _e3322 = storage_0_20_[_e1394];
                    let _e3325 = storage_0_20_[_e1399];
                    let _e3328 = storage_0_20_[_e1404];
                    let _e3329 = bitcast<f32>(_e3322);
                    let _e3330 = bitcast<f32>(_e3325);
                    let _e3331 = bitcast<f32>(_e3328);
                    let _e3335 = (1f / length(vec3<f32>(_e3329, _e3330, _e3331)));
                    let _e3336 = (_e3335 * _e3329);
                    let _e3337 = (_e3335 * _e3330);
                    let _e3338 = (_e3335 * _e3331);
                    let _e3341 = storage_0_20_[_e1437];
                    let _e3342 = bitcast<f32>(_e3341);
                    let _e3345 = storage_0_20_[_e1431];
                    let _e3346 = bitcast<f32>(_e3345);
                    let _e3347 = bitcast<f32>(_e3285);
                    let _e3348 = bitcast<f32>(_e3288);
                    let _e3349 = bitcast<f32>(_e3291);
                    let _e3350 = (_e149 - _e3347);
                    let _e3351 = (_e150 - _e3348);
                    let _e3352 = (_e151 - _e3349);
                    let _e3356 = (1f / length(vec3<f32>(_e3305, _e3311, _e3317)));
                    let _e3357 = (_e3356 * _e3305);
                    let _e3358 = (_e3356 * _e3311);
                    let _e3359 = (_e3356 * _e3317);
                    let _e3364 = clamp(dot(vec3<f32>(_e3350, _e3351, _e3352), vec3<f32>(_e3336, _e3337, _e3338)), -(_e3342), _e3342);
                    let _e3369 = clamp(dot(vec3<f32>(_e3350, _e3351, _e3352), vec3<f32>(_e3357, _e3358, _e3359)), -(_e3346), _e3346);
                    _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3336 * _e3364) + (_e3357 * _e3369)) + _e3347);
                    _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3337 * _e3364) + (_e3358 * _e3369)) + _e3348);
                    _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3338 * _e3364) + (_e3359 * _e3369)) + _e3349);
                } else {
                    let _e3387 = storage_0_20_[_e1437];
                    let _e3391 = (1f / length(vec3<f32>(_e3305, _e3311, _e3317)));
                    let _e3392 = (_e3391 * _e3305);
                    let _e3393 = (_e3391 * _e3311);
                    let _e3394 = (_e3391 * _e3317);
                    let _e3395 = bitcast<f32>(_e3285);
                    let _e3396 = bitcast<f32>(_e3288);
                    let _e3397 = bitcast<f32>(_e3291);
                    let _e3398 = (_e149 - _e3395);
                    let _e3399 = (_e150 - _e3396);
                    let _e3400 = (_e151 - _e3397);
                    let _e3403 = dot(vec3<f32>(_e3398, _e3399, _e3400), vec3<f32>(_e3392, _e3393, _e3394));
                    let _e3407 = (_e3398 - (_e3403 * _e3392));
                    let _e3408 = (_e3399 - (_e3403 * _e3393));
                    let _e3409 = (_e3400 - (_e3403 * _e3394));
                    let _e3411 = length(vec3<f32>(_e3407, _e3408, _e3409));
                    if (_e3411 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3387) / _e3411), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e3422 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3407 * _e3422) + _e3395);
                    _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3408 * _e3422) + _e3396);
                    _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3409 * _e3422) + _e3397);
                }
            }
            let _e3433 = _5_u002e_sroa_u002e_0_u002e_0_;
            let _e3435 = _5_u002e_sroa_u002e_6_u002e_0_;
            let _e3437 = _5_u002e_sroa_u002e_9_u002e_0_;
            let _e3438 = (_e3433 - _e149);
            let _e3439 = (_e3435 - _e150);
            let _e3440 = (_e3437 - _e151);
            let _e3442 = length(vec3<f32>(_e3438, _e3439, _e3440));
            let _e3448 = (1f / select(_e3442, 0.000001f, (_e3442 < 0.000001f)));
            let _e3456 = select(1f, 0f, (_e3278 < 0.5f));
            let _e3459 = storage_0_20_[_e1394];
            let _e3462 = storage_0_20_[_e1399];
            let _e3465 = storage_0_20_[_e1404];
            let _e3466 = bitcast<f32>(_e3459);
            let _e3467 = bitcast<f32>(_e3462);
            let _e3468 = bitcast<f32>(_e3465);
            let _e3472 = (1f / length(vec3<f32>(_e3466, _e3467, _e3468)));
            let _e3481 = storage_0_20_[_e1145];
            let _e3482 = bitcast<f32>(_e3481);
            if (_e3482 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e3491 = storage_0_20_[_e1437];
                let _e3492 = bitcast<f32>(_e3491);
                if (_e3482 < 4f) {
                    let _e3495 = storage_0_20_[_e1431];
                    let _e3496 = bitcast<f32>(_e3495);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3492 * _e3492) + (_e3496 * _e3496)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e3492;
                }
            }
            let _e3504 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e3507 = (!((_e3278 < 2.5f)) & (_e3504 < 0.000001f));
            let _e3514 = mix(select((_e3472 * _e3466), 0f, _e3507), (_e3438 * _e3448), _e3456);
            let _e3515 = mix(select((_e3472 * _e3467), 0f, _e3507), (_e3439 * _e3448), _e3456);
            let _e3516 = mix(select((_e3472 * _e3468), 1f, _e3507), (_e3440 * _e3448), _e3456);
            let _e3520 = (1f / length(vec3<f32>(_e3514, _e3515, _e3516)));
            let _e3521 = (_e3514 * _e3520);
            let _e3522 = (_e3515 * _e3520);
            let _e3523 = (_e3516 * _e3520);
            let _e3526 = storage_0_20_[_e1145];
            let _e3527 = bitcast<f32>(_e3526);
            if (_e3527 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e3536 = storage_0_20_[_e1437];
                let _e3537 = bitcast<f32>(_e3536);
                if (_e3527 < 4f) {
                    let _e3540 = storage_0_20_[_e1431];
                    let _e3541 = bitcast<f32>(_e3540);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3537 * _e3537) + (_e3541 * _e3541)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e3537;
                }
            }
            let _e3549 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e3549 <= 0f)) {
                let _e3555 = storage_0_20_[_e1145];
                let _e3556 = bitcast<f32>(_e3555);
                let _e3559 = storage_0_20_[_e1155];
                let _e3562 = storage_0_20_[_e1160];
                let _e3565 = storage_0_20_[_e1165];
                if (_e3556 < 2.5f) {
                    _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3559);
                    _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3562);
                    _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3565);
                } else {
                    let _e3578 = storage_0_20_[(_e1145 | 1u)];
                    let _e3579 = bitcast<f32>(_e3578);
                    let _e3584 = storage_0_20_[(_e1145 | 2u)];
                    let _e3585 = bitcast<f32>(_e3584);
                    let _e3590 = storage_0_20_[(_e1145 | 3u)];
                    let _e3591 = bitcast<f32>(_e3590);
                    if (_e3556 < 4f) {
                        let _e3596 = storage_0_20_[_e1394];
                        let _e3599 = storage_0_20_[_e1399];
                        let _e3602 = storage_0_20_[_e1404];
                        let _e3603 = bitcast<f32>(_e3596);
                        let _e3604 = bitcast<f32>(_e3599);
                        let _e3605 = bitcast<f32>(_e3602);
                        let _e3609 = (1f / length(vec3<f32>(_e3603, _e3604, _e3605)));
                        let _e3610 = (_e3609 * _e3603);
                        let _e3611 = (_e3609 * _e3604);
                        let _e3612 = (_e3609 * _e3605);
                        let _e3615 = storage_0_20_[_e1437];
                        let _e3616 = bitcast<f32>(_e3615);
                        let _e3619 = storage_0_20_[_e1431];
                        let _e3620 = bitcast<f32>(_e3619);
                        let _e3621 = bitcast<f32>(_e3559);
                        let _e3622 = bitcast<f32>(_e3562);
                        let _e3623 = bitcast<f32>(_e3565);
                        let _e3624 = (_e149 - _e3621);
                        let _e3625 = (_e150 - _e3622);
                        let _e3626 = (_e151 - _e3623);
                        let _e3630 = (1f / length(vec3<f32>(_e3579, _e3585, _e3591)));
                        let _e3631 = (_e3630 * _e3579);
                        let _e3632 = (_e3630 * _e3585);
                        let _e3633 = (_e3630 * _e3591);
                        let _e3638 = clamp(dot(vec3<f32>(_e3624, _e3625, _e3626), vec3<f32>(_e3610, _e3611, _e3612)), -(_e3616), _e3616);
                        let _e3643 = clamp(dot(vec3<f32>(_e3624, _e3625, _e3626), vec3<f32>(_e3631, _e3632, _e3633)), -(_e3620), _e3620);
                        _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3610 * _e3638) + (_e3631 * _e3643)) + _e3621);
                        _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3611 * _e3638) + (_e3632 * _e3643)) + _e3622);
                        _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3612 * _e3638) + (_e3633 * _e3643)) + _e3623);
                    } else {
                        let _e3661 = storage_0_20_[_e1437];
                        let _e3665 = (1f / length(vec3<f32>(_e3579, _e3585, _e3591)));
                        let _e3666 = (_e3665 * _e3579);
                        let _e3667 = (_e3665 * _e3585);
                        let _e3668 = (_e3665 * _e3591);
                        let _e3669 = bitcast<f32>(_e3559);
                        let _e3670 = bitcast<f32>(_e3562);
                        let _e3671 = bitcast<f32>(_e3565);
                        let _e3672 = (_e149 - _e3669);
                        let _e3673 = (_e150 - _e3670);
                        let _e3674 = (_e151 - _e3671);
                        let _e3677 = dot(vec3<f32>(_e3672, _e3673, _e3674), vec3<f32>(_e3666, _e3667, _e3668));
                        let _e3681 = (_e3672 - (_e3677 * _e3666));
                        let _e3682 = (_e3673 - (_e3677 * _e3667));
                        let _e3683 = (_e3674 - (_e3677 * _e3668));
                        let _e3685 = length(vec3<f32>(_e3681, _e3682, _e3683));
                        if (_e3685 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3661) / _e3685), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e3696 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3681 * _e3696) + _e3669);
                        _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3682 * _e3696) + _e3670);
                        _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3683 * _e3696) + _e3671);
                    }
                }
                let _e3707 = _6_u002e_sroa_u002e_0_u002e_0_;
                let _e3709 = _6_u002e_sroa_u002e_6_u002e_0_;
                let _e3711 = _6_u002e_sroa_u002e_9_u002e_0_;
                let _e3716 = length(vec3<f32>((_e3707 - _e149), (_e3709 - _e150), (_e3711 - _e151)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3549 / select(_e3716, 0.000001f, (_e3716 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e3729 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e3734 = ((_e208 + _e3521) + 0f);
            let _e3736 = ((_e209 + _e3522) + 0f);
            let _e3738 = ((_e210 + _e3523) + 0.000001f);
            let _e3742 = (1f / length(vec3<f32>(_e3734, _e3736, _e3738)));
            let _e3743 = (_e3734 * _e3742);
            let _e3744 = (_e3736 * _e3742);
            let _e3745 = (_e3738 * _e3742);
            let _e3748 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e3521, _e3522, _e3523));
            let _e3752 = select(_e3748, 0.000001f, (_e3748 < 0.000001f));
            if (_e3752 > 0.000001f) {
                let _e3755 = (_e583 + _e3729);
                let _e3759 = select(1f, _e3755, (_e3755 < 1f));
                let _e3762 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e3743, _e3744, _e3745));
                let _e3766 = select(_e3762, 0.000001f, (_e3762 < 0.000001f));
                let _e3769 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e3743, _e3744, _e3745));
                let _e3773 = select(_e3769, 0.000001f, (_e3769 < 0.000001f));
                let _e3774 = mix(_e984, _e838, _e35.y);
                let _e3775 = mix(_e984, _e839, _e35.y);
                let _e3776 = mix(_e984, _e840, _e35.y);
                let _e3780 = pow(abs(0.85714287f), 5f);
                let _e3784 = select(_e3780, -(_e3780), (0.85714287f < 0f));
                let _e3786 = (1f - _e3774);
                let _e3788 = (_e3774 + (_e3786 * _e3784));
                let _e3790 = (1f - _e3775);
                let _e3792 = (_e3775 + (_e3790 * _e3784));
                let _e3794 = (1f - _e3776);
                let _e3796 = (_e3776 + (_e3794 * _e3784));
                let _e3801 = (1f - _e3773);
                let _e3812 = ((_e3773 * pow(abs(_e3801), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3815 = pow(abs(_e3801), 5f);
                let _e3819 = select(_e3815, -(_e3815), (_e3801 < 0f));
                let _e3841 = mix(_e984, _e838, _e35.y);
                let _e3842 = mix(_e984, _e839, _e35.y);
                let _e3843 = mix(_e984, _e840, _e35.y);
                let _e3847 = pow(abs(0.85714287f), 5f);
                let _e3851 = select(_e3847, -(_e3847), (0.85714287f < 0f));
                let _e3853 = (1f - _e3841);
                let _e3855 = (_e3841 + (_e3853 * _e3851));
                let _e3857 = (1f - _e3842);
                let _e3859 = (_e3842 + (_e3857 * _e3851));
                let _e3861 = (1f - _e3843);
                let _e3863 = (_e3843 + (_e3861 * _e3851));
                let _e3877 = ((_e3773 * pow(abs(_e3801), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3880 = pow(abs(_e3801), 5f);
                let _e3884 = select(_e3880, -(_e3880), (_e3801 < 0f));
                let _e3906 = (_e3759 * _e3759);
                let _e3908 = (_e3906 * sqrt(_e994));
                let _e3911 = (_e989 * (_e3906 * sqrt(_e994)));
                let _e3914 = dot(vec3<f32>(_e3743, _e3744, _e3745), vec3<f32>(_e615, _e616, _e617));
                let _e3917 = dot(vec3<f32>(_e3743, _e3744, _e3745), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3919 = (_e3908 * _e3908);
                let _e3922 = (_e3911 * _e3911);
                let _e3925 = (_e3766 * _e3766);
                let _e3926 = (_e3925 + (((_e3914 * _e3914) / _e3919) + ((_e3917 * _e3917) / _e3922)));
                let _e3933 = (1f / (_e3926 * (((_e3908 * 3.1415927f) * _e3911) * _e3926)));
                let _e3936 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                let _e3939 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3942 = dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(_e615, _e616, _e617));
                let _e3945 = dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3951 = (_e3752 * _e3752);
                let _e3971 = (0.5f / max(((_e217 * sqrt(max((_e3951 + ((_e3919 * (_e3942 * _e3942)) + (_e3922 * (_e3945 * _e3945)))), 0.000001f))) + (_e3752 * sqrt(max((_e758 + ((_e3919 * (_e3936 * _e3936)) + (_e3922 * (_e3939 * _e3939)))), 0.000001f)))), 0.000001f));
                let _e3988 = select(_e3759, _e976, (_e3759 < _e976));
                let _e3992 = (1f / length(vec3<f32>(_e998, _e999, _e1000)));
                let _e3999 = (_e3521 - (_e186 * _e3752));
                let _e4000 = (_e3522 - (_e187 * _e3752));
                let _e4001 = (_e3523 - (_e188 * _e3752));
                let _e4005 = (1f / length(vec3<f32>(_e3999, _e4000, _e4001)));
                let _e4011 = dot(vec3<f32>((_e998 * _e3992), (_e999 * _e3992), (_e1000 * _e3992)), vec3<f32>((_e3999 * _e4005), (_e4000 * _e4005), (_e4001 * _e4005)));
                let _e4018 = max((_e3988 * _e3988), 0.000001f);
                let _e4019 = (_e4018 * _e4018);
                let _e4032 = acos(max(_e217, 0f));
                let _e4035 = acos(max(_e3752, 0f));
                let _e4059 = (max((1f - dot(vec3<f32>((max(((_e3774 + (_e3786 * _e3819)) - ((_e3788 - (_e3788 * _e985)) * _e3812)), 0f) * _e829), (max(((_e3775 + (_e3790 * _e3819)) - ((_e3792 - (_e3792 * _e986)) * _e3812)), 0f) * _e829), (max(((_e3776 + (_e3794 * _e3819)) - ((_e3796 - (_e3796 * _e987)) * _e3812)), 0f) * _e829)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4019 * 0.5f) / (_e4019 + 0.57f))) + (tan(min(_e4032, _e4035)) * ((((_e4019 * 0.45f) / (_e4019 + 0.09f)) * select(0f, _e4011, (_e4011 > 0f))) * sin(max(_e4032, _e4035))))) * 0.31830987f));
                let _e4072 = (_e921 * ((_e815 * ((((max(((_e3841 + (_e3853 * _e3884)) - ((_e3855 - (_e3855 * _e985)) * _e3877)), 0f) * _e829) * _e3933) * _e3971) * _e828)) + (_e815 * (((_e25.x * _e1002) * _e4059) * _e828))));
                let _e4073 = (_e923 * ((_e820 * ((((max(((_e3842 + (_e3857 * _e3884)) - ((_e3859 - (_e3859 * _e986)) * _e3877)), 0f) * _e829) * _e3933) * _e3971) * _e828)) + (_e820 * (((_e25.y * _e1002) * _e4059) * _e828))));
                let _e4074 = (_e925 * ((_e825 * ((((max(((_e3843 + (_e3861 * _e3884)) - ((_e3863 - (_e3863 * _e987)) * _e3877)), 0f) * _e829) * _e3933) * _e3971) * _e828)) + (_e825 * (((_e25.z * _e1002) * _e4059) * _e828))));
                if (_e928 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1128;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1126;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1124;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1122;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1120;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1118;
                } else {
                    let _e4081 = mix(_e984, _e838, _e35.y);
                    let _e4082 = mix(_e984, _e839, _e35.y);
                    let _e4083 = mix(_e984, _e840, _e35.y);
                    let _e4087 = pow(abs(0.85714287f), 5f);
                    let _e4091 = select(_e4087, -(_e4087), (0.85714287f < 0f));
                    let _e4093 = (1f - _e4081);
                    let _e4095 = (_e4081 + (_e4093 * _e4091));
                    let _e4097 = (1f - _e4082);
                    let _e4099 = (_e4082 + (_e4097 * _e4091));
                    let _e4101 = (1f - _e4083);
                    let _e4103 = (_e4083 + (_e4101 * _e4091));
                    let _e4117 = ((_e3773 * pow(abs(_e3801), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4120 = pow(abs(_e3801), 5f);
                    let _e4124 = select(_e4120, -(_e4120), (_e3801 < 0f));
                    let _e4147 = (_e3906 * sqrt(_e994));
                    let _e4150 = (_e989 * (_e3906 * sqrt(_e994)));
                    let _e4153 = dot(vec3<f32>(_e3743, _e3744, _e3745), vec3<f32>(_e615, _e616, _e617));
                    let _e4156 = dot(vec3<f32>(_e3743, _e3744, _e3745), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4158 = (_e4147 * _e4147);
                    let _e4161 = (_e4150 * _e4150);
                    let _e4164 = (_e3925 + (((_e4153 * _e4153) / _e4158) + ((_e4156 * _e4156) / _e4161)));
                    let _e4171 = (1f / (_e4164 * (((_e4147 * 3.1415927f) * _e4150) * _e4164)));
                    let _e4174 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                    let _e4177 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4180 = dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(_e615, _e616, _e617));
                    let _e4183 = dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4208 = (0.5f / max(((_e217 * sqrt(max((_e3951 + ((_e4158 * (_e4180 * _e4180)) + (_e4161 * (_e4183 * _e4183)))), 0.000001f))) + (_e3752 * sqrt(max((_e758 + ((_e4158 * (_e4174 * _e4174)) + (_e4161 * (_e4177 * _e4177)))), 0.000001f)))), 0.000001f));
                    let _e4224 = (_e921 * (_e815 * ((((max(((_e4081 + (_e4093 * _e4124)) - ((_e4095 - (_e4095 * _e985)) * _e4117)), 0f) * _e829) * _e4171) * _e4208) * _e828)));
                    let _e4225 = (_e923 * (_e820 * ((((max(((_e4082 + (_e4097 * _e4124)) - ((_e4099 - (_e4099 * _e986)) * _e4117)), 0f) * _e829) * _e4171) * _e4208) * _e828)));
                    let _e4226 = (_e925 * (_e825 * ((((max(((_e4083 + (_e4101 * _e4124)) - ((_e4103 - (_e4103 * _e987)) * _e4117)), 0f) * _e829) * _e4171) * _e4208) * _e828)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1128 + (_e2474 * (_e3752 * _e4224)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1126 + (_e2475 * (_e3752 * _e4225)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1124 + (_e2476 * (_e3752 * _e4226)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1122 + (_e2474 * (_e3752 * (_e4072 - _e4224))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1120 + (_e2475 * (_e3752 * (_e4073 - _e4225))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1118 + (_e2476 * (_e3752 * (_e4074 - _e4226))));
                }
                let _e4255 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4257 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4259 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e4261 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4263 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4265 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e846 {
                    let _e4268 = pow(abs(_e3801), 5f);
                    let _e4276 = (_e1015 * sqrt(_e1022));
                    let _e4279 = (_e1017 * (_e1015 * sqrt(_e1022)));
                    let _e4282 = dot(vec3<f32>(_e3743, _e3744, _e3745), vec3<f32>(_e615, _e616, _e617));
                    let _e4285 = dot(vec3<f32>(_e3743, _e3744, _e3745), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4287 = (_e4276 * _e4276);
                    let _e4290 = (_e4279 * _e4279);
                    let _e4293 = (_e3925 + (((_e4282 * _e4282) / _e4287) + ((_e4285 * _e4285) / _e4290)));
                    let _e4303 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                    let _e4306 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4309 = dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(_e615, _e616, _e617));
                    let _e4312 = dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4339 = ((_e1012 + ((1f - _e1012) * select(_e4268, -(_e4268), (_e3801 < 0f)))) * ((1f / (_e4293 * (((_e4276 * 3.1415927f) * _e4279) * _e4293))) * (0.5f / max(((_e217 * sqrt(max((_e3951 + ((_e4287 * (_e4309 * _e4309)) + (_e4290 * (_e4312 * _e4312)))), 0.000001f))) + (_e3752 * sqrt(max((_e758 + ((_e4287 * (_e4303 * _e4303)) + (_e4290 * (_e4306 * _e4306)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4339 * bitcast<f32>(_e474)) * _e826);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4339 * bitcast<f32>(_e479)) * _e826);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4339 * bitcast<f32>(_e484)) * _e826);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4356 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4358 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4360 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1026 <= 0f)) {
                    let _e4363 = (((_e1031 + -1f) * _e3925) + 1f);
                    let _e4384 = ((_e3773 * ((1f / ((_e1031 * (((1f / _e217) + (1f / _e3752)) + -2f)) + 1f)) * (_e1031 / ((_e4363 * _e4363) * 3.1415927f)))) / max(((_e217 * 4f) * _e3752), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4384 * bitcast<f32>(_e439)) * _e1026);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4384 * bitcast<f32>(_e444)) * _e1026);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4384 * bitcast<f32>(_e449)) * _e1026);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4401 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4403 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4405 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1041 <= 0f)) {
                    let _e4407 = ((_e583 * _e583) * sqrt(_e994));
                    if !((_e1042 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e349), 0.000001f))) / _e1042);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e354), 0.000001f))) / _e1042);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e359), 0.000001f))) / _e1042);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4427 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e4429 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e4431 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e4434 = pow(abs(_e1064), 5f);
                    let _e4443 = (_e4407 * _e4407);
                    let _e4448 = ((_e3925 * (_e4443 + -1f)) + 1f);
                    let _e4454 = (1f - _e4443);
                    let _e4473 = ((1f - (_e984 + ((1f - _e984) * select(_e4434, -(_e4434), (_e1064 < 0f))))) * ((_e4443 / (_e4448 * (_e4448 * 3.1415927f))) * (0.5f / max(((_e217 * sqrt(max((_e4443 + (_e3951 * _e4454)), 0.000001f))) + (_e3752 * sqrt(max((_e4443 + (_e758 * _e4454)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1042 * -(_e4427))) * _e4473) * bitcast<f32>(_e349)) * _e1041);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1042 * -(_e4429))) * _e4473) * bitcast<f32>(_e354)) * _e1041);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1042 * -(_e4431))) * _e4473) * bitcast<f32>(_e359)) * _e1041);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4502 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4504 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4506 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e830 <= 0f)) {
                    let _e4511 = length(vec3<f32>((_e998 - _e3999), (_e999 - _e4000), (_e1000 - _e4001)));
                    let _e4513 = sqrt(3f);
                    let _e4536 = -(_e4511);
                    let _e4544 = (max(((clamp(((_e217 * _e3752) + (((_e762 + max((1f - _e3951), 0f)) - (_e4511 * _e4511)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e399)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1075 * bitcast<f32>(_e394)), 0.000001f)) * _e4513) * _e4536)) * _e4544) * _e841) * _e830);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1075 * bitcast<f32>(_e419)), 0.000001f)) * _e4513) * _e4536)) * _e4544) * _e842) * _e830);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1075 * bitcast<f32>(_e424)), 0.000001f)) * _e4513) * _e4536)) * _e4544) * _e843) * _e830);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4564 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4566 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4568 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1134 + (_e2474 * (_e3752 * (((_e4072 + _e4356) + (_e4401 + _e4502)) + _e4564))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1132 + (_e2475 * (_e3752 * (((_e4073 + _e4358) + (_e4403 + _e4504)) + _e4566))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1130 + (_e2476 * (_e3752 * (((_e4074 + _e4360) + (_e4405 + _e4506)) + _e4568))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4255;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4257;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4259;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4261;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4263;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4265;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1134;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1132;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1130;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1128;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1126;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1124;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1122;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1120;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1118;
            }
            let _e4609 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4609;
            let _e4612 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4612;
            let _e4615 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4615;
            let _e4618 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4618;
            let _e4621 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4621;
            let _e4624 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4624;
            let _e4627 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4627;
            let _e4630 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4630;
            let _e4633 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4633;
            let _e4636 = (_e1116 + 1u);
            if (_e4636 == _e944) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4609;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4612;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4615;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4618;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4621;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4624;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4627;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4630;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4633;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3273;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3273;
                k_u002e_sroa_u002e_0_u002e_0_ = _e4636;
                diff_acc_u002e_sroa_u002e_9_ = _e4633;
                diff_acc_u002e_sroa_u002e_6_ = _e4630;
                diff_acc_u002e_sroa_u002e_0_ = _e4627;
                spec_acc_u002e_sroa_u002e_9_ = _e4624;
                spec_acc_u002e_sroa_u002e_6_ = _e4621;
                spec_acc_u002e_sroa_u002e_0_ = _e4618;
                lo_u002e_sroa_u002e_9_ = _e4615;
                lo_u002e_sroa_u002e_6_ = _e4612;
                lo_u002e_sroa_u002e_0_ = _e4609;
                continue;
            }
        }
    }
    let _e4680 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4682 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4684 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4686 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4688 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4690 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4692 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4694 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4696 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4698 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4708 = uniform_struct_0_1_.f0_.x;
    let _e4712 = uniform_struct_0_1_.f0_.y;
    let _e4716 = uniform_struct_0_1_.f0_.z;
    let _e4720 = (_e752 * (mix(_e25.x, (_e25.x * _e829), _e35.y) * _e4708));
    let _e4721 = (_e752 * (mix(_e25.y, (_e25.y * _e829), _e35.y) * _e4712));
    let _e4722 = (_e752 * (mix(_e25.z, (_e25.z * _e829), _e35.y) * _e4716));
    let _e4723 = bitcast<f32>(_e509);
    if !((_e4723 <= 0f)) {
        let _e4727 = ((_e41.x * bitcast<f32>(_e514)) * _e4723);
        let _e4728 = ((_e41.y * bitcast<f32>(_e519)) * _e4723);
        let _e4729 = ((_e35.z * bitcast<f32>(_e524)) * _e4723);
        let _e4731 = (1f - _e217);
        let _e4734 = pow(abs(_e4731), 5f);
        let _e4744 = ((1f - _e826) + ((1f - select(_e4734, -(_e4734), (_e4731 < 0f))) * _e826));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e4727 + ((((_e4727 * bitcast<f32>(_e474)) * _e4744) - _e4727) * _e826));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e4728 + ((((_e4728 * bitcast<f32>(_e479)) * _e4744) - _e4728) * _e826));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e4729 + ((((_e4729 * bitcast<f32>(_e484)) * _e4744) - _e4729) * _e826));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4773 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4775 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4777 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4778 = bitcast<f32>(_e304);
    let _e4783 = ((_e4778 + -1f) / (_e4778 + 1f));
    let _e4784 = (_e4783 * _e4783);
    let _e4792 = (dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e208, _e209, _e210)) * 2f);
    let _e4801 = uniform_struct_0_1_.f4_;
    let _e4806 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e186 * _e4792) - _e208), ((_e187 * _e4792) - _e209), ((_e188 * _e4792) - _e210)), (_e583 * _e4801));
    let _e4812 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e186, _e187, _e188));
    let _e4818 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e217, _e583));
    let _e4823 = uniform_struct_0_1_.f3_;
    let _e4825 = (1f - _e35.y);
    let _e4835 = (_e4806.x * ((mix(_e4784, _e838, _e35.y) * _e4818.x) + _e4818.y));
    let _e4836 = (_e4806.y * ((mix(_e4784, _e839, _e35.y) * _e4818.x) + _e4818.y));
    let _e4837 = (_e4806.z * ((mix(_e4784, _e840, _e35.y) * _e4818.x) + _e4818.y));
    let _e4841 = max((1f - _e4818.y), 0f);
    let _e4854 = (_e752 * (_e4823 * (_e4835 + (((_e25.x * _e4825) * _e4812.x) * _e4841))));
    let _e4855 = (_e752 * (_e4823 * (_e4836 + (((_e25.y * _e4825) * _e4812.y) * _e4841))));
    let _e4856 = (_e752 * (_e4823 * (_e4837 + (((_e25.z * _e4825) * _e4812.z) * _e4841))));
    let _e4869 = !((bitcast<f32>(_e539) >= 0.5f));
    let _e4870 = select(_e4773, (((_e4680 + _e4720) + _e4773) + _e4854), _e4869);
    let _e4871 = select(_e4775, (((_e4682 + _e4721) + _e4775) + _e4855), _e4869);
    let _e4872 = select(_e4777, (((_e4684 + _e4722) + _e4777) + _e4856), _e4869);
    let _e4876 = ((_e4870 <= _e4870) && (0f <= 0f));
    if _e4876 {
        if (abs(_e4870) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4870;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4886 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4890 = ((_e4871 <= _e4871) && (0f <= 0f));
    if _e4890 {
        if (abs(_e4871) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4871;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4900 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4904 = ((_e4872 <= _e4872) && (0f <= 0f));
    if _e4904 {
        if (abs(_e4872) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4872;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4914 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4876 {
        if !((abs(_e4870) < 1e20f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4926 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4890 {
        if !((abs(_e4871) < 1e20f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4938 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4904 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4942 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4947 = select(0f, 1f, (_e928 == 8u));
        let _e4952 = select(0f, 1f, (_e928 == 7u));
        let _e4972 = select(0f, 1f, (_e928 == 3u));
        let _e4977 = select(0f, 1f, (_e928 == 2u));
        let _e4982 = select(0f, 1f, (_e928 == 1u));
        let _e4987 = select(0f, 1f, (_e928 == 0u));
        let _e4989 = (_e4823 * _e4837);
        let _e4993 = (_e4823 * _e4836);
        let _e4997 = (_e4823 * _e4835);
        let _e5002 = select(_e4942, _e4938, (_e4938 > _e4942));
        let _e5004 = select(_e5002, _e4926, (_e4926 > _e5002));
        let _e5015 = select(0f, 1f, (dot(vec3<f32>(_e4886, _e4900, _e4914), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5049 = (_e583 * select(0f, 1f, (_e928 == 4u)));
        let _e5053 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
        let _e5057 = (select(0f, 1f, (_e928 == 6u)) * _e4698);
        let _e5069 = (f32(_e941) * 0.125f);
        let _e5075 = (select(1f, _e5069, (_e5069 < 1f)) * 3f);
        let _e5079 = select(1f, _e5075, (_e5075 < 1f));
        let _e5081 = (_e5075 + -1f);
        let _e5085 = select(0f, _e5081, (_e5081 > 0f));
        let _e5089 = select(1f, _e5085, (_e5085 < 1f));
        let _e5091 = (_e5075 + -2f);
        let _e5095 = select(0f, _e5091, (_e5091 > 0f));
        let _e5099 = select(1f, _e5095, (_e5095 < 1f));
        fragment_out = vec4<f32>((((_e5057 + (_e5053 + (_e5049 + ((_e4972 * ((_e4692 + _e4720) + (_e4854 - _e4997))) + ((_e4977 * _e4997) + ((_e4982 * _e4686) + (_e4987 * _e4886))))))) + (_e4952 * mix(mix(_e4886, 1f, _e5015), 1f, _e5004))) + (_e4947 * mix(mix(mix(0f, 0f, _e5079), 1f, _e5089), 1f, _e5099))), (((_e5057 + (_e5053 + (_e5049 + ((_e4972 * ((_e4694 + _e4721) + (_e4855 - _e4993))) + ((_e4977 * _e4993) + ((_e4982 * _e4688) + (_e4987 * _e4900))))))) + (_e4952 * mix(mix(_e4900, 0f, _e5015), 0f, _e5004))) + (_e4947 * mix(mix(mix(0f, 1f, _e5079), 1f, _e5089), 0f, _e5099))), (((_e5057 + (_e5053 + (_e5049 + ((_e4972 * ((_e4696 + _e4722) + (_e4856 - _e4989))) + ((_e4977 * _e4989) + ((_e4982 * _e4690) + (_e4987 * _e4914))))))) + (_e4952 * mix(mix(_e4914, 0f, _e5015), 1f, _e5004))) + (_e4947 * mix(mix(mix(1f, 0f, _e5079), 0f, _e5089), 0f, _e5099))), bitcast<f32>(_e529));
        let _e5130 = fragment_out;
        return _e5130;
    }
    if !((abs(_e4872) < 1e20f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e5138 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5143 = select(0f, 1f, (_e928 == 8u));
        let _e5148 = select(0f, 1f, (_e928 == 7u));
        let _e5168 = select(0f, 1f, (_e928 == 3u));
        let _e5173 = select(0f, 1f, (_e928 == 2u));
        let _e5178 = select(0f, 1f, (_e928 == 1u));
        let _e5183 = select(0f, 1f, (_e928 == 0u));
        let _e5185 = (_e4823 * _e4837);
        let _e5189 = (_e4823 * _e4836);
        let _e5193 = (_e4823 * _e4835);
        let _e5198 = select(_e5138, _e4938, (_e4938 > _e5138));
        let _e5200 = select(_e5198, _e4926, (_e4926 > _e5198));
        let _e5211 = select(0f, 1f, (dot(vec3<f32>(_e4886, _e4900, _e4914), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5245 = (_e583 * select(0f, 1f, (_e928 == 4u)));
        let _e5249 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
        let _e5253 = (select(0f, 1f, (_e928 == 6u)) * _e4698);
        let _e5265 = (f32(_e941) * 0.125f);
        let _e5271 = (select(1f, _e5265, (_e5265 < 1f)) * 3f);
        let _e5275 = select(1f, _e5271, (_e5271 < 1f));
        let _e5277 = (_e5271 + -1f);
        let _e5281 = select(0f, _e5277, (_e5277 > 0f));
        let _e5285 = select(1f, _e5281, (_e5281 < 1f));
        let _e5287 = (_e5271 + -2f);
        let _e5291 = select(0f, _e5287, (_e5287 > 0f));
        let _e5295 = select(1f, _e5291, (_e5291 < 1f));
        fragment_out = vec4<f32>((((_e5253 + (_e5249 + (_e5245 + ((_e5168 * ((_e4692 + _e4720) + (_e4854 - _e5193))) + ((_e5173 * _e5193) + ((_e5178 * _e4686) + (_e5183 * _e4886))))))) + (_e5148 * mix(mix(_e4886, 1f, _e5211), 1f, _e5200))) + (_e5143 * mix(mix(mix(0f, 0f, _e5275), 1f, _e5285), 1f, _e5295))), (((_e5253 + (_e5249 + (_e5245 + ((_e5168 * ((_e4694 + _e4721) + (_e4855 - _e5189))) + ((_e5173 * _e5189) + ((_e5178 * _e4688) + (_e5183 * _e4900))))))) + (_e5148 * mix(mix(_e4900, 0f, _e5211), 0f, _e5200))) + (_e5143 * mix(mix(mix(0f, 1f, _e5275), 1f, _e5285), 0f, _e5295))), (((_e5253 + (_e5249 + (_e5245 + ((_e5168 * ((_e4696 + _e4722) + (_e4856 - _e5185))) + ((_e5173 * _e5185) + ((_e5178 * _e4690) + (_e5183 * _e4914))))))) + (_e5148 * mix(mix(_e4914, 0f, _e5211), 1f, _e5200))) + (_e5143 * mix(mix(mix(1f, 0f, _e5275), 0f, _e5285), 0f, _e5295))), bitcast<f32>(_e529));
        let _e5326 = fragment_out;
        return _e5326;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e5330 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e5335 = select(0f, 1f, (_e928 == 8u));
    let _e5340 = select(0f, 1f, (_e928 == 7u));
    let _e5360 = select(0f, 1f, (_e928 == 3u));
    let _e5365 = select(0f, 1f, (_e928 == 2u));
    let _e5370 = select(0f, 1f, (_e928 == 1u));
    let _e5375 = select(0f, 1f, (_e928 == 0u));
    let _e5377 = (_e4823 * _e4837);
    let _e5381 = (_e4823 * _e4836);
    let _e5385 = (_e4823 * _e4835);
    let _e5390 = select(_e5330, _e4938, (_e4938 > _e5330));
    let _e5392 = select(_e5390, _e4926, (_e4926 > _e5390));
    let _e5403 = select(0f, 1f, (dot(vec3<f32>(_e4886, _e4900, _e4914), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e5437 = (_e583 * select(0f, 1f, (_e928 == 4u)));
    let _e5441 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
    let _e5445 = (select(0f, 1f, (_e928 == 6u)) * _e4698);
    let _e5457 = (f32(_e941) * 0.125f);
    let _e5463 = (select(1f, _e5457, (_e5457 < 1f)) * 3f);
    let _e5467 = select(1f, _e5463, (_e5463 < 1f));
    let _e5469 = (_e5463 + -1f);
    let _e5473 = select(0f, _e5469, (_e5469 > 0f));
    let _e5477 = select(1f, _e5473, (_e5473 < 1f));
    let _e5479 = (_e5463 + -2f);
    let _e5483 = select(0f, _e5479, (_e5479 > 0f));
    let _e5487 = select(1f, _e5483, (_e5483 < 1f));
    fragment_out = vec4<f32>((((_e5445 + (_e5441 + (_e5437 + ((_e5360 * ((_e4692 + _e4720) + (_e4854 - _e5385))) + ((_e5365 * _e5385) + ((_e5370 * _e4686) + (_e5375 * _e4886))))))) + (_e5340 * mix(mix(_e4886, 1f, _e5403), 1f, _e5392))) + (_e5335 * mix(mix(mix(0f, 0f, _e5467), 1f, _e5477), 1f, _e5487))), (((_e5445 + (_e5441 + (_e5437 + ((_e5360 * ((_e4694 + _e4721) + (_e4855 - _e5381))) + ((_e5365 * _e5381) + ((_e5370 * _e4688) + (_e5375 * _e4900))))))) + (_e5340 * mix(mix(_e4900, 0f, _e5403), 0f, _e5392))) + (_e5335 * mix(mix(mix(0f, 1f, _e5467), 1f, _e5477), 0f, _e5487))), (((_e5445 + (_e5441 + (_e5437 + ((_e5360 * ((_e4696 + _e4722) + (_e4856 - _e5377))) + ((_e5365 * _e5377) + ((_e5370 * _e4690) + (_e5375 * _e4914))))))) + (_e5340 * mix(mix(_e4914, 0f, _e5403), 1f, _e5392))) + (_e5335 * mix(mix(mix(1f, 0f, _e5467), 0f, _e5477), 0f, _e5487))), bitcast<f32>(_e529));
    let _e5518 = fragment_out;
    return _e5518;
}
