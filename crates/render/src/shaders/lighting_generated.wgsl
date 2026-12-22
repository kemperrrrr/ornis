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
        let _e932 = (1f - bitcast<f32>(_e289));
        let _e937 = (2f / ((_e932 * _e932) + 1f));
        let _e941 = (_e188 - (_e166 * _e197));
        let _e942 = (_e189 - (_e167 * _e197));
        let _e943 = (_e190 - (_e168 * _e197));
        let _e945 = (1f - _e767);
        let _e954 = bitcast<f32>(_e439);
        let _e955 = (_e775 * _e775);
        let _e958 = (_e954 * _e954);
        let _e960 = (1f - bitcast<f32>(_e444));
        let _e965 = (2f / ((_e960 * _e960) + 1f));
        let _e969 = bitcast<f32>(_e409);
        let _e973 = bitcast<f32>(_e414);
        let _e974 = (_e973 * _e973);
        let _e984 = bitcast<f32>(_e309);
        let _e985 = bitcast<f32>(_e314);
        let _e1007 = select(0.999999f, (1f - _e193), _e195);
        let _e1018 = bitcast<f32>(_e369);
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
            let _e1057 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1059 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1061 = diff_acc_u002e_sroa_u002e_9_;
            let _e1063 = diff_acc_u002e_sroa_u002e_6_;
            let _e1065 = diff_acc_u002e_sroa_u002e_0_;
            let _e1067 = spec_acc_u002e_sroa_u002e_9_;
            let _e1069 = spec_acc_u002e_sroa_u002e_6_;
            let _e1071 = spec_acc_u002e_sroa_u002e_0_;
            let _e1073 = lo_u002e_sroa_u002e_9_;
            let _e1075 = lo_u002e_sroa_u002e_6_;
            let _e1077 = lo_u002e_sroa_u002e_0_;
            if (_e1059 < _e874) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1059;
            } else {
                let _e1083 = storage_0_21_[(((_e877 * _e679) - _e874) + _e1059)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1083;
            }
            let _e1086 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1088 = (_e1086 * 36u);
            let _e1091 = storage_0_20_[_e1088];
            let _e1092 = bitcast<f32>(_e1091);
            let _e1095 = storage_0_20_[_e1088];
            let _e1096 = bitcast<f32>(_e1095);
            let _e1098 = (_e1088 + 8u);
            let _e1101 = storage_0_20_[_e1098];
            let _e1103 = (_e1088 + 9u);
            let _e1106 = storage_0_20_[_e1103];
            let _e1108 = (_e1088 + 10u);
            let _e1111 = storage_0_20_[_e1108];
            if (_e1096 < 2.5f) {
                surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1101);
                surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1106);
                surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1111);
            } else {
                let _e1124 = storage_0_20_[(_e1088 | 1u)];
                let _e1125 = bitcast<f32>(_e1124);
                let _e1130 = storage_0_20_[(_e1088 | 2u)];
                let _e1131 = bitcast<f32>(_e1130);
                let _e1136 = storage_0_20_[(_e1088 | 3u)];
                let _e1137 = bitcast<f32>(_e1136);
                if (_e1096 < 4f) {
                    let _e1144 = storage_0_20_[(_e1088 + 4u)];
                    let _e1149 = storage_0_20_[(_e1088 + 5u)];
                    let _e1154 = storage_0_20_[(_e1088 + 6u)];
                    let _e1155 = bitcast<f32>(_e1144);
                    let _e1156 = bitcast<f32>(_e1149);
                    let _e1157 = bitcast<f32>(_e1154);
                    let _e1161 = (1f / length(vec3<f32>(_e1155, _e1156, _e1157)));
                    let _e1162 = (_e1161 * _e1155);
                    let _e1163 = (_e1161 * _e1156);
                    let _e1164 = (_e1161 * _e1157);
                    let _e1169 = storage_0_20_[(_e1088 + 17u)];
                    let _e1170 = bitcast<f32>(_e1169);
                    let _e1175 = storage_0_20_[(_e1088 + 18u)];
                    let _e1176 = bitcast<f32>(_e1175);
                    let _e1177 = bitcast<f32>(_e1101);
                    let _e1178 = bitcast<f32>(_e1106);
                    let _e1179 = bitcast<f32>(_e1111);
                    let _e1180 = (_e129 - _e1177);
                    let _e1181 = (_e130 - _e1178);
                    let _e1182 = (_e131 - _e1179);
                    let _e1186 = (1f / length(vec3<f32>(_e1125, _e1131, _e1137)));
                    let _e1187 = (_e1186 * _e1125);
                    let _e1188 = (_e1186 * _e1131);
                    let _e1189 = (_e1186 * _e1137);
                    let _e1194 = clamp(dot(vec3<f32>(_e1180, _e1181, _e1182), vec3<f32>(_e1162, _e1163, _e1164)), -(_e1170), _e1170);
                    let _e1199 = clamp(dot(vec3<f32>(_e1180, _e1181, _e1182), vec3<f32>(_e1187, _e1188, _e1189)), -(_e1176), _e1176);
                    surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1162 * _e1194) + (_e1187 * _e1199)) + _e1177);
                    surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1163 * _e1194) + (_e1188 * _e1199)) + _e1178);
                    surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1164 * _e1194) + (_e1189 * _e1199)) + _e1179);
                } else {
                    let _e1219 = storage_0_20_[(_e1088 + 17u)];
                    let _e1223 = (1f / length(vec3<f32>(_e1125, _e1131, _e1137)));
                    let _e1224 = (_e1223 * _e1125);
                    let _e1225 = (_e1223 * _e1131);
                    let _e1226 = (_e1223 * _e1137);
                    let _e1227 = bitcast<f32>(_e1101);
                    let _e1228 = bitcast<f32>(_e1106);
                    let _e1229 = bitcast<f32>(_e1111);
                    let _e1230 = (_e129 - _e1227);
                    let _e1231 = (_e130 - _e1228);
                    let _e1232 = (_e131 - _e1229);
                    let _e1235 = dot(vec3<f32>(_e1230, _e1231, _e1232), vec3<f32>(_e1224, _e1225, _e1226));
                    let _e1239 = (_e1230 - (_e1235 * _e1224));
                    let _e1240 = (_e1231 - (_e1235 * _e1225));
                    let _e1241 = (_e1232 - (_e1235 * _e1226));
                    let _e1243 = length(vec3<f32>(_e1239, _e1240, _e1241));
                    if (_e1243 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1219) / _e1243), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    }
                    let _e1254 = pull_u002e_sroa_u002e_0_u002e_0_2;
                    surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1239 * _e1254) + _e1227);
                    surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1240 * _e1254) + _e1228);
                    surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1241 * _e1254) + _e1229);
                }
            }
            let _e1265 = surface_u002e_sroa_u002e_0_u002e_0_;
            let _e1267 = surface_u002e_sroa_u002e_6_u002e_0_;
            let _e1269 = surface_u002e_sroa_u002e_9_u002e_0_;
            let _e1274 = length(vec3<f32>((_e1265 - _e129), (_e1267 - _e130), (_e1269 - _e131)));
            let _e1276 = (_e1092 < 0.5f);
            let _e1279 = select(1f, 0f, _e1276);
            let _e1281 = (_e1088 + 16u);
            let _e1284 = storage_0_20_[_e1281];
            let _e1285 = bitcast<f32>(_e1284);
            let _e1297 = storage_0_20_[(_e1088 + 12u)];
            let _e1302 = storage_0_20_[(_e1088 + 13u)];
            let _e1307 = storage_0_20_[(_e1088 + 14u)];
            let _e1312 = storage_0_20_[(_e1088 + 15u)];
            let _e1313 = bitcast<f32>(_e1312);
            let _e1316 = storage_0_20_[_e1098];
            let _e1319 = storage_0_20_[_e1103];
            let _e1322 = storage_0_20_[_e1108];
            let _e1324 = (_e129 - bitcast<f32>(_e1316));
            let _e1326 = (_e130 - bitcast<f32>(_e1319));
            let _e1328 = (_e131 - bitcast<f32>(_e1322));
            let _e1332 = (1f / length(vec3<f32>(_e1324, _e1326, _e1328)));
            let _e1337 = (_e1088 + 4u);
            let _e1340 = storage_0_20_[_e1337];
            let _e1342 = (_e1088 + 5u);
            let _e1345 = storage_0_20_[_e1342];
            let _e1347 = (_e1088 + 6u);
            let _e1350 = storage_0_20_[_e1347];
            let _e1351 = bitcast<f32>(_e1340);
            let _e1352 = bitcast<f32>(_e1345);
            let _e1353 = bitcast<f32>(_e1350);
            let _e1357 = (1f / length(vec3<f32>(_e1351, _e1352, _e1353)));
            let _e1368 = select(1f, 0f, (_e1092 < 1.5f));
            let _e1374 = (_e1088 + 18u);
            let _e1377 = storage_0_20_[_e1374];
            let _e1380 = (_e1088 + 17u);
            let _e1383 = storage_0_20_[_e1380];
            let _e1387 = mix(1f, smoothstep(bitcast<f32>(_e1377), bitcast<f32>(_e1383), dot(vec3<f32>((_e1357 * _e1351), (_e1357 * _e1352), (_e1357 * _e1353)), vec3<f32>((_e1324 * _e1332), (_e1326 * _e1332), (_e1328 * _e1332)))), select(0f, _e1368, (_e1092 < 2.5f)));
            let _e1388 = (_e1274 * _e1274);
            let _e1403 = (mix(1f, (1f - smoothstep((_e1285 * 0.99f), _e1285, _e1274)), _e1279) * mix(1f, (1f / select(_e1388, 0.000001f, (_e1388 < 0.000001f))), _e1279));
            let _e1407 = (_e1387 * ((bitcast<f32>(_e1297) * _e1313) * _e1403));
            let _e1408 = (_e1387 * ((bitcast<f32>(_e1302) * _e1313) * _e1403));
            let _e1409 = (_e1387 * ((bitcast<f32>(_e1307) * _e1313) * _e1403));
            let _e1413 = select((1f - _e1368), 0f, _e1276);
            if (((1f - _e1279) * select(1f, 0f, (_e1285 < 0.5f))) > 0.5f) {
                let _e1428 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1433 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1438 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1441 = dot(vec3<f32>((_e129 - _e172), (_e130 - _e176), (_e131 - _e180)), vec3<f32>(_e1428, _e1433, _e1438));
                let _e1446 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1451 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1456 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1461 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1465 = uniform_struct_0_1_.f6_.f3_;
                let _e1469 = select(1f, 0f, (_e1441 < _e1451));
                let _e1473 = select(1f, 0f, (_e1441 < _e1456));
                let _e1477 = select(1f, 0f, (_e1441 < _e1461));
                let _e1480 = u32(((_e1469 + _e1473) + _e1477));
                let _e1483 = mix(mix(mix(_e1451, _e1456, _e1469), _e1461, _e1473), _e1465, _e1477);
                let _e1493 = uniform_struct_0_1_.f6_.f0_[_e1480].f0_.x;
                let _e1500 = uniform_struct_0_1_.f6_.f0_[_e1480].f1_.x;
                let _e1507 = uniform_struct_0_1_.f6_.f0_[_e1480].f2_.x;
                let _e1514 = uniform_struct_0_1_.f6_.f0_[_e1480].f3_.x;
                let _e1527 = uniform_struct_0_1_.f6_.f0_[_e1480].f0_.y;
                let _e1534 = uniform_struct_0_1_.f6_.f0_[_e1480].f1_.y;
                let _e1541 = uniform_struct_0_1_.f6_.f0_[_e1480].f2_.y;
                let _e1548 = uniform_struct_0_1_.f6_.f0_[_e1480].f3_.y;
                let _e1561 = uniform_struct_0_1_.f6_.f0_[_e1480].f0_.z;
                let _e1568 = uniform_struct_0_1_.f6_.f0_[_e1480].f1_.z;
                let _e1575 = uniform_struct_0_1_.f6_.f0_[_e1480].f2_.z;
                let _e1582 = uniform_struct_0_1_.f6_.f0_[_e1480].f3_.z;
                let _e1595 = uniform_struct_0_1_.f6_.f0_[_e1480].f0_.w;
                let _e1602 = uniform_struct_0_1_.f6_.f0_[_e1480].f1_.w;
                let _e1609 = uniform_struct_0_1_.f6_.f0_[_e1480].f2_.w;
                let _e1616 = uniform_struct_0_1_.f6_.f0_[_e1480].f3_.w;
                let _e1622 = (_e1616 + (((_e129 * _e1595) + (_e130 * _e1602)) + (_e131 * _e1609)));
                let _e1639 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1514 + (((_e129 * _e1493) + (_e130 * _e1500)) + (_e131 * _e1507))) / _e1622) * 0.5f) + 0.5f), (0.5f - (((_e1548 + (((_e129 * _e1527) + (_e130 * _e1534)) + (_e131 * _e1541))) / _e1622) * 0.5f))), _e1480, (((_e1582 + (((_e129 * _e1561) + (_e130 * _e1568)) + (_e131 * _e1575))) / _e1622) + -0.001f));
                if (_e1480 < 3u) {
                    let _e1644 = ((_e1483 - mix(mix(mix(_e1446, _e1451, _e1469), _e1456, _e1473), _e1461, _e1477)) * 0.08f);
                    let _e1650 = ((_e1483 - _e1441) / select(_e1644, 0.000001f, (_e1644 < 0.000001f)));
                    let _e1654 = select(_e1650, 0f, (_e1650 < 0f));
                    let _e1660 = (_e1480 + 1u);
                    let _e1667 = uniform_struct_0_1_.f6_.f0_[_e1660].f0_.x;
                    let _e1674 = uniform_struct_0_1_.f6_.f0_[_e1660].f1_.x;
                    let _e1681 = uniform_struct_0_1_.f6_.f0_[_e1660].f2_.x;
                    let _e1688 = uniform_struct_0_1_.f6_.f0_[_e1660].f3_.x;
                    let _e1701 = uniform_struct_0_1_.f6_.f0_[_e1660].f0_.y;
                    let _e1708 = uniform_struct_0_1_.f6_.f0_[_e1660].f1_.y;
                    let _e1715 = uniform_struct_0_1_.f6_.f0_[_e1660].f2_.y;
                    let _e1722 = uniform_struct_0_1_.f6_.f0_[_e1660].f3_.y;
                    let _e1735 = uniform_struct_0_1_.f6_.f0_[_e1660].f0_.z;
                    let _e1742 = uniform_struct_0_1_.f6_.f0_[_e1660].f1_.z;
                    let _e1749 = uniform_struct_0_1_.f6_.f0_[_e1660].f2_.z;
                    let _e1756 = uniform_struct_0_1_.f6_.f0_[_e1660].f3_.z;
                    let _e1769 = uniform_struct_0_1_.f6_.f0_[_e1660].f0_.w;
                    let _e1776 = uniform_struct_0_1_.f6_.f0_[_e1660].f1_.w;
                    let _e1783 = uniform_struct_0_1_.f6_.f0_[_e1660].f2_.w;
                    let _e1790 = uniform_struct_0_1_.f6_.f0_[_e1660].f3_.w;
                    let _e1796 = (_e1790 + (((_e129 * _e1769) + (_e130 * _e1776)) + (_e131 * _e1783)));
                    let _e1813 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1688 + (((_e129 * _e1667) + (_e130 * _e1674)) + (_e131 * _e1681))) / _e1796) * 0.5f) + 0.5f), (0.5f - (((_e1722 + (((_e129 * _e1701) + (_e130 * _e1708)) + (_e131 * _e1715))) / _e1796) * 0.5f))), _e1660, (((_e1756 + (((_e129 * _e1735) + (_e130 * _e1742)) + (_e131 * _e1749))) / _e1796) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1813, _e1639, select(_e1654, 1f, (_e1654 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1639;
                }
                let _e1818 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1407 * _e1818);
                radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1408 * _e1818);
                radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1409 * _e1818);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1407;
                radiance_u002e_sroa_u002e_12_u002e_0_ = _e1408;
                radiance_u002e_sroa_u002e_20_u002e_0_ = _e1409;
            }
            let _e1829 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1831 = radiance_u002e_sroa_u002e_12_u002e_0_;
            let _e1833 = radiance_u002e_sroa_u002e_20_u002e_0_;
            let _e1835 = (_e1088 + 19u);
            let _e1838 = storage_0_20_[_e1835];
            if !((bitcast<f32>(_e1838) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1829;
                radiance_u002e_sroa_u002e_12_u002e_2_ = _e1831;
                radiance_u002e_sroa_u002e_20_u002e_2_ = _e1833;
            } else {
                if !((_e1413 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1829;
                    radiance_u002e_sroa_u002e_12_u002e_1_ = _e1831;
                    radiance_u002e_sroa_u002e_20_u002e_1_ = _e1833;
                } else {
                    let _e1856 = storage_0_20_[(_e1088 + 20u)];
                    let _e1862 = storage_0_20_[(_e1088 + 24u)];
                    let _e1868 = storage_0_20_[(_e1088 + 28u)];
                    let _e1874 = storage_0_20_[(_e1088 + 32u)];
                    let _e1886 = storage_0_20_[(_e1088 + 21u)];
                    let _e1892 = storage_0_20_[(_e1088 + 25u)];
                    let _e1898 = storage_0_20_[(_e1088 + 29u)];
                    let _e1904 = storage_0_20_[(_e1088 + 33u)];
                    let _e1916 = storage_0_20_[(_e1088 + 22u)];
                    let _e1922 = storage_0_20_[(_e1088 + 26u)];
                    let _e1928 = storage_0_20_[(_e1088 + 30u)];
                    let _e1934 = storage_0_20_[(_e1088 + 34u)];
                    let _e1946 = storage_0_20_[(_e1088 + 23u)];
                    let _e1952 = storage_0_20_[(_e1088 + 27u)];
                    let _e1958 = storage_0_20_[(_e1088 + 31u)];
                    let _e1964 = storage_0_20_[(_e1088 + 35u)];
                    let _e1971 = ((((_e129 * bitcast<f32>(_e1946)) + (_e130 * bitcast<f32>(_e1952))) + (_e131 * bitcast<f32>(_e1958))) + bitcast<f32>(_e1964));
                    let _e1976 = (((((((_e129 * bitcast<f32>(_e1856)) + (_e130 * bitcast<f32>(_e1862))) + (_e131 * bitcast<f32>(_e1868))) + bitcast<f32>(_e1874)) / _e1971) * 0.5f) + 0.5f);
                    let _e1981 = (0.5f - ((((((_e129 * bitcast<f32>(_e1886)) + (_e130 * bitcast<f32>(_e1892))) + (_e131 * bitcast<f32>(_e1898))) + bitcast<f32>(_e1904)) / _e1971) * 0.5f));
                    let _e1986 = storage_0_20_[(_e1088 | 3u)];
                    let _e1987 = bitcast<f32>(_e1986);
                    let _e1990 = storage_0_20_[_e1835];
                    if (_e1987 > 0f) {
                        let _e1999 = storage_0_20_[(_e1088 | 1u)];
                        let _e2005 = storage_0_20_[(_e1088 | 2u)];
                        let _e2009 = storage_0_20_[_e1835];
                        let _e2014 = (((bitcast<f32>(_e2009) - _e1987) * 0.25f) / _e1987);
                        let _e2016 = (1f - _e2014);
                        let _e2018 = select(_e1976, _e2014, (_e1976 < _e2014));
                        let _e2022 = select(_e1981, _e2014, (_e1981 < _e2014));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2022, _e2016, (_e2022 > _e2016)) * _e1987) + bitcast<f32>(_e2005));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2018, _e2016, (_e2018 > _e2016)) * _e1987) + bitcast<f32>(_e1999));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1990));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1981;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1976;
                    }
                    let _e2037 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e2039 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e2041 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e2048 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2041, _e2039), _e2037, ((((((_e129 * bitcast<f32>(_e1916)) + (_e130 * bitcast<f32>(_e1922))) + (_e131 * bitcast<f32>(_e1928))) + bitcast<f32>(_e1934)) / _e1971) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1829 * _e2048);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1831 * _e2048);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1833 * _e2048);
                }
                let _e2056 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e2058 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e2060 = radiance_u002e_sroa_u002e_20_u002e_1_;
                if (_e1413 > 0.5f) {
                    let _e2065 = storage_0_20_[_e1098];
                    let _e2068 = storage_0_20_[_e1103];
                    let _e2071 = storage_0_20_[_e1108];
                    let _e2073 = (_e129 - bitcast<f32>(_e2065));
                    let _e2075 = (_e130 - bitcast<f32>(_e2068));
                    let _e2077 = (_e131 - bitcast<f32>(_e2071));
                    let _e2078 = abs(_e2073);
                    let _e2079 = abs(_e2075);
                    let _e2081 = select(_e2078, _e2079, (_e2079 > _e2078));
                    let _e2082 = abs(_e2077);
                    let _e2087 = storage_0_20_[_e1281];
                    let _e2093 = select(bitcast<f32>(_e2087), 1f, (bitcast<f32>(_e2087) < 1f));
                    let _e2095 = (_e2093 + -0.1f);
                    let _e2103 = (((_e2093 / _e2095) - ((_e2093 * 0.1f) / (select(_e2081, _e2082, (_e2082 > _e2081)) * _e2095))) + -0.001f);
                    let _e2108 = storage_0_20_[(_e1088 | 3u)];
                    let _e2109 = bitcast<f32>(_e2108);
                    if (_e2109 > 0f) {
                        let _e2112 = abs(_e2073);
                        let _e2113 = abs(_e2075);
                        let _e2114 = abs(_e2077);
                        let _e2116 = select(_e2113, _e2114, (_e2114 > _e2113));
                        let _e2118 = select(_e2112, _e2116, (_e2116 > _e2112));
                        let _e2119 = -(_e2077);
                        let _e2120 = -(_e2075);
                        if ((_e2112 >= _e2113) & (_e2112 >= _e2114)) {
                            if (_e2073 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2120;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2077;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2120;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2119;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e2113 >= _e2114)) {
                                if (_e2077 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2120;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2073);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2120;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2073;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e2075 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2119;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2073;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2077;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2073;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2158 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2160 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2162 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2167 = (((_e2160 / _e2118) * 0.5f) + 0.5f);
                        let _e2172 = (((_e2158 / _e2118) * 0.5f) + 0.5f);
                        let _e2177 = storage_0_20_[(_e1088 | 1u)];
                        let _e2183 = storage_0_20_[(_e1088 | 2u)];
                        let _e2187 = storage_0_20_[_e1835];
                        let _e2188 = bitcast<f32>(_e2187);
                        let _e2192 = (((_e2188 - _e2109) * 0.25f) / _e2109);
                        let _e2194 = (1f - _e2192);
                        let _e2196 = select(_e2167, _e2192, (_e2167 < _e2192));
                        let _e2200 = select(_e2172, _e2192, (_e2172 < _e2192));
                        let _e2213 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2162 * _e2188) + bitcast<f32>(_e2177)) + (select(_e2196, _e2194, (_e2196 > _e2194)) * _e2109)), ((select(_e2200, _e2194, (_e2200 > _e2194)) * _e2109) + bitcast<f32>(_e2183))), 0u, _e2103);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2213;
                    } else {
                        let _e2217 = storage_0_20_[_e1835];
                        let _e2223 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2073, _e2075, _e2077), u32(bitcast<f32>(_e2217)), _e2103);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2223;
                    }
                    let _e2226 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2056 * _e2226);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2058 * _e2226);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2060 * _e2226);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e2056;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e2058;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e2060;
                }
            }
            let _e2237 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2239 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e2241 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e871 == 6u) {
                let _e2244 = storage_0_20_[_e1088];
                let _e2245 = bitcast<f32>(_e2244);
                let _e2248 = storage_0_20_[_e1281];
                let _e2252 = storage_0_20_[_e1835];
                let _e2257 = select(1f, 0f, (_e2245 < 0.5f));
                if (((1f - _e2257) * select(1f, 0f, (bitcast<f32>(_e2248) < 0.5f))) > 0.5f) {
                    let _e2274 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2279 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2284 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2287 = dot(vec3<f32>((_e129 - _e172), (_e130 - _e176), (_e131 - _e180)), vec3<f32>(_e2274, _e2279, _e2284));
                    let _e2292 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2297 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2302 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2307 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2311 = uniform_struct_0_1_.f6_.f3_;
                    let _e2315 = select(1f, 0f, (_e2287 < _e2297));
                    let _e2319 = select(1f, 0f, (_e2287 < _e2302));
                    let _e2323 = select(1f, 0f, (_e2287 < _e2307));
                    let _e2326 = u32(((_e2315 + _e2319) + _e2323));
                    let _e2329 = mix(mix(mix(_e2297, _e2302, _e2315), _e2307, _e2319), _e2311, _e2323);
                    let _e2339 = uniform_struct_0_1_.f6_.f0_[_e2326].f0_.x;
                    let _e2346 = uniform_struct_0_1_.f6_.f0_[_e2326].f1_.x;
                    let _e2353 = uniform_struct_0_1_.f6_.f0_[_e2326].f2_.x;
                    let _e2360 = uniform_struct_0_1_.f6_.f0_[_e2326].f3_.x;
                    let _e2373 = uniform_struct_0_1_.f6_.f0_[_e2326].f0_.y;
                    let _e2380 = uniform_struct_0_1_.f6_.f0_[_e2326].f1_.y;
                    let _e2387 = uniform_struct_0_1_.f6_.f0_[_e2326].f2_.y;
                    let _e2394 = uniform_struct_0_1_.f6_.f0_[_e2326].f3_.y;
                    let _e2407 = uniform_struct_0_1_.f6_.f0_[_e2326].f0_.z;
                    let _e2414 = uniform_struct_0_1_.f6_.f0_[_e2326].f1_.z;
                    let _e2421 = uniform_struct_0_1_.f6_.f0_[_e2326].f2_.z;
                    let _e2428 = uniform_struct_0_1_.f6_.f0_[_e2326].f3_.z;
                    let _e2441 = uniform_struct_0_1_.f6_.f0_[_e2326].f0_.w;
                    let _e2448 = uniform_struct_0_1_.f6_.f0_[_e2326].f1_.w;
                    let _e2455 = uniform_struct_0_1_.f6_.f0_[_e2326].f2_.w;
                    let _e2462 = uniform_struct_0_1_.f6_.f0_[_e2326].f3_.w;
                    let _e2468 = (_e2462 + (((_e129 * _e2441) + (_e130 * _e2448)) + (_e131 * _e2455)));
                    let _e2485 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2360 + (((_e129 * _e2339) + (_e130 * _e2346)) + (_e131 * _e2353))) / _e2468) * 0.5f) + 0.5f), (0.5f - (((_e2394 + (((_e129 * _e2373) + (_e130 * _e2380)) + (_e131 * _e2387))) / _e2468) * 0.5f))), _e2326, (((_e2428 + (((_e129 * _e2407) + (_e130 * _e2414)) + (_e131 * _e2421))) / _e2468) + -0.001f));
                    if (_e2326 < 3u) {
                        let _e2490 = ((_e2329 - mix(mix(mix(_e2292, _e2297, _e2315), _e2302, _e2319), _e2307, _e2323)) * 0.08f);
                        let _e2496 = ((_e2329 - _e2287) / select(_e2490, 0.000001f, (_e2490 < 0.000001f)));
                        let _e2500 = select(_e2496, 0f, (_e2496 < 0f));
                        let _e2506 = (_e2326 + 1u);
                        let _e2513 = uniform_struct_0_1_.f6_.f0_[_e2506].f0_.x;
                        let _e2520 = uniform_struct_0_1_.f6_.f0_[_e2506].f1_.x;
                        let _e2527 = uniform_struct_0_1_.f6_.f0_[_e2506].f2_.x;
                        let _e2534 = uniform_struct_0_1_.f6_.f0_[_e2506].f3_.x;
                        let _e2547 = uniform_struct_0_1_.f6_.f0_[_e2506].f0_.y;
                        let _e2554 = uniform_struct_0_1_.f6_.f0_[_e2506].f1_.y;
                        let _e2561 = uniform_struct_0_1_.f6_.f0_[_e2506].f2_.y;
                        let _e2568 = uniform_struct_0_1_.f6_.f0_[_e2506].f3_.y;
                        let _e2581 = uniform_struct_0_1_.f6_.f0_[_e2506].f0_.z;
                        let _e2588 = uniform_struct_0_1_.f6_.f0_[_e2506].f1_.z;
                        let _e2595 = uniform_struct_0_1_.f6_.f0_[_e2506].f2_.z;
                        let _e2602 = uniform_struct_0_1_.f6_.f0_[_e2506].f3_.z;
                        let _e2615 = uniform_struct_0_1_.f6_.f0_[_e2506].f0_.w;
                        let _e2622 = uniform_struct_0_1_.f6_.f0_[_e2506].f1_.w;
                        let _e2629 = uniform_struct_0_1_.f6_.f0_[_e2506].f2_.w;
                        let _e2636 = uniform_struct_0_1_.f6_.f0_[_e2506].f3_.w;
                        let _e2642 = (_e2636 + (((_e129 * _e2615) + (_e130 * _e2622)) + (_e131 * _e2629)));
                        let _e2659 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2534 + (((_e129 * _e2513) + (_e130 * _e2520)) + (_e131 * _e2527))) / _e2642) * 0.5f) + 0.5f), (0.5f - (((_e2568 + (((_e129 * _e2547) + (_e130 * _e2554)) + (_e131 * _e2561))) / _e2642) * 0.5f))), _e2506, (((_e2602 + (((_e129 * _e2581) + (_e130 * _e2588)) + (_e131 * _e2595))) / _e2642) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_4 = mix(_e2659, _e2485, select(_e2500, 1f, (_e2500 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2485;
                    }
                } else {
                    if (bitcast<f32>(_e2252) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        if ((_e2245 < 1.5f) & (_e2257 > 0.5f)) {
                            let _e2673 = storage_0_20_[_e1098];
                            let _e2676 = storage_0_20_[_e1103];
                            let _e2679 = storage_0_20_[_e1108];
                            let _e2681 = (_e129 - bitcast<f32>(_e2673));
                            let _e2683 = (_e130 - bitcast<f32>(_e2676));
                            let _e2685 = (_e131 - bitcast<f32>(_e2679));
                            let _e2686 = abs(_e2681);
                            let _e2687 = abs(_e2683);
                            let _e2689 = select(_e2686, _e2687, (_e2687 > _e2686));
                            let _e2690 = abs(_e2685);
                            let _e2695 = storage_0_20_[_e1281];
                            let _e2701 = select(bitcast<f32>(_e2695), 1f, (bitcast<f32>(_e2695) < 1f));
                            let _e2703 = (_e2701 + -0.1f);
                            let _e2711 = (((_e2701 / _e2703) - ((_e2701 * 0.1f) / (select(_e2689, _e2690, (_e2690 > _e2689)) * _e2703))) + -0.001f);
                            let _e2716 = storage_0_20_[(_e1088 | 3u)];
                            let _e2717 = bitcast<f32>(_e2716);
                            if (_e2717 > 0f) {
                                let _e2720 = abs(_e2681);
                                let _e2721 = abs(_e2683);
                                let _e2722 = abs(_e2685);
                                let _e2724 = select(_e2721, _e2722, (_e2722 > _e2721));
                                let _e2726 = select(_e2720, _e2724, (_e2724 > _e2720));
                                let _e2727 = -(_e2685);
                                let _e2728 = -(_e2683);
                                if ((_e2720 >= _e2721) & (_e2720 >= _e2722)) {
                                    if (_e2681 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2728;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2685;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2728;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2727;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2721 >= _e2722)) {
                                        if (_e2685 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2728;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2681);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2728;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2681;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2683 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2727;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2681;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2685;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2681;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2766 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2768 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2770 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2775 = (((_e2768 / _e2726) * 0.5f) + 0.5f);
                                let _e2780 = (((_e2766 / _e2726) * 0.5f) + 0.5f);
                                let _e2785 = storage_0_20_[(_e1088 | 1u)];
                                let _e2791 = storage_0_20_[(_e1088 | 2u)];
                                let _e2795 = storage_0_20_[_e1835];
                                let _e2796 = bitcast<f32>(_e2795);
                                let _e2800 = (((_e2796 - _e2717) * 0.25f) / _e2717);
                                let _e2802 = (1f - _e2800);
                                let _e2804 = select(_e2775, _e2800, (_e2775 < _e2800));
                                let _e2808 = select(_e2780, _e2800, (_e2780 < _e2800));
                                let _e2821 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2770 * _e2796) + bitcast<f32>(_e2785)) + (select(_e2804, _e2802, (_e2804 > _e2802)) * _e2717)), ((select(_e2808, _e2802, (_e2808 > _e2802)) * _e2717) + bitcast<f32>(_e2791))), 0u, _e2711);
                                _0_u002e_sroa_u002e_0_u002e_0_4 = _e2821;
                            } else {
                                let _e2825 = storage_0_20_[_e1835];
                                let _e2831 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2681, _e2683, _e2685), u32(bitcast<f32>(_e2825)), _e2711);
                                _0_u002e_sroa_u002e_0_u002e_0_4 = _e2831;
                            }
                        } else {
                            let _e2837 = storage_0_20_[(_e1088 + 20u)];
                            let _e2843 = storage_0_20_[(_e1088 + 24u)];
                            let _e2849 = storage_0_20_[(_e1088 + 28u)];
                            let _e2855 = storage_0_20_[(_e1088 + 32u)];
                            let _e2867 = storage_0_20_[(_e1088 + 21u)];
                            let _e2873 = storage_0_20_[(_e1088 + 25u)];
                            let _e2879 = storage_0_20_[(_e1088 + 29u)];
                            let _e2885 = storage_0_20_[(_e1088 + 33u)];
                            let _e2897 = storage_0_20_[(_e1088 + 22u)];
                            let _e2903 = storage_0_20_[(_e1088 + 26u)];
                            let _e2909 = storage_0_20_[(_e1088 + 30u)];
                            let _e2915 = storage_0_20_[(_e1088 + 34u)];
                            let _e2927 = storage_0_20_[(_e1088 + 23u)];
                            let _e2933 = storage_0_20_[(_e1088 + 27u)];
                            let _e2939 = storage_0_20_[(_e1088 + 31u)];
                            let _e2945 = storage_0_20_[(_e1088 + 35u)];
                            let _e2952 = ((((_e129 * bitcast<f32>(_e2927)) + (_e130 * bitcast<f32>(_e2933))) + (_e131 * bitcast<f32>(_e2939))) + bitcast<f32>(_e2945));
                            let _e2957 = (((((((_e129 * bitcast<f32>(_e2837)) + (_e130 * bitcast<f32>(_e2843))) + (_e131 * bitcast<f32>(_e2849))) + bitcast<f32>(_e2855)) / _e2952) * 0.5f) + 0.5f);
                            let _e2962 = (0.5f - ((((((_e129 * bitcast<f32>(_e2867)) + (_e130 * bitcast<f32>(_e2873))) + (_e131 * bitcast<f32>(_e2879))) + bitcast<f32>(_e2885)) / _e2952) * 0.5f));
                            let _e2967 = storage_0_20_[(_e1088 | 3u)];
                            let _e2968 = bitcast<f32>(_e2967);
                            let _e2971 = storage_0_20_[_e1835];
                            if (_e2968 > 0f) {
                                let _e2980 = storage_0_20_[(_e1088 | 1u)];
                                let _e2986 = storage_0_20_[(_e1088 | 2u)];
                                let _e2990 = storage_0_20_[_e1835];
                                let _e2995 = (((bitcast<f32>(_e2990) - _e2968) * 0.25f) / _e2968);
                                let _e2997 = (1f - _e2995);
                                let _e2999 = select(_e2957, _e2995, (_e2957 < _e2995));
                                let _e3003 = select(_e2962, _e2995, (_e2962 < _e2995));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3003, _e2997, (_e3003 > _e2997)) * _e2968) + bitcast<f32>(_e2986));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2999, _e2997, (_e2999 > _e2997)) * _e2968) + bitcast<f32>(_e2980));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2971));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e2962;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e2957;
                            }
                            let _e3018 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3020 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3022 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3029 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3022, _e3020), _e3018, ((((((_e129 * bitcast<f32>(_e2897)) + (_e130 * bitcast<f32>(_e2903))) + (_e131 * bitcast<f32>(_e2909))) + bitcast<f32>(_e2915)) / _e2952) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_4 = _e3029;
                        }
                    }
                }
                let _e3032 = _0_u002e_sroa_u002e_0_u002e_0_4;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3032, _e1057, (_e1057 < _e3032));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1057;
            }
            let _e3038 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3038;
            let _e3042 = storage_0_20_[_e1088];
            let _e3043 = bitcast<f32>(_e3042);
            let _e3046 = storage_0_20_[_e1088];
            let _e3047 = bitcast<f32>(_e3046);
            let _e3050 = storage_0_20_[_e1098];
            let _e3053 = storage_0_20_[_e1103];
            let _e3056 = storage_0_20_[_e1108];
            if (_e3047 < 2.5f) {
                _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3050);
                _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3053);
                _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3056);
            } else {
                let _e3069 = storage_0_20_[(_e1088 | 1u)];
                let _e3070 = bitcast<f32>(_e3069);
                let _e3075 = storage_0_20_[(_e1088 | 2u)];
                let _e3076 = bitcast<f32>(_e3075);
                let _e3081 = storage_0_20_[(_e1088 | 3u)];
                let _e3082 = bitcast<f32>(_e3081);
                if (_e3047 < 4f) {
                    let _e3087 = storage_0_20_[_e1337];
                    let _e3090 = storage_0_20_[_e1342];
                    let _e3093 = storage_0_20_[_e1347];
                    let _e3094 = bitcast<f32>(_e3087);
                    let _e3095 = bitcast<f32>(_e3090);
                    let _e3096 = bitcast<f32>(_e3093);
                    let _e3100 = (1f / length(vec3<f32>(_e3094, _e3095, _e3096)));
                    let _e3101 = (_e3100 * _e3094);
                    let _e3102 = (_e3100 * _e3095);
                    let _e3103 = (_e3100 * _e3096);
                    let _e3106 = storage_0_20_[_e1380];
                    let _e3107 = bitcast<f32>(_e3106);
                    let _e3110 = storage_0_20_[_e1374];
                    let _e3111 = bitcast<f32>(_e3110);
                    let _e3112 = bitcast<f32>(_e3050);
                    let _e3113 = bitcast<f32>(_e3053);
                    let _e3114 = bitcast<f32>(_e3056);
                    let _e3115 = (_e129 - _e3112);
                    let _e3116 = (_e130 - _e3113);
                    let _e3117 = (_e131 - _e3114);
                    let _e3121 = (1f / length(vec3<f32>(_e3070, _e3076, _e3082)));
                    let _e3122 = (_e3121 * _e3070);
                    let _e3123 = (_e3121 * _e3076);
                    let _e3124 = (_e3121 * _e3082);
                    let _e3129 = clamp(dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(_e3101, _e3102, _e3103)), -(_e3107), _e3107);
                    let _e3134 = clamp(dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(_e3122, _e3123, _e3124)), -(_e3111), _e3111);
                    _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3101 * _e3129) + (_e3122 * _e3134)) + _e3112);
                    _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3102 * _e3129) + (_e3123 * _e3134)) + _e3113);
                    _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3103 * _e3129) + (_e3124 * _e3134)) + _e3114);
                } else {
                    let _e3152 = storage_0_20_[_e1380];
                    let _e3156 = (1f / length(vec3<f32>(_e3070, _e3076, _e3082)));
                    let _e3157 = (_e3156 * _e3070);
                    let _e3158 = (_e3156 * _e3076);
                    let _e3159 = (_e3156 * _e3082);
                    let _e3160 = bitcast<f32>(_e3050);
                    let _e3161 = bitcast<f32>(_e3053);
                    let _e3162 = bitcast<f32>(_e3056);
                    let _e3163 = (_e129 - _e3160);
                    let _e3164 = (_e130 - _e3161);
                    let _e3165 = (_e131 - _e3162);
                    let _e3168 = dot(vec3<f32>(_e3163, _e3164, _e3165), vec3<f32>(_e3157, _e3158, _e3159));
                    let _e3172 = (_e3163 - (_e3168 * _e3157));
                    let _e3173 = (_e3164 - (_e3168 * _e3158));
                    let _e3174 = (_e3165 - (_e3168 * _e3159));
                    let _e3176 = length(vec3<f32>(_e3172, _e3173, _e3174));
                    if (_e3176 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3152) / _e3176), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e3187 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3172 * _e3187) + _e3160);
                    _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3173 * _e3187) + _e3161);
                    _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3174 * _e3187) + _e3162);
                }
            }
            let _e3198 = _5_u002e_sroa_u002e_0_u002e_0_;
            let _e3200 = _5_u002e_sroa_u002e_6_u002e_0_;
            let _e3202 = _5_u002e_sroa_u002e_9_u002e_0_;
            let _e3203 = (_e3198 - _e129);
            let _e3204 = (_e3200 - _e130);
            let _e3205 = (_e3202 - _e131);
            let _e3207 = length(vec3<f32>(_e3203, _e3204, _e3205));
            let _e3213 = (1f / select(_e3207, 0.000001f, (_e3207 < 0.000001f)));
            let _e3221 = select(1f, 0f, (_e3043 < 0.5f));
            let _e3224 = storage_0_20_[_e1337];
            let _e3227 = storage_0_20_[_e1342];
            let _e3230 = storage_0_20_[_e1347];
            let _e3231 = bitcast<f32>(_e3224);
            let _e3232 = bitcast<f32>(_e3227);
            let _e3233 = bitcast<f32>(_e3230);
            let _e3237 = (1f / length(vec3<f32>(_e3231, _e3232, _e3233)));
            let _e3246 = storage_0_20_[_e1088];
            let _e3247 = bitcast<f32>(_e3246);
            if (_e3247 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e3256 = storage_0_20_[_e1380];
                let _e3257 = bitcast<f32>(_e3256);
                if (_e3247 < 4f) {
                    let _e3260 = storage_0_20_[_e1374];
                    let _e3261 = bitcast<f32>(_e3260);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3257 * _e3257) + (_e3261 * _e3261)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e3257;
                }
            }
            let _e3269 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e3272 = (!((_e3043 < 2.5f)) & (_e3269 < 0.000001f));
            let _e3279 = mix(select((_e3237 * _e3231), 0f, _e3272), (_e3203 * _e3213), _e3221);
            let _e3280 = mix(select((_e3237 * _e3232), 0f, _e3272), (_e3204 * _e3213), _e3221);
            let _e3281 = mix(select((_e3237 * _e3233), 1f, _e3272), (_e3205 * _e3213), _e3221);
            let _e3285 = (1f / length(vec3<f32>(_e3279, _e3280, _e3281)));
            let _e3286 = (_e3279 * _e3285);
            let _e3287 = (_e3280 * _e3285);
            let _e3288 = (_e3281 * _e3285);
            let _e3291 = storage_0_20_[_e1088];
            let _e3292 = bitcast<f32>(_e3291);
            if (_e3292 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e3301 = storage_0_20_[_e1380];
                let _e3302 = bitcast<f32>(_e3301);
                if (_e3292 < 4f) {
                    let _e3305 = storage_0_20_[_e1374];
                    let _e3306 = bitcast<f32>(_e3305);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3302 * _e3302) + (_e3306 * _e3306)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e3302;
                }
            }
            let _e3314 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e3314 <= 0f)) {
                let _e3320 = storage_0_20_[_e1088];
                let _e3321 = bitcast<f32>(_e3320);
                let _e3324 = storage_0_20_[_e1098];
                let _e3327 = storage_0_20_[_e1103];
                let _e3330 = storage_0_20_[_e1108];
                if (_e3321 < 2.5f) {
                    _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3324);
                    _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3327);
                    _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3330);
                } else {
                    let _e3343 = storage_0_20_[(_e1088 | 1u)];
                    let _e3344 = bitcast<f32>(_e3343);
                    let _e3349 = storage_0_20_[(_e1088 | 2u)];
                    let _e3350 = bitcast<f32>(_e3349);
                    let _e3355 = storage_0_20_[(_e1088 | 3u)];
                    let _e3356 = bitcast<f32>(_e3355);
                    if (_e3321 < 4f) {
                        let _e3361 = storage_0_20_[_e1337];
                        let _e3364 = storage_0_20_[_e1342];
                        let _e3367 = storage_0_20_[_e1347];
                        let _e3368 = bitcast<f32>(_e3361);
                        let _e3369 = bitcast<f32>(_e3364);
                        let _e3370 = bitcast<f32>(_e3367);
                        let _e3374 = (1f / length(vec3<f32>(_e3368, _e3369, _e3370)));
                        let _e3375 = (_e3374 * _e3368);
                        let _e3376 = (_e3374 * _e3369);
                        let _e3377 = (_e3374 * _e3370);
                        let _e3380 = storage_0_20_[_e1380];
                        let _e3381 = bitcast<f32>(_e3380);
                        let _e3384 = storage_0_20_[_e1374];
                        let _e3385 = bitcast<f32>(_e3384);
                        let _e3386 = bitcast<f32>(_e3324);
                        let _e3387 = bitcast<f32>(_e3327);
                        let _e3388 = bitcast<f32>(_e3330);
                        let _e3389 = (_e129 - _e3386);
                        let _e3390 = (_e130 - _e3387);
                        let _e3391 = (_e131 - _e3388);
                        let _e3395 = (1f / length(vec3<f32>(_e3344, _e3350, _e3356)));
                        let _e3396 = (_e3395 * _e3344);
                        let _e3397 = (_e3395 * _e3350);
                        let _e3398 = (_e3395 * _e3356);
                        let _e3403 = clamp(dot(vec3<f32>(_e3389, _e3390, _e3391), vec3<f32>(_e3375, _e3376, _e3377)), -(_e3381), _e3381);
                        let _e3408 = clamp(dot(vec3<f32>(_e3389, _e3390, _e3391), vec3<f32>(_e3396, _e3397, _e3398)), -(_e3385), _e3385);
                        _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3375 * _e3403) + (_e3396 * _e3408)) + _e3386);
                        _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3376 * _e3403) + (_e3397 * _e3408)) + _e3387);
                        _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3377 * _e3403) + (_e3398 * _e3408)) + _e3388);
                    } else {
                        let _e3426 = storage_0_20_[_e1380];
                        let _e3430 = (1f / length(vec3<f32>(_e3344, _e3350, _e3356)));
                        let _e3431 = (_e3430 * _e3344);
                        let _e3432 = (_e3430 * _e3350);
                        let _e3433 = (_e3430 * _e3356);
                        let _e3434 = bitcast<f32>(_e3324);
                        let _e3435 = bitcast<f32>(_e3327);
                        let _e3436 = bitcast<f32>(_e3330);
                        let _e3437 = (_e129 - _e3434);
                        let _e3438 = (_e130 - _e3435);
                        let _e3439 = (_e131 - _e3436);
                        let _e3442 = dot(vec3<f32>(_e3437, _e3438, _e3439), vec3<f32>(_e3431, _e3432, _e3433));
                        let _e3446 = (_e3437 - (_e3442 * _e3431));
                        let _e3447 = (_e3438 - (_e3442 * _e3432));
                        let _e3448 = (_e3439 - (_e3442 * _e3433));
                        let _e3450 = length(vec3<f32>(_e3446, _e3447, _e3448));
                        if (_e3450 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3426) / _e3450), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e3461 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3446 * _e3461) + _e3434);
                        _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3447 * _e3461) + _e3435);
                        _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3448 * _e3461) + _e3436);
                    }
                }
                let _e3472 = _6_u002e_sroa_u002e_0_u002e_0_;
                let _e3474 = _6_u002e_sroa_u002e_6_u002e_0_;
                let _e3476 = _6_u002e_sroa_u002e_9_u002e_0_;
                let _e3481 = length(vec3<f32>((_e3472 - _e129), (_e3474 - _e130), (_e3476 - _e131)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3314 / select(_e3481, 0.000001f, (_e3481 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e3494 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e3499 = ((_e188 + _e3286) + 0f);
            let _e3501 = ((_e189 + _e3287) + 0f);
            let _e3503 = ((_e190 + _e3288) + 0.000001f);
            let _e3507 = (1f / length(vec3<f32>(_e3499, _e3501, _e3503)));
            let _e3508 = (_e3499 * _e3507);
            let _e3509 = (_e3501 * _e3507);
            let _e3510 = (_e3503 * _e3507);
            let _e3513 = dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e3286, _e3287, _e3288));
            let _e3517 = select(_e3513, 0.000001f, (_e3513 < 0.000001f));
            if (_e3517 > 0.000001f) {
                let _e3520 = (_e276 + _e3494);
                let _e3524 = select(1f, _e3520, (_e3520 < 1f));
                let _e3527 = dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e3508, _e3509, _e3510));
                let _e3531 = select(_e3527, 0.000001f, (_e3527 < 0.000001f));
                let _e3534 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e3508, _e3509, _e3510));
                let _e3538 = select(_e3534, 0.000001f, (_e3534 < 0.000001f));
                let _e3539 = mix(_e927, _e781, _e767);
                let _e3540 = mix(_e927, _e782, _e767);
                let _e3541 = mix(_e927, _e783, _e767);
                let _e3545 = pow(abs(0.85714287f), 5f);
                let _e3549 = select(_e3545, -(_e3545), (0.85714287f < 0f));
                let _e3551 = (1f - _e3539);
                let _e3553 = (_e3539 + (_e3551 * _e3549));
                let _e3555 = (1f - _e3540);
                let _e3557 = (_e3540 + (_e3555 * _e3549));
                let _e3559 = (1f - _e3541);
                let _e3561 = (_e3541 + (_e3559 * _e3549));
                let _e3566 = (1f - _e3538);
                let _e3577 = ((_e3538 * pow(abs(_e3566), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3580 = pow(abs(_e3566), 5f);
                let _e3584 = select(_e3580, -(_e3580), (_e3566 < 0f));
                let _e3606 = mix(_e927, _e781, _e767);
                let _e3607 = mix(_e927, _e782, _e767);
                let _e3608 = mix(_e927, _e783, _e767);
                let _e3612 = pow(abs(0.85714287f), 5f);
                let _e3616 = select(_e3612, -(_e3612), (0.85714287f < 0f));
                let _e3618 = (1f - _e3606);
                let _e3620 = (_e3606 + (_e3618 * _e3616));
                let _e3622 = (1f - _e3607);
                let _e3624 = (_e3607 + (_e3622 * _e3616));
                let _e3626 = (1f - _e3608);
                let _e3628 = (_e3608 + (_e3626 * _e3616));
                let _e3642 = ((_e3538 * pow(abs(_e3566), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3645 = pow(abs(_e3566), 5f);
                let _e3649 = select(_e3645, -(_e3645), (_e3566 < 0f));
                let _e3671 = (_e3524 * _e3524);
                let _e3673 = (_e3671 * sqrt(_e937));
                let _e3676 = (_e932 * (_e3671 * sqrt(_e937)));
                let _e3679 = dot(vec3<f32>(_e3508, _e3509, _e3510), vec3<f32>(_e551, _e552, _e553));
                let _e3682 = dot(vec3<f32>(_e3508, _e3509, _e3510), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3684 = (_e3673 * _e3673);
                let _e3687 = (_e3676 * _e3676);
                let _e3690 = (_e3531 * _e3531);
                let _e3691 = (_e3690 + (((_e3679 * _e3679) / _e3684) + ((_e3682 * _e3682) / _e3687)));
                let _e3698 = (1f / (_e3691 * (((_e3673 * 3.1415927f) * _e3676) * _e3691)));
                let _e3701 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                let _e3704 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3707 = dot(vec3<f32>(_e3286, _e3287, _e3288), vec3<f32>(_e551, _e552, _e553));
                let _e3710 = dot(vec3<f32>(_e3286, _e3287, _e3288), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3716 = (_e3517 * _e3517);
                let _e3736 = (0.5f / max(((_e197 * sqrt(max((_e3716 + ((_e3684 * (_e3707 * _e3707)) + (_e3687 * (_e3710 * _e3710)))), 0.000001f))) + (_e3517 * sqrt(max((_e697 + ((_e3684 * (_e3701 * _e3701)) + (_e3687 * (_e3704 * _e3704)))), 0.000001f)))), 0.000001f));
                let _e3753 = select(_e3524, _e919, (_e3524 < _e919));
                let _e3757 = (1f / length(vec3<f32>(_e941, _e942, _e943)));
                let _e3764 = (_e3286 - (_e166 * _e3517));
                let _e3765 = (_e3287 - (_e167 * _e3517));
                let _e3766 = (_e3288 - (_e168 * _e3517));
                let _e3770 = (1f / length(vec3<f32>(_e3764, _e3765, _e3766)));
                let _e3776 = dot(vec3<f32>((_e941 * _e3757), (_e942 * _e3757), (_e943 * _e3757)), vec3<f32>((_e3764 * _e3770), (_e3765 * _e3770), (_e3766 * _e3770)));
                let _e3783 = max((_e3753 * _e3753), 0.000001f);
                let _e3784 = (_e3783 * _e3783);
                let _e3797 = acos(max(_e197, 0f));
                let _e3800 = acos(max(_e3517, 0f));
                let _e3824 = (max((1f - dot(vec3<f32>((max(((_e3539 + (_e3551 * _e3584)) - ((_e3553 - (_e3553 * _e928)) * _e3577)), 0f) * _e769), (max(((_e3540 + (_e3555 * _e3584)) - ((_e3557 - (_e3557 * _e929)) * _e3577)), 0f) * _e769), (max(((_e3541 + (_e3559 * _e3584)) - ((_e3561 - (_e3561 * _e930)) * _e3577)), 0f) * _e769)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e3784 * 0.5f) / (_e3784 + 0.57f))) + (tan(min(_e3797, _e3800)) * ((((_e3784 * 0.45f) / (_e3784 + 0.09f)) * select(0f, _e3776, (_e3776 > 0f))) * sin(max(_e3797, _e3800))))) * 0.31830987f));
                let _e3837 = (_e864 * ((_e754 * ((((max(((_e3606 + (_e3618 * _e3649)) - ((_e3620 - (_e3620 * _e928)) * _e3642)), 0f) * _e769) * _e3698) * _e3736) * _e768)) + (_e754 * (((_e945 * _e778) * _e3824) * _e768))));
                let _e3838 = (_e866 * ((_e759 * ((((max(((_e3607 + (_e3622 * _e3649)) - ((_e3624 - (_e3624 * _e929)) * _e3642)), 0f) * _e769) * _e3698) * _e3736) * _e768)) + (_e759 * (((_e945 * _e779) * _e3824) * _e768))));
                let _e3839 = (_e868 * ((_e764 * ((((max(((_e3608 + (_e3626 * _e3649)) - ((_e3628 - (_e3628 * _e930)) * _e3642)), 0f) * _e769) * _e3698) * _e3736) * _e768)) + (_e764 * (((_e945 * _e780) * _e3824) * _e768))));
                if (_e871 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1071;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1069;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1067;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1065;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1063;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1061;
                } else {
                    let _e3846 = mix(_e927, _e781, _e767);
                    let _e3847 = mix(_e927, _e782, _e767);
                    let _e3848 = mix(_e927, _e783, _e767);
                    let _e3852 = pow(abs(0.85714287f), 5f);
                    let _e3856 = select(_e3852, -(_e3852), (0.85714287f < 0f));
                    let _e3858 = (1f - _e3846);
                    let _e3860 = (_e3846 + (_e3858 * _e3856));
                    let _e3862 = (1f - _e3847);
                    let _e3864 = (_e3847 + (_e3862 * _e3856));
                    let _e3866 = (1f - _e3848);
                    let _e3868 = (_e3848 + (_e3866 * _e3856));
                    let _e3882 = ((_e3538 * pow(abs(_e3566), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3885 = pow(abs(_e3566), 5f);
                    let _e3889 = select(_e3885, -(_e3885), (_e3566 < 0f));
                    let _e3912 = (_e3671 * sqrt(_e937));
                    let _e3915 = (_e932 * (_e3671 * sqrt(_e937)));
                    let _e3918 = dot(vec3<f32>(_e3508, _e3509, _e3510), vec3<f32>(_e551, _e552, _e553));
                    let _e3921 = dot(vec3<f32>(_e3508, _e3509, _e3510), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3923 = (_e3912 * _e3912);
                    let _e3926 = (_e3915 * _e3915);
                    let _e3929 = (_e3690 + (((_e3918 * _e3918) / _e3923) + ((_e3921 * _e3921) / _e3926)));
                    let _e3936 = (1f / (_e3929 * (((_e3912 * 3.1415927f) * _e3915) * _e3929)));
                    let _e3939 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                    let _e3942 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3945 = dot(vec3<f32>(_e3286, _e3287, _e3288), vec3<f32>(_e551, _e552, _e553));
                    let _e3948 = dot(vec3<f32>(_e3286, _e3287, _e3288), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e3973 = (0.5f / max(((_e197 * sqrt(max((_e3716 + ((_e3923 * (_e3945 * _e3945)) + (_e3926 * (_e3948 * _e3948)))), 0.000001f))) + (_e3517 * sqrt(max((_e697 + ((_e3923 * (_e3939 * _e3939)) + (_e3926 * (_e3942 * _e3942)))), 0.000001f)))), 0.000001f));
                    let _e3989 = (_e864 * (_e754 * ((((max(((_e3846 + (_e3858 * _e3889)) - ((_e3860 - (_e3860 * _e928)) * _e3882)), 0f) * _e769) * _e3936) * _e3973) * _e768)));
                    let _e3990 = (_e866 * (_e759 * ((((max(((_e3847 + (_e3862 * _e3889)) - ((_e3864 - (_e3864 * _e929)) * _e3882)), 0f) * _e769) * _e3936) * _e3973) * _e768)));
                    let _e3991 = (_e868 * (_e764 * ((((max(((_e3848 + (_e3866 * _e3889)) - ((_e3868 - (_e3868 * _e930)) * _e3882)), 0f) * _e769) * _e3936) * _e3973) * _e768)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1071 + (_e2237 * (_e3517 * _e3989)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1069 + (_e2239 * (_e3517 * _e3990)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1067 + (_e2241 * (_e3517 * _e3991)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1065 + (_e2237 * (_e3517 * (_e3837 - _e3989))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1063 + (_e2239 * (_e3517 * (_e3838 - _e3990))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1061 + (_e2241 * (_e3517 * (_e3839 - _e3991))));
                }
                let _e4020 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4022 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4024 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e4026 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4028 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4030 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e789 {
                    let _e4033 = pow(abs(_e3566), 5f);
                    let _e4041 = (_e958 * sqrt(_e965));
                    let _e4044 = (_e960 * (_e958 * sqrt(_e965)));
                    let _e4047 = dot(vec3<f32>(_e3508, _e3509, _e3510), vec3<f32>(_e551, _e552, _e553));
                    let _e4050 = dot(vec3<f32>(_e3508, _e3509, _e3510), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4052 = (_e4041 * _e4041);
                    let _e4055 = (_e4044 * _e4044);
                    let _e4058 = (_e3690 + (((_e4047 * _e4047) / _e4052) + ((_e4050 * _e4050) / _e4055)));
                    let _e4068 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                    let _e4071 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4074 = dot(vec3<f32>(_e3286, _e3287, _e3288), vec3<f32>(_e551, _e552, _e553));
                    let _e4077 = dot(vec3<f32>(_e3286, _e3287, _e3288), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4104 = ((_e955 + ((1f - _e955) * select(_e4033, -(_e4033), (_e3566 < 0f)))) * ((1f / (_e4058 * (((_e4041 * 3.1415927f) * _e4044) * _e4058))) * (0.5f / max(((_e197 * sqrt(max((_e3716 + ((_e4052 * (_e4074 * _e4074)) + (_e4055 * (_e4077 * _e4077)))), 0.000001f))) + (_e3517 * sqrt(max((_e697 + ((_e4052 * (_e4068 * _e4068)) + (_e4055 * (_e4071 * _e4071)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4104 * bitcast<f32>(_e454)) * _e765);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4104 * bitcast<f32>(_e459)) * _e765);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4104 * bitcast<f32>(_e464)) * _e765);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4121 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4123 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4125 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e969 <= 0f)) {
                    let _e4128 = (((_e974 + -1f) * _e3690) + 1f);
                    let _e4149 = ((_e3538 * ((1f / ((_e974 * (((1f / _e197) + (1f / _e3517)) + -2f)) + 1f)) * (_e974 / ((_e4128 * _e4128) * 3.1415927f)))) / max(((_e197 * 4f) * _e3517), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4149 * bitcast<f32>(_e419)) * _e969);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4149 * bitcast<f32>(_e424)) * _e969);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4149 * bitcast<f32>(_e429)) * _e969);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4166 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4168 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4170 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e984 <= 0f)) {
                    let _e4172 = ((_e276 * _e276) * sqrt(_e937));
                    if !((_e985 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e329), 0.000001f))) / _e985);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e334), 0.000001f))) / _e985);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e339), 0.000001f))) / _e985);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4192 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e4194 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e4196 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e4199 = pow(abs(_e1007), 5f);
                    let _e4208 = (_e4172 * _e4172);
                    let _e4213 = ((_e3690 * (_e4208 + -1f)) + 1f);
                    let _e4219 = (1f - _e4208);
                    let _e4238 = ((1f - (_e927 + ((1f - _e927) * select(_e4199, -(_e4199), (_e1007 < 0f))))) * ((_e4208 / (_e4213 * (_e4213 * 3.1415927f))) * (0.5f / max(((_e197 * sqrt(max((_e4208 + (_e3716 * _e4219)), 0.000001f))) + (_e3517 * sqrt(max((_e4208 + (_e697 * _e4219)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e985 * -(_e4192))) * _e4238) * bitcast<f32>(_e329)) * _e984);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e985 * -(_e4194))) * _e4238) * bitcast<f32>(_e334)) * _e984);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e985 * -(_e4196))) * _e4238) * bitcast<f32>(_e339)) * _e984);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4267 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4269 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4271 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e770 <= 0f)) {
                    let _e4276 = length(vec3<f32>((_e941 - _e3764), (_e942 - _e3765), (_e943 - _e3766)));
                    let _e4278 = sqrt(3f);
                    let _e4301 = -(_e4276);
                    let _e4309 = (max(((clamp(((_e197 * _e3517) + (((_e701 + max((1f - _e3716), 0f)) - (_e4276 * _e4276)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e379)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1018 * bitcast<f32>(_e374)), 0.000001f)) * _e4278) * _e4301)) * _e4309) * _e784) * _e770);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1018 * bitcast<f32>(_e399)), 0.000001f)) * _e4278) * _e4301)) * _e4309) * _e785) * _e770);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1018 * bitcast<f32>(_e404)), 0.000001f)) * _e4278) * _e4301)) * _e4309) * _e786) * _e770);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4329 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4331 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4333 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1077 + (_e2237 * (_e3517 * (((_e3837 + _e4121) + (_e4166 + _e4267)) + _e4329))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1075 + (_e2239 * (_e3517 * (((_e3838 + _e4123) + (_e4168 + _e4269)) + _e4331))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1073 + (_e2241 * (_e3517 * (((_e3839 + _e4125) + (_e4170 + _e4271)) + _e4333))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4020;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4022;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4024;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4026;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4028;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4030;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1077;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1075;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1073;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1071;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1069;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1067;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1065;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1063;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1061;
            }
            let _e4374 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4374;
            let _e4377 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4377;
            let _e4380 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4380;
            let _e4383 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4383;
            let _e4386 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4386;
            let _e4389 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4389;
            let _e4392 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4392;
            let _e4395 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4395;
            let _e4398 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4398;
            let _e4401 = (_e1059 + 1u);
            if (_e4401 == _e887) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4374;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4377;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4380;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4383;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4386;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4389;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4392;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4395;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4398;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3038;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3038;
                k_u002e_sroa_u002e_0_u002e_0_ = _e4401;
                diff_acc_u002e_sroa_u002e_9_ = _e4398;
                diff_acc_u002e_sroa_u002e_6_ = _e4395;
                diff_acc_u002e_sroa_u002e_0_ = _e4392;
                spec_acc_u002e_sroa_u002e_9_ = _e4389;
                spec_acc_u002e_sroa_u002e_6_ = _e4386;
                spec_acc_u002e_sroa_u002e_0_ = _e4383;
                lo_u002e_sroa_u002e_9_ = _e4380;
                lo_u002e_sroa_u002e_6_ = _e4377;
                lo_u002e_sroa_u002e_0_ = _e4374;
                continue;
            }
        }
    }
    let _e4445 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4447 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4449 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4451 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4453 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4455 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4457 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4459 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4461 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4463 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4473 = uniform_struct_0_1_.f0_.x;
    let _e4477 = uniform_struct_0_1_.f0_.y;
    let _e4481 = uniform_struct_0_1_.f0_.z;
    let _e4485 = (_e682.x * (mix(_e778, (_e778 * _e769), _e767) * _e4473));
    let _e4486 = (_e682.x * (mix(_e779, (_e779 * _e769), _e767) * _e4477));
    let _e4487 = (_e682.x * (mix(_e780, (_e780 * _e769), _e767) * _e4481));
    let _e4488 = bitcast<f32>(_e489);
    if !((_e4488 <= 0f)) {
        let _e4495 = (_e4488 * bitcast<f32>(_e494));
        let _e4496 = (_e4488 * bitcast<f32>(_e499));
        let _e4497 = (_e4488 * bitcast<f32>(_e504));
        let _e4499 = (1f - _e197);
        let _e4502 = pow(abs(_e4499), 5f);
        let _e4512 = ((1f - _e765) + ((1f - select(_e4502, -(_e4502), (_e4499 < 0f))) * _e765));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e4495 + ((((_e4495 * bitcast<f32>(_e454)) * _e4512) - _e4495) * _e765));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e4496 + ((((_e4496 * bitcast<f32>(_e459)) * _e4512) - _e4496) * _e765));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e4497 + ((((_e4497 * bitcast<f32>(_e464)) * _e4512) - _e4497) * _e765));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4541 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4543 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4545 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4546 = bitcast<f32>(_e284);
    let _e4551 = ((_e4546 + -1f) / (_e4546 + 1f));
    let _e4552 = (_e4551 * _e4551);
    let _e4560 = (dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e188, _e189, _e190)) * 2f);
    let _e4569 = uniform_struct_0_1_.f4_;
    let _e4574 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e166 * _e4560) - _e188), ((_e167 * _e4560) - _e189), ((_e168 * _e4560) - _e190)), (_e276 * _e4569));
    let _e4580 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e166, _e167, _e168));
    let _e4586 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e197, _e276));
    let _e4591 = uniform_struct_0_1_.f3_;
    let _e4593 = (1f - _e767);
    let _e4603 = (_e4574.x * ((mix(_e4552, _e781, _e767) * _e4586.x) + _e4586.y));
    let _e4604 = (_e4574.y * ((mix(_e4552, _e782, _e767) * _e4586.x) + _e4586.y));
    let _e4605 = (_e4574.z * ((mix(_e4552, _e783, _e767) * _e4586.x) + _e4586.y));
    let _e4609 = max((1f - _e4586.y), 0f);
    let _e4622 = (_e682.x * (_e4591 * (_e4603 + (((_e4593 * _e778) * _e4580.x) * _e4609))));
    let _e4623 = (_e682.x * (_e4591 * (_e4604 + (((_e4593 * _e779) * _e4580.y) * _e4609))));
    let _e4624 = (_e682.x * (_e4591 * (_e4605 + (((_e4593 * _e780) * _e4580.z) * _e4609))));
    let _e4637 = !((bitcast<f32>(_e519) >= 0.5f));
    let _e4638 = select(_e4541, (((_e4445 + _e4485) + _e4541) + _e4622), _e4637);
    let _e4639 = select(_e4543, (((_e4447 + _e4486) + _e4543) + _e4623), _e4637);
    let _e4640 = select(_e4545, (((_e4449 + _e4487) + _e4545) + _e4624), _e4637);
    let _e4644 = ((_e4638 <= _e4638) && (0f <= 0f));
    if _e4644 {
        if (abs(_e4638) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4638;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4654 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4658 = ((_e4639 <= _e4639) && (0f <= 0f));
    if _e4658 {
        if (abs(_e4639) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4639;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4668 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4672 = ((_e4640 <= _e4640) && (0f <= 0f));
    if _e4672 {
        if (abs(_e4640) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4640;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4682 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4644 {
        if !((abs(_e4638) < 1e20f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4694 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4658 {
        if !((abs(_e4639) < 1e20f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4706 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4672 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4710 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4715 = select(0f, 1f, (_e871 == 7u));
        let _e4735 = select(0f, 1f, (_e871 == 3u));
        let _e4740 = select(0f, 1f, (_e871 == 2u));
        let _e4745 = select(0f, 1f, (_e871 == 1u));
        let _e4750 = select(0f, 1f, (_e871 == 0u));
        let _e4752 = (_e4591 * _e4605);
        let _e4756 = (_e4591 * _e4604);
        let _e4760 = (_e4591 * _e4603);
        let _e4765 = select(_e4710, _e4706, (_e4706 > _e4710));
        let _e4767 = select(_e4765, _e4694, (_e4694 > _e4765));
        let _e4778 = select(0f, 1f, (dot(vec3<f32>(_e4654, _e4668, _e4682), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4812 = (_e276 * select(0f, 1f, (_e871 == 4u)));
        let _e4816 = (select(0f, 1f, (_e871 == 5u)) * _e767);
        let _e4820 = (select(0f, 1f, (_e871 == 6u)) * _e4463);
        fragment_out = vec4<f32>(((_e4820 + (_e4816 + (_e4812 + ((_e4735 * ((_e4457 + _e4485) + (_e4622 - _e4760))) + ((_e4740 * _e4760) + ((_e4745 * _e4451) + (_e4750 * _e4654))))))) + (_e4715 * mix(mix(_e4654, 1f, _e4778), 1f, _e4767))), ((_e4820 + (_e4816 + (_e4812 + ((_e4735 * ((_e4459 + _e4486) + (_e4623 - _e4756))) + ((_e4740 * _e4756) + ((_e4745 * _e4453) + (_e4750 * _e4668))))))) + (_e4715 * mix(mix(_e4668, 0f, _e4778), 0f, _e4767))), ((_e4820 + (_e4816 + (_e4812 + ((_e4735 * ((_e4461 + _e4487) + (_e4624 - _e4752))) + ((_e4740 * _e4752) + ((_e4745 * _e4455) + (_e4750 * _e4682))))))) + (_e4715 * mix(mix(_e4682, 0f, _e4778), 1f, _e4767))), bitcast<f32>(_e509));
        let _e4833 = fragment_out;
        return _e4833;
    }
    if !((abs(_e4640) < 1e20f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4841 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4846 = select(0f, 1f, (_e871 == 7u));
        let _e4866 = select(0f, 1f, (_e871 == 3u));
        let _e4871 = select(0f, 1f, (_e871 == 2u));
        let _e4876 = select(0f, 1f, (_e871 == 1u));
        let _e4881 = select(0f, 1f, (_e871 == 0u));
        let _e4883 = (_e4591 * _e4605);
        let _e4887 = (_e4591 * _e4604);
        let _e4891 = (_e4591 * _e4603);
        let _e4896 = select(_e4841, _e4706, (_e4706 > _e4841));
        let _e4898 = select(_e4896, _e4694, (_e4694 > _e4896));
        let _e4909 = select(0f, 1f, (dot(vec3<f32>(_e4654, _e4668, _e4682), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4943 = (_e276 * select(0f, 1f, (_e871 == 4u)));
        let _e4947 = (select(0f, 1f, (_e871 == 5u)) * _e767);
        let _e4951 = (select(0f, 1f, (_e871 == 6u)) * _e4463);
        fragment_out = vec4<f32>(((_e4951 + (_e4947 + (_e4943 + ((_e4866 * ((_e4457 + _e4485) + (_e4622 - _e4891))) + ((_e4871 * _e4891) + ((_e4876 * _e4451) + (_e4881 * _e4654))))))) + (_e4846 * mix(mix(_e4654, 1f, _e4909), 1f, _e4898))), ((_e4951 + (_e4947 + (_e4943 + ((_e4866 * ((_e4459 + _e4486) + (_e4623 - _e4887))) + ((_e4871 * _e4887) + ((_e4876 * _e4453) + (_e4881 * _e4668))))))) + (_e4846 * mix(mix(_e4668, 0f, _e4909), 0f, _e4898))), ((_e4951 + (_e4947 + (_e4943 + ((_e4866 * ((_e4461 + _e4487) + (_e4624 - _e4883))) + ((_e4871 * _e4883) + ((_e4876 * _e4455) + (_e4881 * _e4682))))))) + (_e4846 * mix(mix(_e4682, 0f, _e4909), 1f, _e4898))), bitcast<f32>(_e509));
        let _e4964 = fragment_out;
        return _e4964;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4968 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4973 = select(0f, 1f, (_e871 == 7u));
    let _e4993 = select(0f, 1f, (_e871 == 3u));
    let _e4998 = select(0f, 1f, (_e871 == 2u));
    let _e5003 = select(0f, 1f, (_e871 == 1u));
    let _e5008 = select(0f, 1f, (_e871 == 0u));
    let _e5010 = (_e4591 * _e4605);
    let _e5014 = (_e4591 * _e4604);
    let _e5018 = (_e4591 * _e4603);
    let _e5023 = select(_e4968, _e4706, (_e4706 > _e4968));
    let _e5025 = select(_e5023, _e4694, (_e4694 > _e5023));
    let _e5036 = select(0f, 1f, (dot(vec3<f32>(_e4654, _e4668, _e4682), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e5070 = (_e276 * select(0f, 1f, (_e871 == 4u)));
    let _e5074 = (select(0f, 1f, (_e871 == 5u)) * _e767);
    let _e5078 = (select(0f, 1f, (_e871 == 6u)) * _e4463);
    fragment_out = vec4<f32>(((_e5078 + (_e5074 + (_e5070 + ((_e4993 * ((_e4457 + _e4485) + (_e4622 - _e5018))) + ((_e4998 * _e5018) + ((_e5003 * _e4451) + (_e5008 * _e4654))))))) + (_e4973 * mix(mix(_e4654, 1f, _e5036), 1f, _e5025))), ((_e5078 + (_e5074 + (_e5070 + ((_e4993 * ((_e4459 + _e4486) + (_e4623 - _e5014))) + ((_e4998 * _e5014) + ((_e5003 * _e4453) + (_e5008 * _e4668))))))) + (_e4973 * mix(mix(_e4668, 0f, _e5036), 0f, _e5025))), ((_e5078 + (_e5074 + (_e5070 + ((_e4993 * ((_e4461 + _e4487) + (_e4624 - _e5010))) + ((_e4998 * _e5010) + ((_e5003 * _e4455) + (_e5008 * _e4682))))))) + (_e4973 * mix(mix(_e4682, 0f, _e5036), 1f, _e5025))), bitcast<f32>(_e509));
    let _e5091 = fragment_out;
    return _e5091;
}
