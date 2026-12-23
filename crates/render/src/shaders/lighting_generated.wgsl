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
    let _e884 = (_e883 * _e679);
    if (_e25.w < 0.001f) {
        discard;
    }
    let _e887 = (_e884 + _e874);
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
                _33_u002e_sroa_u002e_0_u002e_0_ = (_e1407 * _e1818);
                _33_u002e_sroa_u002e_10_u002e_0_ = (_e1408 * _e1818);
                _33_u002e_sroa_u002e_18_u002e_0_ = (_e1409 * _e1818);
            } else {
                _33_u002e_sroa_u002e_0_u002e_0_ = _e1407;
                _33_u002e_sroa_u002e_10_u002e_0_ = _e1408;
                _33_u002e_sroa_u002e_18_u002e_0_ = _e1409;
            }
            let _e1829 = _33_u002e_sroa_u002e_0_u002e_0_;
            let _e1831 = _33_u002e_sroa_u002e_10_u002e_0_;
            let _e1833 = _33_u002e_sroa_u002e_18_u002e_0_;
            let _e1835 = (_e1088 + 19u);
            let _e1838 = storage_0_20_[_e1835];
            if !((bitcast<f32>(_e1838) >= 0f)) {
                _33_u002e_sroa_u002e_0_u002e_2_ = _e1829;
                _33_u002e_sroa_u002e_10_u002e_2_ = _e1831;
                _33_u002e_sroa_u002e_18_u002e_2_ = _e1833;
            } else {
                if !((_e1413 <= 0.5f)) {
                    _33_u002e_sroa_u002e_0_u002e_1_ = _e1829;
                    _33_u002e_sroa_u002e_10_u002e_1_ = _e1831;
                    _33_u002e_sroa_u002e_18_u002e_1_ = _e1833;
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
                    _33_u002e_sroa_u002e_0_u002e_1_ = (_e1829 * _e2048);
                    _33_u002e_sroa_u002e_10_u002e_1_ = (_e1831 * _e2048);
                    _33_u002e_sroa_u002e_18_u002e_1_ = (_e1833 * _e2048);
                }
                let _e2056 = _33_u002e_sroa_u002e_0_u002e_1_;
                let _e2058 = _33_u002e_sroa_u002e_10_u002e_1_;
                let _e2060 = _33_u002e_sroa_u002e_18_u002e_1_;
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
                    _33_u002e_sroa_u002e_0_u002e_2_ = (_e2056 * _e2226);
                    _33_u002e_sroa_u002e_10_u002e_2_ = (_e2058 * _e2226);
                    _33_u002e_sroa_u002e_18_u002e_2_ = (_e2060 * _e2226);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2056;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2058;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2060;
                }
            }
            let _e2237 = _33_u002e_sroa_u002e_0_u002e_2_;
            let _e2239 = _33_u002e_sroa_u002e_10_u002e_2_;
            let _e2241 = _33_u002e_sroa_u002e_18_u002e_2_;
            let _e2246 = storage_0_20_[(_e1088 + 7u)];
            let _e2247 = bitcast<f32>(_e2246);
            if (_e2247 < 0.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
            } else {
                let _e2254 = storage_0_20_[_e1088];
                let _e2255 = bitcast<f32>(_e2254);
                if ((_e2255 < 0.5f) | !((_e2255 < 2.5f))) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2266 = storage_0_20_[_e1337];
                    let _e2269 = storage_0_20_[_e1342];
                    let _e2272 = storage_0_20_[_e1347];
                    let _e2273 = bitcast<f32>(_e2266);
                    let _e2274 = bitcast<f32>(_e2269);
                    let _e2275 = bitcast<f32>(_e2272);
                    let _e2279 = (1f / length(vec3<f32>(_e2273, _e2274, _e2275)));
                    let _e2280 = (_e2279 * _e2273);
                    let _e2281 = (_e2279 * _e2274);
                    let _e2282 = (_e2279 * _e2275);
                    let _e2285 = storage_0_20_[_e1098];
                    let _e2288 = storage_0_20_[_e1103];
                    let _e2291 = storage_0_20_[_e1108];
                    let _e2293 = (_e129 - bitcast<f32>(_e2285));
                    let _e2295 = (_e130 - bitcast<f32>(_e2288));
                    let _e2297 = (_e131 - bitcast<f32>(_e2291));
                    let _e2299 = length(vec3<f32>(_e2293, _e2295, _e2297));
                    let _e2305 = (1f / select(_e2299, 0.000001f, (_e2299 < 0.000001f)));
                    let _e2306 = (_e2293 * _e2305);
                    let _e2307 = (_e2295 * _e2305);
                    let _e2308 = (_e2297 * _e2305);
                    let _e2314 = select(1f, 0f, (abs(_e2281) < 0.99f));
                    let _e2317 = mix(0f, 1f, _e2314);
                    let _e2320 = mix(1f, 0f, _e2314);
                    let _e2323 = mix(0f, 0f, _e2314);
                    let _e2339 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2317, _e2320, _e2323), vec3<f32>(_e2280, _e2281, _e2282)).x, cross(vec3<f32>(_e2317, _e2320, _e2323), vec3<f32>(_e2280, _e2281, _e2282)).y, cross(vec3<f32>(_e2317, _e2320, _e2323), vec3<f32>(_e2280, _e2281, _e2282)).z)));
                    let _e2340 = (cross(vec3<f32>(_e2317, _e2320, _e2323), vec3<f32>(_e2280, _e2281, _e2282)).x * _e2339);
                    let _e2341 = (cross(vec3<f32>(_e2317, _e2320, _e2323), vec3<f32>(_e2280, _e2281, _e2282)).y * _e2339);
                    let _e2342 = (cross(vec3<f32>(_e2317, _e2320, _e2323), vec3<f32>(_e2280, _e2281, _e2282)).z * _e2339);
                    let _e2372 = (atan2(dot(vec3<f32>(_e2306, _e2307, _e2308), vec3<f32>(cross(vec3<f32>(_e2280, _e2281, _e2282), vec3<f32>(_e2340, _e2341, _e2342)).x, cross(vec3<f32>(_e2280, _e2281, _e2282), vec3<f32>(_e2340, _e2341, _e2342)).y, cross(vec3<f32>(_e2280, _e2281, _e2282), vec3<f32>(_e2340, _e2341, _e2342)).z)), dot(vec3<f32>(_e2306, _e2307, _e2308), vec3<f32>(_e2340, _e2341, _e2342))) * 57.295776f);
                    let _e2378 = u32(_e2247);
                    let _e2412 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2372, (_e2372 + 360f), (_e2372 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2378 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2280, _e2281, _e2282), vec3<f32>(_e2306, _e2307, _e2308)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2378 << 4u) & 4294967168u)))), 0i);
                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e2412.x;
                }
            }
            let _e2416 = _0_u002e_sroa_u002e_0_u002e_0_4;
            let _e2417 = (_e2237 * _e2416);
            let _e2418 = (_e2239 * _e2416);
            let _e2419 = (_e2241 * _e2416);
            if (_e871 == 6u) {
                let _e2422 = storage_0_20_[_e1088];
                let _e2423 = bitcast<f32>(_e2422);
                let _e2426 = storage_0_20_[_e1281];
                let _e2430 = storage_0_20_[_e1835];
                let _e2435 = select(1f, 0f, (_e2423 < 0.5f));
                if (((1f - _e2435) * select(1f, 0f, (bitcast<f32>(_e2426) < 0.5f))) > 0.5f) {
                    let _e2452 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2457 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2462 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2465 = dot(vec3<f32>((_e129 - _e172), (_e130 - _e176), (_e131 - _e180)), vec3<f32>(_e2452, _e2457, _e2462));
                    let _e2470 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2475 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2480 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2485 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2489 = uniform_struct_0_1_.f6_.f3_;
                    let _e2493 = select(1f, 0f, (_e2465 < _e2475));
                    let _e2497 = select(1f, 0f, (_e2465 < _e2480));
                    let _e2501 = select(1f, 0f, (_e2465 < _e2485));
                    let _e2504 = u32(((_e2493 + _e2497) + _e2501));
                    let _e2507 = mix(mix(mix(_e2475, _e2480, _e2493), _e2485, _e2497), _e2489, _e2501);
                    let _e2517 = uniform_struct_0_1_.f6_.f0_[_e2504].f0_.x;
                    let _e2524 = uniform_struct_0_1_.f6_.f0_[_e2504].f1_.x;
                    let _e2531 = uniform_struct_0_1_.f6_.f0_[_e2504].f2_.x;
                    let _e2538 = uniform_struct_0_1_.f6_.f0_[_e2504].f3_.x;
                    let _e2551 = uniform_struct_0_1_.f6_.f0_[_e2504].f0_.y;
                    let _e2558 = uniform_struct_0_1_.f6_.f0_[_e2504].f1_.y;
                    let _e2565 = uniform_struct_0_1_.f6_.f0_[_e2504].f2_.y;
                    let _e2572 = uniform_struct_0_1_.f6_.f0_[_e2504].f3_.y;
                    let _e2585 = uniform_struct_0_1_.f6_.f0_[_e2504].f0_.z;
                    let _e2592 = uniform_struct_0_1_.f6_.f0_[_e2504].f1_.z;
                    let _e2599 = uniform_struct_0_1_.f6_.f0_[_e2504].f2_.z;
                    let _e2606 = uniform_struct_0_1_.f6_.f0_[_e2504].f3_.z;
                    let _e2619 = uniform_struct_0_1_.f6_.f0_[_e2504].f0_.w;
                    let _e2626 = uniform_struct_0_1_.f6_.f0_[_e2504].f1_.w;
                    let _e2633 = uniform_struct_0_1_.f6_.f0_[_e2504].f2_.w;
                    let _e2640 = uniform_struct_0_1_.f6_.f0_[_e2504].f3_.w;
                    let _e2646 = (_e2640 + (((_e129 * _e2619) + (_e130 * _e2626)) + (_e131 * _e2633)));
                    let _e2663 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2538 + (((_e129 * _e2517) + (_e130 * _e2524)) + (_e131 * _e2531))) / _e2646) * 0.5f) + 0.5f), (0.5f - (((_e2572 + (((_e129 * _e2551) + (_e130 * _e2558)) + (_e131 * _e2565))) / _e2646) * 0.5f))), _e2504, (((_e2606 + (((_e129 * _e2585) + (_e130 * _e2592)) + (_e131 * _e2599))) / _e2646) + -0.001f));
                    if (_e2504 < 3u) {
                        let _e2668 = ((_e2507 - mix(mix(mix(_e2470, _e2475, _e2493), _e2480, _e2497), _e2485, _e2501)) * 0.08f);
                        let _e2674 = ((_e2507 - _e2465) / select(_e2668, 0.000001f, (_e2668 < 0.000001f)));
                        let _e2678 = select(_e2674, 0f, (_e2674 < 0f));
                        let _e2684 = (_e2504 + 1u);
                        let _e2691 = uniform_struct_0_1_.f6_.f0_[_e2684].f0_.x;
                        let _e2698 = uniform_struct_0_1_.f6_.f0_[_e2684].f1_.x;
                        let _e2705 = uniform_struct_0_1_.f6_.f0_[_e2684].f2_.x;
                        let _e2712 = uniform_struct_0_1_.f6_.f0_[_e2684].f3_.x;
                        let _e2725 = uniform_struct_0_1_.f6_.f0_[_e2684].f0_.y;
                        let _e2732 = uniform_struct_0_1_.f6_.f0_[_e2684].f1_.y;
                        let _e2739 = uniform_struct_0_1_.f6_.f0_[_e2684].f2_.y;
                        let _e2746 = uniform_struct_0_1_.f6_.f0_[_e2684].f3_.y;
                        let _e2759 = uniform_struct_0_1_.f6_.f0_[_e2684].f0_.z;
                        let _e2766 = uniform_struct_0_1_.f6_.f0_[_e2684].f1_.z;
                        let _e2773 = uniform_struct_0_1_.f6_.f0_[_e2684].f2_.z;
                        let _e2780 = uniform_struct_0_1_.f6_.f0_[_e2684].f3_.z;
                        let _e2793 = uniform_struct_0_1_.f6_.f0_[_e2684].f0_.w;
                        let _e2800 = uniform_struct_0_1_.f6_.f0_[_e2684].f1_.w;
                        let _e2807 = uniform_struct_0_1_.f6_.f0_[_e2684].f2_.w;
                        let _e2814 = uniform_struct_0_1_.f6_.f0_[_e2684].f3_.w;
                        let _e2820 = (_e2814 + (((_e129 * _e2793) + (_e130 * _e2800)) + (_e131 * _e2807)));
                        let _e2837 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2712 + (((_e129 * _e2691) + (_e130 * _e2698)) + (_e131 * _e2705))) / _e2820) * 0.5f) + 0.5f), (0.5f - (((_e2746 + (((_e129 * _e2725) + (_e130 * _e2732)) + (_e131 * _e2739))) / _e2820) * 0.5f))), _e2684, (((_e2780 + (((_e129 * _e2759) + (_e130 * _e2766)) + (_e131 * _e2773))) / _e2820) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e2837, _e2663, select(_e2678, 1f, (_e2678 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = _e2663;
                    }
                } else {
                    if (bitcast<f32>(_e2430) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                    } else {
                        if ((_e2423 < 1.5f) & (_e2435 > 0.5f)) {
                            let _e2851 = storage_0_20_[_e1098];
                            let _e2854 = storage_0_20_[_e1103];
                            let _e2857 = storage_0_20_[_e1108];
                            let _e2859 = (_e129 - bitcast<f32>(_e2851));
                            let _e2861 = (_e130 - bitcast<f32>(_e2854));
                            let _e2863 = (_e131 - bitcast<f32>(_e2857));
                            let _e2864 = abs(_e2859);
                            let _e2865 = abs(_e2861);
                            let _e2867 = select(_e2864, _e2865, (_e2865 > _e2864));
                            let _e2868 = abs(_e2863);
                            let _e2873 = storage_0_20_[_e1281];
                            let _e2879 = select(bitcast<f32>(_e2873), 1f, (bitcast<f32>(_e2873) < 1f));
                            let _e2881 = (_e2879 + -0.1f);
                            let _e2889 = (((_e2879 / _e2881) - ((_e2879 * 0.1f) / (select(_e2867, _e2868, (_e2868 > _e2867)) * _e2881))) + -0.001f);
                            let _e2894 = storage_0_20_[(_e1088 | 3u)];
                            let _e2895 = bitcast<f32>(_e2894);
                            if (_e2895 > 0f) {
                                let _e2898 = abs(_e2859);
                                let _e2899 = abs(_e2861);
                                let _e2900 = abs(_e2863);
                                let _e2902 = select(_e2899, _e2900, (_e2900 > _e2899));
                                let _e2904 = select(_e2898, _e2902, (_e2902 > _e2898));
                                let _e2905 = -(_e2863);
                                let _e2906 = -(_e2861);
                                if ((_e2898 >= _e2899) & (_e2898 >= _e2900)) {
                                    if (_e2859 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2906;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2863;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2906;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2905;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2899 >= _e2900)) {
                                        if (_e2863 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2906;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2859);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2906;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2859;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2861 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2905;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2859;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2863;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2859;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2944 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2946 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2948 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2953 = (((_e2946 / _e2904) * 0.5f) + 0.5f);
                                let _e2958 = (((_e2944 / _e2904) * 0.5f) + 0.5f);
                                let _e2963 = storage_0_20_[(_e1088 | 1u)];
                                let _e2969 = storage_0_20_[(_e1088 | 2u)];
                                let _e2973 = storage_0_20_[_e1835];
                                let _e2974 = bitcast<f32>(_e2973);
                                let _e2978 = (((_e2974 - _e2895) * 0.25f) / _e2895);
                                let _e2980 = (1f - _e2978);
                                let _e2982 = select(_e2953, _e2978, (_e2953 < _e2978));
                                let _e2986 = select(_e2958, _e2978, (_e2958 < _e2978));
                                let _e2999 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2948 * _e2974) + bitcast<f32>(_e2963)) + (select(_e2982, _e2980, (_e2982 > _e2980)) * _e2895)), ((select(_e2986, _e2980, (_e2986 > _e2980)) * _e2895) + bitcast<f32>(_e2969))), 0u, _e2889);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e2999;
                            } else {
                                let _e3003 = storage_0_20_[_e1835];
                                let _e3009 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2859, _e2861, _e2863), u32(bitcast<f32>(_e3003)), _e2889);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3009;
                            }
                        } else {
                            let _e3015 = storage_0_20_[(_e1088 + 20u)];
                            let _e3021 = storage_0_20_[(_e1088 + 24u)];
                            let _e3027 = storage_0_20_[(_e1088 + 28u)];
                            let _e3033 = storage_0_20_[(_e1088 + 32u)];
                            let _e3045 = storage_0_20_[(_e1088 + 21u)];
                            let _e3051 = storage_0_20_[(_e1088 + 25u)];
                            let _e3057 = storage_0_20_[(_e1088 + 29u)];
                            let _e3063 = storage_0_20_[(_e1088 + 33u)];
                            let _e3075 = storage_0_20_[(_e1088 + 22u)];
                            let _e3081 = storage_0_20_[(_e1088 + 26u)];
                            let _e3087 = storage_0_20_[(_e1088 + 30u)];
                            let _e3093 = storage_0_20_[(_e1088 + 34u)];
                            let _e3105 = storage_0_20_[(_e1088 + 23u)];
                            let _e3111 = storage_0_20_[(_e1088 + 27u)];
                            let _e3117 = storage_0_20_[(_e1088 + 31u)];
                            let _e3123 = storage_0_20_[(_e1088 + 35u)];
                            let _e3130 = ((((_e129 * bitcast<f32>(_e3105)) + (_e130 * bitcast<f32>(_e3111))) + (_e131 * bitcast<f32>(_e3117))) + bitcast<f32>(_e3123));
                            let _e3135 = (((((((_e129 * bitcast<f32>(_e3015)) + (_e130 * bitcast<f32>(_e3021))) + (_e131 * bitcast<f32>(_e3027))) + bitcast<f32>(_e3033)) / _e3130) * 0.5f) + 0.5f);
                            let _e3140 = (0.5f - ((((((_e129 * bitcast<f32>(_e3045)) + (_e130 * bitcast<f32>(_e3051))) + (_e131 * bitcast<f32>(_e3057))) + bitcast<f32>(_e3063)) / _e3130) * 0.5f));
                            let _e3145 = storage_0_20_[(_e1088 | 3u)];
                            let _e3146 = bitcast<f32>(_e3145);
                            let _e3149 = storage_0_20_[_e1835];
                            if (_e3146 > 0f) {
                                let _e3158 = storage_0_20_[(_e1088 | 1u)];
                                let _e3164 = storage_0_20_[(_e1088 | 2u)];
                                let _e3168 = storage_0_20_[_e1835];
                                let _e3173 = (((bitcast<f32>(_e3168) - _e3146) * 0.25f) / _e3146);
                                let _e3175 = (1f - _e3173);
                                let _e3177 = select(_e3135, _e3173, (_e3135 < _e3173));
                                let _e3181 = select(_e3140, _e3173, (_e3140 < _e3173));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3181, _e3175, (_e3181 > _e3175)) * _e3146) + bitcast<f32>(_e3164));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3177, _e3175, (_e3177 > _e3175)) * _e3146) + bitcast<f32>(_e3158));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3149));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e3140;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e3135;
                            }
                            let _e3196 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3198 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3200 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3207 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3200, _e3198), _e3196, ((((((_e129 * bitcast<f32>(_e3075)) + (_e130 * bitcast<f32>(_e3081))) + (_e131 * bitcast<f32>(_e3087))) + bitcast<f32>(_e3093)) / _e3130) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e3207;
                        }
                    }
                }
                let _e3210 = _0_u002e_sroa_u002e_0_u002e_0_5;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3210, _e1057, (_e1057 < _e3210));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1057;
            }
            let _e3216 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3216;
            let _e3220 = storage_0_20_[_e1088];
            let _e3221 = bitcast<f32>(_e3220);
            let _e3224 = storage_0_20_[_e1088];
            let _e3225 = bitcast<f32>(_e3224);
            let _e3228 = storage_0_20_[_e1098];
            let _e3231 = storage_0_20_[_e1103];
            let _e3234 = storage_0_20_[_e1108];
            if (_e3225 < 2.5f) {
                _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3228);
                _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3231);
                _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3234);
            } else {
                let _e3247 = storage_0_20_[(_e1088 | 1u)];
                let _e3248 = bitcast<f32>(_e3247);
                let _e3253 = storage_0_20_[(_e1088 | 2u)];
                let _e3254 = bitcast<f32>(_e3253);
                let _e3259 = storage_0_20_[(_e1088 | 3u)];
                let _e3260 = bitcast<f32>(_e3259);
                if (_e3225 < 4f) {
                    let _e3265 = storage_0_20_[_e1337];
                    let _e3268 = storage_0_20_[_e1342];
                    let _e3271 = storage_0_20_[_e1347];
                    let _e3272 = bitcast<f32>(_e3265);
                    let _e3273 = bitcast<f32>(_e3268);
                    let _e3274 = bitcast<f32>(_e3271);
                    let _e3278 = (1f / length(vec3<f32>(_e3272, _e3273, _e3274)));
                    let _e3279 = (_e3278 * _e3272);
                    let _e3280 = (_e3278 * _e3273);
                    let _e3281 = (_e3278 * _e3274);
                    let _e3284 = storage_0_20_[_e1380];
                    let _e3285 = bitcast<f32>(_e3284);
                    let _e3288 = storage_0_20_[_e1374];
                    let _e3289 = bitcast<f32>(_e3288);
                    let _e3290 = bitcast<f32>(_e3228);
                    let _e3291 = bitcast<f32>(_e3231);
                    let _e3292 = bitcast<f32>(_e3234);
                    let _e3293 = (_e129 - _e3290);
                    let _e3294 = (_e130 - _e3291);
                    let _e3295 = (_e131 - _e3292);
                    let _e3299 = (1f / length(vec3<f32>(_e3248, _e3254, _e3260)));
                    let _e3300 = (_e3299 * _e3248);
                    let _e3301 = (_e3299 * _e3254);
                    let _e3302 = (_e3299 * _e3260);
                    let _e3307 = clamp(dot(vec3<f32>(_e3293, _e3294, _e3295), vec3<f32>(_e3279, _e3280, _e3281)), -(_e3285), _e3285);
                    let _e3312 = clamp(dot(vec3<f32>(_e3293, _e3294, _e3295), vec3<f32>(_e3300, _e3301, _e3302)), -(_e3289), _e3289);
                    _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3279 * _e3307) + (_e3300 * _e3312)) + _e3290);
                    _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3280 * _e3307) + (_e3301 * _e3312)) + _e3291);
                    _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3281 * _e3307) + (_e3302 * _e3312)) + _e3292);
                } else {
                    let _e3330 = storage_0_20_[_e1380];
                    let _e3334 = (1f / length(vec3<f32>(_e3248, _e3254, _e3260)));
                    let _e3335 = (_e3334 * _e3248);
                    let _e3336 = (_e3334 * _e3254);
                    let _e3337 = (_e3334 * _e3260);
                    let _e3338 = bitcast<f32>(_e3228);
                    let _e3339 = bitcast<f32>(_e3231);
                    let _e3340 = bitcast<f32>(_e3234);
                    let _e3341 = (_e129 - _e3338);
                    let _e3342 = (_e130 - _e3339);
                    let _e3343 = (_e131 - _e3340);
                    let _e3346 = dot(vec3<f32>(_e3341, _e3342, _e3343), vec3<f32>(_e3335, _e3336, _e3337));
                    let _e3350 = (_e3341 - (_e3346 * _e3335));
                    let _e3351 = (_e3342 - (_e3346 * _e3336));
                    let _e3352 = (_e3343 - (_e3346 * _e3337));
                    let _e3354 = length(vec3<f32>(_e3350, _e3351, _e3352));
                    if (_e3354 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3330) / _e3354), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e3365 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3350 * _e3365) + _e3338);
                    _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3351 * _e3365) + _e3339);
                    _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3352 * _e3365) + _e3340);
                }
            }
            let _e3376 = _5_u002e_sroa_u002e_0_u002e_0_;
            let _e3378 = _5_u002e_sroa_u002e_6_u002e_0_;
            let _e3380 = _5_u002e_sroa_u002e_9_u002e_0_;
            let _e3381 = (_e3376 - _e129);
            let _e3382 = (_e3378 - _e130);
            let _e3383 = (_e3380 - _e131);
            let _e3385 = length(vec3<f32>(_e3381, _e3382, _e3383));
            let _e3391 = (1f / select(_e3385, 0.000001f, (_e3385 < 0.000001f)));
            let _e3399 = select(1f, 0f, (_e3221 < 0.5f));
            let _e3402 = storage_0_20_[_e1337];
            let _e3405 = storage_0_20_[_e1342];
            let _e3408 = storage_0_20_[_e1347];
            let _e3409 = bitcast<f32>(_e3402);
            let _e3410 = bitcast<f32>(_e3405);
            let _e3411 = bitcast<f32>(_e3408);
            let _e3415 = (1f / length(vec3<f32>(_e3409, _e3410, _e3411)));
            let _e3424 = storage_0_20_[_e1088];
            let _e3425 = bitcast<f32>(_e3424);
            if (_e3425 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e3434 = storage_0_20_[_e1380];
                let _e3435 = bitcast<f32>(_e3434);
                if (_e3425 < 4f) {
                    let _e3438 = storage_0_20_[_e1374];
                    let _e3439 = bitcast<f32>(_e3438);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3435 * _e3435) + (_e3439 * _e3439)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e3435;
                }
            }
            let _e3447 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e3450 = (!((_e3221 < 2.5f)) & (_e3447 < 0.000001f));
            let _e3457 = mix(select((_e3415 * _e3409), 0f, _e3450), (_e3381 * _e3391), _e3399);
            let _e3458 = mix(select((_e3415 * _e3410), 0f, _e3450), (_e3382 * _e3391), _e3399);
            let _e3459 = mix(select((_e3415 * _e3411), 1f, _e3450), (_e3383 * _e3391), _e3399);
            let _e3463 = (1f / length(vec3<f32>(_e3457, _e3458, _e3459)));
            let _e3464 = (_e3457 * _e3463);
            let _e3465 = (_e3458 * _e3463);
            let _e3466 = (_e3459 * _e3463);
            let _e3469 = storage_0_20_[_e1088];
            let _e3470 = bitcast<f32>(_e3469);
            if (_e3470 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e3479 = storage_0_20_[_e1380];
                let _e3480 = bitcast<f32>(_e3479);
                if (_e3470 < 4f) {
                    let _e3483 = storage_0_20_[_e1374];
                    let _e3484 = bitcast<f32>(_e3483);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3480 * _e3480) + (_e3484 * _e3484)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e3480;
                }
            }
            let _e3492 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e3492 <= 0f)) {
                let _e3498 = storage_0_20_[_e1088];
                let _e3499 = bitcast<f32>(_e3498);
                let _e3502 = storage_0_20_[_e1098];
                let _e3505 = storage_0_20_[_e1103];
                let _e3508 = storage_0_20_[_e1108];
                if (_e3499 < 2.5f) {
                    _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3502);
                    _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3505);
                    _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3508);
                } else {
                    let _e3521 = storage_0_20_[(_e1088 | 1u)];
                    let _e3522 = bitcast<f32>(_e3521);
                    let _e3527 = storage_0_20_[(_e1088 | 2u)];
                    let _e3528 = bitcast<f32>(_e3527);
                    let _e3533 = storage_0_20_[(_e1088 | 3u)];
                    let _e3534 = bitcast<f32>(_e3533);
                    if (_e3499 < 4f) {
                        let _e3539 = storage_0_20_[_e1337];
                        let _e3542 = storage_0_20_[_e1342];
                        let _e3545 = storage_0_20_[_e1347];
                        let _e3546 = bitcast<f32>(_e3539);
                        let _e3547 = bitcast<f32>(_e3542);
                        let _e3548 = bitcast<f32>(_e3545);
                        let _e3552 = (1f / length(vec3<f32>(_e3546, _e3547, _e3548)));
                        let _e3553 = (_e3552 * _e3546);
                        let _e3554 = (_e3552 * _e3547);
                        let _e3555 = (_e3552 * _e3548);
                        let _e3558 = storage_0_20_[_e1380];
                        let _e3559 = bitcast<f32>(_e3558);
                        let _e3562 = storage_0_20_[_e1374];
                        let _e3563 = bitcast<f32>(_e3562);
                        let _e3564 = bitcast<f32>(_e3502);
                        let _e3565 = bitcast<f32>(_e3505);
                        let _e3566 = bitcast<f32>(_e3508);
                        let _e3567 = (_e129 - _e3564);
                        let _e3568 = (_e130 - _e3565);
                        let _e3569 = (_e131 - _e3566);
                        let _e3573 = (1f / length(vec3<f32>(_e3522, _e3528, _e3534)));
                        let _e3574 = (_e3573 * _e3522);
                        let _e3575 = (_e3573 * _e3528);
                        let _e3576 = (_e3573 * _e3534);
                        let _e3581 = clamp(dot(vec3<f32>(_e3567, _e3568, _e3569), vec3<f32>(_e3553, _e3554, _e3555)), -(_e3559), _e3559);
                        let _e3586 = clamp(dot(vec3<f32>(_e3567, _e3568, _e3569), vec3<f32>(_e3574, _e3575, _e3576)), -(_e3563), _e3563);
                        _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3553 * _e3581) + (_e3574 * _e3586)) + _e3564);
                        _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3554 * _e3581) + (_e3575 * _e3586)) + _e3565);
                        _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3555 * _e3581) + (_e3576 * _e3586)) + _e3566);
                    } else {
                        let _e3604 = storage_0_20_[_e1380];
                        let _e3608 = (1f / length(vec3<f32>(_e3522, _e3528, _e3534)));
                        let _e3609 = (_e3608 * _e3522);
                        let _e3610 = (_e3608 * _e3528);
                        let _e3611 = (_e3608 * _e3534);
                        let _e3612 = bitcast<f32>(_e3502);
                        let _e3613 = bitcast<f32>(_e3505);
                        let _e3614 = bitcast<f32>(_e3508);
                        let _e3615 = (_e129 - _e3612);
                        let _e3616 = (_e130 - _e3613);
                        let _e3617 = (_e131 - _e3614);
                        let _e3620 = dot(vec3<f32>(_e3615, _e3616, _e3617), vec3<f32>(_e3609, _e3610, _e3611));
                        let _e3624 = (_e3615 - (_e3620 * _e3609));
                        let _e3625 = (_e3616 - (_e3620 * _e3610));
                        let _e3626 = (_e3617 - (_e3620 * _e3611));
                        let _e3628 = length(vec3<f32>(_e3624, _e3625, _e3626));
                        if (_e3628 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3604) / _e3628), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e3639 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3624 * _e3639) + _e3612);
                        _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3625 * _e3639) + _e3613);
                        _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3626 * _e3639) + _e3614);
                    }
                }
                let _e3650 = _6_u002e_sroa_u002e_0_u002e_0_;
                let _e3652 = _6_u002e_sroa_u002e_6_u002e_0_;
                let _e3654 = _6_u002e_sroa_u002e_9_u002e_0_;
                let _e3659 = length(vec3<f32>((_e3650 - _e129), (_e3652 - _e130), (_e3654 - _e131)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3492 / select(_e3659, 0.000001f, (_e3659 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e3672 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e3677 = ((_e188 + _e3464) + 0f);
            let _e3679 = ((_e189 + _e3465) + 0f);
            let _e3681 = ((_e190 + _e3466) + 0.000001f);
            let _e3685 = (1f / length(vec3<f32>(_e3677, _e3679, _e3681)));
            let _e3686 = (_e3677 * _e3685);
            let _e3687 = (_e3679 * _e3685);
            let _e3688 = (_e3681 * _e3685);
            let _e3691 = dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e3464, _e3465, _e3466));
            let _e3695 = select(_e3691, 0.000001f, (_e3691 < 0.000001f));
            if (_e3695 > 0.000001f) {
                let _e3698 = (_e276 + _e3672);
                let _e3702 = select(1f, _e3698, (_e3698 < 1f));
                let _e3705 = dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e3686, _e3687, _e3688));
                let _e3709 = select(_e3705, 0.000001f, (_e3705 < 0.000001f));
                let _e3712 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e3686, _e3687, _e3688));
                let _e3716 = select(_e3712, 0.000001f, (_e3712 < 0.000001f));
                let _e3717 = mix(_e927, _e781, _e767);
                let _e3718 = mix(_e927, _e782, _e767);
                let _e3719 = mix(_e927, _e783, _e767);
                let _e3723 = pow(abs(0.85714287f), 5f);
                let _e3727 = select(_e3723, -(_e3723), (0.85714287f < 0f));
                let _e3729 = (1f - _e3717);
                let _e3731 = (_e3717 + (_e3729 * _e3727));
                let _e3733 = (1f - _e3718);
                let _e3735 = (_e3718 + (_e3733 * _e3727));
                let _e3737 = (1f - _e3719);
                let _e3739 = (_e3719 + (_e3737 * _e3727));
                let _e3744 = (1f - _e3716);
                let _e3755 = ((_e3716 * pow(abs(_e3744), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3758 = pow(abs(_e3744), 5f);
                let _e3762 = select(_e3758, -(_e3758), (_e3744 < 0f));
                let _e3784 = mix(_e927, _e781, _e767);
                let _e3785 = mix(_e927, _e782, _e767);
                let _e3786 = mix(_e927, _e783, _e767);
                let _e3790 = pow(abs(0.85714287f), 5f);
                let _e3794 = select(_e3790, -(_e3790), (0.85714287f < 0f));
                let _e3796 = (1f - _e3784);
                let _e3798 = (_e3784 + (_e3796 * _e3794));
                let _e3800 = (1f - _e3785);
                let _e3802 = (_e3785 + (_e3800 * _e3794));
                let _e3804 = (1f - _e3786);
                let _e3806 = (_e3786 + (_e3804 * _e3794));
                let _e3820 = ((_e3716 * pow(abs(_e3744), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3823 = pow(abs(_e3744), 5f);
                let _e3827 = select(_e3823, -(_e3823), (_e3744 < 0f));
                let _e3849 = (_e3702 * _e3702);
                let _e3851 = (_e3849 * sqrt(_e937));
                let _e3854 = (_e932 * (_e3849 * sqrt(_e937)));
                let _e3857 = dot(vec3<f32>(_e3686, _e3687, _e3688), vec3<f32>(_e551, _e552, _e553));
                let _e3860 = dot(vec3<f32>(_e3686, _e3687, _e3688), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3862 = (_e3851 * _e3851);
                let _e3865 = (_e3854 * _e3854);
                let _e3868 = (_e3709 * _e3709);
                let _e3869 = (_e3868 + (((_e3857 * _e3857) / _e3862) + ((_e3860 * _e3860) / _e3865)));
                let _e3876 = (1f / (_e3869 * (((_e3851 * 3.1415927f) * _e3854) * _e3869)));
                let _e3879 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                let _e3882 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3885 = dot(vec3<f32>(_e3464, _e3465, _e3466), vec3<f32>(_e551, _e552, _e553));
                let _e3888 = dot(vec3<f32>(_e3464, _e3465, _e3466), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                let _e3894 = (_e3695 * _e3695);
                let _e3914 = (0.5f / max(((_e197 * sqrt(max((_e3894 + ((_e3862 * (_e3885 * _e3885)) + (_e3865 * (_e3888 * _e3888)))), 0.000001f))) + (_e3695 * sqrt(max((_e697 + ((_e3862 * (_e3879 * _e3879)) + (_e3865 * (_e3882 * _e3882)))), 0.000001f)))), 0.000001f));
                let _e3931 = select(_e3702, _e919, (_e3702 < _e919));
                let _e3935 = (1f / length(vec3<f32>(_e941, _e942, _e943)));
                let _e3942 = (_e3464 - (_e166 * _e3695));
                let _e3943 = (_e3465 - (_e167 * _e3695));
                let _e3944 = (_e3466 - (_e168 * _e3695));
                let _e3948 = (1f / length(vec3<f32>(_e3942, _e3943, _e3944)));
                let _e3954 = dot(vec3<f32>((_e941 * _e3935), (_e942 * _e3935), (_e943 * _e3935)), vec3<f32>((_e3942 * _e3948), (_e3943 * _e3948), (_e3944 * _e3948)));
                let _e3961 = max((_e3931 * _e3931), 0.000001f);
                let _e3962 = (_e3961 * _e3961);
                let _e3975 = acos(max(_e197, 0f));
                let _e3978 = acos(max(_e3695, 0f));
                let _e4002 = (max((1f - dot(vec3<f32>((max(((_e3717 + (_e3729 * _e3762)) - ((_e3731 - (_e3731 * _e928)) * _e3755)), 0f) * _e769), (max(((_e3718 + (_e3733 * _e3762)) - ((_e3735 - (_e3735 * _e929)) * _e3755)), 0f) * _e769), (max(((_e3719 + (_e3737 * _e3762)) - ((_e3739 - (_e3739 * _e930)) * _e3755)), 0f) * _e769)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e3962 * 0.5f) / (_e3962 + 0.57f))) + (tan(min(_e3975, _e3978)) * ((((_e3962 * 0.45f) / (_e3962 + 0.09f)) * select(0f, _e3954, (_e3954 > 0f))) * sin(max(_e3975, _e3978))))) * 0.31830987f));
                let _e4015 = (_e864 * ((_e754 * ((((max(((_e3784 + (_e3796 * _e3827)) - ((_e3798 - (_e3798 * _e928)) * _e3820)), 0f) * _e769) * _e3876) * _e3914) * _e768)) + (_e754 * (((_e945 * _e778) * _e4002) * _e768))));
                let _e4016 = (_e866 * ((_e759 * ((((max(((_e3785 + (_e3800 * _e3827)) - ((_e3802 - (_e3802 * _e929)) * _e3820)), 0f) * _e769) * _e3876) * _e3914) * _e768)) + (_e759 * (((_e945 * _e779) * _e4002) * _e768))));
                let _e4017 = (_e868 * ((_e764 * ((((max(((_e3786 + (_e3804 * _e3827)) - ((_e3806 - (_e3806 * _e930)) * _e3820)), 0f) * _e769) * _e3876) * _e3914) * _e768)) + (_e764 * (((_e945 * _e780) * _e4002) * _e768))));
                if (_e871 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1071;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1069;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1067;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1065;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1063;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1061;
                } else {
                    let _e4024 = mix(_e927, _e781, _e767);
                    let _e4025 = mix(_e927, _e782, _e767);
                    let _e4026 = mix(_e927, _e783, _e767);
                    let _e4030 = pow(abs(0.85714287f), 5f);
                    let _e4034 = select(_e4030, -(_e4030), (0.85714287f < 0f));
                    let _e4036 = (1f - _e4024);
                    let _e4038 = (_e4024 + (_e4036 * _e4034));
                    let _e4040 = (1f - _e4025);
                    let _e4042 = (_e4025 + (_e4040 * _e4034));
                    let _e4044 = (1f - _e4026);
                    let _e4046 = (_e4026 + (_e4044 * _e4034));
                    let _e4060 = ((_e3716 * pow(abs(_e3744), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4063 = pow(abs(_e3744), 5f);
                    let _e4067 = select(_e4063, -(_e4063), (_e3744 < 0f));
                    let _e4090 = (_e3849 * sqrt(_e937));
                    let _e4093 = (_e932 * (_e3849 * sqrt(_e937)));
                    let _e4096 = dot(vec3<f32>(_e3686, _e3687, _e3688), vec3<f32>(_e551, _e552, _e553));
                    let _e4099 = dot(vec3<f32>(_e3686, _e3687, _e3688), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4101 = (_e4090 * _e4090);
                    let _e4104 = (_e4093 * _e4093);
                    let _e4107 = (_e3868 + (((_e4096 * _e4096) / _e4101) + ((_e4099 * _e4099) / _e4104)));
                    let _e4114 = (1f / (_e4107 * (((_e4090 * 3.1415927f) * _e4093) * _e4107)));
                    let _e4117 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                    let _e4120 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4123 = dot(vec3<f32>(_e3464, _e3465, _e3466), vec3<f32>(_e551, _e552, _e553));
                    let _e4126 = dot(vec3<f32>(_e3464, _e3465, _e3466), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4151 = (0.5f / max(((_e197 * sqrt(max((_e3894 + ((_e4101 * (_e4123 * _e4123)) + (_e4104 * (_e4126 * _e4126)))), 0.000001f))) + (_e3695 * sqrt(max((_e697 + ((_e4101 * (_e4117 * _e4117)) + (_e4104 * (_e4120 * _e4120)))), 0.000001f)))), 0.000001f));
                    let _e4167 = (_e864 * (_e754 * ((((max(((_e4024 + (_e4036 * _e4067)) - ((_e4038 - (_e4038 * _e928)) * _e4060)), 0f) * _e769) * _e4114) * _e4151) * _e768)));
                    let _e4168 = (_e866 * (_e759 * ((((max(((_e4025 + (_e4040 * _e4067)) - ((_e4042 - (_e4042 * _e929)) * _e4060)), 0f) * _e769) * _e4114) * _e4151) * _e768)));
                    let _e4169 = (_e868 * (_e764 * ((((max(((_e4026 + (_e4044 * _e4067)) - ((_e4046 - (_e4046 * _e930)) * _e4060)), 0f) * _e769) * _e4114) * _e4151) * _e768)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1071 + (_e2417 * (_e3695 * _e4167)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1069 + (_e2418 * (_e3695 * _e4168)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1067 + (_e2419 * (_e3695 * _e4169)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1065 + (_e2417 * (_e3695 * (_e4015 - _e4167))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1063 + (_e2418 * (_e3695 * (_e4016 - _e4168))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1061 + (_e2419 * (_e3695 * (_e4017 - _e4169))));
                }
                let _e4198 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4200 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4202 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e4204 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4206 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4208 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e789 {
                    let _e4211 = pow(abs(_e3744), 5f);
                    let _e4219 = (_e958 * sqrt(_e965));
                    let _e4222 = (_e960 * (_e958 * sqrt(_e965)));
                    let _e4225 = dot(vec3<f32>(_e3686, _e3687, _e3688), vec3<f32>(_e551, _e552, _e553));
                    let _e4228 = dot(vec3<f32>(_e3686, _e3687, _e3688), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4230 = (_e4219 * _e4219);
                    let _e4233 = (_e4222 * _e4222);
                    let _e4236 = (_e3868 + (((_e4225 * _e4225) / _e4230) + ((_e4228 * _e4228) / _e4233)));
                    let _e4246 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(_e551, _e552, _e553));
                    let _e4249 = dot(vec3<f32>(_e188, _e189, _e190), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4252 = dot(vec3<f32>(_e3464, _e3465, _e3466), vec3<f32>(_e551, _e552, _e553));
                    let _e4255 = dot(vec3<f32>(_e3464, _e3465, _e3466), vec3<f32>(cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).x, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).y, cross(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e551, _e552, _e553)).z));
                    let _e4282 = ((_e955 + ((1f - _e955) * select(_e4211, -(_e4211), (_e3744 < 0f)))) * ((1f / (_e4236 * (((_e4219 * 3.1415927f) * _e4222) * _e4236))) * (0.5f / max(((_e197 * sqrt(max((_e3894 + ((_e4230 * (_e4252 * _e4252)) + (_e4233 * (_e4255 * _e4255)))), 0.000001f))) + (_e3695 * sqrt(max((_e697 + ((_e4230 * (_e4246 * _e4246)) + (_e4233 * (_e4249 * _e4249)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4282 * bitcast<f32>(_e454)) * _e765);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4282 * bitcast<f32>(_e459)) * _e765);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4282 * bitcast<f32>(_e464)) * _e765);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4299 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4301 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4303 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e969 <= 0f)) {
                    let _e4306 = (((_e974 + -1f) * _e3868) + 1f);
                    let _e4327 = ((_e3716 * ((1f / ((_e974 * (((1f / _e197) + (1f / _e3695)) + -2f)) + 1f)) * (_e974 / ((_e4306 * _e4306) * 3.1415927f)))) / max(((_e197 * 4f) * _e3695), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4327 * bitcast<f32>(_e419)) * _e969);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4327 * bitcast<f32>(_e424)) * _e969);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4327 * bitcast<f32>(_e429)) * _e969);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4344 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4346 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4348 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e984 <= 0f)) {
                    let _e4350 = ((_e276 * _e276) * sqrt(_e937));
                    if !((_e985 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e329), 0.000001f))) / _e985);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e334), 0.000001f))) / _e985);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e339), 0.000001f))) / _e985);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4370 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e4372 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e4374 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e4377 = pow(abs(_e1007), 5f);
                    let _e4386 = (_e4350 * _e4350);
                    let _e4391 = ((_e3868 * (_e4386 + -1f)) + 1f);
                    let _e4397 = (1f - _e4386);
                    let _e4416 = ((1f - (_e927 + ((1f - _e927) * select(_e4377, -(_e4377), (_e1007 < 0f))))) * ((_e4386 / (_e4391 * (_e4391 * 3.1415927f))) * (0.5f / max(((_e197 * sqrt(max((_e4386 + (_e3894 * _e4397)), 0.000001f))) + (_e3695 * sqrt(max((_e4386 + (_e697 * _e4397)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e985 * -(_e4370))) * _e4416) * bitcast<f32>(_e329)) * _e984);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e985 * -(_e4372))) * _e4416) * bitcast<f32>(_e334)) * _e984);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e985 * -(_e4374))) * _e4416) * bitcast<f32>(_e339)) * _e984);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4445 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4447 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4449 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e770 <= 0f)) {
                    let _e4454 = length(vec3<f32>((_e941 - _e3942), (_e942 - _e3943), (_e943 - _e3944)));
                    let _e4456 = sqrt(3f);
                    let _e4479 = -(_e4454);
                    let _e4487 = (max(((clamp(((_e197 * _e3695) + (((_e701 + max((1f - _e3894), 0f)) - (_e4454 * _e4454)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e379)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1018 * bitcast<f32>(_e374)), 0.000001f)) * _e4456) * _e4479)) * _e4487) * _e784) * _e770);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1018 * bitcast<f32>(_e399)), 0.000001f)) * _e4456) * _e4479)) * _e4487) * _e785) * _e770);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1018 * bitcast<f32>(_e404)), 0.000001f)) * _e4456) * _e4479)) * _e4487) * _e786) * _e770);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4507 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4509 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4511 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1077 + (_e2417 * (_e3695 * (((_e4015 + _e4299) + (_e4344 + _e4445)) + _e4507))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1075 + (_e2418 * (_e3695 * (((_e4016 + _e4301) + (_e4346 + _e4447)) + _e4509))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1073 + (_e2419 * (_e3695 * (((_e4017 + _e4303) + (_e4348 + _e4449)) + _e4511))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4198;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4200;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4202;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4204;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4206;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4208;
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
            let _e4552 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4552;
            let _e4555 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4555;
            let _e4558 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4558;
            let _e4561 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4561;
            let _e4564 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4564;
            let _e4567 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4567;
            let _e4570 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4570;
            let _e4573 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4573;
            let _e4576 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4576;
            let _e4579 = (_e1059 + 1u);
            if (_e4579 == _e887) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4552;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4555;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4558;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4561;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4564;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4567;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4570;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4573;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4576;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3216;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3216;
                k_u002e_sroa_u002e_0_u002e_0_ = _e4579;
                diff_acc_u002e_sroa_u002e_9_ = _e4576;
                diff_acc_u002e_sroa_u002e_6_ = _e4573;
                diff_acc_u002e_sroa_u002e_0_ = _e4570;
                spec_acc_u002e_sroa_u002e_9_ = _e4567;
                spec_acc_u002e_sroa_u002e_6_ = _e4564;
                spec_acc_u002e_sroa_u002e_0_ = _e4561;
                lo_u002e_sroa_u002e_9_ = _e4558;
                lo_u002e_sroa_u002e_6_ = _e4555;
                lo_u002e_sroa_u002e_0_ = _e4552;
                continue;
            }
        }
    }
    let _e4623 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4625 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4627 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4629 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4631 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4633 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4635 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4637 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e4639 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e4641 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e4651 = uniform_struct_0_1_.f0_.x;
    let _e4655 = uniform_struct_0_1_.f0_.y;
    let _e4659 = uniform_struct_0_1_.f0_.z;
    let _e4663 = (_e682.x * (mix(_e778, (_e778 * _e769), _e767) * _e4651));
    let _e4664 = (_e682.x * (mix(_e779, (_e779 * _e769), _e767) * _e4655));
    let _e4665 = (_e682.x * (mix(_e780, (_e780 * _e769), _e767) * _e4659));
    let _e4666 = bitcast<f32>(_e489);
    if !((_e4666 <= 0f)) {
        let _e4673 = (_e4666 * bitcast<f32>(_e494));
        let _e4674 = (_e4666 * bitcast<f32>(_e499));
        let _e4675 = (_e4666 * bitcast<f32>(_e504));
        let _e4677 = (1f - _e197);
        let _e4680 = pow(abs(_e4677), 5f);
        let _e4690 = ((1f - _e765) + ((1f - select(_e4680, -(_e4680), (_e4677 < 0f))) * _e765));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e4673 + ((((_e4673 * bitcast<f32>(_e454)) * _e4690) - _e4673) * _e765));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e4674 + ((((_e4674 * bitcast<f32>(_e459)) * _e4690) - _e4674) * _e765));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e4675 + ((((_e4675 * bitcast<f32>(_e464)) * _e4690) - _e4675) * _e765));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4719 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4721 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4723 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4724 = bitcast<f32>(_e284);
    let _e4729 = ((_e4724 + -1f) / (_e4724 + 1f));
    let _e4730 = (_e4729 * _e4729);
    let _e4738 = (dot(vec3<f32>(_e166, _e167, _e168), vec3<f32>(_e188, _e189, _e190)) * 2f);
    let _e4747 = uniform_struct_0_1_.f4_;
    let _e4752 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e166 * _e4738) - _e188), ((_e167 * _e4738) - _e189), ((_e168 * _e4738) - _e190)), (_e276 * _e4747));
    let _e4758 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e166, _e167, _e168));
    let _e4764 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e197, _e276));
    let _e4769 = uniform_struct_0_1_.f3_;
    let _e4771 = (1f - _e767);
    let _e4781 = (_e4752.x * ((mix(_e4730, _e781, _e767) * _e4764.x) + _e4764.y));
    let _e4782 = (_e4752.y * ((mix(_e4730, _e782, _e767) * _e4764.x) + _e4764.y));
    let _e4783 = (_e4752.z * ((mix(_e4730, _e783, _e767) * _e4764.x) + _e4764.y));
    let _e4787 = max((1f - _e4764.y), 0f);
    let _e4800 = (_e682.x * (_e4769 * (_e4781 + (((_e4771 * _e778) * _e4758.x) * _e4787))));
    let _e4801 = (_e682.x * (_e4769 * (_e4782 + (((_e4771 * _e779) * _e4758.y) * _e4787))));
    let _e4802 = (_e682.x * (_e4769 * (_e4783 + (((_e4771 * _e780) * _e4758.z) * _e4787))));
    let _e4815 = !((bitcast<f32>(_e519) >= 0.5f));
    let _e4816 = select(_e4719, (((_e4623 + _e4663) + _e4719) + _e4800), _e4815);
    let _e4817 = select(_e4721, (((_e4625 + _e4664) + _e4721) + _e4801), _e4815);
    let _e4818 = select(_e4723, (((_e4627 + _e4665) + _e4723) + _e4802), _e4815);
    let _e4822 = ((_e4816 <= _e4816) && (0f <= 0f));
    if _e4822 {
        if (abs(_e4816) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4816;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4832 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4836 = ((_e4817 <= _e4817) && (0f <= 0f));
    if _e4836 {
        if (abs(_e4817) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4817;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4846 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4850 = ((_e4818 <= _e4818) && (0f <= 0f));
    if _e4850 {
        if (abs(_e4818) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4818;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4860 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4822 {
        if !((abs(_e4816) < 1e20f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4872 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4836 {
        if !((abs(_e4817) < 1e20f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4884 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4850 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4888 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4893 = select(0f, 1f, (_e871 == 8u));
        let _e4898 = select(0f, 1f, (_e871 == 7u));
        let _e4918 = select(0f, 1f, (_e871 == 3u));
        let _e4923 = select(0f, 1f, (_e871 == 2u));
        let _e4928 = select(0f, 1f, (_e871 == 1u));
        let _e4933 = select(0f, 1f, (_e871 == 0u));
        let _e4935 = (_e4769 * _e4783);
        let _e4939 = (_e4769 * _e4782);
        let _e4943 = (_e4769 * _e4781);
        let _e4948 = select(_e4888, _e4884, (_e4884 > _e4888));
        let _e4950 = select(_e4948, _e4872, (_e4872 > _e4948));
        let _e4961 = select(0f, 1f, (dot(vec3<f32>(_e4832, _e4846, _e4860), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4995 = (_e276 * select(0f, 1f, (_e871 == 4u)));
        let _e4999 = (select(0f, 1f, (_e871 == 5u)) * _e767);
        let _e5003 = (select(0f, 1f, (_e871 == 6u)) * _e4641);
        let _e5015 = (f32(_e884) * 0.125f);
        let _e5021 = (select(1f, _e5015, (_e5015 < 1f)) * 3f);
        let _e5025 = select(1f, _e5021, (_e5021 < 1f));
        let _e5027 = (_e5021 + -1f);
        let _e5031 = select(0f, _e5027, (_e5027 > 0f));
        let _e5035 = select(1f, _e5031, (_e5031 < 1f));
        let _e5037 = (_e5021 + -2f);
        let _e5041 = select(0f, _e5037, (_e5037 > 0f));
        let _e5045 = select(1f, _e5041, (_e5041 < 1f));
        fragment_out = vec4<f32>((((_e5003 + (_e4999 + (_e4995 + ((_e4918 * ((_e4635 + _e4663) + (_e4800 - _e4943))) + ((_e4923 * _e4943) + ((_e4928 * _e4629) + (_e4933 * _e4832))))))) + (_e4898 * mix(mix(_e4832, 1f, _e4961), 1f, _e4950))) + (_e4893 * mix(mix(mix(0f, 0f, _e5025), 1f, _e5035), 1f, _e5045))), (((_e5003 + (_e4999 + (_e4995 + ((_e4918 * ((_e4637 + _e4664) + (_e4801 - _e4939))) + ((_e4923 * _e4939) + ((_e4928 * _e4631) + (_e4933 * _e4846))))))) + (_e4898 * mix(mix(_e4846, 0f, _e4961), 0f, _e4950))) + (_e4893 * mix(mix(mix(0f, 1f, _e5025), 1f, _e5035), 0f, _e5045))), (((_e5003 + (_e4999 + (_e4995 + ((_e4918 * ((_e4639 + _e4665) + (_e4802 - _e4935))) + ((_e4923 * _e4935) + ((_e4928 * _e4633) + (_e4933 * _e4860))))))) + (_e4898 * mix(mix(_e4860, 0f, _e4961), 1f, _e4950))) + (_e4893 * mix(mix(mix(1f, 0f, _e5025), 0f, _e5035), 0f, _e5045))), bitcast<f32>(_e509));
        let _e5076 = fragment_out;
        return _e5076;
    }
    if !((abs(_e4818) < 1e20f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e5084 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5089 = select(0f, 1f, (_e871 == 8u));
        let _e5094 = select(0f, 1f, (_e871 == 7u));
        let _e5114 = select(0f, 1f, (_e871 == 3u));
        let _e5119 = select(0f, 1f, (_e871 == 2u));
        let _e5124 = select(0f, 1f, (_e871 == 1u));
        let _e5129 = select(0f, 1f, (_e871 == 0u));
        let _e5131 = (_e4769 * _e4783);
        let _e5135 = (_e4769 * _e4782);
        let _e5139 = (_e4769 * _e4781);
        let _e5144 = select(_e5084, _e4884, (_e4884 > _e5084));
        let _e5146 = select(_e5144, _e4872, (_e4872 > _e5144));
        let _e5157 = select(0f, 1f, (dot(vec3<f32>(_e4832, _e4846, _e4860), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5191 = (_e276 * select(0f, 1f, (_e871 == 4u)));
        let _e5195 = (select(0f, 1f, (_e871 == 5u)) * _e767);
        let _e5199 = (select(0f, 1f, (_e871 == 6u)) * _e4641);
        let _e5211 = (f32(_e884) * 0.125f);
        let _e5217 = (select(1f, _e5211, (_e5211 < 1f)) * 3f);
        let _e5221 = select(1f, _e5217, (_e5217 < 1f));
        let _e5223 = (_e5217 + -1f);
        let _e5227 = select(0f, _e5223, (_e5223 > 0f));
        let _e5231 = select(1f, _e5227, (_e5227 < 1f));
        let _e5233 = (_e5217 + -2f);
        let _e5237 = select(0f, _e5233, (_e5233 > 0f));
        let _e5241 = select(1f, _e5237, (_e5237 < 1f));
        fragment_out = vec4<f32>((((_e5199 + (_e5195 + (_e5191 + ((_e5114 * ((_e4635 + _e4663) + (_e4800 - _e5139))) + ((_e5119 * _e5139) + ((_e5124 * _e4629) + (_e5129 * _e4832))))))) + (_e5094 * mix(mix(_e4832, 1f, _e5157), 1f, _e5146))) + (_e5089 * mix(mix(mix(0f, 0f, _e5221), 1f, _e5231), 1f, _e5241))), (((_e5199 + (_e5195 + (_e5191 + ((_e5114 * ((_e4637 + _e4664) + (_e4801 - _e5135))) + ((_e5119 * _e5135) + ((_e5124 * _e4631) + (_e5129 * _e4846))))))) + (_e5094 * mix(mix(_e4846, 0f, _e5157), 0f, _e5146))) + (_e5089 * mix(mix(mix(0f, 1f, _e5221), 1f, _e5231), 0f, _e5241))), (((_e5199 + (_e5195 + (_e5191 + ((_e5114 * ((_e4639 + _e4665) + (_e4802 - _e5131))) + ((_e5119 * _e5131) + ((_e5124 * _e4633) + (_e5129 * _e4860))))))) + (_e5094 * mix(mix(_e4860, 0f, _e5157), 1f, _e5146))) + (_e5089 * mix(mix(mix(1f, 0f, _e5221), 0f, _e5231), 0f, _e5241))), bitcast<f32>(_e509));
        let _e5272 = fragment_out;
        return _e5272;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e5276 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e5281 = select(0f, 1f, (_e871 == 8u));
    let _e5286 = select(0f, 1f, (_e871 == 7u));
    let _e5306 = select(0f, 1f, (_e871 == 3u));
    let _e5311 = select(0f, 1f, (_e871 == 2u));
    let _e5316 = select(0f, 1f, (_e871 == 1u));
    let _e5321 = select(0f, 1f, (_e871 == 0u));
    let _e5323 = (_e4769 * _e4783);
    let _e5327 = (_e4769 * _e4782);
    let _e5331 = (_e4769 * _e4781);
    let _e5336 = select(_e5276, _e4884, (_e4884 > _e5276));
    let _e5338 = select(_e5336, _e4872, (_e4872 > _e5336));
    let _e5349 = select(0f, 1f, (dot(vec3<f32>(_e4832, _e4846, _e4860), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e5383 = (_e276 * select(0f, 1f, (_e871 == 4u)));
    let _e5387 = (select(0f, 1f, (_e871 == 5u)) * _e767);
    let _e5391 = (select(0f, 1f, (_e871 == 6u)) * _e4641);
    let _e5403 = (f32(_e884) * 0.125f);
    let _e5409 = (select(1f, _e5403, (_e5403 < 1f)) * 3f);
    let _e5413 = select(1f, _e5409, (_e5409 < 1f));
    let _e5415 = (_e5409 + -1f);
    let _e5419 = select(0f, _e5415, (_e5415 > 0f));
    let _e5423 = select(1f, _e5419, (_e5419 < 1f));
    let _e5425 = (_e5409 + -2f);
    let _e5429 = select(0f, _e5425, (_e5425 > 0f));
    let _e5433 = select(1f, _e5429, (_e5429 < 1f));
    fragment_out = vec4<f32>((((_e5391 + (_e5387 + (_e5383 + ((_e5306 * ((_e4635 + _e4663) + (_e4800 - _e5331))) + ((_e5311 * _e5331) + ((_e5316 * _e4629) + (_e5321 * _e4832))))))) + (_e5286 * mix(mix(_e4832, 1f, _e5349), 1f, _e5338))) + (_e5281 * mix(mix(mix(0f, 0f, _e5413), 1f, _e5423), 1f, _e5433))), (((_e5391 + (_e5387 + (_e5383 + ((_e5306 * ((_e4637 + _e4664) + (_e4801 - _e5327))) + ((_e5311 * _e5327) + ((_e5316 * _e4631) + (_e5321 * _e4846))))))) + (_e5286 * mix(mix(_e4846, 0f, _e5349), 0f, _e5338))) + (_e5281 * mix(mix(mix(0f, 1f, _e5413), 1f, _e5423), 0f, _e5433))), (((_e5391 + (_e5387 + (_e5383 + ((_e5306 * ((_e4639 + _e4665) + (_e4802 - _e5323))) + ((_e5311 * _e5323) + ((_e5316 * _e4633) + (_e5321 * _e4860))))))) + (_e5286 * mix(mix(_e4860, 0f, _e5349), 1f, _e5338))) + (_e5281 * mix(mix(mix(1f, 0f, _e5413), 0f, _e5423), 0f, _e5433))), bitcast<f32>(_e509));
    let _e5464 = fragment_out;
    return _e5464;
}
