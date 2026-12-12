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
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _15_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_5_u002e_0_: f32;
    var _15_u002e_sroa_u002e_8_u002e_0_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var _4_u002e_sroa_u002e_0_u002e_0_: f32;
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
        let _e988 = (_e583 * _e583);
        let _e990 = (1f - bitcast<f32>(_e309));
        let _e995 = (2f / ((_e990 * _e990) + 1f));
        let _e997 = select(_e583, _e976, (_e583 < _e976));
        let _e1001 = (_e208 - (_e186 * _e217));
        let _e1002 = (_e209 - (_e187 * _e217));
        let _e1003 = (_e210 - (_e188 * _e217));
        let _e1006 = (1f - _e35.y);
        let _e1011 = max((_e997 * _e997), 0.000001f);
        let _e1012 = (_e1011 * _e1011);
        let _e1030 = bitcast<f32>(_e459);
        let _e1031 = (_e835 * _e835);
        let _e1034 = (_e1030 * _e1030);
        let _e1036 = (1f - bitcast<f32>(_e464));
        let _e1041 = (2f / ((_e1036 * _e1036) + 1f));
        let _e1045 = bitcast<f32>(_e429);
        let _e1049 = bitcast<f32>(_e434);
        let _e1050 = (_e1049 * _e1049);
        let _e1060 = bitcast<f32>(_e329);
        let _e1061 = bitcast<f32>(_e334);
        let _e1082 = select(0.999999f, (1f - _e213), _e215);
        let _e1093 = bitcast<f32>(_e389);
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
            let _e1132 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1134 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1136 = diff_acc_u002e_sroa_u002e_9_;
            let _e1138 = diff_acc_u002e_sroa_u002e_6_;
            let _e1140 = diff_acc_u002e_sroa_u002e_0_;
            let _e1142 = spec_acc_u002e_sroa_u002e_9_;
            let _e1144 = spec_acc_u002e_sroa_u002e_6_;
            let _e1146 = spec_acc_u002e_sroa_u002e_0_;
            let _e1148 = lo_u002e_sroa_u002e_9_;
            let _e1150 = lo_u002e_sroa_u002e_6_;
            let _e1152 = lo_u002e_sroa_u002e_0_;
            if (_e1134 < _e931) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1134;
            } else {
                let _e1158 = storage_0_21_[(((_e934 * _e743) - _e931) + _e1134)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1158;
            }
            let _e1161 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1163 = (_e1161 * 36u);
            let _e1166 = storage_0_20_[_e1163];
            let _e1167 = bitcast<f32>(_e1166);
            let _e1169 = (_e1163 + 8u);
            let _e1172 = storage_0_20_[_e1169];
            let _e1174 = (_e1163 + 9u);
            let _e1177 = storage_0_20_[_e1174];
            let _e1179 = (_e1163 + 10u);
            let _e1182 = storage_0_20_[_e1179];
            let _e1190 = length(vec3<f32>((bitcast<f32>(_e1172) - _e149), (bitcast<f32>(_e1177) - _e150), (bitcast<f32>(_e1182) - _e151)));
            let _e1192 = (_e1167 < 0.5f);
            let _e1195 = select(1f, 0f, _e1192);
            let _e1197 = (_e1163 + 16u);
            let _e1200 = storage_0_20_[_e1197];
            let _e1201 = bitcast<f32>(_e1200);
            let _e1213 = storage_0_20_[(_e1163 + 12u)];
            let _e1218 = storage_0_20_[(_e1163 + 13u)];
            let _e1223 = storage_0_20_[(_e1163 + 14u)];
            let _e1228 = storage_0_20_[(_e1163 + 15u)];
            let _e1229 = bitcast<f32>(_e1228);
            let _e1232 = storage_0_20_[_e1169];
            let _e1235 = storage_0_20_[_e1174];
            let _e1238 = storage_0_20_[_e1179];
            let _e1240 = (_e149 - bitcast<f32>(_e1232));
            let _e1242 = (_e150 - bitcast<f32>(_e1235));
            let _e1244 = (_e151 - bitcast<f32>(_e1238));
            let _e1248 = (1f / length(vec3<f32>(_e1240, _e1242, _e1244)));
            let _e1253 = (_e1163 + 4u);
            let _e1256 = storage_0_20_[_e1253];
            let _e1258 = (_e1163 + 5u);
            let _e1261 = storage_0_20_[_e1258];
            let _e1263 = (_e1163 + 6u);
            let _e1266 = storage_0_20_[_e1263];
            let _e1267 = bitcast<f32>(_e1256);
            let _e1268 = bitcast<f32>(_e1261);
            let _e1269 = bitcast<f32>(_e1266);
            let _e1273 = (1f / length(vec3<f32>(_e1267, _e1268, _e1269)));
            let _e1284 = storage_0_20_[(_e1163 + 18u)];
            let _e1290 = storage_0_20_[(_e1163 + 17u)];
            let _e1297 = select(1f, 0f, (_e1167 < 1.5f));
            let _e1299 = mix(1f, smoothstep(bitcast<f32>(_e1284), bitcast<f32>(_e1290), dot(vec3<f32>((_e1273 * _e1267), (_e1273 * _e1268), (_e1273 * _e1269)), vec3<f32>((_e1240 * _e1248), (_e1242 * _e1248), (_e1244 * _e1248)))), _e1297);
            let _e1300 = (_e1190 * _e1190);
            let _e1315 = (mix(1f, (1f - smoothstep((_e1201 * 0.99f), _e1201, _e1190)), _e1195) * mix(1f, (1f / select(_e1300, 0.000001f, (_e1300 < 0.000001f))), _e1195));
            let _e1319 = (_e1299 * ((bitcast<f32>(_e1213) * _e1229) * _e1315));
            let _e1320 = (_e1299 * ((bitcast<f32>(_e1218) * _e1229) * _e1315));
            let _e1321 = (_e1299 * ((bitcast<f32>(_e1223) * _e1229) * _e1315));
            let _e1325 = select((1f - _e1297), 0f, _e1192);
            if (((1f - _e1195) * select(1f, 0f, (_e1201 < 0.5f))) > 0.5f) {
                let _e1340 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1345 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1350 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1353 = dot(vec3<f32>((_e149 - _e192), (_e150 - _e196), (_e151 - _e200)), vec3<f32>(_e1340, _e1345, _e1350));
                let _e1358 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1363 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1368 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1373 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1377 = uniform_struct_0_1_.f6_.f3_;
                let _e1381 = select(1f, 0f, (_e1353 < _e1363));
                let _e1385 = select(1f, 0f, (_e1353 < _e1368));
                let _e1389 = select(1f, 0f, (_e1353 < _e1373));
                let _e1392 = u32(((_e1381 + _e1385) + _e1389));
                let _e1395 = mix(mix(mix(_e1363, _e1368, _e1381), _e1373, _e1385), _e1377, _e1389);
                let _e1405 = uniform_struct_0_1_.f6_.f0_[_e1392].f0_.x;
                let _e1412 = uniform_struct_0_1_.f6_.f0_[_e1392].f1_.x;
                let _e1419 = uniform_struct_0_1_.f6_.f0_[_e1392].f2_.x;
                let _e1426 = uniform_struct_0_1_.f6_.f0_[_e1392].f3_.x;
                let _e1439 = uniform_struct_0_1_.f6_.f0_[_e1392].f0_.y;
                let _e1446 = uniform_struct_0_1_.f6_.f0_[_e1392].f1_.y;
                let _e1453 = uniform_struct_0_1_.f6_.f0_[_e1392].f2_.y;
                let _e1460 = uniform_struct_0_1_.f6_.f0_[_e1392].f3_.y;
                let _e1473 = uniform_struct_0_1_.f6_.f0_[_e1392].f0_.z;
                let _e1480 = uniform_struct_0_1_.f6_.f0_[_e1392].f1_.z;
                let _e1487 = uniform_struct_0_1_.f6_.f0_[_e1392].f2_.z;
                let _e1494 = uniform_struct_0_1_.f6_.f0_[_e1392].f3_.z;
                let _e1507 = uniform_struct_0_1_.f6_.f0_[_e1392].f0_.w;
                let _e1514 = uniform_struct_0_1_.f6_.f0_[_e1392].f1_.w;
                let _e1521 = uniform_struct_0_1_.f6_.f0_[_e1392].f2_.w;
                let _e1528 = uniform_struct_0_1_.f6_.f0_[_e1392].f3_.w;
                let _e1534 = (_e1528 + (((_e149 * _e1507) + (_e150 * _e1514)) + (_e151 * _e1521)));
                let _e1551 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1426 + (((_e149 * _e1405) + (_e150 * _e1412)) + (_e151 * _e1419))) / _e1534) * 0.5f) + 0.5f), (0.5f - (((_e1460 + (((_e149 * _e1439) + (_e150 * _e1446)) + (_e151 * _e1453))) / _e1534) * 0.5f))), _e1392, (((_e1494 + (((_e149 * _e1473) + (_e150 * _e1480)) + (_e151 * _e1487))) / _e1534) + -0.001f));
                if (_e1392 < 3u) {
                    let _e1556 = ((_e1395 - mix(mix(mix(_e1358, _e1363, _e1381), _e1368, _e1385), _e1373, _e1389)) * 0.08f);
                    let _e1562 = ((_e1395 - _e1353) / select(_e1556, 0.000001f, (_e1556 < 0.000001f)));
                    let _e1566 = select(_e1562, 0f, (_e1562 < 0f));
                    let _e1572 = (_e1392 + 1u);
                    let _e1579 = uniform_struct_0_1_.f6_.f0_[_e1572].f0_.x;
                    let _e1586 = uniform_struct_0_1_.f6_.f0_[_e1572].f1_.x;
                    let _e1593 = uniform_struct_0_1_.f6_.f0_[_e1572].f2_.x;
                    let _e1600 = uniform_struct_0_1_.f6_.f0_[_e1572].f3_.x;
                    let _e1613 = uniform_struct_0_1_.f6_.f0_[_e1572].f0_.y;
                    let _e1620 = uniform_struct_0_1_.f6_.f0_[_e1572].f1_.y;
                    let _e1627 = uniform_struct_0_1_.f6_.f0_[_e1572].f2_.y;
                    let _e1634 = uniform_struct_0_1_.f6_.f0_[_e1572].f3_.y;
                    let _e1647 = uniform_struct_0_1_.f6_.f0_[_e1572].f0_.z;
                    let _e1654 = uniform_struct_0_1_.f6_.f0_[_e1572].f1_.z;
                    let _e1661 = uniform_struct_0_1_.f6_.f0_[_e1572].f2_.z;
                    let _e1668 = uniform_struct_0_1_.f6_.f0_[_e1572].f3_.z;
                    let _e1681 = uniform_struct_0_1_.f6_.f0_[_e1572].f0_.w;
                    let _e1688 = uniform_struct_0_1_.f6_.f0_[_e1572].f1_.w;
                    let _e1695 = uniform_struct_0_1_.f6_.f0_[_e1572].f2_.w;
                    let _e1702 = uniform_struct_0_1_.f6_.f0_[_e1572].f3_.w;
                    let _e1708 = (_e1702 + (((_e149 * _e1681) + (_e150 * _e1688)) + (_e151 * _e1695)));
                    let _e1725 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1600 + (((_e149 * _e1579) + (_e150 * _e1586)) + (_e151 * _e1593))) / _e1708) * 0.5f) + 0.5f), (0.5f - (((_e1634 + (((_e149 * _e1613) + (_e150 * _e1620)) + (_e151 * _e1627))) / _e1708) * 0.5f))), _e1572, (((_e1668 + (((_e149 * _e1647) + (_e150 * _e1654)) + (_e151 * _e1661))) / _e1708) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1725, _e1551, select(_e1566, 1f, (_e1566 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1551;
                }
                let _e1730 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1319 * _e1730);
                radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1320 * _e1730);
                radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1321 * _e1730);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1319;
                radiance_u002e_sroa_u002e_12_u002e_0_ = _e1320;
                radiance_u002e_sroa_u002e_20_u002e_0_ = _e1321;
            }
            let _e1741 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1743 = radiance_u002e_sroa_u002e_12_u002e_0_;
            let _e1745 = radiance_u002e_sroa_u002e_20_u002e_0_;
            let _e1747 = (_e1163 + 19u);
            let _e1750 = storage_0_20_[_e1747];
            if !((bitcast<f32>(_e1750) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1741;
                radiance_u002e_sroa_u002e_12_u002e_2_ = _e1743;
                radiance_u002e_sroa_u002e_20_u002e_2_ = _e1745;
            } else {
                if !((_e1325 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1741;
                    radiance_u002e_sroa_u002e_12_u002e_1_ = _e1743;
                    radiance_u002e_sroa_u002e_20_u002e_1_ = _e1745;
                } else {
                    let _e1768 = storage_0_20_[(_e1163 + 20u)];
                    let _e1774 = storage_0_20_[(_e1163 + 24u)];
                    let _e1780 = storage_0_20_[(_e1163 + 28u)];
                    let _e1786 = storage_0_20_[(_e1163 + 32u)];
                    let _e1798 = storage_0_20_[(_e1163 + 21u)];
                    let _e1804 = storage_0_20_[(_e1163 + 25u)];
                    let _e1810 = storage_0_20_[(_e1163 + 29u)];
                    let _e1816 = storage_0_20_[(_e1163 + 33u)];
                    let _e1828 = storage_0_20_[(_e1163 + 22u)];
                    let _e1834 = storage_0_20_[(_e1163 + 26u)];
                    let _e1840 = storage_0_20_[(_e1163 + 30u)];
                    let _e1846 = storage_0_20_[(_e1163 + 34u)];
                    let _e1858 = storage_0_20_[(_e1163 + 23u)];
                    let _e1864 = storage_0_20_[(_e1163 + 27u)];
                    let _e1870 = storage_0_20_[(_e1163 + 31u)];
                    let _e1876 = storage_0_20_[(_e1163 + 35u)];
                    let _e1883 = ((((_e149 * bitcast<f32>(_e1858)) + (_e150 * bitcast<f32>(_e1864))) + (_e151 * bitcast<f32>(_e1870))) + bitcast<f32>(_e1876));
                    let _e1888 = (((((((_e149 * bitcast<f32>(_e1768)) + (_e150 * bitcast<f32>(_e1774))) + (_e151 * bitcast<f32>(_e1780))) + bitcast<f32>(_e1786)) / _e1883) * 0.5f) + 0.5f);
                    let _e1893 = (0.5f - ((((((_e149 * bitcast<f32>(_e1798)) + (_e150 * bitcast<f32>(_e1804))) + (_e151 * bitcast<f32>(_e1810))) + bitcast<f32>(_e1816)) / _e1883) * 0.5f));
                    let _e1898 = storage_0_20_[(_e1163 | 3u)];
                    let _e1899 = bitcast<f32>(_e1898);
                    let _e1902 = storage_0_20_[_e1747];
                    if (_e1899 > 0f) {
                        let _e1911 = storage_0_20_[(_e1163 | 1u)];
                        let _e1917 = storage_0_20_[(_e1163 | 2u)];
                        let _e1921 = storage_0_20_[_e1747];
                        let _e1926 = (((bitcast<f32>(_e1921) - _e1899) * 0.25f) / _e1899);
                        let _e1928 = (1f - _e1926);
                        let _e1930 = select(_e1888, _e1926, (_e1888 < _e1926));
                        let _e1934 = select(_e1893, _e1926, (_e1893 < _e1926));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1934, _e1928, (_e1934 > _e1928)) * _e1899) + bitcast<f32>(_e1917));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1930, _e1928, (_e1930 > _e1928)) * _e1899) + bitcast<f32>(_e1911));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1902));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1893;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1888;
                    }
                    let _e1949 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1951 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1953 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1960 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e1953, _e1951), _e1949, ((((((_e149 * bitcast<f32>(_e1828)) + (_e150 * bitcast<f32>(_e1834))) + (_e151 * bitcast<f32>(_e1840))) + bitcast<f32>(_e1846)) / _e1883) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1741 * _e1960);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1743 * _e1960);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1745 * _e1960);
                }
                let _e1968 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1970 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e1972 = radiance_u002e_sroa_u002e_20_u002e_1_;
                if (_e1325 > 0.5f) {
                    let _e1977 = storage_0_20_[_e1169];
                    let _e1980 = storage_0_20_[_e1174];
                    let _e1983 = storage_0_20_[_e1179];
                    let _e1985 = (_e149 - bitcast<f32>(_e1977));
                    let _e1987 = (_e150 - bitcast<f32>(_e1980));
                    let _e1989 = (_e151 - bitcast<f32>(_e1983));
                    let _e1990 = abs(_e1985);
                    let _e1991 = abs(_e1987);
                    let _e1993 = select(_e1990, _e1991, (_e1991 > _e1990));
                    let _e1994 = abs(_e1989);
                    let _e1999 = storage_0_20_[_e1197];
                    let _e2005 = select(bitcast<f32>(_e1999), 1f, (bitcast<f32>(_e1999) < 1f));
                    let _e2007 = (_e2005 + -0.1f);
                    let _e2015 = (((_e2005 / _e2007) - ((_e2005 * 0.1f) / (select(_e1993, _e1994, (_e1994 > _e1993)) * _e2007))) + -0.001f);
                    let _e2020 = storage_0_20_[(_e1163 | 3u)];
                    let _e2021 = bitcast<f32>(_e2020);
                    if (_e2021 > 0f) {
                        let _e2024 = abs(_e1985);
                        let _e2025 = abs(_e1987);
                        let _e2026 = abs(_e1989);
                        let _e2028 = select(_e2025, _e2026, (_e2026 > _e2025));
                        let _e2030 = select(_e2024, _e2028, (_e2028 > _e2024));
                        let _e2031 = -(_e1989);
                        let _e2032 = -(_e1987);
                        if ((_e2024 >= _e2025) & (_e2024 >= _e2026)) {
                            if (_e1985 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2032;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1989;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2032;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2031;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e2025 >= _e2026)) {
                                if (_e1989 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2032;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1985);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2032;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1985;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1987 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2031;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1985;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1989;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1985;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2070 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2072 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2074 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2079 = (((_e2072 / _e2030) * 0.5f) + 0.5f);
                        let _e2084 = (((_e2070 / _e2030) * 0.5f) + 0.5f);
                        let _e2089 = storage_0_20_[(_e1163 | 1u)];
                        let _e2095 = storage_0_20_[(_e1163 | 2u)];
                        let _e2099 = storage_0_20_[_e1747];
                        let _e2100 = bitcast<f32>(_e2099);
                        let _e2104 = (((_e2100 - _e2021) * 0.25f) / _e2021);
                        let _e2106 = (1f - _e2104);
                        let _e2108 = select(_e2079, _e2104, (_e2079 < _e2104));
                        let _e2112 = select(_e2084, _e2104, (_e2084 < _e2104));
                        let _e2125 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2074 * _e2100) + bitcast<f32>(_e2089)) + (select(_e2108, _e2106, (_e2108 > _e2106)) * _e2021)), ((select(_e2112, _e2106, (_e2112 > _e2106)) * _e2021) + bitcast<f32>(_e2095))), 0u, _e2015);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2125;
                    } else {
                        let _e2129 = storage_0_20_[_e1747];
                        let _e2135 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e1985, _e1987, _e1989), u32(bitcast<f32>(_e2129)), _e2015);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2135;
                    }
                    let _e2138 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1968 * _e2138);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e1970 * _e2138);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e1972 * _e2138);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1968;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1970;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1972;
                }
            }
            let _e2149 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2151 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e2153 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e928 == 6u) {
                let _e2156 = storage_0_20_[_e1163];
                let _e2157 = bitcast<f32>(_e2156);
                let _e2160 = storage_0_20_[_e1197];
                let _e2164 = storage_0_20_[_e1747];
                let _e2169 = select(1f, 0f, (_e2157 < 0.5f));
                if (((1f - _e2169) * select(1f, 0f, (bitcast<f32>(_e2160) < 0.5f))) > 0.5f) {
                    let _e2186 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2191 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2196 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2199 = dot(vec3<f32>((_e149 - _e192), (_e150 - _e196), (_e151 - _e200)), vec3<f32>(_e2186, _e2191, _e2196));
                    let _e2204 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2209 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2214 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2219 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2223 = uniform_struct_0_1_.f6_.f3_;
                    let _e2227 = select(1f, 0f, (_e2199 < _e2209));
                    let _e2231 = select(1f, 0f, (_e2199 < _e2214));
                    let _e2235 = select(1f, 0f, (_e2199 < _e2219));
                    let _e2238 = u32(((_e2227 + _e2231) + _e2235));
                    let _e2241 = mix(mix(mix(_e2209, _e2214, _e2227), _e2219, _e2231), _e2223, _e2235);
                    let _e2251 = uniform_struct_0_1_.f6_.f0_[_e2238].f0_.x;
                    let _e2258 = uniform_struct_0_1_.f6_.f0_[_e2238].f1_.x;
                    let _e2265 = uniform_struct_0_1_.f6_.f0_[_e2238].f2_.x;
                    let _e2272 = uniform_struct_0_1_.f6_.f0_[_e2238].f3_.x;
                    let _e2285 = uniform_struct_0_1_.f6_.f0_[_e2238].f0_.y;
                    let _e2292 = uniform_struct_0_1_.f6_.f0_[_e2238].f1_.y;
                    let _e2299 = uniform_struct_0_1_.f6_.f0_[_e2238].f2_.y;
                    let _e2306 = uniform_struct_0_1_.f6_.f0_[_e2238].f3_.y;
                    let _e2319 = uniform_struct_0_1_.f6_.f0_[_e2238].f0_.z;
                    let _e2326 = uniform_struct_0_1_.f6_.f0_[_e2238].f1_.z;
                    let _e2333 = uniform_struct_0_1_.f6_.f0_[_e2238].f2_.z;
                    let _e2340 = uniform_struct_0_1_.f6_.f0_[_e2238].f3_.z;
                    let _e2353 = uniform_struct_0_1_.f6_.f0_[_e2238].f0_.w;
                    let _e2360 = uniform_struct_0_1_.f6_.f0_[_e2238].f1_.w;
                    let _e2367 = uniform_struct_0_1_.f6_.f0_[_e2238].f2_.w;
                    let _e2374 = uniform_struct_0_1_.f6_.f0_[_e2238].f3_.w;
                    let _e2380 = (_e2374 + (((_e149 * _e2353) + (_e150 * _e2360)) + (_e151 * _e2367)));
                    let _e2397 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2272 + (((_e149 * _e2251) + (_e150 * _e2258)) + (_e151 * _e2265))) / _e2380) * 0.5f) + 0.5f), (0.5f - (((_e2306 + (((_e149 * _e2285) + (_e150 * _e2292)) + (_e151 * _e2299))) / _e2380) * 0.5f))), _e2238, (((_e2340 + (((_e149 * _e2319) + (_e150 * _e2326)) + (_e151 * _e2333))) / _e2380) + -0.001f));
                    if (_e2238 < 3u) {
                        let _e2402 = ((_e2241 - mix(mix(mix(_e2204, _e2209, _e2227), _e2214, _e2231), _e2219, _e2235)) * 0.08f);
                        let _e2408 = ((_e2241 - _e2199) / select(_e2402, 0.000001f, (_e2402 < 0.000001f)));
                        let _e2412 = select(_e2408, 0f, (_e2408 < 0f));
                        let _e2418 = (_e2238 + 1u);
                        let _e2425 = uniform_struct_0_1_.f6_.f0_[_e2418].f0_.x;
                        let _e2432 = uniform_struct_0_1_.f6_.f0_[_e2418].f1_.x;
                        let _e2439 = uniform_struct_0_1_.f6_.f0_[_e2418].f2_.x;
                        let _e2446 = uniform_struct_0_1_.f6_.f0_[_e2418].f3_.x;
                        let _e2459 = uniform_struct_0_1_.f6_.f0_[_e2418].f0_.y;
                        let _e2466 = uniform_struct_0_1_.f6_.f0_[_e2418].f1_.y;
                        let _e2473 = uniform_struct_0_1_.f6_.f0_[_e2418].f2_.y;
                        let _e2480 = uniform_struct_0_1_.f6_.f0_[_e2418].f3_.y;
                        let _e2493 = uniform_struct_0_1_.f6_.f0_[_e2418].f0_.z;
                        let _e2500 = uniform_struct_0_1_.f6_.f0_[_e2418].f1_.z;
                        let _e2507 = uniform_struct_0_1_.f6_.f0_[_e2418].f2_.z;
                        let _e2514 = uniform_struct_0_1_.f6_.f0_[_e2418].f3_.z;
                        let _e2527 = uniform_struct_0_1_.f6_.f0_[_e2418].f0_.w;
                        let _e2534 = uniform_struct_0_1_.f6_.f0_[_e2418].f1_.w;
                        let _e2541 = uniform_struct_0_1_.f6_.f0_[_e2418].f2_.w;
                        let _e2548 = uniform_struct_0_1_.f6_.f0_[_e2418].f3_.w;
                        let _e2554 = (_e2548 + (((_e149 * _e2527) + (_e150 * _e2534)) + (_e151 * _e2541)));
                        let _e2571 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2446 + (((_e149 * _e2425) + (_e150 * _e2432)) + (_e151 * _e2439))) / _e2554) * 0.5f) + 0.5f), (0.5f - (((_e2480 + (((_e149 * _e2459) + (_e150 * _e2466)) + (_e151 * _e2473))) / _e2554) * 0.5f))), _e2418, (((_e2514 + (((_e149 * _e2493) + (_e150 * _e2500)) + (_e151 * _e2507))) / _e2554) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2571, _e2397, select(_e2412, 1f, (_e2412 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e2397;
                    }
                } else {
                    if (bitcast<f32>(_e2164) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                    } else {
                        if ((_e2157 < 1.5f) & (_e2169 > 0.5f)) {
                            let _e2585 = storage_0_20_[_e1169];
                            let _e2588 = storage_0_20_[_e1174];
                            let _e2591 = storage_0_20_[_e1179];
                            let _e2593 = (_e149 - bitcast<f32>(_e2585));
                            let _e2595 = (_e150 - bitcast<f32>(_e2588));
                            let _e2597 = (_e151 - bitcast<f32>(_e2591));
                            let _e2598 = abs(_e2593);
                            let _e2599 = abs(_e2595);
                            let _e2601 = select(_e2598, _e2599, (_e2599 > _e2598));
                            let _e2602 = abs(_e2597);
                            let _e2607 = storage_0_20_[_e1197];
                            let _e2613 = select(bitcast<f32>(_e2607), 1f, (bitcast<f32>(_e2607) < 1f));
                            let _e2615 = (_e2613 + -0.1f);
                            let _e2623 = (((_e2613 / _e2615) - ((_e2613 * 0.1f) / (select(_e2601, _e2602, (_e2602 > _e2601)) * _e2615))) + -0.001f);
                            let _e2628 = storage_0_20_[(_e1163 | 3u)];
                            let _e2629 = bitcast<f32>(_e2628);
                            if (_e2629 > 0f) {
                                let _e2632 = abs(_e2593);
                                let _e2633 = abs(_e2595);
                                let _e2634 = abs(_e2597);
                                let _e2636 = select(_e2633, _e2634, (_e2634 > _e2633));
                                let _e2638 = select(_e2632, _e2636, (_e2636 > _e2632));
                                let _e2639 = -(_e2597);
                                let _e2640 = -(_e2595);
                                if ((_e2632 >= _e2633) & (_e2632 >= _e2634)) {
                                    if (_e2593 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2640;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2597;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2640;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2639;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2633 >= _e2634)) {
                                        if (_e2597 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2640;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2593);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2640;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2593;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2595 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2639;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2593;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2597;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2593;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2678 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2680 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2682 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2687 = (((_e2680 / _e2638) * 0.5f) + 0.5f);
                                let _e2692 = (((_e2678 / _e2638) * 0.5f) + 0.5f);
                                let _e2697 = storage_0_20_[(_e1163 | 1u)];
                                let _e2703 = storage_0_20_[(_e1163 | 2u)];
                                let _e2707 = storage_0_20_[_e1747];
                                let _e2708 = bitcast<f32>(_e2707);
                                let _e2712 = (((_e2708 - _e2629) * 0.25f) / _e2629);
                                let _e2714 = (1f - _e2712);
                                let _e2716 = select(_e2687, _e2712, (_e2687 < _e2712));
                                let _e2720 = select(_e2692, _e2712, (_e2692 < _e2712));
                                let _e2733 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2682 * _e2708) + bitcast<f32>(_e2697)) + (select(_e2716, _e2714, (_e2716 > _e2714)) * _e2629)), ((select(_e2720, _e2714, (_e2720 > _e2714)) * _e2629) + bitcast<f32>(_e2703))), 0u, _e2623);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2733;
                            } else {
                                let _e2737 = storage_0_20_[_e1747];
                                let _e2743 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2593, _e2595, _e2597), u32(bitcast<f32>(_e2737)), _e2623);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2743;
                            }
                        } else {
                            let _e2749 = storage_0_20_[(_e1163 + 20u)];
                            let _e2755 = storage_0_20_[(_e1163 + 24u)];
                            let _e2761 = storage_0_20_[(_e1163 + 28u)];
                            let _e2767 = storage_0_20_[(_e1163 + 32u)];
                            let _e2779 = storage_0_20_[(_e1163 + 21u)];
                            let _e2785 = storage_0_20_[(_e1163 + 25u)];
                            let _e2791 = storage_0_20_[(_e1163 + 29u)];
                            let _e2797 = storage_0_20_[(_e1163 + 33u)];
                            let _e2809 = storage_0_20_[(_e1163 + 22u)];
                            let _e2815 = storage_0_20_[(_e1163 + 26u)];
                            let _e2821 = storage_0_20_[(_e1163 + 30u)];
                            let _e2827 = storage_0_20_[(_e1163 + 34u)];
                            let _e2839 = storage_0_20_[(_e1163 + 23u)];
                            let _e2845 = storage_0_20_[(_e1163 + 27u)];
                            let _e2851 = storage_0_20_[(_e1163 + 31u)];
                            let _e2857 = storage_0_20_[(_e1163 + 35u)];
                            let _e2864 = ((((_e149 * bitcast<f32>(_e2839)) + (_e150 * bitcast<f32>(_e2845))) + (_e151 * bitcast<f32>(_e2851))) + bitcast<f32>(_e2857));
                            let _e2869 = (((((((_e149 * bitcast<f32>(_e2749)) + (_e150 * bitcast<f32>(_e2755))) + (_e151 * bitcast<f32>(_e2761))) + bitcast<f32>(_e2767)) / _e2864) * 0.5f) + 0.5f);
                            let _e2874 = (0.5f - ((((((_e149 * bitcast<f32>(_e2779)) + (_e150 * bitcast<f32>(_e2785))) + (_e151 * bitcast<f32>(_e2791))) + bitcast<f32>(_e2797)) / _e2864) * 0.5f));
                            let _e2879 = storage_0_20_[(_e1163 | 3u)];
                            let _e2880 = bitcast<f32>(_e2879);
                            let _e2883 = storage_0_20_[_e1747];
                            if (_e2880 > 0f) {
                                let _e2892 = storage_0_20_[(_e1163 | 1u)];
                                let _e2898 = storage_0_20_[(_e1163 | 2u)];
                                let _e2902 = storage_0_20_[_e1747];
                                let _e2907 = (((bitcast<f32>(_e2902) - _e2880) * 0.25f) / _e2880);
                                let _e2909 = (1f - _e2907);
                                let _e2911 = select(_e2869, _e2907, (_e2869 < _e2907));
                                let _e2915 = select(_e2874, _e2907, (_e2874 < _e2907));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2915, _e2909, (_e2915 > _e2909)) * _e2880) + bitcast<f32>(_e2898));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2911, _e2909, (_e2911 > _e2909)) * _e2880) + bitcast<f32>(_e2892));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2883));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e2874;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e2869;
                            }
                            let _e2930 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2932 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2934 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2941 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2934, _e2932), _e2930, ((((((_e149 * bitcast<f32>(_e2809)) + (_e150 * bitcast<f32>(_e2815))) + (_e151 * bitcast<f32>(_e2821))) + bitcast<f32>(_e2827)) / _e2864) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2941;
                        }
                    }
                }
                let _e2944 = _0_u002e_sroa_u002e_0_u002e_0_1;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2944, _e1132, (_e1132 < _e2944));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1132;
            }
            let _e2950 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2950;
            let _e2954 = storage_0_20_[_e1169];
            let _e2957 = storage_0_20_[_e1174];
            let _e2960 = storage_0_20_[_e1179];
            let _e2962 = (bitcast<f32>(_e2954) - _e149);
            let _e2964 = (bitcast<f32>(_e2957) - _e150);
            let _e2966 = (bitcast<f32>(_e2960) - _e151);
            let _e2969 = storage_0_20_[_e1163];
            let _e2975 = select(1f, 0f, (bitcast<f32>(_e2969) < 0.5f));
            let _e2978 = storage_0_20_[_e1253];
            let _e2981 = storage_0_20_[_e1258];
            let _e2984 = storage_0_20_[_e1263];
            let _e2985 = bitcast<f32>(_e2978);
            let _e2986 = bitcast<f32>(_e2981);
            let _e2987 = bitcast<f32>(_e2984);
            let _e2991 = (1f / length(vec3<f32>(_e2985, _e2986, _e2987)));
            let _e2998 = (1f / length(vec3<f32>(_e2962, _e2964, _e2966)));
            let _e3002 = mix((_e2991 * _e2985), (_e2962 * _e2998), _e2975);
            let _e3003 = mix((_e2991 * _e2986), (_e2964 * _e2998), _e2975);
            let _e3004 = mix((_e2991 * _e2987), (_e2966 * _e2998), _e2975);
            let _e3008 = (1f / length(vec3<f32>(_e3002, _e3003, _e3004)));
            let _e3009 = (_e3002 * _e3008);
            let _e3010 = (_e3003 * _e3008);
            let _e3011 = (_e3004 * _e3008);
            let _e3016 = ((_e208 + _e3009) + 0f);
            let _e3018 = ((_e209 + _e3010) + 0f);
            let _e3020 = ((_e210 + _e3011) + 0.000001f);
            let _e3024 = (1f / length(vec3<f32>(_e3016, _e3018, _e3020)));
            let _e3025 = (_e3024 * _e3016);
            let _e3026 = (_e3024 * _e3018);
            let _e3027 = (_e3024 * _e3020);
            let _e3030 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e3009, _e3010, _e3011));
            let _e3034 = select(_e3030, 0.000001f, (_e3030 < 0.000001f));
            if (_e3034 > 0.000001f) {
                let _e3039 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e3025, _e3026, _e3027));
                let _e3043 = select(_e3039, 0.000001f, (_e3039 < 0.000001f));
                let _e3046 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e3025, _e3026, _e3027));
                let _e3050 = select(_e3046, 0.000001f, (_e3046 < 0.000001f));
                let _e3051 = mix(_e984, _e838, _e35.y);
                let _e3052 = mix(_e984, _e839, _e35.y);
                let _e3053 = mix(_e984, _e840, _e35.y);
                let _e3057 = pow(abs(0.85714287f), 5f);
                let _e3061 = select(_e3057, -(_e3057), (0.85714287f < 0f));
                let _e3063 = (1f - _e3051);
                let _e3065 = (_e3051 + (_e3063 * _e3061));
                let _e3067 = (1f - _e3052);
                let _e3069 = (_e3052 + (_e3067 * _e3061));
                let _e3071 = (1f - _e3053);
                let _e3073 = (_e3053 + (_e3071 * _e3061));
                let _e3078 = (1f - _e3050);
                let _e3089 = ((_e3050 * pow(abs(_e3078), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3092 = pow(abs(_e3078), 5f);
                let _e3096 = select(_e3092, -(_e3092), (_e3078 < 0f));
                let _e3118 = mix(_e984, _e838, _e35.y);
                let _e3119 = mix(_e984, _e839, _e35.y);
                let _e3120 = mix(_e984, _e840, _e35.y);
                let _e3124 = pow(abs(0.85714287f), 5f);
                let _e3128 = select(_e3124, -(_e3124), (0.85714287f < 0f));
                let _e3130 = (1f - _e3118);
                let _e3132 = (_e3118 + (_e3130 * _e3128));
                let _e3134 = (1f - _e3119);
                let _e3136 = (_e3119 + (_e3134 * _e3128));
                let _e3138 = (1f - _e3120);
                let _e3140 = (_e3120 + (_e3138 * _e3128));
                let _e3154 = ((_e3050 * pow(abs(_e3078), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3157 = pow(abs(_e3078), 5f);
                let _e3161 = select(_e3157, -(_e3157), (_e3078 < 0f));
                let _e3184 = (_e988 * sqrt(_e995));
                let _e3187 = (_e990 * (_e988 * sqrt(_e995)));
                let _e3190 = dot(vec3<f32>(_e3025, _e3026, _e3027), vec3<f32>(_e615, _e616, _e617));
                let _e3193 = dot(vec3<f32>(_e3025, _e3026, _e3027), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3195 = (_e3184 * _e3184);
                let _e3198 = (_e3187 * _e3187);
                let _e3201 = (_e3043 * _e3043);
                let _e3202 = (_e3201 + (((_e3190 * _e3190) / _e3195) + ((_e3193 * _e3193) / _e3198)));
                let _e3209 = (1f / (_e3202 * (((_e3184 * 3.1415927f) * _e3187) * _e3202)));
                let _e3212 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                let _e3215 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3218 = dot(vec3<f32>(_e3009, _e3010, _e3011), vec3<f32>(_e615, _e616, _e617));
                let _e3221 = dot(vec3<f32>(_e3009, _e3010, _e3011), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                let _e3227 = (_e3034 * _e3034);
                let _e3247 = (0.5f / max(((_e217 * sqrt(max((_e3227 + ((_e3195 * (_e3218 * _e3218)) + (_e3198 * (_e3221 * _e3221)))), 0.000001f))) + (_e3034 * sqrt(max((_e758 + ((_e3195 * (_e3212 * _e3212)) + (_e3198 * (_e3215 * _e3215)))), 0.000001f)))), 0.000001f));
                let _e3266 = (1f / length(vec3<f32>(_e1001, _e1002, _e1003)));
                let _e3273 = (_e3009 - (_e186 * _e3034));
                let _e3274 = (_e3010 - (_e187 * _e3034));
                let _e3275 = (_e3011 - (_e188 * _e3034));
                let _e3279 = (1f / length(vec3<f32>(_e3273, _e3274, _e3275)));
                let _e3285 = dot(vec3<f32>((_e1001 * _e3266), (_e1002 * _e3266), (_e1003 * _e3266)), vec3<f32>((_e3273 * _e3279), (_e3274 * _e3279), (_e3275 * _e3279)));
                let _e3290 = acos(max(_e217, 0f));
                let _e3293 = acos(max(_e3034, 0f));
                let _e3317 = (max((1f - dot(vec3<f32>((max(((_e3051 + (_e3063 * _e3096)) - ((_e3065 - (_e3065 * _e985)) * _e3089)), 0f) * _e829), (max(((_e3052 + (_e3067 * _e3096)) - ((_e3069 - (_e3069 * _e986)) * _e3089)), 0f) * _e829), (max(((_e3053 + (_e3071 * _e3096)) - ((_e3073 - (_e3073 * _e987)) * _e3089)), 0f) * _e829)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1012 * 0.5f) / (_e1012 + 0.57f))) + (tan(min(_e3290, _e3293)) * ((((_e1012 * 0.45f) / (_e1012 + 0.09f)) * select(0f, _e3285, (_e3285 > 0f))) * sin(max(_e3290, _e3293))))) * 0.31830987f));
                let _e3330 = (_e921 * ((_e815 * ((((max(((_e3118 + (_e3130 * _e3161)) - ((_e3132 - (_e3132 * _e985)) * _e3154)), 0f) * _e829) * _e3209) * _e3247) * _e828)) + (_e815 * (((_e25.x * _e1006) * _e3317) * _e828))));
                let _e3331 = (_e923 * ((_e820 * ((((max(((_e3119 + (_e3134 * _e3161)) - ((_e3136 - (_e3136 * _e986)) * _e3154)), 0f) * _e829) * _e3209) * _e3247) * _e828)) + (_e820 * (((_e25.y * _e1006) * _e3317) * _e828))));
                let _e3332 = (_e925 * ((_e825 * ((((max(((_e3120 + (_e3138 * _e3161)) - ((_e3140 - (_e3140 * _e987)) * _e3154)), 0f) * _e829) * _e3209) * _e3247) * _e828)) + (_e825 * (((_e25.z * _e1006) * _e3317) * _e828))));
                if (_e928 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1146;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1144;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1142;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1140;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1138;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1136;
                } else {
                    let _e3339 = mix(_e984, _e838, _e35.y);
                    let _e3340 = mix(_e984, _e839, _e35.y);
                    let _e3341 = mix(_e984, _e840, _e35.y);
                    let _e3345 = pow(abs(0.85714287f), 5f);
                    let _e3349 = select(_e3345, -(_e3345), (0.85714287f < 0f));
                    let _e3351 = (1f - _e3339);
                    let _e3353 = (_e3339 + (_e3351 * _e3349));
                    let _e3355 = (1f - _e3340);
                    let _e3357 = (_e3340 + (_e3355 * _e3349));
                    let _e3359 = (1f - _e3341);
                    let _e3361 = (_e3341 + (_e3359 * _e3349));
                    let _e3375 = ((_e3050 * pow(abs(_e3078), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3378 = pow(abs(_e3078), 5f);
                    let _e3382 = select(_e3378, -(_e3378), (_e3078 < 0f));
                    let _e3405 = (_e988 * sqrt(_e995));
                    let _e3408 = (_e990 * (_e988 * sqrt(_e995)));
                    let _e3411 = dot(vec3<f32>(_e3025, _e3026, _e3027), vec3<f32>(_e615, _e616, _e617));
                    let _e3414 = dot(vec3<f32>(_e3025, _e3026, _e3027), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e3416 = (_e3405 * _e3405);
                    let _e3419 = (_e3408 * _e3408);
                    let _e3422 = (_e3201 + (((_e3411 * _e3411) / _e3416) + ((_e3414 * _e3414) / _e3419)));
                    let _e3429 = (1f / (_e3422 * (((_e3405 * 3.1415927f) * _e3408) * _e3422)));
                    let _e3432 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                    let _e3435 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e3438 = dot(vec3<f32>(_e3009, _e3010, _e3011), vec3<f32>(_e615, _e616, _e617));
                    let _e3441 = dot(vec3<f32>(_e3009, _e3010, _e3011), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e3466 = (0.5f / max(((_e217 * sqrt(max((_e3227 + ((_e3416 * (_e3438 * _e3438)) + (_e3419 * (_e3441 * _e3441)))), 0.000001f))) + (_e3034 * sqrt(max((_e758 + ((_e3416 * (_e3432 * _e3432)) + (_e3419 * (_e3435 * _e3435)))), 0.000001f)))), 0.000001f));
                    let _e3482 = (_e921 * (_e815 * ((((max(((_e3339 + (_e3351 * _e3382)) - ((_e3353 - (_e3353 * _e985)) * _e3375)), 0f) * _e829) * _e3429) * _e3466) * _e828)));
                    let _e3483 = (_e923 * (_e820 * ((((max(((_e3340 + (_e3355 * _e3382)) - ((_e3357 - (_e3357 * _e986)) * _e3375)), 0f) * _e829) * _e3429) * _e3466) * _e828)));
                    let _e3484 = (_e925 * (_e825 * ((((max(((_e3341 + (_e3359 * _e3382)) - ((_e3361 - (_e3361 * _e987)) * _e3375)), 0f) * _e829) * _e3429) * _e3466) * _e828)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1146 + (_e2149 * (_e3034 * _e3482)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1144 + (_e2151 * (_e3034 * _e3483)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1142 + (_e2153 * (_e3034 * _e3484)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1140 + (_e2149 * (_e3034 * (_e3330 - _e3482))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1138 + (_e2151 * (_e3034 * (_e3331 - _e3483))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1136 + (_e2153 * (_e3034 * (_e3332 - _e3484))));
                }
                let _e3513 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3515 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3517 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e3519 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3521 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3523 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e846 {
                    let _e3526 = pow(abs(_e3078), 5f);
                    let _e3534 = (_e1034 * sqrt(_e1041));
                    let _e3537 = (_e1036 * (_e1034 * sqrt(_e1041)));
                    let _e3540 = dot(vec3<f32>(_e3025, _e3026, _e3027), vec3<f32>(_e615, _e616, _e617));
                    let _e3543 = dot(vec3<f32>(_e3025, _e3026, _e3027), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e3545 = (_e3534 * _e3534);
                    let _e3548 = (_e3537 * _e3537);
                    let _e3551 = (_e3201 + (((_e3540 * _e3540) / _e3545) + ((_e3543 * _e3543) / _e3548)));
                    let _e3561 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(_e615, _e616, _e617));
                    let _e3564 = dot(vec3<f32>(_e208, _e209, _e210), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e3567 = dot(vec3<f32>(_e3009, _e3010, _e3011), vec3<f32>(_e615, _e616, _e617));
                    let _e3570 = dot(vec3<f32>(_e3009, _e3010, _e3011), vec3<f32>(cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).x, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).y, cross(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e615, _e616, _e617)).z));
                    let _e3597 = ((_e1031 + ((1f - _e1031) * select(_e3526, -(_e3526), (_e3078 < 0f)))) * ((1f / (_e3551 * (((_e3534 * 3.1415927f) * _e3537) * _e3551))) * (0.5f / max(((_e217 * sqrt(max((_e3227 + ((_e3545 * (_e3567 * _e3567)) + (_e3548 * (_e3570 * _e3570)))), 0.000001f))) + (_e3034 * sqrt(max((_e758 + ((_e3545 * (_e3561 * _e3561)) + (_e3548 * (_e3564 * _e3564)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3597 * bitcast<f32>(_e474)) * _e826);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3597 * bitcast<f32>(_e479)) * _e826);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3597 * bitcast<f32>(_e484)) * _e826);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3614 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3616 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3618 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1045 <= 0f)) {
                    let _e3621 = (((_e1050 + -1f) * _e3201) + 1f);
                    let _e3642 = ((_e3050 * ((1f / ((_e1050 * (((1f / _e217) + (1f / _e3034)) + -2f)) + 1f)) * (_e1050 / ((_e3621 * _e3621) * 3.1415927f)))) / max(((_e217 * 4f) * _e3034), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3642 * bitcast<f32>(_e439)) * _e1045);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3642 * bitcast<f32>(_e444)) * _e1045);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3642 * bitcast<f32>(_e449)) * _e1045);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3659 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3661 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3663 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1060 <= 0f)) {
                    let _e3665 = (_e988 * sqrt(_e995));
                    if !((_e1061 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e349), 0.000001f))) / _e1061);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e354), 0.000001f))) / _e1061);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e359), 0.000001f))) / _e1061);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3685 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3687 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3689 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3692 = pow(abs(_e1082), 5f);
                    let _e3701 = (_e3665 * _e3665);
                    let _e3706 = ((_e3201 * (_e3701 + -1f)) + 1f);
                    let _e3712 = (1f - _e3701);
                    let _e3731 = ((1f - (_e984 + ((1f - _e984) * select(_e3692, -(_e3692), (_e1082 < 0f))))) * ((_e3701 / (_e3706 * (_e3706 * 3.1415927f))) * (0.5f / max(((_e217 * sqrt(max((_e3701 + (_e3227 * _e3712)), 0.000001f))) + (_e3034 * sqrt(max((_e3701 + (_e758 * _e3712)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1061 * -(_e3685))) * _e3731) * bitcast<f32>(_e349)) * _e1060);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1061 * -(_e3687))) * _e3731) * bitcast<f32>(_e354)) * _e1060);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1061 * -(_e3689))) * _e3731) * bitcast<f32>(_e359)) * _e1060);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3760 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3762 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3764 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e830 <= 0f)) {
                    let _e3769 = length(vec3<f32>((_e1001 - _e3273), (_e1002 - _e3274), (_e1003 - _e3275)));
                    let _e3771 = sqrt(3f);
                    let _e3794 = -(_e3769);
                    let _e3802 = (max(((clamp(((_e217 * _e3034) + (((_e762 + max((1f - _e3227), 0f)) - (_e3769 * _e3769)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e399)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1093 * bitcast<f32>(_e394)), 0.000001f)) * _e3771) * _e3794)) * _e3802) * _e841) * _e830);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1093 * bitcast<f32>(_e419)), 0.000001f)) * _e3771) * _e3794)) * _e3802) * _e842) * _e830);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1093 * bitcast<f32>(_e424)), 0.000001f)) * _e3771) * _e3794)) * _e3802) * _e843) * _e830);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3822 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3824 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3826 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1152 + (_e2149 * (_e3034 * (((_e3330 + _e3614) + (_e3659 + _e3760)) + _e3822))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1150 + (_e2151 * (_e3034 * (((_e3331 + _e3616) + (_e3661 + _e3762)) + _e3824))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1148 + (_e2153 * (_e3034 * (((_e3332 + _e3618) + (_e3663 + _e3764)) + _e3826))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3513;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3515;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3517;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3519;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3521;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3523;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1152;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1150;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1148;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1146;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1144;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1142;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1140;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1138;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1136;
            }
            let _e3867 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3867;
            let _e3870 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3870;
            let _e3873 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3873;
            let _e3876 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3876;
            let _e3879 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3879;
            let _e3882 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3882;
            let _e3885 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3885;
            let _e3888 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3888;
            let _e3891 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3891;
            let _e3894 = (_e1134 + 1u);
            if (_e3894 == _e944) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3867;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3870;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3873;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3876;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3879;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3882;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3885;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3888;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3891;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2950;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2950;
                k_u002e_sroa_u002e_0_u002e_0_ = _e3894;
                diff_acc_u002e_sroa_u002e_9_ = _e3891;
                diff_acc_u002e_sroa_u002e_6_ = _e3888;
                diff_acc_u002e_sroa_u002e_0_ = _e3885;
                spec_acc_u002e_sroa_u002e_9_ = _e3882;
                spec_acc_u002e_sroa_u002e_6_ = _e3879;
                spec_acc_u002e_sroa_u002e_0_ = _e3876;
                lo_u002e_sroa_u002e_9_ = _e3873;
                lo_u002e_sroa_u002e_6_ = _e3870;
                lo_u002e_sroa_u002e_0_ = _e3867;
                continue;
            }
        }
    }
    let _e3938 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3940 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3942 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3944 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3946 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3948 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3950 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3952 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3954 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3956 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3966 = uniform_struct_0_1_.f0_.x;
    let _e3970 = uniform_struct_0_1_.f0_.y;
    let _e3974 = uniform_struct_0_1_.f0_.z;
    let _e3978 = (_e752 * (mix(_e25.x, (_e25.x * _e829), _e35.y) * _e3966));
    let _e3979 = (_e752 * (mix(_e25.y, (_e25.y * _e829), _e35.y) * _e3970));
    let _e3980 = (_e752 * (mix(_e25.z, (_e25.z * _e829), _e35.y) * _e3974));
    let _e3981 = bitcast<f32>(_e509);
    if !((_e3981 <= 0f)) {
        let _e3985 = ((_e41.x * bitcast<f32>(_e514)) * _e3981);
        let _e3986 = ((_e41.y * bitcast<f32>(_e519)) * _e3981);
        let _e3987 = ((_e35.z * bitcast<f32>(_e524)) * _e3981);
        let _e3989 = (1f - _e217);
        let _e3992 = pow(abs(_e3989), 5f);
        let _e4002 = ((1f - _e826) + ((1f - select(_e3992, -(_e3992), (_e3989 < 0f))) * _e826));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3985 + ((((_e3985 * bitcast<f32>(_e474)) * _e4002) - _e3985) * _e826));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e3986 + ((((_e3986 * bitcast<f32>(_e479)) * _e4002) - _e3986) * _e826));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e3987 + ((((_e3987 * bitcast<f32>(_e484)) * _e4002) - _e3987) * _e826));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4031 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4033 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4035 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4036 = bitcast<f32>(_e304);
    let _e4041 = ((_e4036 + -1f) / (_e4036 + 1f));
    let _e4042 = (_e4041 * _e4041);
    let _e4050 = (dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e208, _e209, _e210)) * 2f);
    let _e4059 = uniform_struct_0_1_.f4_;
    let _e4064 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e186 * _e4050) - _e208), ((_e187 * _e4050) - _e209), ((_e188 * _e4050) - _e210)), (_e583 * _e4059));
    let _e4070 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e186, _e187, _e188));
    let _e4076 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e217, _e583));
    let _e4081 = uniform_struct_0_1_.f3_;
    let _e4083 = (1f - _e35.y);
    let _e4093 = (_e4064.x * ((mix(_e4042, _e838, _e35.y) * _e4076.x) + _e4076.y));
    let _e4094 = (_e4064.y * ((mix(_e4042, _e839, _e35.y) * _e4076.x) + _e4076.y));
    let _e4095 = (_e4064.z * ((mix(_e4042, _e840, _e35.y) * _e4076.x) + _e4076.y));
    let _e4099 = max((1f - _e4076.y), 0f);
    let _e4112 = (_e752 * (_e4081 * (_e4093 + (((_e25.x * _e4083) * _e4070.x) * _e4099))));
    let _e4113 = (_e752 * (_e4081 * (_e4094 + (((_e25.y * _e4083) * _e4070.y) * _e4099))));
    let _e4114 = (_e752 * (_e4081 * (_e4095 + (((_e25.z * _e4083) * _e4070.z) * _e4099))));
    let _e4127 = !((bitcast<f32>(_e539) >= 0.5f));
    let _e4128 = select(_e4031, (((_e3938 + _e3978) + _e4031) + _e4112), _e4127);
    let _e4129 = select(_e4033, (((_e3940 + _e3979) + _e4033) + _e4113), _e4127);
    let _e4130 = select(_e4035, (((_e3942 + _e3980) + _e4035) + _e4114), _e4127);
    let _e4134 = ((_e4128 <= _e4128) && (0f <= 0f));
    if _e4134 {
        if (abs(_e4128) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4128;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4144 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4148 = ((_e4129 <= _e4129) && (0f <= 0f));
    if _e4148 {
        if (abs(_e4129) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4129;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4158 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4162 = ((_e4130 <= _e4130) && (0f <= 0f));
    if _e4162 {
        if (abs(_e4130) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4130;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4172 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4134 {
        if !((abs(_e4128) < 100000000000000000000f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4184 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4148 {
        if !((abs(_e4129) < 100000000000000000000f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4196 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4162 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4200 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4205 = select(0f, 1f, (_e928 == 7u));
        let _e4225 = select(0f, 1f, (_e928 == 3u));
        let _e4230 = select(0f, 1f, (_e928 == 2u));
        let _e4235 = select(0f, 1f, (_e928 == 1u));
        let _e4240 = select(0f, 1f, (_e928 == 0u));
        let _e4242 = (_e4081 * _e4095);
        let _e4246 = (_e4081 * _e4094);
        let _e4250 = (_e4081 * _e4093);
        let _e4255 = select(_e4200, _e4196, (_e4196 > _e4200));
        let _e4257 = select(_e4255, _e4184, (_e4184 > _e4255));
        let _e4268 = select(0f, 1f, (dot(vec3<f32>(_e4144, _e4158, _e4172), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4302 = (_e583 * select(0f, 1f, (_e928 == 4u)));
        let _e4306 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
        let _e4310 = (select(0f, 1f, (_e928 == 6u)) * _e3956);
        fragment_out = vec4<f32>(((_e4310 + (_e4306 + (_e4302 + ((_e4225 * ((_e3950 + _e3978) + (_e4112 - _e4250))) + ((_e4230 * _e4250) + ((_e4235 * _e3944) + (_e4240 * _e4144))))))) + (_e4205 * mix(mix(_e4144, 1f, _e4268), 1f, _e4257))), ((_e4310 + (_e4306 + (_e4302 + ((_e4225 * ((_e3952 + _e3979) + (_e4113 - _e4246))) + ((_e4230 * _e4246) + ((_e4235 * _e3946) + (_e4240 * _e4158))))))) + (_e4205 * mix(mix(_e4158, 0f, _e4268), 0f, _e4257))), ((_e4310 + (_e4306 + (_e4302 + ((_e4225 * ((_e3954 + _e3980) + (_e4114 - _e4242))) + ((_e4230 * _e4242) + ((_e4235 * _e3948) + (_e4240 * _e4172))))))) + (_e4205 * mix(mix(_e4172, 0f, _e4268), 1f, _e4257))), bitcast<f32>(_e529));
        let _e4323 = fragment_out;
        return _e4323;
    }
    if !((abs(_e4130) < 100000000000000000000f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4331 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4336 = select(0f, 1f, (_e928 == 7u));
        let _e4356 = select(0f, 1f, (_e928 == 3u));
        let _e4361 = select(0f, 1f, (_e928 == 2u));
        let _e4366 = select(0f, 1f, (_e928 == 1u));
        let _e4371 = select(0f, 1f, (_e928 == 0u));
        let _e4373 = (_e4081 * _e4095);
        let _e4377 = (_e4081 * _e4094);
        let _e4381 = (_e4081 * _e4093);
        let _e4386 = select(_e4331, _e4196, (_e4196 > _e4331));
        let _e4388 = select(_e4386, _e4184, (_e4184 > _e4386));
        let _e4399 = select(0f, 1f, (dot(vec3<f32>(_e4144, _e4158, _e4172), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4433 = (_e583 * select(0f, 1f, (_e928 == 4u)));
        let _e4437 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
        let _e4441 = (select(0f, 1f, (_e928 == 6u)) * _e3956);
        fragment_out = vec4<f32>(((_e4441 + (_e4437 + (_e4433 + ((_e4356 * ((_e3950 + _e3978) + (_e4112 - _e4381))) + ((_e4361 * _e4381) + ((_e4366 * _e3944) + (_e4371 * _e4144))))))) + (_e4336 * mix(mix(_e4144, 1f, _e4399), 1f, _e4388))), ((_e4441 + (_e4437 + (_e4433 + ((_e4356 * ((_e3952 + _e3979) + (_e4113 - _e4377))) + ((_e4361 * _e4377) + ((_e4366 * _e3946) + (_e4371 * _e4158))))))) + (_e4336 * mix(mix(_e4158, 0f, _e4399), 0f, _e4388))), ((_e4441 + (_e4437 + (_e4433 + ((_e4356 * ((_e3954 + _e3980) + (_e4114 - _e4373))) + ((_e4361 * _e4373) + ((_e4366 * _e3948) + (_e4371 * _e4172))))))) + (_e4336 * mix(mix(_e4172, 0f, _e4399), 1f, _e4388))), bitcast<f32>(_e529));
        let _e4454 = fragment_out;
        return _e4454;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4458 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4463 = select(0f, 1f, (_e928 == 7u));
    let _e4483 = select(0f, 1f, (_e928 == 3u));
    let _e4488 = select(0f, 1f, (_e928 == 2u));
    let _e4493 = select(0f, 1f, (_e928 == 1u));
    let _e4498 = select(0f, 1f, (_e928 == 0u));
    let _e4500 = (_e4081 * _e4095);
    let _e4504 = (_e4081 * _e4094);
    let _e4508 = (_e4081 * _e4093);
    let _e4513 = select(_e4458, _e4196, (_e4196 > _e4458));
    let _e4515 = select(_e4513, _e4184, (_e4184 > _e4513));
    let _e4526 = select(0f, 1f, (dot(vec3<f32>(_e4144, _e4158, _e4172), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e4560 = (_e583 * select(0f, 1f, (_e928 == 4u)));
    let _e4564 = (_e35.y * select(0f, 1f, (_e928 == 5u)));
    let _e4568 = (select(0f, 1f, (_e928 == 6u)) * _e3956);
    fragment_out = vec4<f32>(((_e4568 + (_e4564 + (_e4560 + ((_e4483 * ((_e3950 + _e3978) + (_e4112 - _e4508))) + ((_e4488 * _e4508) + ((_e4493 * _e3944) + (_e4498 * _e4144))))))) + (_e4463 * mix(mix(_e4144, 1f, _e4526), 1f, _e4515))), ((_e4568 + (_e4564 + (_e4560 + ((_e4483 * ((_e3952 + _e3979) + (_e4113 - _e4504))) + ((_e4488 * _e4504) + ((_e4493 * _e3946) + (_e4498 * _e4158))))))) + (_e4463 * mix(mix(_e4158, 0f, _e4526), 0f, _e4515))), ((_e4568 + (_e4564 + (_e4560 + ((_e4483 * ((_e3954 + _e3980) + (_e4114 - _e4500))) + ((_e4488 * _e4500) + ((_e4493 * _e3948) + (_e4498 * _e4172))))))) + (_e4463 * mix(mix(_e4172, 0f, _e4526), 1f, _e4515))), bitcast<f32>(_e529));
    let _e4581 = fragment_out;
    return _e4581;
}
