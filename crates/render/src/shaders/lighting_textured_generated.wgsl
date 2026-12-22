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
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _15_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_5_u002e_0_: f32;
    var _15_u002e_sroa_u002e_8_u002e_0_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var radiance_u002e_sroa_u002e_0_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_2_: f32;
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
    if (_e25.w < 0.001f) {
        discard;
    }
    let _e944 = ((_e940 * _e743) + _e931);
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
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1464 * _e1875);
                radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1465 * _e1875);
                radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1466 * _e1875);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1464;
                radiance_u002e_sroa_u002e_12_u002e_0_ = _e1465;
                radiance_u002e_sroa_u002e_20_u002e_0_ = _e1466;
            }
            let _e1886 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1888 = radiance_u002e_sroa_u002e_12_u002e_0_;
            let _e1890 = radiance_u002e_sroa_u002e_20_u002e_0_;
            let _e1892 = (_e1145 + 19u);
            let _e1895 = storage_0_20_[_e1892];
            if !((bitcast<f32>(_e1895) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1886;
                radiance_u002e_sroa_u002e_12_u002e_2_ = _e1888;
                radiance_u002e_sroa_u002e_20_u002e_2_ = _e1890;
            } else {
                if !((_e1470 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1886;
                    radiance_u002e_sroa_u002e_12_u002e_1_ = _e1888;
                    radiance_u002e_sroa_u002e_20_u002e_1_ = _e1890;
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
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1886 * _e2105);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1888 * _e2105);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1890 * _e2105);
                }
                let _e2113 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e2115 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e2117 = radiance_u002e_sroa_u002e_20_u002e_1_;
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
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2113 * _e2283);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2115 * _e2283);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2117 * _e2283);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e2113;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e2115;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e2117;
                }
            }
            let _e2294 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2296 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e2298 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e928 == 6u) {
                let _e2301 = storage_0_20_[_e1145];
                let _e2302 = bitcast<f32>(_e2301);
                let _e2305 = storage_0_20_[_e1338];
                let _e2309 = storage_0_20_[_e1892];
                let _e2314 = select(1f, 0f, (_e2302 < 0.5f));
                if (((1f - _e2314) * select(1f, 0f, (bitcast<f32>(_e2305) < 0.5f))) > 0.5f) {
                    let _e2331 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2336 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2341 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2344 = dot(vec3<f32>((_e149 - _e192), (_e150 - _e196), (_e151 - _e200)), vec3<f32>(_e2331, _e2336, _e2341));
                    let _e2349 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2354 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2359 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2364 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2368 = uniform_struct_0_1_.f6_.f3_;
                    let _e2372 = select(1f, 0f, (_e2344 < _e2354));
                    let _e2376 = select(1f, 0f, (_e2344 < _e2359));
                    let _e2380 = select(1f, 0f, (_e2344 < _e2364));
                    let _e2383 = u32(((_e2372 + _e2376) + _e2380));
                    let _e2386 = mix(mix(mix(_e2354, _e2359, _e2372), _e2364, _e2376), _e2368, _e2380);
                    let _e2396 = uniform_struct_0_1_.f6_.f0_[_e2383].f0_.x;
                    let _e2403 = uniform_struct_0_1_.f6_.f0_[_e2383].f1_.x;
                    let _e2410 = uniform_struct_0_1_.f6_.f0_[_e2383].f2_.x;
                    let _e2417 = uniform_struct_0_1_.f6_.f0_[_e2383].f3_.x;
                    let _e2430 = uniform_struct_0_1_.f6_.f0_[_e2383].f0_.y;
                    let _e2437 = uniform_struct_0_1_.f6_.f0_[_e2383].f1_.y;
                    let _e2444 = uniform_struct_0_1_.f6_.f0_[_e2383].f2_.y;
                    let _e2451 = uniform_struct_0_1_.f6_.f0_[_e2383].f3_.y;
                    let _e2464 = uniform_struct_0_1_.f6_.f0_[_e2383].f0_.z;
                    let _e2471 = uniform_struct_0_1_.f6_.f0_[_e2383].f1_.z;
                    let _e2478 = uniform_struct_0_1_.f6_.f0_[_e2383].f2_.z;
                    let _e2485 = uniform_struct_0_1_.f6_.f0_[_e2383].f3_.z;
                    let _e2498 = uniform_struct_0_1_.f6_.f0_[_e2383].f0_.w;
                    let _e2505 = uniform_struct_0_1_.f6_.f0_[_e2383].f1_.w;
                    let _e2512 = uniform_struct_0_1_.f6_.f0_[_e2383].f2_.w;
                    let _e2519 = uniform_struct_0_1_.f6_.f0_[_e2383].f3_.w;
                    let _e2525 = (_e2519 + (((_e149 * _e2498) + (_e150 * _e2505)) + (_e151 * _e2512)));
                    let _e2542 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2417 + (((_e149 * _e2396) + (_e150 * _e2403)) + (_e151 * _e2410))) / _e2525) * 0.5f) + 0.5f), (0.5f - (((_e2451 + (((_e149 * _e2430) + (_e150 * _e2437)) + (_e151 * _e2444))) / _e2525) * 0.5f))), _e2383, (((_e2485 + (((_e149 * _e2464) + (_e150 * _e2471)) + (_e151 * _e2478))) / _e2525) + -0.001f));
                    if (_e2383 < 3u) {
                        let _e2547 = ((_e2386 - mix(mix(mix(_e2349, _e2354, _e2372), _e2359, _e2376), _e2364, _e2380)) * 0.08f);
                        let _e2553 = ((_e2386 - _e2344) / select(_e2547, 0.000001f, (_e2547 < 0.000001f)));
                        let _e2557 = select(_e2553, 0f, (_e2553 < 0f));
                        let _e2563 = (_e2383 + 1u);
                        let _e2570 = uniform_struct_0_1_.f6_.f0_[_e2563].f0_.x;
                        let _e2577 = uniform_struct_0_1_.f6_.f0_[_e2563].f1_.x;
                        let _e2584 = uniform_struct_0_1_.f6_.f0_[_e2563].f2_.x;
                        let _e2591 = uniform_struct_0_1_.f6_.f0_[_e2563].f3_.x;
                        let _e2604 = uniform_struct_0_1_.f6_.f0_[_e2563].f0_.y;
                        let _e2611 = uniform_struct_0_1_.f6_.f0_[_e2563].f1_.y;
                        let _e2618 = uniform_struct_0_1_.f6_.f0_[_e2563].f2_.y;
                        let _e2625 = uniform_struct_0_1_.f6_.f0_[_e2563].f3_.y;
                        let _e2638 = uniform_struct_0_1_.f6_.f0_[_e2563].f0_.z;
                        let _e2645 = uniform_struct_0_1_.f6_.f0_[_e2563].f1_.z;
                        let _e2652 = uniform_struct_0_1_.f6_.f0_[_e2563].f2_.z;
                        let _e2659 = uniform_struct_0_1_.f6_.f0_[_e2563].f3_.z;
                        let _e2672 = uniform_struct_0_1_.f6_.f0_[_e2563].f0_.w;
                        let _e2679 = uniform_struct_0_1_.f6_.f0_[_e2563].f1_.w;
                        let _e2686 = uniform_struct_0_1_.f6_.f0_[_e2563].f2_.w;
                        let _e2693 = uniform_struct_0_1_.f6_.f0_[_e2563].f3_.w;
                        let _e2699 = (_e2693 + (((_e149 * _e2672) + (_e150 * _e2679)) + (_e151 * _e2686)));
                        let _e2716 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2591 + (((_e149 * _e2570) + (_e150 * _e2577)) + (_e151 * _e2584))) / _e2699) * 0.5f) + 0.5f), (0.5f - (((_e2625 + (((_e149 * _e2604) + (_e150 * _e2611)) + (_e151 * _e2618))) / _e2699) * 0.5f))), _e2563, (((_e2659 + (((_e149 * _e2638) + (_e150 * _e2645)) + (_e151 * _e2652))) / _e2699) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_4 = mix(_e2716, _e2542, select(_e2557, 1f, (_e2557 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2542;
                    }
                } else {
                    if (bitcast<f32>(_e2309) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        if ((_e2302 < 1.5f) & (_e2314 > 0.5f)) {
                            let _e2730 = storage_0_20_[_e1155];
                            let _e2733 = storage_0_20_[_e1160];
                            let _e2736 = storage_0_20_[_e1165];
                            let _e2738 = (_e149 - bitcast<f32>(_e2730));
                            let _e2740 = (_e150 - bitcast<f32>(_e2733));
                            let _e2742 = (_e151 - bitcast<f32>(_e2736));
                            let _e2743 = abs(_e2738);
                            let _e2744 = abs(_e2740);
                            let _e2746 = select(_e2743, _e2744, (_e2744 > _e2743));
                            let _e2747 = abs(_e2742);
                            let _e2752 = storage_0_20_[_e1338];
                            let _e2758 = select(bitcast<f32>(_e2752), 1f, (bitcast<f32>(_e2752) < 1f));
                            let _e2760 = (_e2758 + -0.1f);
                            let _e2768 = (((_e2758 / _e2760) - ((_e2758 * 0.1f) / (select(_e2746, _e2747, (_e2747 > _e2746)) * _e2760))) + -0.001f);
                            let _e2773 = storage_0_20_[(_e1145 | 3u)];
                            let _e2774 = bitcast<f32>(_e2773);
                            if (_e2774 > 0f) {
                                let _e2777 = abs(_e2738);
                                let _e2778 = abs(_e2740);
                                let _e2779 = abs(_e2742);
                                let _e2781 = select(_e2778, _e2779, (_e2779 > _e2778));
                                let _e2783 = select(_e2777, _e2781, (_e2781 > _e2777));
                                let _e2784 = -(_e2742);
                                let _e2785 = -(_e2740);
                                if ((_e2777 >= _e2778) & (_e2777 >= _e2779)) {
                                    if (_e2738 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2785;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2742;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2785;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2784;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2778 >= _e2779)) {
                                        if (_e2742 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2785;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2738);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2785;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2738;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2740 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2784;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2738;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2742;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2738;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2823 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2825 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2827 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2832 = (((_e2825 / _e2783) * 0.5f) + 0.5f);
                                let _e2837 = (((_e2823 / _e2783) * 0.5f) + 0.5f);
                                let _e2842 = storage_0_20_[(_e1145 | 1u)];
                                let _e2848 = storage_0_20_[(_e1145 | 2u)];
                                let _e2852 = storage_0_20_[_e1892];
                                let _e2853 = bitcast<f32>(_e2852);
                                let _e2857 = (((_e2853 - _e2774) * 0.25f) / _e2774);
                                let _e2859 = (1f - _e2857);
                                let _e2861 = select(_e2832, _e2857, (_e2832 < _e2857));
                                let _e2865 = select(_e2837, _e2857, (_e2837 < _e2857));
                                let _e2878 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2827 * _e2853) + bitcast<f32>(_e2842)) + (select(_e2861, _e2859, (_e2861 > _e2859)) * _e2774)), ((select(_e2865, _e2859, (_e2865 > _e2859)) * _e2774) + bitcast<f32>(_e2848))), 0u, _e2768);
                                _0_u002e_sroa_u002e_0_u002e_0_4 = _e2878;
                            } else {
                                let _e2882 = storage_0_20_[_e1892];
                                let _e2888 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2738, _e2740, _e2742), u32(bitcast<f32>(_e2882)), _e2768);
                                _0_u002e_sroa_u002e_0_u002e_0_4 = _e2888;
                            }
                        } else {
                            let _e2894 = storage_0_20_[(_e1145 + 20u)];
                            let _e2900 = storage_0_20_[(_e1145 + 24u)];
                            let _e2906 = storage_0_20_[(_e1145 + 28u)];
                            let _e2912 = storage_0_20_[(_e1145 + 32u)];
                            let _e2924 = storage_0_20_[(_e1145 + 21u)];
                            let _e2930 = storage_0_20_[(_e1145 + 25u)];
                            let _e2936 = storage_0_20_[(_e1145 + 29u)];
                            let _e2942 = storage_0_20_[(_e1145 + 33u)];
                            let _e2954 = storage_0_20_[(_e1145 + 22u)];
                            let _e2960 = storage_0_20_[(_e1145 + 26u)];
                            let _e2966 = storage_0_20_[(_e1145 + 30u)];
                            let _e2972 = storage_0_20_[(_e1145 + 34u)];
                            let _e2984 = storage_0_20_[(_e1145 + 23u)];
                            let _e2990 = storage_0_20_[(_e1145 + 27u)];
                            let _e2996 = storage_0_20_[(_e1145 + 31u)];
                            let _e3002 = storage_0_20_[(_e1145 + 35u)];
                            let _e3009 = ((((_e149 * bitcast<f32>(_e2984)) + (_e150 * bitcast<f32>(_e2990))) + (_e151 * bitcast<f32>(_e2996))) + bitcast<f32>(_e3002));
                            let _e3014 = (((((((_e149 * bitcast<f32>(_e2894)) + (_e150 * bitcast<f32>(_e2900))) + (_e151 * bitcast<f32>(_e2906))) + bitcast<f32>(_e2912)) / _e3009) * 0.5f) + 0.5f);
                            let _e3019 = (0.5f - ((((((_e149 * bitcast<f32>(_e2924)) + (_e150 * bitcast<f32>(_e2930))) + (_e151 * bitcast<f32>(_e2936))) + bitcast<f32>(_e2942)) / _e3009) * 0.5f));
                            let _e3024 = storage_0_20_[(_e1145 | 3u)];
                            let _e3025 = bitcast<f32>(_e3024);
                            let _e3028 = storage_0_20_[_e1892];
                            if (_e3025 > 0f) {
                                let _e3037 = storage_0_20_[(_e1145 | 1u)];
                                let _e3043 = storage_0_20_[(_e1145 | 2u)];
                                let _e3047 = storage_0_20_[_e1892];
                                let _e3052 = (((bitcast<f32>(_e3047) - _e3025) * 0.25f) / _e3025);
                                let _e3054 = (1f - _e3052);
                                let _e3056 = select(_e3014, _e3052, (_e3014 < _e3052));
                                let _e3060 = select(_e3019, _e3052, (_e3019 < _e3052));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3060, _e3054, (_e3060 > _e3054)) * _e3025) + bitcast<f32>(_e3043));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3056, _e3054, (_e3056 > _e3054)) * _e3025) + bitcast<f32>(_e3037));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3028));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e3019;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e3014;
                            }
                            let _e3075 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3077 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3079 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3086 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3079, _e3077), _e3075, ((((((_e149 * bitcast<f32>(_e2954)) + (_e150 * bitcast<f32>(_e2960))) + (_e151 * bitcast<f32>(_e2966))) + bitcast<f32>(_e2972)) / _e3009) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_4 = _e3086;
                        }
                    }
                }
                let _e3089 = _0_u002e_sroa_u002e_0_u002e_0_4;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3089, _e1114, (_e1114 < _e3089));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1114;
            }
            let _e3095 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3095;
            let _e3099 = storage_0_20_[_e1145];
            let _e3100 = bitcast<f32>(_e3099);
            let _e3103 = storage_0_20_[_e1145];
            let _e3104 = bitcast<f32>(_e3103);
            let _e3107 = storage_0_20_[_e1155];
            let _e3110 = storage_0_20_[_e1160];
            let _e3113 = storage_0_20_[_e1165];
            if (_e3104 < 2.5f) {
                _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3107);
                _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3110);
                _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3113);
            } else {
                let _e3126 = storage_0_20_[(_e1145 | 1u)];
                let _e3127 = bitcast<f32>(_e3126);
                let _e3132 = storage_0_20_[(_e1145 | 2u)];
                let _e3133 = bitcast<f32>(_e3132);
                let _e3138 = storage_0_20_[(_e1145 | 3u)];
                let _e3139 = bitcast<f32>(_e3138);
                if (_e3104 < 4f) {
                    let _e3144 = storage_0_20_[_e1394];
                    let _e3147 = storage_0_20_[_e1399];
                    let _e3150 = storage_0_20_[_e1404];
                    let _e3151 = bitcast<f32>(_e3144);
                    let _e3152 = bitcast<f32>(_e3147);
                    let _e3153 = bitcast<f32>(_e3150);
                    let _e3157 = (1f / length(vec3<f32>(_e3151, _e3152, _e3153)));
                    let _e3158 = (_e3157 * _e3151);
                    let _e3159 = (_e3157 * _e3152);
                    let _e3160 = (_e3157 * _e3153);
                    let _e3163 = storage_0_20_[_e1437];
                    let _e3164 = bitcast<f32>(_e3163);
                    let _e3167 = storage_0_20_[_e1431];
                    let _e3168 = bitcast<f32>(_e3167);
                    let _e3169 = bitcast<f32>(_e3107);
                    let _e3170 = bitcast<f32>(_e3110);
                    let _e3171 = bitcast<f32>(_e3113);
                    let _e3172 = (_e149 - _e3169);
                    let _e3173 = (_e150 - _e3170);
                    let _e3174 = (_e151 - _e3171);
                    let _e3178 = (1f / length(vec3<f32>(_e3127, _e3133, _e3139)));
                    let _e3179 = (_e3178 * _e3127);
                    let _e3180 = (_e3178 * _e3133);
                    let _e3181 = (_e3178 * _e3139);
                    let _e3186 = clamp(dot(vec3<f32>(_e3172, _e3173, _e3174), vec3<f32>(_e3158, _e3159, _e3160)), -(_e3164), _e3164);
                    let _e3191 = clamp(dot(vec3<f32>(_e3172, _e3173, _e3174), vec3<f32>(_e3179, _e3180, _e3181)), -(_e3168), _e3168);
                    _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3158 * _e3186) + (_e3179 * _e3191)) + _e3169);
                    _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3159 * _e3186) + (_e3180 * _e3191)) + _e3170);
                    _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3160 * _e3186) + (_e3181 * _e3191)) + _e3171);
                } else {
                    let _e3209 = storage_0_20_[_e1437];
                    let _e3213 = (1f / length(vec3<f32>(_e3127, _e3133, _e3139)));
                    let _e3214 = (_e3213 * _e3127);
                    let _e3215 = (_e3213 * _e3133);
                    let _e3216 = (_e3213 * _e3139);
                    let _e3217 = bitcast<f32>(_e3107);
                    let _e3218 = bitcast<f32>(_e3110);
                    let _e3219 = bitcast<f32>(_e3113);
                    let _e3220 = (_e149 - _e3217);
                    let _e3221 = (_e150 - _e3218);
                    let _e3222 = (_e151 - _e3219);
                    let _e3225 = dot(vec3<f32>(_e3220, _e3221, _e3222), vec3<f32>(_e3214, _e3215, _e3216));
                    let _e3229 = (_e3220 - (_e3225 * _e3214));
                    let _e3230 = (_e3221 - (_e3225 * _e3215));
                    let _e3231 = (_e3222 - (_e3225 * _e3216));
                    let _e3233 = length(vec3<f32>(_e3229, _e3230, _e3231));
                    if (_e3233 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3209) / _e3233), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e3244 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3229 * _e3244) + _e3217);
                    _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3230 * _e3244) + _e3218);
                    _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3231 * _e3244) + _e3219);
                }
            }
            let _e3255 = _5_u002e_sroa_u002e_0_u002e_0_;
            let _e3257 = _5_u002e_sroa_u002e_6_u002e_0_;
            let _e3259 = _5_u002e_sroa_u002e_9_u002e_0_;
            let _e3260 = (_e3255 - _e149);
            let _e3261 = (_e3257 - _e150);
            let _e3262 = (_e3259 - _e151);
            let _e3264 = length(vec3<f32>(_e3260, _e3261, _e3262));
            let _e3270 = (1f / select(_e3264, 0.000001f, (_e3264 < 0.000001f)));
            let _e3278 = select(1f, 0f, (_e3100 < 0.5f));
            let _e3281 = storage_0_20_[_e1394];
            let _e3284 = storage_0_20_[_e1399];
            let _e3287 = storage_0_20_[_e1404];
            let _e3288 = bitcast<f32>(_e3281);
            let _e3289 = bitcast<f32>(_e3284);
            let _e3290 = bitcast<f32>(_e3287);
            let _e3294 = (1f / length(vec3<f32>(_e3288, _e3289, _e3290)));
            let _e3303 = storage_0_20_[_e1145];
            let _e3304 = bitcast<f32>(_e3303);
            if (_e3304 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e3313 = storage_0_20_[_e1437];
                let _e3314 = bitcast<f32>(_e3313);
                if (_e3304 < 4f) {
                    let _e3317 = storage_0_20_[_e1431];
                    let _e3318 = bitcast<f32>(_e3317);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3314 * _e3314) + (_e3318 * _e3318)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e3314;
                }
            }
            let _e3326 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e3329 = (!((_e3100 < 2.5f)) & (_e3326 < 0.000001f));
            let _e3336 = mix(select((_e3294 * _e3288), 0f, _e3329), (_e3260 * _e3270), _e3278);
            let _e3337 = mix(select((_e3294 * _e3289), 0f, _e3329), (_e3261 * _e3270), _e3278);
            let _e3338 = mix(select((_e3294 * _e3290), 1f, _e3329), (_e3262 * _e3270), _e3278);
            let _e3342 = (1f / length(vec3<f32>(_e3336, _e3337, _e3338)));
            let _e3343 = (_e3336 * _e3342);
            let _e3344 = (_e3337 * _e3342);
            let _e3345 = (_e3338 * _e3342);
            let _e3348 = storage_0_20_[_e1145];
            let _e3349 = bitcast<f32>(_e3348);
            if (_e3349 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e3358 = storage_0_20_[_e1437];
                let _e3359 = bitcast<f32>(_e3358);
                if (_e3349 < 4f) {
                    let _e3362 = storage_0_20_[_e1431];
                    let _e3363 = bitcast<f32>(_e3362);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3359 * _e3359) + (_e3363 * _e3363)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e3359;
                }
            }
            let _e3371 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e3371 <= 0f)) {
                let _e3377 = storage_0_20_[_e1145];
                let _e3378 = bitcast<f32>(_e3377);
                let _e3381 = storage_0_20_[_e1155];
                let _e3384 = storage_0_20_[_e1160];
                let _e3387 = storage_0_20_[_e1165];
                if (_e3378 < 2.5f) {
                    _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3381);
                    _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3384);
                    _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3387);
                } else {
                    let _e3400 = storage_0_20_[(_e1145 | 1u)];
                    let _e3401 = bitcast<f32>(_e3400);
                    let _e3406 = storage_0_20_[(_e1145 | 2u)];
                    let _e3407 = bitcast<f32>(_e3406);
                    let _e3412 = storage_0_20_[(_e1145 | 3u)];
                    let _e3413 = bitcast<f32>(_e3412);
                    if (_e3378 < 4f) {
                        let _e3418 = storage_0_20_[_e1394];
                        let _e3421 = storage_0_20_[_e1399];
                        let _e3424 = storage_0_20_[_e1404];
                        let _e3425 = bitcast<f32>(_e3418);
                        let _e3426 = bitcast<f32>(_e3421);
                        let _e3427 = bitcast<f32>(_e3424);
                        let _e3431 = (1f / length(vec3<f32>(_e3425, _e3426, _e3427)));
                        let _e3432 = (_e3431 * _e3425);
                        let _e3433 = (_e3431 * _e3426);
                        let _e3434 = (_e3431 * _e3427);
                        let _e3437 = storage_0_20_[_e1437];
                        let _e3438 = bitcast<f32>(_e3437);
                        let _e3441 = storage_0_20_[_e1431];
                        let _e3442 = bitcast<f32>(_e3441);
                        let _e3443 = bitcast<f32>(_e3381);
                        let _e3444 = bitcast<f32>(_e3384);
                        let _e3445 = bitcast<f32>(_e3387);
                        let _e3446 = (_e149 - _e3443);
                        let _e3447 = (_e150 - _e3444);
                        let _e3448 = (_e151 - _e3445);
                        let _e3452 = (1f / length(vec3<f32>(_e3401, _e3407, _e3413)));
                        let _e3453 = (_e3452 * _e3401);
                        let _e3454 = (_e3452 * _e3407);
                        let _e3455 = (_e3452 * _e3413);
                        let _e3460 = clamp(dot(vec3<f32>(_e3446, _e3447, _e3448), vec3<f32>(_e3432, _e3433, _e3434)), -(_e3438), _e3438);
                        let _e3465 = clamp(dot(vec3<f32>(_e3446, _e3447, _e3448), vec3<f32>(_e3453, _e3454, _e3455)), -(_e3442), _e3442);
                        _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3432 * _e3460) + (_e3453 * _e3465)) + _e3443);
                        _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3433 * _e3460) + (_e3454 * _e3465)) + _e3444);
                        _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3434 * _e3460) + (_e3455 * _e3465)) + _e3445);
                    } else {
                        let _e3483 = storage_0_20_[_e1437];
                        let _e3487 = (1f / length(vec3<f32>(_e3401, _e3407, _e3413)));
                        let _e3488 = (_e3487 * _e3401);
                        let _e3489 = (_e3487 * _e3407);
                        let _e3490 = (_e3487 * _e3413);
                        let _e3491 = bitcast<f32>(_e3381);
                        let _e3492 = bitcast<f32>(_e3384);
                        let _e3493 = bitcast<f32>(_e3387);
                        let _e3494 = (_e149 - _e3491);
                        let _e3495 = (_e150 - _e3492);
                        let _e3496 = (_e151 - _e3493);
                        let _e3499 = dot(vec3<f32>(_e3494, _e3495, _e3496), vec3<f32>(_e3488, _e3489, _e3490));
                        let _e3503 = (_e3494 - (_e3499 * _e3488));
                        let _e3504 = (_e3495 - (_e3499 * _e3489));
                        let _e3505 = (_e3496 - (_e3499 * _e3490));
                        let _e3507 = length(vec3<f32>(_e3503, _e3504, _e3505));
                        if (_e3507 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3483) / _e3507), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e3518 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3503 * _e3518) + _e3491);
                        _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3504 * _e3518) + _e3492);
                        _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3505 * _e3518) + _e3493);
                    }
                }
                let _e3529 = _6_u002e_sroa_u002e_0_u002e_0_;
                let _e3531 = _6_u002e_sroa_u002e_6_u002e_0_;
                let _e3533 = _6_u002e_sroa_u002e_9_u002e_0_;
                let _e3538 = length(vec3<f32>((_e3529 - _e149), (_e3531 - _e150), (_e3533 - _e151)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3371 / select(_e3538, 0.000001f, (_e3538 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e3551 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e3556 = ((_e208 + _e3343) + 0f);
            let _e3558 = ((_e209 + _e3344) + 0f);
            let _e3560 = ((_e210 + _e3345) + 0.000001f);
            let _e3564 = (1f / length(vec3<f32>(_e3556, _e3558, _e3560)));
            let _e3565 = (_e3556 * _e3564);
            let _e3566 = (_e3558 * _e3564);
            let _e3567 = (_e3560 * _e3564);
            let _e3570 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e3343, _e3344, _e3345));
            let _e3574 = select(_e3570, 0.000001f, (_e3570 < 0.000001f));
            if (_e3574 > 0.000001f) {
                let _e3577 = (_e583 + _e3551);
                let _e3581 = select(1f, _e3577, (_e3577 < 1f));
                let _e3584 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e3565, _e3566, _e3567));
                let _e3588 = select(_e3584, 0.000001f, (_e3584 < 0.000001f));
                let _e3591 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e3565, _e3566, _e3567));
                let _e3595 = select(_e3591, 0.000001f, (_e3591 < 0.000001f));
                let _e3596 = mix(_e984, _e838, _e35.y);
                let _e3597 = mix(_e984, _e839, _e35.y);
                let _e3598 = mix(_e984, _e840, _e35.y);
                let _e3602 = pow(abs(0.85714287f), 5f);
                let _e3606 = select(_e3602, -(_e3602), (0.85714287f < 0f));
                let _e3608 = (1f - _e3596);
                let _e3610 = (_e3596 + (_e3608 * _e3606));
                let _e3612 = (1f - _e3597);
                let _e3614 = (_e3597 + (_e3612 * _e3606));
                let _e3616 = (1f - _e3598);
                let _e3618 = (_e3598 + (_e3616 * _e3606));
                let _e3623 = (1f - _e3595);
                let _e3634 = ((_e3595 * pow(abs(_e3623), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3637 = pow(abs(_e3623), 5f);
                let _e3641 = select(_e3637, -(_e3637), (_e3623 < 0f));
                let _e3663 = mix(_e984, _e838, _e35.y);
                let _e3664 = mix(_e984, _e839, _e35.y);
                let _e3665 = mix(_e984, _e840, _e35.y);
                let _e3669 = pow(abs(0.85714287f), 5f);
                let _e3673 = select(_e3669, -(_e3669), (0.85714287f < 0f));
                let _e3675 = (1f - _e3663);
                let _e3677 = (_e3663 + (_e3675 * _e3673));
                let _e3679 = (1f - _e3664);
                let _e3681 = (_e3664 + (_e3679 * _e3673));
                let _e3683 = (1f - _e3665);
                let _e3685 = (_e3665 + (_e3683 * _e3673));
                let _e3699 = ((_e3595 * pow(abs(_e3623), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3702 = pow(abs(_e3623), 5f);
                let _e3706 = select(_e3702, -(_e3702), (_e3623 < 0f));
                let _e3728 = (_e3581 * _e3581);
                let _e3730 = (_e3728 * sqrt(_e994));
                let _e3733 = (_e989 * (_e3728 * sqrt(_e994)));
                let _e3736 = dot(vec3<f32>(_e3565, _e3566, _e3567), vec3<f32>(_e615, _e616, _e617));
                let _e3739 = dot(vec3<f32>(_e3565, _e3566, _e3567), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3741 = (_e3730 * _e3730);
                let _e3744 = (_e3733 * _e3733);
                let _e3747 = (_e3588 * _e3588);
                let _e3748 = (_e3747 + (((_e3736 * _e3736) / _e3741) + ((_e3739 * _e3739) / _e3744)));
                let _e3755 = (1f / (_e3748 * (((_e3730 * 3.1415927f) * _e3733) * _e3748)));
                let _e3758 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                let _e3761 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3764 = dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(_e615, _e616, _e617));
                let _e3767 = dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3773 = (_e3574 * _e3574);
                let _e3793 = (0.5f / max(((_e217 * sqrt(max((_e3773 + ((_e3741 * (_e3764 * _e3764)) + (_e3744 * (_e3767 * _e3767)))), 0.000001f))) + (_e3574 * sqrt(max((_e758 + ((_e3741 * (_e3758 * _e3758)) + (_e3744 * (_e3761 * _e3761)))), 0.000001f)))), 0.000001f));
                let _e3810 = select(_e3581, _e976, (_e3581 < _e976));
                let _e3814 = (1f / length(vec3<f32>(_e998, _e999, _e1000)));
                let _e3821 = (_e3343 - (_e186 * _e3574));
                let _e3822 = (_e3344 - (_e187 * _e3574));
                let _e3823 = (_e3345 - (_e188 * _e3574));
                let _e3827 = (1f / length(vec3<f32>(_e3821, _e3822, _e3823)));
                let _e3833 = dot(vec3<f32>((_e998 * _e3814), (_e999 * _e3814), (_e1000 * _e3814)), vec3<f32>((_e3821 * _e3827), (_e3822 * _e3827), (_e3823 * _e3827)));
                let _e3840 = max((_e3810 * _e3810), 0.000001f);
                let _e3841 = (_e3840 * _e3840);
                let _e3854 = acos(max(_e217, 0f));
                let _e3857 = acos(max(_e3574, 0f));
                let _e3881 = (max((1f - dot(vec3<f32>((max(((_e3596 + (_e3608 * _e3641)) - ((_e3610 - (_e3610 * _e985)) * _e3634)), 0f) * _e829), (max(((_e3597 + (_e3612 * _e3641)) - ((_e3614 - (_e3614 * _e986)) * _e3634)), 0f) * _e829), (max(((_e3598 + (_e3616 * _e3641)) - ((_e3618 - (_e3618 * _e987)) * _e3634)), 0f) * _e829)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e3841 * 0.5f) / (_e3841 + 0.57f))) + (tan(min(_e3854, _e3857)) * ((((_e3841 * 0.45f) / (_e3841 + 0.09f)) * select(0f, _e3833, (_e3833 > 0f))) * sin(max(_e3854, _e3857))))) * 0.31830987f));
                let _e3894 = (_e921 * ((_e815 * ((((max(((_e3663 + (_e3675 * _e3706)) - ((_e3677 - (_e3677 * _e985)) * _e3699)), 0f) * _e829) * _e3755) * _e3793) * _e828)) + (_e815 * (((_e25.x * _e1002) * _e3881) * _e828))));
                let _e3895 = (_e923 * ((_e820 * ((((max(((_e3664 + (_e3679 * _e3706)) - ((_e3681 - (_e3681 * _e986)) * _e3699)), 0f) * _e829) * _e3755) * _e3793) * _e828)) + (_e820 * (((_e25.y * _e1002) * _e3881) * _e828))));
                let _e3896 = (_e925 * ((_e825 * ((((max(((_e3665 + (_e3683 * _e3706)) - ((_e3685 - (_e3685 * _e987)) * _e3699)), 0f) * _e829) * _e3755) * _e3793) * _e828)) + (_e825 * (((_e25.z * _e1002) * _e3881) * _e828))));
                if (_e928 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1128;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1126;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1124;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1122;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1120;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1118;
                } else {
                    let _e3903 = mix(_e984, _e838, _e35.y);
                    let _e3904 = mix(_e984, _e839, _e35.y);
                    let _e3905 = mix(_e984, _e840, _e35.y);
                    let _e3909 = pow(abs(0.85714287f), 5f);
                    let _e3913 = select(_e3909, -(_e3909), (0.85714287f < 0f));
                    let _e3915 = (1f - _e3903);
                    let _e3917 = (_e3903 + (_e3915 * _e3913));
                    let _e3919 = (1f - _e3904);
                    let _e3921 = (_e3904 + (_e3919 * _e3913));
                    let _e3923 = (1f - _e3905);
                    let _e3925 = (_e3905 + (_e3923 * _e3913));
                    let _e3939 = ((_e3595 * pow(abs(_e3623), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3942 = pow(abs(_e3623), 5f);
                    let _e3946 = select(_e3942, -(_e3942), (_e3623 < 0f));
                    let _e3969 = (_e3728 * sqrt(_e994));
                    let _e3972 = (_e989 * (_e3728 * sqrt(_e994)));
                    let _e3975 = dot(vec3<f32>(_e3565, _e3566, _e3567), vec3<f32>(_e615, _e616, _e617));
                    let _e3978 = dot(vec3<f32>(_e3565, _e3566, _e3567), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e3980 = (_e3969 * _e3969);
                    let _e3983 = (_e3972 * _e3972);
                    let _e3986 = (_e3747 + (((_e3975 * _e3975) / _e3980) + ((_e3978 * _e3978) / _e3983)));
                    let _e3993 = (1f / (_e3986 * (((_e3969 * 3.1415927f) * _e3972) * _e3986)));
                    let _e3996 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                    let _e3999 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4002 = dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(_e615, _e616, _e617));
                    let _e4005 = dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4030 = (0.5f / max(((_e217 * sqrt(max((_e3773 + ((_e3980 * (_e4002 * _e4002)) + (_e3983 * (_e4005 * _e4005)))), 0.000001f))) + (_e3574 * sqrt(max((_e758 + ((_e3980 * (_e3996 * _e3996)) + (_e3983 * (_e3999 * _e3999)))), 0.000001f)))), 0.000001f));
                    let _e4046 = (_e921 * (_e815 * ((((max(((_e3903 + (_e3915 * _e3946)) - ((_e3917 - (_e3917 * _e985)) * _e3939)), 0f) * _e829) * _e3993) * _e4030) * _e828)));
                    let _e4047 = (_e923 * (_e820 * ((((max(((_e3904 + (_e3919 * _e3946)) - ((_e3921 - (_e3921 * _e986)) * _e3939)), 0f) * _e829) * _e3993) * _e4030) * _e828)));
                    let _e4048 = (_e925 * (_e825 * ((((max(((_e3905 + (_e3923 * _e3946)) - ((_e3925 - (_e3925 * _e987)) * _e3939)), 0f) * _e829) * _e3993) * _e4030) * _e828)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1128 + (_e2294 * (_e3574 * _e4046)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1126 + (_e2296 * (_e3574 * _e4047)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1124 + (_e2298 * (_e3574 * _e4048)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1122 + (_e2294 * (_e3574 * (_e3894 - _e4046))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1120 + (_e2296 * (_e3574 * (_e3895 - _e4047))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1118 + (_e2298 * (_e3574 * (_e3896 - _e4048))));
                }
                let _e4077 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4079 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4081 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e4083 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4085 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4087 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e846 {
                    let _e4090 = pow(abs(_e3623), 5f);
                    let _e4098 = (_e1015 * sqrt(_e1022));
                    let _e4101 = (_e1017 * (_e1015 * sqrt(_e1022)));
                    let _e4104 = dot(vec3<f32>(_e3565, _e3566, _e3567), vec3<f32>(_e615, _e616, _e617));
                    let _e4107 = dot(vec3<f32>(_e3565, _e3566, _e3567), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4109 = (_e4098 * _e4098);
                    let _e4112 = (_e4101 * _e4101);
                    let _e4115 = (_e3747 + (((_e4104 * _e4104) / _e4109) + ((_e4107 * _e4107) / _e4112)));
                    let _e4125 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                    let _e4128 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4131 = dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(_e615, _e616, _e617));
                    let _e4134 = dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e4161 = ((_e1012 + ((1f - _e1012) * select(_e4090, -(_e4090), (_e3623 < 0f)))) * ((1f / (_e4115 * (((_e4098 * 3.1415927f) * _e4101) * _e4115))) * (0.5f / max(((_e217 * sqrt(max((_e3773 + ((_e4109 * (_e4131 * _e4131)) + (_e4112 * (_e4134 * _e4134)))), 0.000001f))) + (_e3574 * sqrt(max((_e758 + ((_e4109 * (_e4125 * _e4125)) + (_e4112 * (_e4128 * _e4128)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4161 * bitcast<f32>(_e474)) * _e826);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4161 * bitcast<f32>(_e479)) * _e826);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4161 * bitcast<f32>(_e484)) * _e826);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4178 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4180 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4182 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1026 <= 0f)) {
                    let _e4185 = (((_e1031 + -1f) * _e3747) + 1f);
                    let _e4206 = ((_e3595 * ((1f / ((_e1031 * (((1f / _e217) + (1f / _e3574)) + -2f)) + 1f)) * (_e1031 / ((_e4185 * _e4185) * 3.1415927f)))) / max(((_e217 * 4f) * _e3574), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4206 * bitcast<f32>(_e439)) * _e1026);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4206 * bitcast<f32>(_e444)) * _e1026);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4206 * bitcast<f32>(_e449)) * _e1026);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4223 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4225 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4227 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1041 <= 0f)) {
                    let _e4229 = ((_e583 * _e583) * sqrt(_e994));
                    if !((_e1042 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e349), 0.000001f))) / _e1042);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e354), 0.000001f))) / _e1042);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e359), 0.000001f))) / _e1042);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4249 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e4251 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e4253 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e4256 = pow(abs(_e1064), 5f);
                    let _e4265 = (_e4229 * _e4229);
                    let _e4270 = ((_e3747 * (_e4265 + -1f)) + 1f);
                    let _e4276 = (1f - _e4265);
                    let _e4295 = ((1f - (_e984 + ((1f - _e984) * select(_e4256, -(_e4256), (_e1064 < 0f))))) * ((_e4265 / (_e4270 * (_e4270 * 3.1415927f))) * (0.5f / max(((_e217 * sqrt(max((_e4265 + (_e3773 * _e4276)), 0.000001f))) + (_e3574 * sqrt(max((_e4265 + (_e758 * _e4276)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1042 * -(_e4249))) * _e4295) * bitcast<f32>(_e349)) * _e1041);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1042 * -(_e4251))) * _e4295) * bitcast<f32>(_e354)) * _e1041);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1042 * -(_e4253))) * _e4295) * bitcast<f32>(_e359)) * _e1041);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4324 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4326 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4328 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e830 <= 0f)) {
                    let _e4333 = length(vec3<f32>((_e998 - _e3821), (_e999 - _e3822), (_e1000 - _e3823)));
                    let _e4335 = sqrt(3f);
                    let _e4358 = -(_e4333);
                    let _e4366 = (max(((clamp(((_e217 * _e3574) + (((_e762 + max((1f - _e3773), 0f)) - (_e4333 * _e4333)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e399)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1075 * bitcast<f32>(_e394)), 0.000001f)) * _e4335) * _e4358)) * _e4366) * _e841) * _e830);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1075 * bitcast<f32>(_e419)), 0.000001f)) * _e4335) * _e4358)) * _e4366) * _e842) * _e830);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1075 * bitcast<f32>(_e424)), 0.000001f)) * _e4335) * _e4358)) * _e4366) * _e843) * _e830);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4386 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4388 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4390 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1134 + (_e2294 * (_e3574 * (((_e3894 + _e4178) + (_e4223 + _e4324)) + _e4386))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1132 + (_e2296 * (_e3574 * (((_e3895 + _e4180) + (_e4225 + _e4326)) + _e4388))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1130 + (_e2298 * (_e3574 * (((_e3896 + _e4182) + (_e4227 + _e4328)) + _e4390))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4077;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4079;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4081;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4083;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4085;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4087;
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
            let _e4431 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4431;
            let _e4434 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4434;
            let _e4437 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4437;
            let _e4440 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4440;
            let _e4443 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4443;
            let _e4446 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4446;
            let _e4449 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4449;
            let _e4452 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4452;
            let _e4455 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4455;
            let _e4458 = (_e1116 + 1u);
            if (_e4458 == _e944) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4431;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4434;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4437;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4440;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4443;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4446;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4449;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4452;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4455;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3095;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3095;
                k_u002e_sroa_u002e_0_u002e_0_ = _e4458;
                diff_acc_u002e_sroa_u002e_9_ = _e4455;
                diff_acc_u002e_sroa_u002e_6_ = _e4452;
                diff_acc_u002e_sroa_u002e_0_ = _e4449;
                spec_acc_u002e_sroa_u002e_9_ = _e4446;
                spec_acc_u002e_sroa_u002e_6_ = _e4443;
                spec_acc_u002e_sroa_u002e_0_ = _e4440;
                lo_u002e_sroa_u002e_9_ = _e4437;
                lo_u002e_sroa_u002e_6_ = _e4434;
                lo_u002e_sroa_u002e_0_ = _e4431;
                continue;
            }
        }
    }
    let _e4502 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4504 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4506 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4508 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4510 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4512 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4514 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4516 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4518 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4520 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4530 = uniform_struct_0_1_.f0_.x;
    let _e4534 = uniform_struct_0_1_.f0_.y;
    let _e4538 = uniform_struct_0_1_.f0_.z;
    let _e4542 = (_e752 * (mix(_e25.x, (_e25.x * _e829), _e35.y) * _e4530));
    let _e4543 = (_e752 * (mix(_e25.y, (_e25.y * _e829), _e35.y) * _e4534));
    let _e4544 = (_e752 * (mix(_e25.z, (_e25.z * _e829), _e35.y) * _e4538));
    let _e4545 = bitcast<f32>(_e509);
    if !((_e4545 <= 0f)) {
        let _e4549 = ((_e41.x * bitcast<f32>(_e514)) * _e4545);
        let _e4550 = ((_e41.y * bitcast<f32>(_e519)) * _e4545);
        let _e4551 = ((_e35.z * bitcast<f32>(_e524)) * _e4545);
        let _e4553 = (1f - _e217);
        let _e4556 = pow(abs(_e4553), 5f);
        let _e4566 = ((1f - _e826) + ((1f - select(_e4556, -(_e4556), (_e4553 < 0f))) * _e826));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e4549 + ((((_e4549 * bitcast<f32>(_e474)) * _e4566) - _e4549) * _e826));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e4550 + ((((_e4550 * bitcast<f32>(_e479)) * _e4566) - _e4550) * _e826));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e4551 + ((((_e4551 * bitcast<f32>(_e484)) * _e4566) - _e4551) * _e826));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4595 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4597 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4599 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4600 = bitcast<f32>(_e304);
    let _e4605 = ((_e4600 + -1f) / (_e4600 + 1f));
    let _e4606 = (_e4605 * _e4605);
    let _e4614 = (dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e208, _e209, _e210)) * 2f);
    let _e4623 = uniform_struct_0_1_.f4_;
    let _e4628 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e186 * _e4614) - _e208), ((_e187 * _e4614) - _e209), ((_e188 * _e4614) - _e210)), (_e583 * _e4623));
    let _e4634 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e186, _e187, _e188));
    let _e4640 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e217, _e583));
    let _e4645 = uniform_struct_0_1_.f3_;
    let _e4647 = (1f - _e35.y);
    let _e4657 = (_e4628.x * ((mix(_e4606, _e838, _e35.y) * _e4640.x) + _e4640.y));
    let _e4658 = (_e4628.y * ((mix(_e4606, _e839, _e35.y) * _e4640.x) + _e4640.y));
    let _e4659 = (_e4628.z * ((mix(_e4606, _e840, _e35.y) * _e4640.x) + _e4640.y));
    let _e4663 = max((1f - _e4640.y), 0f);
    let _e4676 = (_e752 * (_e4645 * (_e4657 + (((_e25.x * _e4647) * _e4634.x) * _e4663))));
    let _e4677 = (_e752 * (_e4645 * (_e4658 + (((_e25.y * _e4647) * _e4634.y) * _e4663))));
    let _e4678 = (_e752 * (_e4645 * (_e4659 + (((_e25.z * _e4647) * _e4634.z) * _e4663))));
    let _e4691 = !((bitcast<f32>(_e539) >= 0.5f));
    let _e4692 = select(_e4595, (((_e4502 + _e4542) + _e4595) + _e4676), _e4691);
    let _e4693 = select(_e4597, (((_e4504 + _e4543) + _e4597) + _e4677), _e4691);
    let _e4694 = select(_e4599, (((_e4506 + _e4544) + _e4599) + _e4678), _e4691);
    let _e4698 = ((_e4692 <= _e4692) && (0f <= 0f));
    if _e4698 {
        if (abs(_e4692) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4692;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4708 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4712 = ((_e4693 <= _e4693) && (0f <= 0f));
    if _e4712 {
        if (abs(_e4693) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4693;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4722 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4726 = ((_e4694 <= _e4694) && (0f <= 0f));
    if _e4726 {
        if (abs(_e4694) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4694;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4736 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4698 {
        if !((abs(_e4692) < 1e20f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4748 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4712 {
        if !((abs(_e4693) < 1e20f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4760 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4726 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4764 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4769 = select(0f, 1f, (_e928 == 7u));
        let _e4789 = select(0f, 1f, (_e928 == 3u));
        let _e4794 = select(0f, 1f, (_e928 == 2u));
        let _e4799 = select(0f, 1f, (_e928 == 1u));
        let _e4804 = select(0f, 1f, (_e928 == 0u));
        let _e4806 = (_e4645 * _e4659);
        let _e4810 = (_e4645 * _e4658);
        let _e4814 = (_e4645 * _e4657);
        let _e4819 = select(_e4764, _e4760, (_e4760 > _e4764));
        let _e4821 = select(_e4819, _e4748, (_e4748 > _e4819));
        let _e4832 = select(0f, 1f, (dot(vec3<f32>(_e4708, _e4722, _e4736), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4866 = (_e583 * select(0f, 1f, (_e928 == 4u)));
        let _e4870 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
        let _e4874 = (select(0f, 1f, (_e928 == 6u)) * _e4520);
        fragment_out = vec4<f32>(((_e4874 + (_e4870 + (_e4866 + ((_e4789 * ((_e4514 + _e4542) + (_e4676 - _e4814))) + ((_e4794 * _e4814) + ((_e4799 * _e4508) + (_e4804 * _e4708))))))) + (_e4769 * mix(mix(_e4708, 1f, _e4832), 1f, _e4821))), ((_e4874 + (_e4870 + (_e4866 + ((_e4789 * ((_e4516 + _e4543) + (_e4677 - _e4810))) + ((_e4794 * _e4810) + ((_e4799 * _e4510) + (_e4804 * _e4722))))))) + (_e4769 * mix(mix(_e4722, 0f, _e4832), 0f, _e4821))), ((_e4874 + (_e4870 + (_e4866 + ((_e4789 * ((_e4518 + _e4544) + (_e4678 - _e4806))) + ((_e4794 * _e4806) + ((_e4799 * _e4512) + (_e4804 * _e4736))))))) + (_e4769 * mix(mix(_e4736, 0f, _e4832), 1f, _e4821))), bitcast<f32>(_e529));
        let _e4887 = fragment_out;
        return _e4887;
    }
    if !((abs(_e4694) < 1e20f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4895 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4900 = select(0f, 1f, (_e928 == 7u));
        let _e4920 = select(0f, 1f, (_e928 == 3u));
        let _e4925 = select(0f, 1f, (_e928 == 2u));
        let _e4930 = select(0f, 1f, (_e928 == 1u));
        let _e4935 = select(0f, 1f, (_e928 == 0u));
        let _e4937 = (_e4645 * _e4659);
        let _e4941 = (_e4645 * _e4658);
        let _e4945 = (_e4645 * _e4657);
        let _e4950 = select(_e4895, _e4760, (_e4760 > _e4895));
        let _e4952 = select(_e4950, _e4748, (_e4748 > _e4950));
        let _e4963 = select(0f, 1f, (dot(vec3<f32>(_e4708, _e4722, _e4736), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4997 = (_e583 * select(0f, 1f, (_e928 == 4u)));
        let _e5001 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
        let _e5005 = (select(0f, 1f, (_e928 == 6u)) * _e4520);
        fragment_out = vec4<f32>(((_e5005 + (_e5001 + (_e4997 + ((_e4920 * ((_e4514 + _e4542) + (_e4676 - _e4945))) + ((_e4925 * _e4945) + ((_e4930 * _e4508) + (_e4935 * _e4708))))))) + (_e4900 * mix(mix(_e4708, 1f, _e4963), 1f, _e4952))), ((_e5005 + (_e5001 + (_e4997 + ((_e4920 * ((_e4516 + _e4543) + (_e4677 - _e4941))) + ((_e4925 * _e4941) + ((_e4930 * _e4510) + (_e4935 * _e4722))))))) + (_e4900 * mix(mix(_e4722, 0f, _e4963), 0f, _e4952))), ((_e5005 + (_e5001 + (_e4997 + ((_e4920 * ((_e4518 + _e4544) + (_e4678 - _e4937))) + ((_e4925 * _e4937) + ((_e4930 * _e4512) + (_e4935 * _e4736))))))) + (_e4900 * mix(mix(_e4736, 0f, _e4963), 1f, _e4952))), bitcast<f32>(_e529));
        let _e5018 = fragment_out;
        return _e5018;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e5022 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e5027 = select(0f, 1f, (_e928 == 7u));
    let _e5047 = select(0f, 1f, (_e928 == 3u));
    let _e5052 = select(0f, 1f, (_e928 == 2u));
    let _e5057 = select(0f, 1f, (_e928 == 1u));
    let _e5062 = select(0f, 1f, (_e928 == 0u));
    let _e5064 = (_e4645 * _e4659);
    let _e5068 = (_e4645 * _e4658);
    let _e5072 = (_e4645 * _e4657);
    let _e5077 = select(_e5022, _e4760, (_e4760 > _e5022));
    let _e5079 = select(_e5077, _e4748, (_e4748 > _e5077));
    let _e5090 = select(0f, 1f, (dot(vec3<f32>(_e4708, _e4722, _e4736), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e5124 = (_e583 * select(0f, 1f, (_e928 == 4u)));
    let _e5128 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
    let _e5132 = (select(0f, 1f, (_e928 == 6u)) * _e4520);
    fragment_out = vec4<f32>(((_e5132 + (_e5128 + (_e5124 + ((_e5047 * ((_e4514 + _e4542) + (_e4676 - _e5072))) + ((_e5052 * _e5072) + ((_e5057 * _e4508) + (_e5062 * _e4708))))))) + (_e5027 * mix(mix(_e4708, 1f, _e5090), 1f, _e5079))), ((_e5132 + (_e5128 + (_e5124 + ((_e5047 * ((_e4516 + _e4543) + (_e4677 - _e5068))) + ((_e5052 * _e5068) + ((_e5057 * _e4510) + (_e5062 * _e4722))))))) + (_e5027 * mix(mix(_e4722, 0f, _e5090), 0f, _e5079))), ((_e5132 + (_e5128 + (_e5124 + ((_e5047 * ((_e4518 + _e4544) + (_e4678 - _e5064))) + ((_e5052 * _e5064) + ((_e5057 * _e4512) + (_e5062 * _e4736))))))) + (_e5027 * mix(mix(_e4736, 0f, _e5090), 1f, _e5079))), bitcast<f32>(_e529));
    let _e5145 = fragment_out;
    return _e5145;
}
