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
    let _e29 = textureSampleLevel(tex_0_4_, sampler_0_9_, _e21, 0f);
    let _e36 = ((uv.x * 2f) + -1f);
    let _e40 = (1f - (uv.y * 2f));
    let _e44 = uniform_struct_0_0_.f4_.w;
    let _e48 = uniform_struct_0_0_.f5_.w;
    let _e52 = uniform_struct_0_0_.f6_.w;
    let _e56 = uniform_struct_0_0_.f7_.w;
    let _e62 = (_e56 + (((_e36 * _e44) + (_e40 * _e48)) + (_e20 * _e52)));
    let _e66 = uniform_struct_0_0_.f4_.x;
    let _e70 = uniform_struct_0_0_.f5_.x;
    let _e74 = uniform_struct_0_0_.f6_.x;
    let _e78 = uniform_struct_0_0_.f7_.x;
    let _e88 = uniform_struct_0_0_.f4_.y;
    let _e92 = uniform_struct_0_0_.f5_.y;
    let _e96 = uniform_struct_0_0_.f6_.y;
    let _e100 = uniform_struct_0_0_.f7_.y;
    let _e110 = uniform_struct_0_0_.f4_.z;
    let _e114 = uniform_struct_0_0_.f5_.z;
    let _e118 = uniform_struct_0_0_.f6_.z;
    let _e122 = uniform_struct_0_0_.f7_.z;
    let _e129 = ((_e78 + (((_e36 * _e66) + (_e40 * _e70)) + (_e20 * _e74))) / _e62);
    let _e130 = ((_e100 + (((_e36 * _e88) + (_e40 * _e92)) + (_e20 * _e96))) / _e62);
    let _e131 = ((_e122 + (((_e36 * _e110) + (_e40 * _e114)) + (_e20 * _e118))) / _e62);
    let _e137 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), 0i);
    let _e145 = ((1f - abs(_e29.x)) - abs(_e29.y));
    let _e150 = select(0f, -(_e145), (_e145 < 0f));
    let _e154 = -(_e150);
    let _e160 = (_e29.x + select(_e154, _e150, !((_e29.x >= 0f))));
    let _e161 = (_e29.y + select(_e154, _e150, !((_e29.y >= 0f))));
    let _e165 = (1f / length(vec3<f32>(_e160, _e161, _e145)));
    let _e166 = (_e165 * _e160);
    let _e167 = (_e165 * _e161);
    let _e168 = (_e145 * _e165);
    let _e172 = uniform_struct_0_0_.f8_.x;
    let _e176 = uniform_struct_0_0_.f8_.y;
    let _e180 = uniform_struct_0_0_.f8_.z;
    let _e181 = (_e172 - _e129);
    let _e182 = (_e176 - _e130);
    let _e183 = (_e180 - _e131);
    let _e187 = (1f / length(vec3<f32>(_e181, _e182, _e183)));
    let _e188 = (_e181 * _e187);
    let _e189 = (_e182 * _e187);
    let _e190 = (_e183 * _e187);
    let _e193 = dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e188, _e189, _e190));
    let _e195 = (_e193 > 0.000001f);
    let _e197 = select(0.000001f, _e193, _e195);
    let _e199 = ((_e137.x & 4095u) * 80u);
    let _e202 = storage_0_2_[_e199];
    let _e207 = storage_0_2_[(_e199 | 1u)];
    let _e212 = storage_0_2_[(_e199 | 2u)];
    let _e217 = storage_0_2_[(_e199 | 4u)];
    let _e222 = storage_0_2_[(_e199 | 5u)];
    let _e227 = storage_0_2_[(_e199 | 6u)];
    let _e232 = storage_0_2_[(_e199 | 8u)];
    let _e234 = (_e199 | 9u);
    let _e237 = storage_0_2_[_e234];
    let _e238 = bitcast<f32>(_e237);
    let _e239 = dpdx(_e166);
    let _e240 = dpdx(_e167);
    let _e241 = dpdx(_e168);
    let _e242 = dpdy(_e166);
    let _e243 = dpdy(_e167);
    let _e244 = dpdy(_e168);
    let _e255 = (((dot(vec3<f32>(_e239, _e240, _e241), vec3<f32>(_e239, _e240, _e241)) + dot(vec3<f32>(_e242, _e243, _e244), vec3<f32>(_e242, _e243, _e244))) * 0.15f) * 2f);
    let _e260 = (_e238 * _e238);
    let _e262 = ((_e260 * _e260) + select(0.2f, _e255, (_e255 < 0.2f)));
    let _e266 = select(_e262, 0f, (_e262 < 0f));
    let _e270 = select(_e266, 1f, (_e266 > 1f));
    let _e276 = sqrt(sqrt(select(0f, _e270, (_e270 > 0f))));
    let _e284 = storage_0_2_[(_e199 | 10u)];
    let _e289 = storage_0_2_[(_e199 | 11u)];
    let _e294 = storage_0_2_[(_e199 | 12u)];
    let _e299 = storage_0_2_[(_e199 | 13u)];
    let _e304 = storage_0_2_[(_e199 | 14u)];
    let _e309 = storage_0_2_[(_e199 + 16u)];
    let _e314 = storage_0_2_[(_e199 + 17u)];
    let _e329 = storage_0_2_[(_e199 + 20u)];
    let _e334 = storage_0_2_[(_e199 + 21u)];
    let _e339 = storage_0_2_[(_e199 + 22u)];
    let _e364 = storage_0_2_[(_e199 + 28u)];
    let _e369 = storage_0_2_[(_e199 + 29u)];
    let _e374 = storage_0_2_[(_e199 + 30u)];
    let _e379 = storage_0_2_[(_e199 + 31u)];
    let _e384 = storage_0_2_[(_e199 + 32u)];
    let _e389 = storage_0_2_[(_e199 + 33u)];
    let _e394 = storage_0_2_[(_e199 + 34u)];
    let _e399 = storage_0_2_[(_e199 + 36u)];
    let _e404 = storage_0_2_[(_e199 + 37u)];
    let _e409 = storage_0_2_[(_e199 + 40u)];
    let _e414 = storage_0_2_[(_e199 + 41u)];
    let _e419 = storage_0_2_[(_e199 + 44u)];
    let _e424 = storage_0_2_[(_e199 + 45u)];
    let _e429 = storage_0_2_[(_e199 + 46u)];
    let _e434 = storage_0_2_[(_e199 + 48u)];
    let _e439 = storage_0_2_[(_e199 + 49u)];
    let _e444 = storage_0_2_[(_e199 + 50u)];
    let _e449 = storage_0_2_[(_e199 + 51u)];
    let _e454 = storage_0_2_[(_e199 + 52u)];
    let _e459 = storage_0_2_[(_e199 + 53u)];
    let _e464 = storage_0_2_[(_e199 + 54u)];
    let _e469 = storage_0_2_[(_e199 + 56u)];
    let _e474 = storage_0_2_[(_e199 + 60u)];
    let _e479 = storage_0_2_[(_e199 + 61u)];
    let _e484 = storage_0_2_[(_e199 + 62u)];
    let _e489 = storage_0_2_[(_e199 + 64u)];
    let _e494 = storage_0_2_[(_e199 + 68u)];
    let _e499 = storage_0_2_[(_e199 + 69u)];
    let _e504 = storage_0_2_[(_e199 + 70u)];
    let _e509 = storage_0_2_[(_e199 + 72u)];
    let _e519 = storage_0_2_[(_e199 + 74u)];
    let _e542 = (cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(0f, 1f, 0f)).x + 0f);
    let _e544 = (cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(0f, 1f, 0f)).y + 0f);
    let _e546 = (cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
    let _e550 = (1f / length(vec3<f32>(_e542, _e544, _e546)));
    let _e551 = (_e542 * _e550);
    let _e552 = (_e544 * _e550);
    let _e553 = (_e546 * _e550);
    let _e569 = uniform_struct_0_0_.f0_.x;
    let _e573 = uniform_struct_0_0_.f1_.x;
    let _e577 = uniform_struct_0_0_.f2_.x;
    let _e581 = uniform_struct_0_0_.f3_.x;
    let _e591 = uniform_struct_0_0_.f0_.y;
    let _e595 = uniform_struct_0_0_.f1_.y;
    let _e599 = uniform_struct_0_0_.f2_.y;
    let _e603 = uniform_struct_0_0_.f3_.y;
    let _e613 = uniform_struct_0_0_.f0_.w;
    let _e617 = uniform_struct_0_0_.f1_.w;
    let _e621 = uniform_struct_0_0_.f2_.w;
    let _e625 = uniform_struct_0_0_.f3_.w;
    let _e631 = (_e625 + (((_e129 * _e613) + (_e130 * _e617)) + (_e131 * _e621)));
    let _e635 = select(0.5f, _e631, (_e631 > 0.5f));
    let _e676 = ((((min(u32(floor((((((_e603 + (((_e129 * _e591) + (_e130 * _e595)) + (_e131 * _e599))) / _e635) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e581 + (((_e129 * _e569) + (_e130 * _e573)) + (_e131 * _e577))) / _e635) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e635 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e679 = uniform_struct_0_19_.f2_;
    let _e682 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e21, 0f);
    let _e686 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e21, 0f);
    let _e690 = textureSampleLevel(tex_0_7_, sampler_0_9_, _e21, 0f);
    let _e693 = bitcast<f32>(_e484);
    let _e697 = (_e197 * _e197);
    let _e701 = max((1f - _e697), 0f);
    let _e703 = (sqrt(_e701) / _e693);
    let _e714 = ((_e693 + -1f) / (_e693 + 1f));
    let _e716 = (_e714 * _e714);
    let _e720 = (((bitcast<f32>(_e479) * 1000f) * (_e693 * 12.566371f)) * sqrt(max((1f - (_e703 * _e703)), 0f)));
    let _e731 = (_e716 * 2f);
    let _e737 = (1f - (_e716 * _e716));
    let _e749 = clamp(bitcast<f32>(_e474), 0f, 1f);
    let _e754 = ((_e749 * ((((_e731 * cos((_e720 / 650f))) / _e737) + 1f) + -1f)) + 1f);
    let _e759 = ((_e749 * ((((_e731 * cos((_e720 / 550f))) / _e737) + 1f) + -1f)) + 1f);
    let _e764 = ((_e749 * ((((_e731 * cos((_e720 / 450f))) / _e737) + 1f) + -1f)) + 1f);
    let _e765 = bitcast<f32>(_e434);
    let _e766 = bitcast<f32>(_e469);
    let _e767 = bitcast<f32>(_e212);
    let _e768 = bitcast<f32>(_e202);
    let _e769 = bitcast<f32>(_e232);
    let _e770 = bitcast<f32>(_e364);
    let _e775 = ((_e766 + -1f) / (_e766 + 1f));
    let _e778 = bitcast<f32>(_e217);
    let _e779 = bitcast<f32>(_e222);
    let _e780 = bitcast<f32>(_e227);
    let _e781 = (_e768 * _e778);
    let _e782 = (_e768 * _e779);
    let _e783 = (_e768 * _e780);
    let _e784 = bitcast<f32>(_e384);
    let _e785 = bitcast<f32>(_e389);
    let _e786 = bitcast<f32>(_e394);
    let _e789 = !((_e765 <= 0f));
    if _e789 {
        let _e795 = (1f - ((1f - (_e775 * _e775)) / (_e766 * _e766)));
        let _e797 = (1f - _e795);
        let _e798 = (_e783 * _e769);
        let _e811 = (_e782 * _e769);
        let _e824 = (_e781 * _e769);
        let _e838 = (_e765 * bitcast<f32>(_e449));
        _15_u002e_sroa_u002e_0_u002e_0_ = ((_e838 * ((_e797 / max((1f - ((_e824 + (((((_e778 - _e784) * _e770) + _e784) - _e824) * _e767)) * _e795)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_5_u002e_0_ = ((_e838 * ((_e797 / max((1f - ((_e811 + (((((_e779 - _e785) * _e770) + _e785) - _e811) * _e767)) * _e795)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_8_u002e_0_ = ((_e838 * ((_e797 / max((1f - ((_e798 + (((((_e780 - _e786) * _e770) + _e786) - _e798) * _e767)) * _e795)), 0.000001f)) + -1f)) + 1f);
    } else {
        _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e864 = _15_u002e_sroa_u002e_0_u002e_0_;
    let _e866 = _15_u002e_sroa_u002e_5_u002e_0_;
    let _e868 = _15_u002e_sroa_u002e_8_u002e_0_;
    let _e871 = uniform_struct_0_1_.f5_;
    let _e874 = uniform_struct_0_1_.f2_;
    let _e877 = storage_0_22_[_e676];
    let _e883 = storage_0_22_[(_e676 | 1u)];
    if (_e25.w < 0.001f) {
        discard;
    }
    let _e887 = ((_e883 * _e679) + _e874);
    if (_e887 == 0u) {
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
        let _e919 = bitcast<f32>(_e207);
        let _e920 = bitcast<f32>(_e284);
        let _e926 = ((_e920 + -1f) / (_e920 + 1f));
        let _e927 = (_e926 * _e926);
        let _e928 = bitcast<f32>(_e294);
        let _e929 = bitcast<f32>(_e299);
        let _e930 = bitcast<f32>(_e304);
        let _e931 = (_e276 * _e276);
        let _e933 = (1f - bitcast<f32>(_e289));
        let _e938 = (2f / ((_e933 * _e933) + 1f));
        let _e940 = select(_e276, _e919, (_e276 < _e919));
        let _e944 = (_e188 - (_e166 * _e197));
        let _e945 = (_e189 - (_e167 * _e197));
        let _e946 = (_e190 - (_e168 * _e197));
        let _e949 = (1f - _e767);
        let _e954 = max((_e940 * _e940), 0.000001f);
        let _e955 = (_e954 * _e954);
        let _e973 = bitcast<f32>(_e439);
        let _e974 = (_e775 * _e775);
        let _e977 = (_e973 * _e973);
        let _e979 = (1f - bitcast<f32>(_e444));
        let _e984 = (2f / ((_e979 * _e979) + 1f));
        let _e988 = bitcast<f32>(_e409);
        let _e992 = bitcast<f32>(_e414);
        let _e993 = (_e992 * _e992);
        let _e1003 = bitcast<f32>(_e309);
        let _e1004 = bitcast<f32>(_e314);
        let _e1025 = select(0.999999f, (1f - _e193), _e195);
        let _e1036 = bitcast<f32>(_e369);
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
            let _e1075 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1077 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1079 = diff_acc_u002e_sroa_u002e_9_;
            let _e1081 = diff_acc_u002e_sroa_u002e_6_;
            let _e1083 = diff_acc_u002e_sroa_u002e_0_;
            let _e1085 = spec_acc_u002e_sroa_u002e_9_;
            let _e1087 = spec_acc_u002e_sroa_u002e_6_;
            let _e1089 = spec_acc_u002e_sroa_u002e_0_;
            let _e1091 = lo_u002e_sroa_u002e_9_;
            let _e1093 = lo_u002e_sroa_u002e_6_;
            let _e1095 = lo_u002e_sroa_u002e_0_;
            if (_e1077 < _e874) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1077;
            } else {
                let _e1101 = storage_0_21_[(((_e877 * _e679) - _e874) + _e1077)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1101;
            }
            let _e1104 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1106 = (_e1104 * 36u);
            let _e1109 = storage_0_20_[_e1106];
            let _e1110 = bitcast<f32>(_e1109);
            let _e1112 = (_e1106 + 8u);
            let _e1115 = storage_0_20_[_e1112];
            let _e1117 = (_e1106 + 9u);
            let _e1120 = storage_0_20_[_e1117];
            let _e1122 = (_e1106 + 10u);
            let _e1125 = storage_0_20_[_e1122];
            let _e1133 = length(vec3<f32>((bitcast<f32>(_e1115) - _e129), (bitcast<f32>(_e1120) - _e130), (bitcast<f32>(_e1125) - _e131)));
            let _e1135 = (_e1110 < 0.5f);
            let _e1138 = select(1f, 0f, _e1135);
            let _e1140 = (_e1106 + 16u);
            let _e1143 = storage_0_20_[_e1140];
            let _e1144 = bitcast<f32>(_e1143);
            let _e1156 = storage_0_20_[(_e1106 + 12u)];
            let _e1161 = storage_0_20_[(_e1106 + 13u)];
            let _e1166 = storage_0_20_[(_e1106 + 14u)];
            let _e1171 = storage_0_20_[(_e1106 + 15u)];
            let _e1172 = bitcast<f32>(_e1171);
            let _e1175 = storage_0_20_[_e1112];
            let _e1178 = storage_0_20_[_e1117];
            let _e1181 = storage_0_20_[_e1122];
            let _e1183 = (_e129 - bitcast<f32>(_e1175));
            let _e1185 = (_e130 - bitcast<f32>(_e1178));
            let _e1187 = (_e131 - bitcast<f32>(_e1181));
            let _e1191 = (1f / length(vec3<f32>(_e1183, _e1185, _e1187)));
            let _e1196 = (_e1106 + 4u);
            let _e1199 = storage_0_20_[_e1196];
            let _e1201 = (_e1106 + 5u);
            let _e1204 = storage_0_20_[_e1201];
            let _e1206 = (_e1106 + 6u);
            let _e1209 = storage_0_20_[_e1206];
            let _e1210 = bitcast<f32>(_e1199);
            let _e1211 = bitcast<f32>(_e1204);
            let _e1212 = bitcast<f32>(_e1209);
            let _e1216 = (1f / length(vec3<f32>(_e1210, _e1211, _e1212)));
            let _e1227 = storage_0_20_[(_e1106 + 18u)];
            let _e1233 = storage_0_20_[(_e1106 + 17u)];
            let _e1240 = select(1f, 0f, (_e1110 < 1.5f));
            let _e1242 = mix(1f, smoothstep(bitcast<f32>(_e1227), bitcast<f32>(_e1233), dot(vec3<f32>((_e1216 * _e1210), (_e1216 * _e1211), (_e1216 * _e1212)), vec3<f32>((_e1183 * _e1191), (_e1185 * _e1191), (_e1187 * _e1191)))), _e1240);
            let _e1243 = (_e1133 * _e1133);
            let _e1258 = (mix(1f, (1f - smoothstep((_e1144 * 0.99f), _e1144, _e1133)), _e1138) * mix(1f, (1f / select(_e1243, 0.000001f, (_e1243 < 0.000001f))), _e1138));
            let _e1262 = (_e1242 * ((bitcast<f32>(_e1156) * _e1172) * _e1258));
            let _e1263 = (_e1242 * ((bitcast<f32>(_e1161) * _e1172) * _e1258));
            let _e1264 = (_e1242 * ((bitcast<f32>(_e1166) * _e1172) * _e1258));
            let _e1268 = select((1f - _e1240), 0f, _e1135);
            if (((1f - _e1138) * select(1f, 0f, (_e1144 < 0.5f))) > 0.5f) {
                let _e1283 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1288 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1293 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1296 = dot(vec3<f32>((_e129 - _e172), (_e130 - _e176), (_e131 - _e180)), vec3<f32>(_e1283, _e1288, _e1293));
                let _e1301 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1306 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1311 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1316 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1320 = uniform_struct_0_1_.f6_.f3_;
                let _e1324 = select(1f, 0f, (_e1296 < _e1306));
                let _e1328 = select(1f, 0f, (_e1296 < _e1311));
                let _e1332 = select(1f, 0f, (_e1296 < _e1316));
                let _e1335 = u32(((_e1324 + _e1328) + _e1332));
                let _e1338 = mix(mix(mix(_e1306, _e1311, _e1324), _e1316, _e1328), _e1320, _e1332);
                let _e1348 = uniform_struct_0_1_.f6_.f0_[_e1335].f0_.x;
                let _e1355 = uniform_struct_0_1_.f6_.f0_[_e1335].f1_.x;
                let _e1362 = uniform_struct_0_1_.f6_.f0_[_e1335].f2_.x;
                let _e1369 = uniform_struct_0_1_.f6_.f0_[_e1335].f3_.x;
                let _e1382 = uniform_struct_0_1_.f6_.f0_[_e1335].f0_.y;
                let _e1389 = uniform_struct_0_1_.f6_.f0_[_e1335].f1_.y;
                let _e1396 = uniform_struct_0_1_.f6_.f0_[_e1335].f2_.y;
                let _e1403 = uniform_struct_0_1_.f6_.f0_[_e1335].f3_.y;
                let _e1416 = uniform_struct_0_1_.f6_.f0_[_e1335].f0_.z;
                let _e1423 = uniform_struct_0_1_.f6_.f0_[_e1335].f1_.z;
                let _e1430 = uniform_struct_0_1_.f6_.f0_[_e1335].f2_.z;
                let _e1437 = uniform_struct_0_1_.f6_.f0_[_e1335].f3_.z;
                let _e1450 = uniform_struct_0_1_.f6_.f0_[_e1335].f0_.w;
                let _e1457 = uniform_struct_0_1_.f6_.f0_[_e1335].f1_.w;
                let _e1464 = uniform_struct_0_1_.f6_.f0_[_e1335].f2_.w;
                let _e1471 = uniform_struct_0_1_.f6_.f0_[_e1335].f3_.w;
                let _e1477 = (_e1471 + (((_e129 * _e1450) + (_e130 * _e1457)) + (_e131 * _e1464)));
                let _e1494 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1369 + (((_e129 * _e1348) + (_e130 * _e1355)) + (_e131 * _e1362))) / _e1477) * 0.5f) + 0.5f), (0.5f - (((_e1403 + (((_e129 * _e1382) + (_e130 * _e1389)) + (_e131 * _e1396))) / _e1477) * 0.5f))), _e1335, (((_e1437 + (((_e129 * _e1416) + (_e130 * _e1423)) + (_e131 * _e1430))) / _e1477) + -0.001f));
                if (_e1335 < 3u) {
                    let _e1499 = ((_e1338 - mix(mix(mix(_e1301, _e1306, _e1324), _e1311, _e1328), _e1316, _e1332)) * 0.08f);
                    let _e1505 = ((_e1338 - _e1296) / select(_e1499, 0.000001f, (_e1499 < 0.000001f)));
                    let _e1509 = select(_e1505, 0f, (_e1505 < 0f));
                    let _e1515 = (_e1335 + 1u);
                    let _e1522 = uniform_struct_0_1_.f6_.f0_[_e1515].f0_.x;
                    let _e1529 = uniform_struct_0_1_.f6_.f0_[_e1515].f1_.x;
                    let _e1536 = uniform_struct_0_1_.f6_.f0_[_e1515].f2_.x;
                    let _e1543 = uniform_struct_0_1_.f6_.f0_[_e1515].f3_.x;
                    let _e1556 = uniform_struct_0_1_.f6_.f0_[_e1515].f0_.y;
                    let _e1563 = uniform_struct_0_1_.f6_.f0_[_e1515].f1_.y;
                    let _e1570 = uniform_struct_0_1_.f6_.f0_[_e1515].f2_.y;
                    let _e1577 = uniform_struct_0_1_.f6_.f0_[_e1515].f3_.y;
                    let _e1590 = uniform_struct_0_1_.f6_.f0_[_e1515].f0_.z;
                    let _e1597 = uniform_struct_0_1_.f6_.f0_[_e1515].f1_.z;
                    let _e1604 = uniform_struct_0_1_.f6_.f0_[_e1515].f2_.z;
                    let _e1611 = uniform_struct_0_1_.f6_.f0_[_e1515].f3_.z;
                    let _e1624 = uniform_struct_0_1_.f6_.f0_[_e1515].f0_.w;
                    let _e1631 = uniform_struct_0_1_.f6_.f0_[_e1515].f1_.w;
                    let _e1638 = uniform_struct_0_1_.f6_.f0_[_e1515].f2_.w;
                    let _e1645 = uniform_struct_0_1_.f6_.f0_[_e1515].f3_.w;
                    let _e1651 = (_e1645 + (((_e129 * _e1624) + (_e130 * _e1631)) + (_e131 * _e1638)));
                    let _e1668 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1543 + (((_e129 * _e1522) + (_e130 * _e1529)) + (_e131 * _e1536))) / _e1651) * 0.5f) + 0.5f), (0.5f - (((_e1577 + (((_e129 * _e1556) + (_e130 * _e1563)) + (_e131 * _e1570))) / _e1651) * 0.5f))), _e1515, (((_e1611 + (((_e129 * _e1590) + (_e130 * _e1597)) + (_e131 * _e1604))) / _e1651) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1668, _e1494, select(_e1509, 1f, (_e1509 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1494;
                }
                let _e1673 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1262 * _e1673);
                radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1263 * _e1673);
                radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1264 * _e1673);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1262;
                radiance_u002e_sroa_u002e_12_u002e_0_ = _e1263;
                radiance_u002e_sroa_u002e_20_u002e_0_ = _e1264;
            }
            let _e1684 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1686 = radiance_u002e_sroa_u002e_12_u002e_0_;
            let _e1688 = radiance_u002e_sroa_u002e_20_u002e_0_;
            let _e1690 = (_e1106 + 19u);
            let _e1693 = storage_0_20_[_e1690];
            if !((bitcast<f32>(_e1693) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1684;
                radiance_u002e_sroa_u002e_12_u002e_2_ = _e1686;
                radiance_u002e_sroa_u002e_20_u002e_2_ = _e1688;
            } else {
                if !((_e1268 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1684;
                    radiance_u002e_sroa_u002e_12_u002e_1_ = _e1686;
                    radiance_u002e_sroa_u002e_20_u002e_1_ = _e1688;
                } else {
                    let _e1711 = storage_0_20_[(_e1106 + 20u)];
                    let _e1717 = storage_0_20_[(_e1106 + 24u)];
                    let _e1723 = storage_0_20_[(_e1106 + 28u)];
                    let _e1729 = storage_0_20_[(_e1106 + 32u)];
                    let _e1741 = storage_0_20_[(_e1106 + 21u)];
                    let _e1747 = storage_0_20_[(_e1106 + 25u)];
                    let _e1753 = storage_0_20_[(_e1106 + 29u)];
                    let _e1759 = storage_0_20_[(_e1106 + 33u)];
                    let _e1771 = storage_0_20_[(_e1106 + 22u)];
                    let _e1777 = storage_0_20_[(_e1106 + 26u)];
                    let _e1783 = storage_0_20_[(_e1106 + 30u)];
                    let _e1789 = storage_0_20_[(_e1106 + 34u)];
                    let _e1801 = storage_0_20_[(_e1106 + 23u)];
                    let _e1807 = storage_0_20_[(_e1106 + 27u)];
                    let _e1813 = storage_0_20_[(_e1106 + 31u)];
                    let _e1819 = storage_0_20_[(_e1106 + 35u)];
                    let _e1826 = ((((_e129 * bitcast<f32>(_e1801)) + (_e130 * bitcast<f32>(_e1807))) + (_e131 * bitcast<f32>(_e1813))) + bitcast<f32>(_e1819));
                    let _e1831 = (((((((_e129 * bitcast<f32>(_e1711)) + (_e130 * bitcast<f32>(_e1717))) + (_e131 * bitcast<f32>(_e1723))) + bitcast<f32>(_e1729)) / _e1826) * 0.5f) + 0.5f);
                    let _e1836 = (0.5f - ((((((_e129 * bitcast<f32>(_e1741)) + (_e130 * bitcast<f32>(_e1747))) + (_e131 * bitcast<f32>(_e1753))) + bitcast<f32>(_e1759)) / _e1826) * 0.5f));
                    let _e1841 = storage_0_20_[(_e1106 | 3u)];
                    let _e1842 = bitcast<f32>(_e1841);
                    let _e1845 = storage_0_20_[_e1690];
                    if (_e1842 > 0f) {
                        let _e1854 = storage_0_20_[(_e1106 | 1u)];
                        let _e1860 = storage_0_20_[(_e1106 | 2u)];
                        let _e1864 = storage_0_20_[_e1690];
                        let _e1869 = (((bitcast<f32>(_e1864) - _e1842) * 0.25f) / _e1842);
                        let _e1871 = (1f - _e1869);
                        let _e1873 = select(_e1831, _e1869, (_e1831 < _e1869));
                        let _e1877 = select(_e1836, _e1869, (_e1836 < _e1869));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1877, _e1871, (_e1877 > _e1871)) * _e1842) + bitcast<f32>(_e1860));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1873, _e1871, (_e1873 > _e1871)) * _e1842) + bitcast<f32>(_e1854));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1845));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1836;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1831;
                    }
                    let _e1892 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1894 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1896 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1903 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e1896, _e1894), _e1892, ((((((_e129 * bitcast<f32>(_e1771)) + (_e130 * bitcast<f32>(_e1777))) + (_e131 * bitcast<f32>(_e1783))) + bitcast<f32>(_e1789)) / _e1826) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1684 * _e1903);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1686 * _e1903);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1688 * _e1903);
                }
                let _e1911 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1913 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e1915 = radiance_u002e_sroa_u002e_20_u002e_1_;
                if (_e1268 > 0.5f) {
                    let _e1920 = storage_0_20_[_e1112];
                    let _e1923 = storage_0_20_[_e1117];
                    let _e1926 = storage_0_20_[_e1122];
                    let _e1928 = (_e129 - bitcast<f32>(_e1920));
                    let _e1930 = (_e130 - bitcast<f32>(_e1923));
                    let _e1932 = (_e131 - bitcast<f32>(_e1926));
                    let _e1933 = abs(_e1928);
                    let _e1934 = abs(_e1930);
                    let _e1936 = select(_e1933, _e1934, (_e1934 > _e1933));
                    let _e1937 = abs(_e1932);
                    let _e1942 = storage_0_20_[_e1140];
                    let _e1948 = select(bitcast<f32>(_e1942), 1f, (bitcast<f32>(_e1942) < 1f));
                    let _e1950 = (_e1948 + -0.1f);
                    let _e1958 = (((_e1948 / _e1950) - ((_e1948 * 0.1f) / (select(_e1936, _e1937, (_e1937 > _e1936)) * _e1950))) + -0.001f);
                    let _e1963 = storage_0_20_[(_e1106 | 3u)];
                    let _e1964 = bitcast<f32>(_e1963);
                    if (_e1964 > 0f) {
                        let _e1967 = abs(_e1928);
                        let _e1968 = abs(_e1930);
                        let _e1969 = abs(_e1932);
                        let _e1971 = select(_e1968, _e1969, (_e1969 > _e1968));
                        let _e1973 = select(_e1967, _e1971, (_e1971 > _e1967));
                        let _e1974 = -(_e1932);
                        let _e1975 = -(_e1930);
                        if ((_e1967 >= _e1968) & (_e1967 >= _e1969)) {
                            if (_e1928 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1975;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1932;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1975;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1974;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e1968 >= _e1969)) {
                                if (_e1932 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1975;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1928);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1975;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1928;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1930 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1974;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1928;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1932;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1928;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2013 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2015 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2017 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2022 = (((_e2015 / _e1973) * 0.5f) + 0.5f);
                        let _e2027 = (((_e2013 / _e1973) * 0.5f) + 0.5f);
                        let _e2032 = storage_0_20_[(_e1106 | 1u)];
                        let _e2038 = storage_0_20_[(_e1106 | 2u)];
                        let _e2042 = storage_0_20_[_e1690];
                        let _e2043 = bitcast<f32>(_e2042);
                        let _e2047 = (((_e2043 - _e1964) * 0.25f) / _e1964);
                        let _e2049 = (1f - _e2047);
                        let _e2051 = select(_e2022, _e2047, (_e2022 < _e2047));
                        let _e2055 = select(_e2027, _e2047, (_e2027 < _e2047));
                        let _e2068 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2017 * _e2043) + bitcast<f32>(_e2032)) + (select(_e2051, _e2049, (_e2051 > _e2049)) * _e1964)), ((select(_e2055, _e2049, (_e2055 > _e2049)) * _e1964) + bitcast<f32>(_e2038))), 0u, _e1958);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2068;
                    } else {
                        let _e2072 = storage_0_20_[_e1690];
                        let _e2078 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e1928, _e1930, _e1932), u32(bitcast<f32>(_e2072)), _e1958);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2078;
                    }
                    let _e2081 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1911 * _e2081);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e1913 * _e2081);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e1915 * _e2081);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1911;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1913;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1915;
                }
            }
            let _e2092 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2094 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e2096 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e871 == 6u) {
                let _e2099 = storage_0_20_[_e1106];
                let _e2100 = bitcast<f32>(_e2099);
                let _e2103 = storage_0_20_[_e1140];
                let _e2107 = storage_0_20_[_e1690];
                let _e2112 = select(1f, 0f, (_e2100 < 0.5f));
                if (((1f - _e2112) * select(1f, 0f, (bitcast<f32>(_e2103) < 0.5f))) > 0.5f) {
                    let _e2129 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2134 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2139 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2142 = dot(vec3<f32>((_e129 - _e172), (_e130 - _e176), (_e131 - _e180)), vec3<f32>(_e2129, _e2134, _e2139));
                    let _e2147 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2152 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2157 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2162 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2166 = uniform_struct_0_1_.f6_.f3_;
                    let _e2170 = select(1f, 0f, (_e2142 < _e2152));
                    let _e2174 = select(1f, 0f, (_e2142 < _e2157));
                    let _e2178 = select(1f, 0f, (_e2142 < _e2162));
                    let _e2181 = u32(((_e2170 + _e2174) + _e2178));
                    let _e2184 = mix(mix(mix(_e2152, _e2157, _e2170), _e2162, _e2174), _e2166, _e2178);
                    let _e2194 = uniform_struct_0_1_.f6_.f0_[_e2181].f0_.x;
                    let _e2201 = uniform_struct_0_1_.f6_.f0_[_e2181].f1_.x;
                    let _e2208 = uniform_struct_0_1_.f6_.f0_[_e2181].f2_.x;
                    let _e2215 = uniform_struct_0_1_.f6_.f0_[_e2181].f3_.x;
                    let _e2228 = uniform_struct_0_1_.f6_.f0_[_e2181].f0_.y;
                    let _e2235 = uniform_struct_0_1_.f6_.f0_[_e2181].f1_.y;
                    let _e2242 = uniform_struct_0_1_.f6_.f0_[_e2181].f2_.y;
                    let _e2249 = uniform_struct_0_1_.f6_.f0_[_e2181].f3_.y;
                    let _e2262 = uniform_struct_0_1_.f6_.f0_[_e2181].f0_.z;
                    let _e2269 = uniform_struct_0_1_.f6_.f0_[_e2181].f1_.z;
                    let _e2276 = uniform_struct_0_1_.f6_.f0_[_e2181].f2_.z;
                    let _e2283 = uniform_struct_0_1_.f6_.f0_[_e2181].f3_.z;
                    let _e2296 = uniform_struct_0_1_.f6_.f0_[_e2181].f0_.w;
                    let _e2303 = uniform_struct_0_1_.f6_.f0_[_e2181].f1_.w;
                    let _e2310 = uniform_struct_0_1_.f6_.f0_[_e2181].f2_.w;
                    let _e2317 = uniform_struct_0_1_.f6_.f0_[_e2181].f3_.w;
                    let _e2323 = (_e2317 + (((_e129 * _e2296) + (_e130 * _e2303)) + (_e131 * _e2310)));
                    let _e2340 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2215 + (((_e129 * _e2194) + (_e130 * _e2201)) + (_e131 * _e2208))) / _e2323) * 0.5f) + 0.5f), (0.5f - (((_e2249 + (((_e129 * _e2228) + (_e130 * _e2235)) + (_e131 * _e2242))) / _e2323) * 0.5f))), _e2181, (((_e2283 + (((_e129 * _e2262) + (_e130 * _e2269)) + (_e131 * _e2276))) / _e2323) + -0.001f));
                    if (_e2181 < 3u) {
                        let _e2345 = ((_e2184 - mix(mix(mix(_e2147, _e2152, _e2170), _e2157, _e2174), _e2162, _e2178)) * 0.08f);
                        let _e2351 = ((_e2184 - _e2142) / select(_e2345, 0.000001f, (_e2345 < 0.000001f)));
                        let _e2355 = select(_e2351, 0f, (_e2351 < 0f));
                        let _e2361 = (_e2181 + 1u);
                        let _e2368 = uniform_struct_0_1_.f6_.f0_[_e2361].f0_.x;
                        let _e2375 = uniform_struct_0_1_.f6_.f0_[_e2361].f1_.x;
                        let _e2382 = uniform_struct_0_1_.f6_.f0_[_e2361].f2_.x;
                        let _e2389 = uniform_struct_0_1_.f6_.f0_[_e2361].f3_.x;
                        let _e2402 = uniform_struct_0_1_.f6_.f0_[_e2361].f0_.y;
                        let _e2409 = uniform_struct_0_1_.f6_.f0_[_e2361].f1_.y;
                        let _e2416 = uniform_struct_0_1_.f6_.f0_[_e2361].f2_.y;
                        let _e2423 = uniform_struct_0_1_.f6_.f0_[_e2361].f3_.y;
                        let _e2436 = uniform_struct_0_1_.f6_.f0_[_e2361].f0_.z;
                        let _e2443 = uniform_struct_0_1_.f6_.f0_[_e2361].f1_.z;
                        let _e2450 = uniform_struct_0_1_.f6_.f0_[_e2361].f2_.z;
                        let _e2457 = uniform_struct_0_1_.f6_.f0_[_e2361].f3_.z;
                        let _e2470 = uniform_struct_0_1_.f6_.f0_[_e2361].f0_.w;
                        let _e2477 = uniform_struct_0_1_.f6_.f0_[_e2361].f1_.w;
                        let _e2484 = uniform_struct_0_1_.f6_.f0_[_e2361].f2_.w;
                        let _e2491 = uniform_struct_0_1_.f6_.f0_[_e2361].f3_.w;
                        let _e2497 = (_e2491 + (((_e129 * _e2470) + (_e130 * _e2477)) + (_e131 * _e2484)));
                        let _e2514 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2389 + (((_e129 * _e2368) + (_e130 * _e2375)) + (_e131 * _e2382))) / _e2497) * 0.5f) + 0.5f), (0.5f - (((_e2423 + (((_e129 * _e2402) + (_e130 * _e2409)) + (_e131 * _e2416))) / _e2497) * 0.5f))), _e2361, (((_e2457 + (((_e129 * _e2436) + (_e130 * _e2443)) + (_e131 * _e2450))) / _e2497) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2514, _e2340, select(_e2355, 1f, (_e2355 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e2340;
                    }
                } else {
                    if (bitcast<f32>(_e2107) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                    } else {
                        if ((_e2100 < 1.5f) & (_e2112 > 0.5f)) {
                            let _e2528 = storage_0_20_[_e1112];
                            let _e2531 = storage_0_20_[_e1117];
                            let _e2534 = storage_0_20_[_e1122];
                            let _e2536 = (_e129 - bitcast<f32>(_e2528));
                            let _e2538 = (_e130 - bitcast<f32>(_e2531));
                            let _e2540 = (_e131 - bitcast<f32>(_e2534));
                            let _e2541 = abs(_e2536);
                            let _e2542 = abs(_e2538);
                            let _e2544 = select(_e2541, _e2542, (_e2542 > _e2541));
                            let _e2545 = abs(_e2540);
                            let _e2550 = storage_0_20_[_e1140];
                            let _e2556 = select(bitcast<f32>(_e2550), 1f, (bitcast<f32>(_e2550) < 1f));
                            let _e2558 = (_e2556 + -0.1f);
                            let _e2566 = (((_e2556 / _e2558) - ((_e2556 * 0.1f) / (select(_e2544, _e2545, (_e2545 > _e2544)) * _e2558))) + -0.001f);
                            let _e2571 = storage_0_20_[(_e1106 | 3u)];
                            let _e2572 = bitcast<f32>(_e2571);
                            if (_e2572 > 0f) {
                                let _e2575 = abs(_e2536);
                                let _e2576 = abs(_e2538);
                                let _e2577 = abs(_e2540);
                                let _e2579 = select(_e2576, _e2577, (_e2577 > _e2576));
                                let _e2581 = select(_e2575, _e2579, (_e2579 > _e2575));
                                let _e2582 = -(_e2540);
                                let _e2583 = -(_e2538);
                                if ((_e2575 >= _e2576) & (_e2575 >= _e2577)) {
                                    if (_e2536 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2583;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2540;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2583;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2582;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2576 >= _e2577)) {
                                        if (_e2540 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2583;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2536);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2583;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2536;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2538 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2582;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2536;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2540;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2536;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2621 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2623 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2625 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2630 = (((_e2623 / _e2581) * 0.5f) + 0.5f);
                                let _e2635 = (((_e2621 / _e2581) * 0.5f) + 0.5f);
                                let _e2640 = storage_0_20_[(_e1106 | 1u)];
                                let _e2646 = storage_0_20_[(_e1106 | 2u)];
                                let _e2650 = storage_0_20_[_e1690];
                                let _e2651 = bitcast<f32>(_e2650);
                                let _e2655 = (((_e2651 - _e2572) * 0.25f) / _e2572);
                                let _e2657 = (1f - _e2655);
                                let _e2659 = select(_e2630, _e2655, (_e2630 < _e2655));
                                let _e2663 = select(_e2635, _e2655, (_e2635 < _e2655));
                                let _e2676 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2625 * _e2651) + bitcast<f32>(_e2640)) + (select(_e2659, _e2657, (_e2659 > _e2657)) * _e2572)), ((select(_e2663, _e2657, (_e2663 > _e2657)) * _e2572) + bitcast<f32>(_e2646))), 0u, _e2566);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2676;
                            } else {
                                let _e2680 = storage_0_20_[_e1690];
                                let _e2686 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2536, _e2538, _e2540), u32(bitcast<f32>(_e2680)), _e2566);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2686;
                            }
                        } else {
                            let _e2692 = storage_0_20_[(_e1106 + 20u)];
                            let _e2698 = storage_0_20_[(_e1106 + 24u)];
                            let _e2704 = storage_0_20_[(_e1106 + 28u)];
                            let _e2710 = storage_0_20_[(_e1106 + 32u)];
                            let _e2722 = storage_0_20_[(_e1106 + 21u)];
                            let _e2728 = storage_0_20_[(_e1106 + 25u)];
                            let _e2734 = storage_0_20_[(_e1106 + 29u)];
                            let _e2740 = storage_0_20_[(_e1106 + 33u)];
                            let _e2752 = storage_0_20_[(_e1106 + 22u)];
                            let _e2758 = storage_0_20_[(_e1106 + 26u)];
                            let _e2764 = storage_0_20_[(_e1106 + 30u)];
                            let _e2770 = storage_0_20_[(_e1106 + 34u)];
                            let _e2782 = storage_0_20_[(_e1106 + 23u)];
                            let _e2788 = storage_0_20_[(_e1106 + 27u)];
                            let _e2794 = storage_0_20_[(_e1106 + 31u)];
                            let _e2800 = storage_0_20_[(_e1106 + 35u)];
                            let _e2807 = ((((_e129 * bitcast<f32>(_e2782)) + (_e130 * bitcast<f32>(_e2788))) + (_e131 * bitcast<f32>(_e2794))) + bitcast<f32>(_e2800));
                            let _e2812 = (((((((_e129 * bitcast<f32>(_e2692)) + (_e130 * bitcast<f32>(_e2698))) + (_e131 * bitcast<f32>(_e2704))) + bitcast<f32>(_e2710)) / _e2807) * 0.5f) + 0.5f);
                            let _e2817 = (0.5f - ((((((_e129 * bitcast<f32>(_e2722)) + (_e130 * bitcast<f32>(_e2728))) + (_e131 * bitcast<f32>(_e2734))) + bitcast<f32>(_e2740)) / _e2807) * 0.5f));
                            let _e2822 = storage_0_20_[(_e1106 | 3u)];
                            let _e2823 = bitcast<f32>(_e2822);
                            let _e2826 = storage_0_20_[_e1690];
                            if (_e2823 > 0f) {
                                let _e2835 = storage_0_20_[(_e1106 | 1u)];
                                let _e2841 = storage_0_20_[(_e1106 | 2u)];
                                let _e2845 = storage_0_20_[_e1690];
                                let _e2850 = (((bitcast<f32>(_e2845) - _e2823) * 0.25f) / _e2823);
                                let _e2852 = (1f - _e2850);
                                let _e2854 = select(_e2812, _e2850, (_e2812 < _e2850));
                                let _e2858 = select(_e2817, _e2850, (_e2817 < _e2850));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2858, _e2852, (_e2858 > _e2852)) * _e2823) + bitcast<f32>(_e2841));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2854, _e2852, (_e2854 > _e2852)) * _e2823) + bitcast<f32>(_e2835));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2826));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e2817;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e2812;
                            }
                            let _e2873 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2875 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2877 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2884 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2877, _e2875), _e2873, ((((((_e129 * bitcast<f32>(_e2752)) + (_e130 * bitcast<f32>(_e2758))) + (_e131 * bitcast<f32>(_e2764))) + bitcast<f32>(_e2770)) / _e2807) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2884;
                        }
                    }
                }
                let _e2887 = _0_u002e_sroa_u002e_0_u002e_0_1;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2887, _e1075, (_e1075 < _e2887));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1075;
            }
            let _e2893 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2893;
            let _e2897 = storage_0_20_[_e1112];
            let _e2900 = storage_0_20_[_e1117];
            let _e2903 = storage_0_20_[_e1122];
            let _e2905 = (bitcast<f32>(_e2897) - _e129);
            let _e2907 = (bitcast<f32>(_e2900) - _e130);
            let _e2909 = (bitcast<f32>(_e2903) - _e131);
            let _e2912 = storage_0_20_[_e1106];
            let _e2918 = select(1f, 0f, (bitcast<f32>(_e2912) < 0.5f));
            let _e2921 = storage_0_20_[_e1196];
            let _e2924 = storage_0_20_[_e1201];
            let _e2927 = storage_0_20_[_e1206];
            let _e2928 = bitcast<f32>(_e2921);
            let _e2929 = bitcast<f32>(_e2924);
            let _e2930 = bitcast<f32>(_e2927);
            let _e2934 = (1f / length(vec3<f32>(_e2928, _e2929, _e2930)));
            let _e2941 = (1f / length(vec3<f32>(_e2905, _e2907, _e2909)));
            let _e2945 = mix((_e2934 * _e2928), (_e2905 * _e2941), _e2918);
            let _e2946 = mix((_e2934 * _e2929), (_e2907 * _e2941), _e2918);
            let _e2947 = mix((_e2934 * _e2930), (_e2909 * _e2941), _e2918);
            let _e2951 = (1f / length(vec3<f32>(_e2945, _e2946, _e2947)));
            let _e2952 = (_e2945 * _e2951);
            let _e2953 = (_e2946 * _e2951);
            let _e2954 = (_e2947 * _e2951);
            let _e2959 = ((_e188 + _e2952) + 0f);
            let _e2961 = ((_e189 + _e2953) + 0f);
            let _e2963 = ((_e190 + _e2954) + 0.000001f);
            let _e2967 = (1f / length(vec3<f32>(_e2959, _e2961, _e2963)));
            let _e2968 = (_e2967 * _e2959);
            let _e2969 = (_e2967 * _e2961);
            let _e2970 = (_e2967 * _e2963);
            let _e2973 = dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e2952, _e2953, _e2954));
            let _e2977 = select(_e2973, 0.000001f, (_e2973 < 0.000001f));
            if (_e2977 > 0.000001f) {
                let _e2982 = dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e2968, _e2969, _e2970));
                let _e2986 = select(_e2982, 0.000001f, (_e2982 < 0.000001f));
                let _e2989 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e2968, _e2969, _e2970));
                let _e2993 = select(_e2989, 0.000001f, (_e2989 < 0.000001f));
                let _e2994 = mix(_e927, _e781, _e767);
                let _e2995 = mix(_e927, _e782, _e767);
                let _e2996 = mix(_e927, _e783, _e767);
                let _e3000 = pow(abs(0.85714287f), 5f);
                let _e3004 = select(_e3000, -(_e3000), (0.85714287f < 0f));
                let _e3006 = (1f - _e2994);
                let _e3008 = (_e2994 + (_e3006 * _e3004));
                let _e3010 = (1f - _e2995);
                let _e3012 = (_e2995 + (_e3010 * _e3004));
                let _e3014 = (1f - _e2996);
                let _e3016 = (_e2996 + (_e3014 * _e3004));
                let _e3021 = (1f - _e2993);
                let _e3032 = ((_e2993 * pow(abs(_e3021), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3035 = pow(abs(_e3021), 5f);
                let _e3039 = select(_e3035, -(_e3035), (_e3021 < 0f));
                let _e3061 = mix(_e927, _e781, _e767);
                let _e3062 = mix(_e927, _e782, _e767);
                let _e3063 = mix(_e927, _e783, _e767);
                let _e3067 = pow(abs(0.85714287f), 5f);
                let _e3071 = select(_e3067, -(_e3067), (0.85714287f < 0f));
                let _e3073 = (1f - _e3061);
                let _e3075 = (_e3061 + (_e3073 * _e3071));
                let _e3077 = (1f - _e3062);
                let _e3079 = (_e3062 + (_e3077 * _e3071));
                let _e3081 = (1f - _e3063);
                let _e3083 = (_e3063 + (_e3081 * _e3071));
                let _e3097 = ((_e2993 * pow(abs(_e3021), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3100 = pow(abs(_e3021), 5f);
                let _e3104 = select(_e3100, -(_e3100), (_e3021 < 0f));
                let _e3127 = (_e931 * sqrt(_e938));
                let _e3130 = (_e933 * (_e931 * sqrt(_e938)));
                let _e3133 = dot(vec3<f32>(_e2968, _e2969, _e2970), vec3<f32>(_e551, _e552, _e553));
                let _e3136 = dot(vec3<f32>(_e2968, _e2969, _e2970), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3138 = (_e3127 * _e3127);
                let _e3141 = (_e3130 * _e3130);
                let _e3144 = (_e2986 * _e2986);
                let _e3145 = (_e3144 + (((_e3133 * _e3133) / _e3138) + ((_e3136 * _e3136) / _e3141)));
                let _e3152 = (1f / (_e3145 * (((_e3127 * 3.1415927f) * _e3130) * _e3145)));
                let _e3155 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                let _e3158 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3161 = dot(vec3<f32>(_e2952, _e2953, _e2954), vec3<f32>(_e551, _e552, _e553));
                let _e3164 = dot(vec3<f32>(_e2952, _e2953, _e2954), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3170 = (_e2977 * _e2977);
                let _e3190 = (0.5f / max(((_e197 * sqrt(max((_e3170 + ((_e3138 * (_e3161 * _e3161)) + (_e3141 * (_e3164 * _e3164)))), 0.000001f))) + (_e2977 * sqrt(max((_e697 + ((_e3138 * (_e3155 * _e3155)) + (_e3141 * (_e3158 * _e3158)))), 0.000001f)))), 0.000001f));
                let _e3209 = (1f / length(vec3<f32>(_e944, _e945, _e946)));
                let _e3216 = (_e2952 - (_e166 * _e2977));
                let _e3217 = (_e2953 - (_e167 * _e2977));
                let _e3218 = (_e2954 - (_e168 * _e2977));
                let _e3222 = (1f / length(vec3<f32>(_e3216, _e3217, _e3218)));
                let _e3228 = dot(vec3<f32>((_e944 * _e3209), (_e945 * _e3209), (_e946 * _e3209)), vec3<f32>((_e3216 * _e3222), (_e3217 * _e3222), (_e3218 * _e3222)));
                let _e3233 = acos(max(_e197, 0f));
                let _e3236 = acos(max(_e2977, 0f));
                let _e3260 = (max((1f - dot(vec3<f32>((max(((_e2994 + (_e3006 * _e3039)) - ((_e3008 - (_e3008 * _e928)) * _e3032)), 0f) * _e769), (max(((_e2995 + (_e3010 * _e3039)) - ((_e3012 - (_e3012 * _e929)) * _e3032)), 0f) * _e769), (max(((_e2996 + (_e3014 * _e3039)) - ((_e3016 - (_e3016 * _e930)) * _e3032)), 0f) * _e769)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e955 * 0.5f) / (_e955 + 0.57f))) + (tan(min(_e3233, _e3236)) * ((((_e955 * 0.45f) / (_e955 + 0.09f)) * select(0f, _e3228, (_e3228 > 0f))) * sin(max(_e3233, _e3236))))) * 0.31830987f));
                let _e3273 = (_e864 * ((_e754 * ((((max(((_e3061 + (_e3073 * _e3104)) - ((_e3075 - (_e3075 * _e928)) * _e3097)), 0f) * _e769) * _e3152) * _e3190) * _e768)) + (_e754 * (((_e949 * _e778) * _e3260) * _e768))));
                let _e3274 = (_e866 * ((_e759 * ((((max(((_e3062 + (_e3077 * _e3104)) - ((_e3079 - (_e3079 * _e929)) * _e3097)), 0f) * _e769) * _e3152) * _e3190) * _e768)) + (_e759 * (((_e949 * _e779) * _e3260) * _e768))));
                let _e3275 = (_e868 * ((_e764 * ((((max(((_e3063 + (_e3081 * _e3104)) - ((_e3083 - (_e3083 * _e930)) * _e3097)), 0f) * _e769) * _e3152) * _e3190) * _e768)) + (_e764 * (((_e949 * _e780) * _e3260) * _e768))));
                if (_e871 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1089;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1087;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1085;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1083;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1081;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1079;
                } else {
                    let _e3282 = mix(_e927, _e781, _e767);
                    let _e3283 = mix(_e927, _e782, _e767);
                    let _e3284 = mix(_e927, _e783, _e767);
                    let _e3288 = pow(abs(0.85714287f), 5f);
                    let _e3292 = select(_e3288, -(_e3288), (0.85714287f < 0f));
                    let _e3294 = (1f - _e3282);
                    let _e3296 = (_e3282 + (_e3294 * _e3292));
                    let _e3298 = (1f - _e3283);
                    let _e3300 = (_e3283 + (_e3298 * _e3292));
                    let _e3302 = (1f - _e3284);
                    let _e3304 = (_e3284 + (_e3302 * _e3292));
                    let _e3318 = ((_e2993 * pow(abs(_e3021), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3321 = pow(abs(_e3021), 5f);
                    let _e3325 = select(_e3321, -(_e3321), (_e3021 < 0f));
                    let _e3348 = (_e931 * sqrt(_e938));
                    let _e3351 = (_e933 * (_e931 * sqrt(_e938)));
                    let _e3354 = dot(vec3<f32>(_e2968, _e2969, _e2970), vec3<f32>(_e551, _e552, _e553));
                    let _e3357 = dot(vec3<f32>(_e2968, _e2969, _e2970), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3359 = (_e3348 * _e3348);
                    let _e3362 = (_e3351 * _e3351);
                    let _e3365 = (_e3144 + (((_e3354 * _e3354) / _e3359) + ((_e3357 * _e3357) / _e3362)));
                    let _e3372 = (1f / (_e3365 * (((_e3348 * 3.1415927f) * _e3351) * _e3365)));
                    let _e3375 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                    let _e3378 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3381 = dot(vec3<f32>(_e2952, _e2953, _e2954), vec3<f32>(_e551, _e552, _e553));
                    let _e3384 = dot(vec3<f32>(_e2952, _e2953, _e2954), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3409 = (0.5f / max(((_e197 * sqrt(max((_e3170 + ((_e3359 * (_e3381 * _e3381)) + (_e3362 * (_e3384 * _e3384)))), 0.000001f))) + (_e2977 * sqrt(max((_e697 + ((_e3359 * (_e3375 * _e3375)) + (_e3362 * (_e3378 * _e3378)))), 0.000001f)))), 0.000001f));
                    let _e3425 = (_e864 * (_e754 * ((((max(((_e3282 + (_e3294 * _e3325)) - ((_e3296 - (_e3296 * _e928)) * _e3318)), 0f) * _e769) * _e3372) * _e3409) * _e768)));
                    let _e3426 = (_e866 * (_e759 * ((((max(((_e3283 + (_e3298 * _e3325)) - ((_e3300 - (_e3300 * _e929)) * _e3318)), 0f) * _e769) * _e3372) * _e3409) * _e768)));
                    let _e3427 = (_e868 * (_e764 * ((((max(((_e3284 + (_e3302 * _e3325)) - ((_e3304 - (_e3304 * _e930)) * _e3318)), 0f) * _e769) * _e3372) * _e3409) * _e768)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1089 + (_e2092 * (_e2977 * _e3425)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1087 + (_e2094 * (_e2977 * _e3426)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1085 + (_e2096 * (_e2977 * _e3427)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1083 + (_e2092 * (_e2977 * (_e3273 - _e3425))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1081 + (_e2094 * (_e2977 * (_e3274 - _e3426))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1079 + (_e2096 * (_e2977 * (_e3275 - _e3427))));
                }
                let _e3456 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3458 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3460 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e3462 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3464 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3466 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e789 {
                    let _e3469 = pow(abs(_e3021), 5f);
                    let _e3477 = (_e977 * sqrt(_e984));
                    let _e3480 = (_e979 * (_e977 * sqrt(_e984)));
                    let _e3483 = dot(vec3<f32>(_e2968, _e2969, _e2970), vec3<f32>(_e551, _e552, _e553));
                    let _e3486 = dot(vec3<f32>(_e2968, _e2969, _e2970), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3488 = (_e3477 * _e3477);
                    let _e3491 = (_e3480 * _e3480);
                    let _e3494 = (_e3144 + (((_e3483 * _e3483) / _e3488) + ((_e3486 * _e3486) / _e3491)));
                    let _e3504 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                    let _e3507 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3510 = dot(vec3<f32>(_e2952, _e2953, _e2954), vec3<f32>(_e551, _e552, _e553));
                    let _e3513 = dot(vec3<f32>(_e2952, _e2953, _e2954), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3540 = ((_e974 + ((1f - _e974) * select(_e3469, -(_e3469), (_e3021 < 0f)))) * ((1f / (_e3494 * (((_e3477 * 3.1415927f) * _e3480) * _e3494))) * (0.5f / max(((_e197 * sqrt(max((_e3170 + ((_e3488 * (_e3510 * _e3510)) + (_e3491 * (_e3513 * _e3513)))), 0.000001f))) + (_e2977 * sqrt(max((_e697 + ((_e3488 * (_e3504 * _e3504)) + (_e3491 * (_e3507 * _e3507)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3540 * bitcast<f32>(_e454)) * _e765);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3540 * bitcast<f32>(_e459)) * _e765);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3540 * bitcast<f32>(_e464)) * _e765);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3557 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3559 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3561 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e988 <= 0f)) {
                    let _e3564 = (((_e993 + -1f) * _e3144) + 1f);
                    let _e3585 = ((_e2993 * ((1f / ((_e993 * (((1f / _e197) + (1f / _e2977)) + -2f)) + 1f)) * (_e993 / ((_e3564 * _e3564) * 3.1415927f)))) / max(((_e197 * 4f) * _e2977), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3585 * bitcast<f32>(_e419)) * _e988);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3585 * bitcast<f32>(_e424)) * _e988);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3585 * bitcast<f32>(_e429)) * _e988);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3602 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3604 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3606 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1003 <= 0f)) {
                    let _e3608 = (_e931 * sqrt(_e938));
                    if !((_e1004 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e329), 0.000001f))) / _e1004);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e334), 0.000001f))) / _e1004);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e339), 0.000001f))) / _e1004);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3628 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3630 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3632 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3635 = pow(abs(_e1025), 5f);
                    let _e3644 = (_e3608 * _e3608);
                    let _e3649 = ((_e3144 * (_e3644 + -1f)) + 1f);
                    let _e3655 = (1f - _e3644);
                    let _e3674 = ((1f - (_e927 + ((1f - _e927) * select(_e3635, -(_e3635), (_e1025 < 0f))))) * ((_e3644 / (_e3649 * (_e3649 * 3.1415927f))) * (0.5f / max(((_e197 * sqrt(max((_e3644 + (_e3170 * _e3655)), 0.000001f))) + (_e2977 * sqrt(max((_e3644 + (_e697 * _e3655)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1004 * -(_e3628))) * _e3674) * bitcast<f32>(_e329)) * _e1003);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1004 * -(_e3630))) * _e3674) * bitcast<f32>(_e334)) * _e1003);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1004 * -(_e3632))) * _e3674) * bitcast<f32>(_e339)) * _e1003);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3703 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3705 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3707 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e770 <= 0f)) {
                    let _e3712 = length(vec3<f32>((_e944 - _e3216), (_e945 - _e3217), (_e946 - _e3218)));
                    let _e3714 = sqrt(3f);
                    let _e3737 = -(_e3712);
                    let _e3745 = (max(((clamp(((_e197 * _e2977) + (((_e701 + max((1f - _e3170), 0f)) - (_e3712 * _e3712)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e379)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1036 * bitcast<f32>(_e374)), 0.000001f)) * _e3714) * _e3737)) * _e3745) * _e784) * _e770);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1036 * bitcast<f32>(_e399)), 0.000001f)) * _e3714) * _e3737)) * _e3745) * _e785) * _e770);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1036 * bitcast<f32>(_e404)), 0.000001f)) * _e3714) * _e3737)) * _e3745) * _e786) * _e770);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3765 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3767 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3769 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1095 + (_e2092 * (_e2977 * (((_e3273 + _e3557) + (_e3602 + _e3703)) + _e3765))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1093 + (_e2094 * (_e2977 * (((_e3274 + _e3559) + (_e3604 + _e3705)) + _e3767))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1091 + (_e2096 * (_e2977 * (((_e3275 + _e3561) + (_e3606 + _e3707)) + _e3769))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3456;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3458;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3460;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3462;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3464;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3466;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1095;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1093;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1091;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1089;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1087;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1085;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1083;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1081;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1079;
            }
            let _e3810 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3810;
            let _e3813 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3813;
            let _e3816 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3816;
            let _e3819 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3819;
            let _e3822 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3822;
            let _e3825 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3825;
            let _e3828 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3828;
            let _e3831 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3831;
            let _e3834 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3834;
            let _e3837 = (_e1077 + 1u);
            if (_e3837 == _e887) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3810;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3813;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3816;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3819;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3822;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3825;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3828;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3831;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3834;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2893;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2893;
                k_u002e_sroa_u002e_0_u002e_0_ = _e3837;
                diff_acc_u002e_sroa_u002e_9_ = _e3834;
                diff_acc_u002e_sroa_u002e_6_ = _e3831;
                diff_acc_u002e_sroa_u002e_0_ = _e3828;
                spec_acc_u002e_sroa_u002e_9_ = _e3825;
                spec_acc_u002e_sroa_u002e_6_ = _e3822;
                spec_acc_u002e_sroa_u002e_0_ = _e3819;
                lo_u002e_sroa_u002e_9_ = _e3816;
                lo_u002e_sroa_u002e_6_ = _e3813;
                lo_u002e_sroa_u002e_0_ = _e3810;
                continue;
            }
        }
    }
    let _e3881 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3883 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3885 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3887 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3889 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3891 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3893 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3895 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3897 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3899 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3909 = uniform_struct_0_1_.f0_.x;
    let _e3913 = uniform_struct_0_1_.f0_.y;
    let _e3917 = uniform_struct_0_1_.f0_.z;
    let _e3921 = (_e682.x * (mix(_e778, (_e778 * _e769), _e767) * _e3909));
    let _e3922 = (_e682.x * (mix(_e779, (_e779 * _e769), _e767) * _e3913));
    let _e3923 = (_e682.x * (mix(_e780, (_e780 * _e769), _e767) * _e3917));
    let _e3924 = bitcast<f32>(_e489);
    if !((_e3924 <= 0f)) {
        let _e3931 = (_e3924 * bitcast<f32>(_e494));
        let _e3932 = (_e3924 * bitcast<f32>(_e499));
        let _e3933 = (_e3924 * bitcast<f32>(_e504));
        let _e3935 = (1f - _e197);
        let _e3938 = pow(abs(_e3935), 5f);
        let _e3948 = ((1f - _e765) + ((1f - select(_e3938, -(_e3938), (_e3935 < 0f))) * _e765));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3931 + ((((_e3931 * bitcast<f32>(_e454)) * _e3948) - _e3931) * _e765));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e3932 + ((((_e3932 * bitcast<f32>(_e459)) * _e3948) - _e3932) * _e765));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e3933 + ((((_e3933 * bitcast<f32>(_e464)) * _e3948) - _e3933) * _e765));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e3977 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e3979 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e3981 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e3982 = bitcast<f32>(_e284);
    let _e3987 = ((_e3982 + -1f) / (_e3982 + 1f));
    let _e3988 = (_e3987 * _e3987);
    let _e3996 = (dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e188, _e189, _e190)) * 2f);
    let _e4005 = uniform_struct_0_1_.f4_;
    let _e4010 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e166 * _e3996) - _e188), ((_e167 * _e3996) - _e189), ((_e168 * _e3996) - _e190)), (_e276 * _e4005));
    let _e4016 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e166, _e167, _e168));
    let _e4022 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e197, _e276));
    let _e4027 = uniform_struct_0_1_.f3_;
    let _e4029 = (1f - _e767);
    let _e4039 = (_e4010.x * ((mix(_e3988, _e781, _e767) * _e4022.x) + _e4022.y));
    let _e4040 = (_e4010.y * ((mix(_e3988, _e782, _e767) * _e4022.x) + _e4022.y));
    let _e4041 = (_e4010.z * ((mix(_e3988, _e783, _e767) * _e4022.x) + _e4022.y));
    let _e4045 = max((1f - _e4022.y), 0f);
    let _e4058 = (_e682.x * (_e4027 * (_e4039 + (((_e4029 * _e778) * _e4016.x) * _e4045))));
    let _e4059 = (_e682.x * (_e4027 * (_e4040 + (((_e4029 * _e779) * _e4016.y) * _e4045))));
    let _e4060 = (_e682.x * (_e4027 * (_e4041 + (((_e4029 * _e780) * _e4016.z) * _e4045))));
    let _e4073 = !((bitcast<f32>(_e519) >= 0.5f));
    let _e4074 = select(_e3977, (((_e3881 + _e3921) + _e3977) + _e4058), _e4073);
    let _e4075 = select(_e3979, (((_e3883 + _e3922) + _e3979) + _e4059), _e4073);
    let _e4076 = select(_e3981, (((_e3885 + _e3923) + _e3981) + _e4060), _e4073);
    let _e4080 = ((_e4074 <= _e4074) && (0f <= 0f));
    if _e4080 {
        if (abs(_e4074) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4074;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4090 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4094 = ((_e4075 <= _e4075) && (0f <= 0f));
    if _e4094 {
        if (abs(_e4075) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4075;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4104 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4108 = ((_e4076 <= _e4076) && (0f <= 0f));
    if _e4108 {
        if (abs(_e4076) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4076;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4118 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4080 {
        if !((abs(_e4074) < 100000000000000000000f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4130 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4094 {
        if !((abs(_e4075) < 100000000000000000000f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4142 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4108 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4146 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4151 = select(0f, 1f, (_e871 == 7u));
        let _e4171 = select(0f, 1f, (_e871 == 3u));
        let _e4176 = select(0f, 1f, (_e871 == 2u));
        let _e4181 = select(0f, 1f, (_e871 == 1u));
        let _e4186 = select(0f, 1f, (_e871 == 0u));
        let _e4188 = (_e4027 * _e4041);
        let _e4192 = (_e4027 * _e4040);
        let _e4196 = (_e4027 * _e4039);
        let _e4201 = select(_e4146, _e4142, (_e4142 > _e4146));
        let _e4203 = select(_e4201, _e4130, (_e4130 > _e4201));
        let _e4214 = select(0f, 1f, (dot(vec3<f32>(_e4090, _e4104, _e4118), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4248 = (_e276 * select(0f, 1f, (_e871 == 4u)));
        let _e4252 = (select(0f, 1f, (_e871 == 5u)) * _e767);
        let _e4256 = (select(0f, 1f, (_e871 == 6u)) * _e3899);
        fragment_out = vec4<f32>(((_e4256 + (_e4252 + (_e4248 + ((_e4171 * ((_e3893 + _e3921) + (_e4058 - _e4196))) + ((_e4176 * _e4196) + ((_e4181 * _e3887) + (_e4186 * _e4090))))))) + (_e4151 * mix(mix(_e4090, 1f, _e4214), 1f, _e4203))), ((_e4256 + (_e4252 + (_e4248 + ((_e4171 * ((_e3895 + _e3922) + (_e4059 - _e4192))) + ((_e4176 * _e4192) + ((_e4181 * _e3889) + (_e4186 * _e4104))))))) + (_e4151 * mix(mix(_e4104, 0f, _e4214), 0f, _e4203))), ((_e4256 + (_e4252 + (_e4248 + ((_e4171 * ((_e3897 + _e3923) + (_e4060 - _e4188))) + ((_e4176 * _e4188) + ((_e4181 * _e3891) + (_e4186 * _e4118))))))) + (_e4151 * mix(mix(_e4118, 0f, _e4214), 1f, _e4203))), bitcast<f32>(_e509));
        let _e4269 = fragment_out;
        return _e4269;
    }
    if !((abs(_e4076) < 100000000000000000000f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4277 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4282 = select(0f, 1f, (_e871 == 7u));
        let _e4302 = select(0f, 1f, (_e871 == 3u));
        let _e4307 = select(0f, 1f, (_e871 == 2u));
        let _e4312 = select(0f, 1f, (_e871 == 1u));
        let _e4317 = select(0f, 1f, (_e871 == 0u));
        let _e4319 = (_e4027 * _e4041);
        let _e4323 = (_e4027 * _e4040);
        let _e4327 = (_e4027 * _e4039);
        let _e4332 = select(_e4277, _e4142, (_e4142 > _e4277));
        let _e4334 = select(_e4332, _e4130, (_e4130 > _e4332));
        let _e4345 = select(0f, 1f, (dot(vec3<f32>(_e4090, _e4104, _e4118), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4379 = (_e276 * select(0f, 1f, (_e871 == 4u)));
        let _e4383 = (select(0f, 1f, (_e871 == 5u)) * _e767);
        let _e4387 = (select(0f, 1f, (_e871 == 6u)) * _e3899);
        fragment_out = vec4<f32>(((_e4387 + (_e4383 + (_e4379 + ((_e4302 * ((_e3893 + _e3921) + (_e4058 - _e4327))) + ((_e4307 * _e4327) + ((_e4312 * _e3887) + (_e4317 * _e4090))))))) + (_e4282 * mix(mix(_e4090, 1f, _e4345), 1f, _e4334))), ((_e4387 + (_e4383 + (_e4379 + ((_e4302 * ((_e3895 + _e3922) + (_e4059 - _e4323))) + ((_e4307 * _e4323) + ((_e4312 * _e3889) + (_e4317 * _e4104))))))) + (_e4282 * mix(mix(_e4104, 0f, _e4345), 0f, _e4334))), ((_e4387 + (_e4383 + (_e4379 + ((_e4302 * ((_e3897 + _e3923) + (_e4060 - _e4319))) + ((_e4307 * _e4319) + ((_e4312 * _e3891) + (_e4317 * _e4118))))))) + (_e4282 * mix(mix(_e4118, 0f, _e4345), 1f, _e4334))), bitcast<f32>(_e509));
        let _e4400 = fragment_out;
        return _e4400;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4404 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4409 = select(0f, 1f, (_e871 == 7u));
    let _e4429 = select(0f, 1f, (_e871 == 3u));
    let _e4434 = select(0f, 1f, (_e871 == 2u));
    let _e4439 = select(0f, 1f, (_e871 == 1u));
    let _e4444 = select(0f, 1f, (_e871 == 0u));
    let _e4446 = (_e4027 * _e4041);
    let _e4450 = (_e4027 * _e4040);
    let _e4454 = (_e4027 * _e4039);
    let _e4459 = select(_e4404, _e4142, (_e4142 > _e4404));
    let _e4461 = select(_e4459, _e4130, (_e4130 > _e4459));
    let _e4472 = select(0f, 1f, (dot(vec3<f32>(_e4090, _e4104, _e4118), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e4506 = (_e276 * select(0f, 1f, (_e871 == 4u)));
    let _e4510 = (select(0f, 1f, (_e871 == 5u)) * _e767);
    let _e4514 = (select(0f, 1f, (_e871 == 6u)) * _e3899);
    fragment_out = vec4<f32>(((_e4514 + (_e4510 + (_e4506 + ((_e4429 * ((_e3893 + _e3921) + (_e4058 - _e4454))) + ((_e4434 * _e4454) + ((_e4439 * _e3887) + (_e4444 * _e4090))))))) + (_e4409 * mix(mix(_e4090, 1f, _e4472), 1f, _e4461))), ((_e4514 + (_e4510 + (_e4506 + ((_e4429 * ((_e3895 + _e3922) + (_e4059 - _e4450))) + ((_e4434 * _e4450) + ((_e4439 * _e3889) + (_e4444 * _e4104))))))) + (_e4409 * mix(mix(_e4104, 0f, _e4472), 0f, _e4461))), ((_e4514 + (_e4510 + (_e4506 + ((_e4429 * ((_e3897 + _e3923) + (_e4060 - _e4446))) + ((_e4434 * _e4446) + ((_e4439 * _e3891) + (_e4444 * _e4118))))))) + (_e4409 * mix(mix(_e4118, 0f, _e4472), 1f, _e4461))), bitcast<f32>(_e509));
    let _e4527 = fragment_out;
    return _e4527;
}
