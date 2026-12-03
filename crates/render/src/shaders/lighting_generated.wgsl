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
    var fragment_out: vec4<f32>;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var radiance_u002e_sroa_u002e_0_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_2_: f32;
    var layer_u002e_sroa_u002e_0_u002e_0_: u32;
    var v_u002e_sroa_u002e_0_u002e_0_: f32;
    var u_u002e_sroa_u002e_0_u002e_0_: f32;
    var layer_u002e_sroa_u002e_0_u002e_0_1: u32;
    var v_u002e_sroa_u002e_0_u002e_0_1: f32;
    var u_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_: f32;
    var face_u002e_sroa_u002e_0_u002e_0_: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var face_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var extinction_u002e_sroa_u002e_0_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_5_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_8_u002e_0_: f32;
    var emission_u002e_sroa_u002e_0_u002e_1_: f32;
    var emission_u002e_sroa_u002e_8_u002e_1_: f32;
    var emission_u002e_sroa_u002e_11_u002e_1_: f32;
    var ss_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var ss_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var ss_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var trans_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var trans_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var trans_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var _4_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var z_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_5_u002e_0_: f32;
    var _15_u002e_sroa_u002e_8_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_1_: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_1_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var x_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var y_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var spec_acc_u002e_sroa_u002e_0_u002e_2_: f32;
    var spec_acc_u002e_sroa_u002e_6_u002e_2_: f32;
    var spec_acc_u002e_sroa_u002e_9_u002e_2_: f32;
    var diff_acc_u002e_sroa_u002e_0_u002e_2_: f32;
    var diff_acc_u002e_sroa_u002e_6_u002e_2_: f32;
    var diff_acc_u002e_sroa_u002e_9_u002e_2_: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: u32;
    var diff_acc_u002e_sroa_u002e_9_: f32;
    var diff_acc_u002e_sroa_u002e_6_: f32;
    var diff_acc_u002e_sroa_u002e_0_: f32;
    var spec_acc_u002e_sroa_u002e_9_: f32;
    var spec_acc_u002e_sroa_u002e_6_: f32;
    var spec_acc_u002e_sroa_u002e_0_: f32;
    var lo_u002e_sroa_u002e_9_: f32;
    var lo_u002e_sroa_u002e_6_: f32;
    var lo_u002e_sroa_u002e_0_: f32;
    var lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var lo_u002e_sroa_u002e_9_u002e_1_: f32;
    var spec_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var spec_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var spec_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var diff_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var diff_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var diff_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var radiance_u002e_sroa_u002e_0_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_0_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_9_u002e_1_: f32;
    var out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_: f32;
    var out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_: f32;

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
    let _e143 = ((1f - abs(_e29.x)) - abs(_e29.y));
    let _e148 = select(0f, -(_e143), (_e143 < 0f));
    let _e152 = -(_e148);
    let _e158 = (_e29.x + select(_e152, _e148, !((_e29.x >= 0f))));
    let _e159 = (_e29.y + select(_e152, _e148, !((_e29.y >= 0f))));
    let _e163 = (1f / length(vec3<f32>(_e158, _e159, _e143)));
    let _e164 = (_e163 * _e158);
    let _e165 = (_e163 * _e159);
    let _e166 = (_e143 * _e163);
    let _e170 = uniform_struct_0_0_.f8_.x;
    let _e174 = uniform_struct_0_0_.f8_.y;
    let _e178 = uniform_struct_0_0_.f8_.z;
    let _e179 = (_e170 - _e129);
    let _e180 = (_e174 - _e130);
    let _e181 = (_e178 - _e131);
    let _e185 = (1f / length(vec3<f32>(_e179, _e180, _e181)));
    let _e186 = (_e179 * _e185);
    let _e187 = (_e180 * _e185);
    let _e188 = (_e181 * _e185);
    let _e191 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e186, _e187, _e188));
    let _e193 = (_e191 > 0.000001f);
    let _e195 = select(0.000001f, _e191, _e193);
    let _e197 = (_e137.x * 80u);
    let _e200 = storage_0_2_[_e197];
    let _e205 = storage_0_2_[(_e197 | 1u)];
    let _e210 = storage_0_2_[(_e197 | 2u)];
    let _e215 = storage_0_2_[(_e197 | 4u)];
    let _e220 = storage_0_2_[(_e197 | 5u)];
    let _e225 = storage_0_2_[(_e197 | 6u)];
    let _e230 = storage_0_2_[(_e197 | 8u)];
    let _e232 = (_e197 | 9u);
    let _e235 = storage_0_2_[_e232];
    let _e236 = bitcast<f32>(_e235);
    let _e237 = dpdx(_e164);
    let _e238 = dpdx(_e165);
    let _e239 = dpdx(_e166);
    let _e240 = dpdy(_e164);
    let _e241 = dpdy(_e165);
    let _e242 = dpdy(_e166);
    let _e253 = (((dot(vec3<f32>(_e237, _e238, _e239), vec3<f32>(_e237, _e238, _e239)) + dot(vec3<f32>(_e240, _e241, _e242), vec3<f32>(_e240, _e241, _e242))) * 0.15f) * 2f);
    let _e258 = (_e236 * _e236);
    let _e260 = ((_e258 * _e258) + select(0.2f, _e253, (_e253 < 0.2f)));
    let _e264 = select(_e260, 0f, (_e260 < 0f));
    let _e268 = select(_e264, 1f, (_e264 > 1f));
    let _e274 = sqrt(sqrt(select(0f, _e268, (_e268 > 0f))));
    let _e282 = storage_0_2_[(_e197 | 10u)];
    let _e287 = storage_0_2_[(_e197 | 11u)];
    let _e292 = storage_0_2_[(_e197 | 12u)];
    let _e297 = storage_0_2_[(_e197 | 13u)];
    let _e302 = storage_0_2_[(_e197 | 14u)];
    let _e307 = storage_0_2_[(_e197 + 16u)];
    let _e312 = storage_0_2_[(_e197 + 17u)];
    let _e327 = storage_0_2_[(_e197 + 20u)];
    let _e332 = storage_0_2_[(_e197 + 21u)];
    let _e337 = storage_0_2_[(_e197 + 22u)];
    let _e362 = storage_0_2_[(_e197 + 28u)];
    let _e367 = storage_0_2_[(_e197 + 29u)];
    let _e372 = storage_0_2_[(_e197 + 30u)];
    let _e377 = storage_0_2_[(_e197 + 31u)];
    let _e382 = storage_0_2_[(_e197 + 32u)];
    let _e387 = storage_0_2_[(_e197 + 33u)];
    let _e392 = storage_0_2_[(_e197 + 34u)];
    let _e397 = storage_0_2_[(_e197 + 36u)];
    let _e402 = storage_0_2_[(_e197 + 37u)];
    let _e407 = storage_0_2_[(_e197 + 40u)];
    let _e412 = storage_0_2_[(_e197 + 41u)];
    let _e417 = storage_0_2_[(_e197 + 44u)];
    let _e422 = storage_0_2_[(_e197 + 45u)];
    let _e427 = storage_0_2_[(_e197 + 46u)];
    let _e432 = storage_0_2_[(_e197 + 48u)];
    let _e437 = storage_0_2_[(_e197 + 49u)];
    let _e442 = storage_0_2_[(_e197 + 50u)];
    let _e447 = storage_0_2_[(_e197 + 51u)];
    let _e452 = storage_0_2_[(_e197 + 52u)];
    let _e457 = storage_0_2_[(_e197 + 53u)];
    let _e462 = storage_0_2_[(_e197 + 54u)];
    let _e467 = storage_0_2_[(_e197 + 56u)];
    let _e472 = storage_0_2_[(_e197 + 60u)];
    let _e477 = storage_0_2_[(_e197 + 61u)];
    let _e482 = storage_0_2_[(_e197 + 62u)];
    let _e487 = storage_0_2_[(_e197 + 64u)];
    let _e492 = storage_0_2_[(_e197 + 68u)];
    let _e497 = storage_0_2_[(_e197 + 69u)];
    let _e502 = storage_0_2_[(_e197 + 70u)];
    let _e507 = storage_0_2_[(_e197 + 72u)];
    let _e517 = storage_0_2_[(_e197 + 74u)];
    let _e540 = (cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(0f, 1f, 0f)).x + 0f);
    let _e542 = (cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(0f, 1f, 0f)).y + 0f);
    let _e544 = (cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
    let _e548 = (1f / length(vec3<f32>(_e540, _e542, _e544)));
    let _e549 = (_e540 * _e548);
    let _e550 = (_e542 * _e548);
    let _e551 = (_e544 * _e548);
    let _e567 = uniform_struct_0_0_.f0_.x;
    let _e571 = uniform_struct_0_0_.f1_.x;
    let _e575 = uniform_struct_0_0_.f2_.x;
    let _e579 = uniform_struct_0_0_.f3_.x;
    let _e589 = uniform_struct_0_0_.f0_.y;
    let _e593 = uniform_struct_0_0_.f1_.y;
    let _e597 = uniform_struct_0_0_.f2_.y;
    let _e601 = uniform_struct_0_0_.f3_.y;
    let _e611 = uniform_struct_0_0_.f0_.w;
    let _e615 = uniform_struct_0_0_.f1_.w;
    let _e619 = uniform_struct_0_0_.f2_.w;
    let _e623 = uniform_struct_0_0_.f3_.w;
    let _e629 = (_e623 + (((_e129 * _e611) + (_e130 * _e615)) + (_e131 * _e619)));
    let _e633 = select(0.5f, _e629, (_e629 > 0.5f));
    let _e674 = ((((min(u32(floor((((((_e601 + (((_e129 * _e589) + (_e130 * _e593)) + (_e131 * _e597))) / _e633) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e579 + (((_e129 * _e567) + (_e130 * _e571)) + (_e131 * _e575))) / _e633) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e633 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e677 = uniform_struct_0_19_.f2_;
    let _e680 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e21, 0f);
    let _e684 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e21, 0f);
    let _e688 = textureSampleLevel(tex_0_7_, sampler_0_9_, _e21, 0f);
    let _e691 = bitcast<f32>(_e482);
    let _e695 = (_e195 * _e195);
    let _e699 = max((1f - _e695), 0f);
    let _e701 = (sqrt(_e699) / _e691);
    let _e712 = ((_e691 + -1f) / (_e691 + 1f));
    let _e714 = (_e712 * _e712);
    let _e718 = (((bitcast<f32>(_e477) * 1000f) * (_e691 * 12.566371f)) * sqrt(max((1f - (_e701 * _e701)), 0f)));
    let _e729 = (_e714 * 2f);
    let _e735 = (1f - (_e714 * _e714));
    let _e747 = clamp(bitcast<f32>(_e472), 0f, 1f);
    let _e752 = ((_e747 * ((((_e729 * cos((_e718 / 650f))) / _e735) + 1f) + -1f)) + 1f);
    let _e757 = ((_e747 * ((((_e729 * cos((_e718 / 550f))) / _e735) + 1f) + -1f)) + 1f);
    let _e762 = ((_e747 * ((((_e729 * cos((_e718 / 450f))) / _e735) + 1f) + -1f)) + 1f);
    let _e763 = bitcast<f32>(_e432);
    let _e764 = bitcast<f32>(_e467);
    let _e765 = bitcast<f32>(_e210);
    let _e766 = bitcast<f32>(_e200);
    let _e767 = bitcast<f32>(_e230);
    let _e768 = bitcast<f32>(_e362);
    let _e773 = ((_e764 + -1f) / (_e764 + 1f));
    let _e776 = bitcast<f32>(_e215);
    let _e777 = bitcast<f32>(_e220);
    let _e778 = bitcast<f32>(_e225);
    let _e779 = (_e766 * _e776);
    let _e780 = (_e766 * _e777);
    let _e781 = (_e766 * _e778);
    let _e782 = bitcast<f32>(_e382);
    let _e783 = bitcast<f32>(_e387);
    let _e784 = bitcast<f32>(_e392);
    let _e787 = !((_e763 <= 0f));
    if _e787 {
        let _e793 = (1f - ((1f - (_e773 * _e773)) / (_e764 * _e764)));
        let _e795 = (1f - _e793);
        let _e796 = (_e781 * _e767);
        let _e809 = (_e780 * _e767);
        let _e822 = (_e779 * _e767);
        let _e836 = (_e763 * bitcast<f32>(_e447));
        _15_u002e_sroa_u002e_0_u002e_0_ = ((_e836 * ((_e795 / max((1f - ((_e822 + (((((_e776 - _e782) * _e768) + _e782) - _e822) * _e765)) * _e793)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_5_u002e_0_ = ((_e836 * ((_e795 / max((1f - ((_e809 + (((((_e777 - _e783) * _e768) + _e783) - _e809) * _e765)) * _e793)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_8_u002e_0_ = ((_e836 * ((_e795 / max((1f - ((_e796 + (((((_e778 - _e784) * _e768) + _e784) - _e796) * _e765)) * _e793)), 0.000001f)) + -1f)) + 1f);
    } else {
        _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e862 = _15_u002e_sroa_u002e_0_u002e_0_;
    let _e864 = _15_u002e_sroa_u002e_5_u002e_0_;
    let _e866 = _15_u002e_sroa_u002e_8_u002e_0_;
    let _e869 = uniform_struct_0_1_.f5_;
    let _e872 = uniform_struct_0_1_.f2_;
    let _e875 = storage_0_22_[_e674];
    let _e881 = storage_0_22_[(_e674 | 1u)];
    if (_e25.w < 0.001f) {
        discard;
    }
    let _e885 = ((_e881 * _e677) + _e872);
    if (_e885 == 0u) {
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
        let _e917 = bitcast<f32>(_e205);
        let _e918 = bitcast<f32>(_e282);
        let _e924 = ((_e918 + -1f) / (_e918 + 1f));
        let _e925 = (_e924 * _e924);
        let _e926 = bitcast<f32>(_e292);
        let _e927 = bitcast<f32>(_e297);
        let _e928 = bitcast<f32>(_e302);
        let _e929 = (_e274 * _e274);
        let _e931 = (1f - bitcast<f32>(_e287));
        let _e936 = (2f / ((_e931 * _e931) + 1f));
        let _e938 = select(_e274, _e917, (_e274 < _e917));
        let _e942 = (_e186 - (_e164 * _e195));
        let _e943 = (_e187 - (_e165 * _e195));
        let _e944 = (_e188 - (_e166 * _e195));
        let _e947 = (1f - _e765);
        let _e952 = max((_e938 * _e938), 0.000001f);
        let _e953 = (_e952 * _e952);
        let _e971 = bitcast<f32>(_e437);
        let _e972 = (_e773 * _e773);
        let _e975 = (_e971 * _e971);
        let _e977 = (1f - bitcast<f32>(_e442));
        let _e982 = (2f / ((_e977 * _e977) + 1f));
        let _e986 = bitcast<f32>(_e407);
        let _e990 = bitcast<f32>(_e412);
        let _e991 = (_e990 * _e990);
        let _e1001 = bitcast<f32>(_e307);
        let _e1002 = bitcast<f32>(_e312);
        let _e1023 = select(0.999999f, (1f - _e191), _e193);
        let _e1034 = bitcast<f32>(_e367);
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
            let _e1073 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1075 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1077 = diff_acc_u002e_sroa_u002e_9_;
            let _e1079 = diff_acc_u002e_sroa_u002e_6_;
            let _e1081 = diff_acc_u002e_sroa_u002e_0_;
            let _e1083 = spec_acc_u002e_sroa_u002e_9_;
            let _e1085 = spec_acc_u002e_sroa_u002e_6_;
            let _e1087 = spec_acc_u002e_sroa_u002e_0_;
            let _e1089 = lo_u002e_sroa_u002e_9_;
            let _e1091 = lo_u002e_sroa_u002e_6_;
            let _e1093 = lo_u002e_sroa_u002e_0_;
            if (_e1075 < _e872) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1075;
            } else {
                let _e1099 = storage_0_21_[(((_e875 * _e677) - _e872) + _e1075)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1099;
            }
            let _e1102 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1104 = (_e1102 * 36u);
            let _e1107 = storage_0_20_[_e1104];
            let _e1108 = bitcast<f32>(_e1107);
            let _e1110 = (_e1104 + 8u);
            let _e1113 = storage_0_20_[_e1110];
            let _e1115 = (_e1104 + 9u);
            let _e1118 = storage_0_20_[_e1115];
            let _e1120 = (_e1104 + 10u);
            let _e1123 = storage_0_20_[_e1120];
            let _e1131 = length(vec3<f32>((bitcast<f32>(_e1113) - _e129), (bitcast<f32>(_e1118) - _e130), (bitcast<f32>(_e1123) - _e131)));
            let _e1133 = (_e1108 < 0.5f);
            let _e1136 = select(1f, 0f, _e1133);
            let _e1138 = (_e1104 + 16u);
            let _e1141 = storage_0_20_[_e1138];
            let _e1142 = bitcast<f32>(_e1141);
            let _e1154 = storage_0_20_[(_e1104 + 12u)];
            let _e1159 = storage_0_20_[(_e1104 + 13u)];
            let _e1164 = storage_0_20_[(_e1104 + 14u)];
            let _e1169 = storage_0_20_[(_e1104 + 15u)];
            let _e1170 = bitcast<f32>(_e1169);
            let _e1173 = storage_0_20_[_e1110];
            let _e1176 = storage_0_20_[_e1115];
            let _e1179 = storage_0_20_[_e1120];
            let _e1181 = (_e129 - bitcast<f32>(_e1173));
            let _e1183 = (_e130 - bitcast<f32>(_e1176));
            let _e1185 = (_e131 - bitcast<f32>(_e1179));
            let _e1189 = (1f / length(vec3<f32>(_e1181, _e1183, _e1185)));
            let _e1194 = (_e1104 + 4u);
            let _e1197 = storage_0_20_[_e1194];
            let _e1199 = (_e1104 + 5u);
            let _e1202 = storage_0_20_[_e1199];
            let _e1204 = (_e1104 + 6u);
            let _e1207 = storage_0_20_[_e1204];
            let _e1208 = bitcast<f32>(_e1197);
            let _e1209 = bitcast<f32>(_e1202);
            let _e1210 = bitcast<f32>(_e1207);
            let _e1214 = (1f / length(vec3<f32>(_e1208, _e1209, _e1210)));
            let _e1225 = storage_0_20_[(_e1104 + 18u)];
            let _e1231 = storage_0_20_[(_e1104 + 17u)];
            let _e1238 = select(1f, 0f, (_e1108 < 1.5f));
            let _e1240 = mix(1f, smoothstep(bitcast<f32>(_e1225), bitcast<f32>(_e1231), dot(vec3<f32>((_e1214 * _e1208), (_e1214 * _e1209), (_e1214 * _e1210)), vec3<f32>((_e1181 * _e1189), (_e1183 * _e1189), (_e1185 * _e1189)))), _e1238);
            let _e1241 = (_e1131 * _e1131);
            let _e1256 = (mix(1f, (1f - smoothstep((_e1142 * 0.99f), _e1142, _e1131)), _e1136) * mix(1f, (1f / select(_e1241, 0.000001f, (_e1241 < 0.000001f))), _e1136));
            let _e1260 = (_e1240 * ((bitcast<f32>(_e1154) * _e1170) * _e1256));
            let _e1261 = (_e1240 * ((bitcast<f32>(_e1159) * _e1170) * _e1256));
            let _e1262 = (_e1240 * ((bitcast<f32>(_e1164) * _e1170) * _e1256));
            let _e1266 = select((1f - _e1238), 0f, _e1133);
            if (((1f - _e1136) * select(1f, 0f, (_e1142 < 0.5f))) > 0.5f) {
                let _e1281 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1286 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1291 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1294 = dot(vec3<f32>((_e129 - _e170), (_e130 - _e174), (_e131 - _e178)), vec3<f32>(_e1281, _e1286, _e1291));
                let _e1299 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1304 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1309 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1314 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1318 = uniform_struct_0_1_.f6_.f3_;
                let _e1322 = select(1f, 0f, (_e1294 < _e1304));
                let _e1326 = select(1f, 0f, (_e1294 < _e1309));
                let _e1330 = select(1f, 0f, (_e1294 < _e1314));
                let _e1333 = u32(((_e1322 + _e1326) + _e1330));
                let _e1336 = mix(mix(mix(_e1304, _e1309, _e1322), _e1314, _e1326), _e1318, _e1330);
                let _e1346 = uniform_struct_0_1_.f6_.f0_[_e1333].f0_.x;
                let _e1353 = uniform_struct_0_1_.f6_.f0_[_e1333].f1_.x;
                let _e1360 = uniform_struct_0_1_.f6_.f0_[_e1333].f2_.x;
                let _e1367 = uniform_struct_0_1_.f6_.f0_[_e1333].f3_.x;
                let _e1380 = uniform_struct_0_1_.f6_.f0_[_e1333].f0_.y;
                let _e1387 = uniform_struct_0_1_.f6_.f0_[_e1333].f1_.y;
                let _e1394 = uniform_struct_0_1_.f6_.f0_[_e1333].f2_.y;
                let _e1401 = uniform_struct_0_1_.f6_.f0_[_e1333].f3_.y;
                let _e1414 = uniform_struct_0_1_.f6_.f0_[_e1333].f0_.z;
                let _e1421 = uniform_struct_0_1_.f6_.f0_[_e1333].f1_.z;
                let _e1428 = uniform_struct_0_1_.f6_.f0_[_e1333].f2_.z;
                let _e1435 = uniform_struct_0_1_.f6_.f0_[_e1333].f3_.z;
                let _e1448 = uniform_struct_0_1_.f6_.f0_[_e1333].f0_.w;
                let _e1455 = uniform_struct_0_1_.f6_.f0_[_e1333].f1_.w;
                let _e1462 = uniform_struct_0_1_.f6_.f0_[_e1333].f2_.w;
                let _e1469 = uniform_struct_0_1_.f6_.f0_[_e1333].f3_.w;
                let _e1475 = (_e1469 + (((_e129 * _e1448) + (_e130 * _e1455)) + (_e131 * _e1462)));
                let _e1492 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1367 + (((_e129 * _e1346) + (_e130 * _e1353)) + (_e131 * _e1360))) / _e1475) * 0.5f) + 0.5f), (0.5f - (((_e1401 + (((_e129 * _e1380) + (_e130 * _e1387)) + (_e131 * _e1394))) / _e1475) * 0.5f))), _e1333, (((_e1435 + (((_e129 * _e1414) + (_e130 * _e1421)) + (_e131 * _e1428))) / _e1475) + -0.001f));
                if (_e1333 < 3u) {
                    let _e1497 = ((_e1336 - mix(mix(mix(_e1299, _e1304, _e1322), _e1309, _e1326), _e1314, _e1330)) * 0.08f);
                    let _e1503 = ((_e1336 - _e1294) / select(_e1497, 0.000001f, (_e1497 < 0.000001f)));
                    let _e1507 = select(_e1503, 0f, (_e1503 < 0f));
                    let _e1513 = (_e1333 + 1u);
                    let _e1520 = uniform_struct_0_1_.f6_.f0_[_e1513].f0_.x;
                    let _e1527 = uniform_struct_0_1_.f6_.f0_[_e1513].f1_.x;
                    let _e1534 = uniform_struct_0_1_.f6_.f0_[_e1513].f2_.x;
                    let _e1541 = uniform_struct_0_1_.f6_.f0_[_e1513].f3_.x;
                    let _e1554 = uniform_struct_0_1_.f6_.f0_[_e1513].f0_.y;
                    let _e1561 = uniform_struct_0_1_.f6_.f0_[_e1513].f1_.y;
                    let _e1568 = uniform_struct_0_1_.f6_.f0_[_e1513].f2_.y;
                    let _e1575 = uniform_struct_0_1_.f6_.f0_[_e1513].f3_.y;
                    let _e1588 = uniform_struct_0_1_.f6_.f0_[_e1513].f0_.z;
                    let _e1595 = uniform_struct_0_1_.f6_.f0_[_e1513].f1_.z;
                    let _e1602 = uniform_struct_0_1_.f6_.f0_[_e1513].f2_.z;
                    let _e1609 = uniform_struct_0_1_.f6_.f0_[_e1513].f3_.z;
                    let _e1622 = uniform_struct_0_1_.f6_.f0_[_e1513].f0_.w;
                    let _e1629 = uniform_struct_0_1_.f6_.f0_[_e1513].f1_.w;
                    let _e1636 = uniform_struct_0_1_.f6_.f0_[_e1513].f2_.w;
                    let _e1643 = uniform_struct_0_1_.f6_.f0_[_e1513].f3_.w;
                    let _e1649 = (_e1643 + (((_e129 * _e1622) + (_e130 * _e1629)) + (_e131 * _e1636)));
                    let _e1666 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1541 + (((_e129 * _e1520) + (_e130 * _e1527)) + (_e131 * _e1534))) / _e1649) * 0.5f) + 0.5f), (0.5f - (((_e1575 + (((_e129 * _e1554) + (_e130 * _e1561)) + (_e131 * _e1568))) / _e1649) * 0.5f))), _e1513, (((_e1609 + (((_e129 * _e1588) + (_e130 * _e1595)) + (_e131 * _e1602))) / _e1649) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1666, _e1492, select(_e1507, 1f, (_e1507 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1492;
                }
                let _e1671 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1260 * _e1671);
                radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1261 * _e1671);
                radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1262 * _e1671);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1260;
                radiance_u002e_sroa_u002e_12_u002e_0_ = _e1261;
                radiance_u002e_sroa_u002e_20_u002e_0_ = _e1262;
            }
            let _e1682 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1684 = radiance_u002e_sroa_u002e_12_u002e_0_;
            let _e1686 = radiance_u002e_sroa_u002e_20_u002e_0_;
            let _e1688 = (_e1104 + 19u);
            let _e1691 = storage_0_20_[_e1688];
            if !((bitcast<f32>(_e1691) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1682;
                radiance_u002e_sroa_u002e_12_u002e_2_ = _e1684;
                radiance_u002e_sroa_u002e_20_u002e_2_ = _e1686;
            } else {
                if !((_e1266 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1682;
                    radiance_u002e_sroa_u002e_12_u002e_1_ = _e1684;
                    radiance_u002e_sroa_u002e_20_u002e_1_ = _e1686;
                } else {
                    let _e1709 = storage_0_20_[(_e1104 + 20u)];
                    let _e1715 = storage_0_20_[(_e1104 + 24u)];
                    let _e1721 = storage_0_20_[(_e1104 + 28u)];
                    let _e1727 = storage_0_20_[(_e1104 + 32u)];
                    let _e1739 = storage_0_20_[(_e1104 + 21u)];
                    let _e1745 = storage_0_20_[(_e1104 + 25u)];
                    let _e1751 = storage_0_20_[(_e1104 + 29u)];
                    let _e1757 = storage_0_20_[(_e1104 + 33u)];
                    let _e1769 = storage_0_20_[(_e1104 + 22u)];
                    let _e1775 = storage_0_20_[(_e1104 + 26u)];
                    let _e1781 = storage_0_20_[(_e1104 + 30u)];
                    let _e1787 = storage_0_20_[(_e1104 + 34u)];
                    let _e1799 = storage_0_20_[(_e1104 + 23u)];
                    let _e1805 = storage_0_20_[(_e1104 + 27u)];
                    let _e1811 = storage_0_20_[(_e1104 + 31u)];
                    let _e1817 = storage_0_20_[(_e1104 + 35u)];
                    let _e1824 = ((((_e129 * bitcast<f32>(_e1799)) + (_e130 * bitcast<f32>(_e1805))) + (_e131 * bitcast<f32>(_e1811))) + bitcast<f32>(_e1817));
                    let _e1829 = (((((((_e129 * bitcast<f32>(_e1709)) + (_e130 * bitcast<f32>(_e1715))) + (_e131 * bitcast<f32>(_e1721))) + bitcast<f32>(_e1727)) / _e1824) * 0.5f) + 0.5f);
                    let _e1834 = (0.5f - ((((((_e129 * bitcast<f32>(_e1739)) + (_e130 * bitcast<f32>(_e1745))) + (_e131 * bitcast<f32>(_e1751))) + bitcast<f32>(_e1757)) / _e1824) * 0.5f));
                    let _e1839 = storage_0_20_[(_e1104 | 3u)];
                    let _e1840 = bitcast<f32>(_e1839);
                    let _e1843 = storage_0_20_[_e1688];
                    if (_e1840 > 0f) {
                        let _e1852 = storage_0_20_[(_e1104 | 1u)];
                        let _e1858 = storage_0_20_[(_e1104 | 2u)];
                        let _e1862 = storage_0_20_[_e1688];
                        let _e1867 = (((bitcast<f32>(_e1862) - _e1840) * 0.25f) / _e1840);
                        let _e1869 = (1f - _e1867);
                        let _e1871 = select(_e1829, _e1867, (_e1829 < _e1867));
                        let _e1875 = select(_e1834, _e1867, (_e1834 < _e1867));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1875, _e1869, (_e1875 > _e1869)) * _e1840) + bitcast<f32>(_e1858));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1871, _e1869, (_e1871 > _e1869)) * _e1840) + bitcast<f32>(_e1852));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1843));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1834;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1829;
                    }
                    let _e1890 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1892 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1894 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1901 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e1894, _e1892), _e1890, ((((((_e129 * bitcast<f32>(_e1769)) + (_e130 * bitcast<f32>(_e1775))) + (_e131 * bitcast<f32>(_e1781))) + bitcast<f32>(_e1787)) / _e1824) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1682 * _e1901);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1684 * _e1901);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1686 * _e1901);
                }
                let _e1909 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1911 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e1913 = radiance_u002e_sroa_u002e_20_u002e_1_;
                if (_e1266 > 0.5f) {
                    let _e1918 = storage_0_20_[_e1110];
                    let _e1921 = storage_0_20_[_e1115];
                    let _e1924 = storage_0_20_[_e1120];
                    let _e1926 = (_e129 - bitcast<f32>(_e1918));
                    let _e1928 = (_e130 - bitcast<f32>(_e1921));
                    let _e1930 = (_e131 - bitcast<f32>(_e1924));
                    let _e1931 = abs(_e1926);
                    let _e1932 = abs(_e1928);
                    let _e1934 = select(_e1931, _e1932, (_e1932 > _e1931));
                    let _e1935 = abs(_e1930);
                    let _e1940 = storage_0_20_[_e1138];
                    let _e1946 = select(bitcast<f32>(_e1940), 1f, (bitcast<f32>(_e1940) < 1f));
                    let _e1948 = (_e1946 + -0.1f);
                    let _e1956 = (((_e1946 / _e1948) - ((_e1946 * 0.1f) / (select(_e1934, _e1935, (_e1935 > _e1934)) * _e1948))) + -0.001f);
                    let _e1961 = storage_0_20_[(_e1104 | 3u)];
                    let _e1962 = bitcast<f32>(_e1961);
                    if (_e1962 > 0f) {
                        let _e1965 = abs(_e1926);
                        let _e1966 = abs(_e1928);
                        let _e1967 = abs(_e1930);
                        let _e1969 = select(_e1966, _e1967, (_e1967 > _e1966));
                        let _e1971 = select(_e1965, _e1969, (_e1969 > _e1965));
                        let _e1972 = -(_e1930);
                        let _e1973 = -(_e1928);
                        if ((_e1965 >= _e1966) & (_e1965 >= _e1967)) {
                            if (_e1926 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1973;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1930;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1973;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1972;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e1966 >= _e1967)) {
                                if (_e1930 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1973;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1926);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1973;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1926;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1928 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1972;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1926;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1930;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1926;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2011 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2013 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2015 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2020 = (((_e2013 / _e1971) * 0.5f) + 0.5f);
                        let _e2025 = (((_e2011 / _e1971) * 0.5f) + 0.5f);
                        let _e2030 = storage_0_20_[(_e1104 | 1u)];
                        let _e2036 = storage_0_20_[(_e1104 | 2u)];
                        let _e2040 = storage_0_20_[_e1688];
                        let _e2041 = bitcast<f32>(_e2040);
                        let _e2045 = (((_e2041 - _e1962) * 0.25f) / _e1962);
                        let _e2047 = (1f - _e2045);
                        let _e2049 = select(_e2020, _e2045, (_e2020 < _e2045));
                        let _e2053 = select(_e2025, _e2045, (_e2025 < _e2045));
                        let _e2066 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2015 * _e2041) + bitcast<f32>(_e2030)) + (select(_e2049, _e2047, (_e2049 > _e2047)) * _e1962)), ((select(_e2053, _e2047, (_e2053 > _e2047)) * _e1962) + bitcast<f32>(_e2036))), 0u, _e1956);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2066;
                    } else {
                        let _e2070 = storage_0_20_[_e1688];
                        let _e2076 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e1926, _e1928, _e1930), u32(bitcast<f32>(_e2070)), _e1956);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2076;
                    }
                    let _e2079 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1909 * _e2079);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e1911 * _e2079);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e1913 * _e2079);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1909;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1911;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1913;
                }
            }
            let _e2090 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2092 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e2094 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e869 == 6u) {
                let _e2097 = storage_0_20_[_e1104];
                let _e2098 = bitcast<f32>(_e2097);
                let _e2101 = storage_0_20_[_e1138];
                let _e2105 = storage_0_20_[_e1688];
                let _e2110 = select(1f, 0f, (_e2098 < 0.5f));
                if (((1f - _e2110) * select(1f, 0f, (bitcast<f32>(_e2101) < 0.5f))) > 0.5f) {
                    let _e2127 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2132 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2137 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2140 = dot(vec3<f32>((_e129 - _e170), (_e130 - _e174), (_e131 - _e178)), vec3<f32>(_e2127, _e2132, _e2137));
                    let _e2145 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2150 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2155 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2160 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2164 = uniform_struct_0_1_.f6_.f3_;
                    let _e2168 = select(1f, 0f, (_e2140 < _e2150));
                    let _e2172 = select(1f, 0f, (_e2140 < _e2155));
                    let _e2176 = select(1f, 0f, (_e2140 < _e2160));
                    let _e2179 = u32(((_e2168 + _e2172) + _e2176));
                    let _e2182 = mix(mix(mix(_e2150, _e2155, _e2168), _e2160, _e2172), _e2164, _e2176);
                    let _e2192 = uniform_struct_0_1_.f6_.f0_[_e2179].f0_.x;
                    let _e2199 = uniform_struct_0_1_.f6_.f0_[_e2179].f1_.x;
                    let _e2206 = uniform_struct_0_1_.f6_.f0_[_e2179].f2_.x;
                    let _e2213 = uniform_struct_0_1_.f6_.f0_[_e2179].f3_.x;
                    let _e2226 = uniform_struct_0_1_.f6_.f0_[_e2179].f0_.y;
                    let _e2233 = uniform_struct_0_1_.f6_.f0_[_e2179].f1_.y;
                    let _e2240 = uniform_struct_0_1_.f6_.f0_[_e2179].f2_.y;
                    let _e2247 = uniform_struct_0_1_.f6_.f0_[_e2179].f3_.y;
                    let _e2260 = uniform_struct_0_1_.f6_.f0_[_e2179].f0_.z;
                    let _e2267 = uniform_struct_0_1_.f6_.f0_[_e2179].f1_.z;
                    let _e2274 = uniform_struct_0_1_.f6_.f0_[_e2179].f2_.z;
                    let _e2281 = uniform_struct_0_1_.f6_.f0_[_e2179].f3_.z;
                    let _e2294 = uniform_struct_0_1_.f6_.f0_[_e2179].f0_.w;
                    let _e2301 = uniform_struct_0_1_.f6_.f0_[_e2179].f1_.w;
                    let _e2308 = uniform_struct_0_1_.f6_.f0_[_e2179].f2_.w;
                    let _e2315 = uniform_struct_0_1_.f6_.f0_[_e2179].f3_.w;
                    let _e2321 = (_e2315 + (((_e129 * _e2294) + (_e130 * _e2301)) + (_e131 * _e2308)));
                    let _e2338 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2213 + (((_e129 * _e2192) + (_e130 * _e2199)) + (_e131 * _e2206))) / _e2321) * 0.5f) + 0.5f), (0.5f - (((_e2247 + (((_e129 * _e2226) + (_e130 * _e2233)) + (_e131 * _e2240))) / _e2321) * 0.5f))), _e2179, (((_e2281 + (((_e129 * _e2260) + (_e130 * _e2267)) + (_e131 * _e2274))) / _e2321) + -0.001f));
                    if (_e2179 < 3u) {
                        let _e2343 = ((_e2182 - mix(mix(mix(_e2145, _e2150, _e2168), _e2155, _e2172), _e2160, _e2176)) * 0.08f);
                        let _e2349 = ((_e2182 - _e2140) / select(_e2343, 0.000001f, (_e2343 < 0.000001f)));
                        let _e2353 = select(_e2349, 0f, (_e2349 < 0f));
                        let _e2359 = (_e2179 + 1u);
                        let _e2366 = uniform_struct_0_1_.f6_.f0_[_e2359].f0_.x;
                        let _e2373 = uniform_struct_0_1_.f6_.f0_[_e2359].f1_.x;
                        let _e2380 = uniform_struct_0_1_.f6_.f0_[_e2359].f2_.x;
                        let _e2387 = uniform_struct_0_1_.f6_.f0_[_e2359].f3_.x;
                        let _e2400 = uniform_struct_0_1_.f6_.f0_[_e2359].f0_.y;
                        let _e2407 = uniform_struct_0_1_.f6_.f0_[_e2359].f1_.y;
                        let _e2414 = uniform_struct_0_1_.f6_.f0_[_e2359].f2_.y;
                        let _e2421 = uniform_struct_0_1_.f6_.f0_[_e2359].f3_.y;
                        let _e2434 = uniform_struct_0_1_.f6_.f0_[_e2359].f0_.z;
                        let _e2441 = uniform_struct_0_1_.f6_.f0_[_e2359].f1_.z;
                        let _e2448 = uniform_struct_0_1_.f6_.f0_[_e2359].f2_.z;
                        let _e2455 = uniform_struct_0_1_.f6_.f0_[_e2359].f3_.z;
                        let _e2468 = uniform_struct_0_1_.f6_.f0_[_e2359].f0_.w;
                        let _e2475 = uniform_struct_0_1_.f6_.f0_[_e2359].f1_.w;
                        let _e2482 = uniform_struct_0_1_.f6_.f0_[_e2359].f2_.w;
                        let _e2489 = uniform_struct_0_1_.f6_.f0_[_e2359].f3_.w;
                        let _e2495 = (_e2489 + (((_e129 * _e2468) + (_e130 * _e2475)) + (_e131 * _e2482)));
                        let _e2512 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2387 + (((_e129 * _e2366) + (_e130 * _e2373)) + (_e131 * _e2380))) / _e2495) * 0.5f) + 0.5f), (0.5f - (((_e2421 + (((_e129 * _e2400) + (_e130 * _e2407)) + (_e131 * _e2414))) / _e2495) * 0.5f))), _e2359, (((_e2455 + (((_e129 * _e2434) + (_e130 * _e2441)) + (_e131 * _e2448))) / _e2495) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2512, _e2338, select(_e2353, 1f, (_e2353 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e2338;
                    }
                } else {
                    if (bitcast<f32>(_e2105) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                    } else {
                        if ((_e2098 < 1.5f) & (_e2110 > 0.5f)) {
                            let _e2526 = storage_0_20_[_e1110];
                            let _e2529 = storage_0_20_[_e1115];
                            let _e2532 = storage_0_20_[_e1120];
                            let _e2534 = (_e129 - bitcast<f32>(_e2526));
                            let _e2536 = (_e130 - bitcast<f32>(_e2529));
                            let _e2538 = (_e131 - bitcast<f32>(_e2532));
                            let _e2539 = abs(_e2534);
                            let _e2540 = abs(_e2536);
                            let _e2542 = select(_e2539, _e2540, (_e2540 > _e2539));
                            let _e2543 = abs(_e2538);
                            let _e2548 = storage_0_20_[_e1138];
                            let _e2554 = select(bitcast<f32>(_e2548), 1f, (bitcast<f32>(_e2548) < 1f));
                            let _e2556 = (_e2554 + -0.1f);
                            let _e2564 = (((_e2554 / _e2556) - ((_e2554 * 0.1f) / (select(_e2542, _e2543, (_e2543 > _e2542)) * _e2556))) + -0.001f);
                            let _e2569 = storage_0_20_[(_e1104 | 3u)];
                            let _e2570 = bitcast<f32>(_e2569);
                            if (_e2570 > 0f) {
                                let _e2573 = abs(_e2534);
                                let _e2574 = abs(_e2536);
                                let _e2575 = abs(_e2538);
                                let _e2577 = select(_e2574, _e2575, (_e2575 > _e2574));
                                let _e2579 = select(_e2573, _e2577, (_e2577 > _e2573));
                                let _e2580 = -(_e2538);
                                let _e2581 = -(_e2536);
                                if ((_e2573 >= _e2574) & (_e2573 >= _e2575)) {
                                    if (_e2534 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2581;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2538;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2581;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2580;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2574 >= _e2575)) {
                                        if (_e2538 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2581;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2534);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2581;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2534;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2536 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2580;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2534;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2538;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2534;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2619 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2621 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2623 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2628 = (((_e2621 / _e2579) * 0.5f) + 0.5f);
                                let _e2633 = (((_e2619 / _e2579) * 0.5f) + 0.5f);
                                let _e2638 = storage_0_20_[(_e1104 | 1u)];
                                let _e2644 = storage_0_20_[(_e1104 | 2u)];
                                let _e2648 = storage_0_20_[_e1688];
                                let _e2649 = bitcast<f32>(_e2648);
                                let _e2653 = (((_e2649 - _e2570) * 0.25f) / _e2570);
                                let _e2655 = (1f - _e2653);
                                let _e2657 = select(_e2628, _e2653, (_e2628 < _e2653));
                                let _e2661 = select(_e2633, _e2653, (_e2633 < _e2653));
                                let _e2674 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2623 * _e2649) + bitcast<f32>(_e2638)) + (select(_e2657, _e2655, (_e2657 > _e2655)) * _e2570)), ((select(_e2661, _e2655, (_e2661 > _e2655)) * _e2570) + bitcast<f32>(_e2644))), 0u, _e2564);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2674;
                            } else {
                                let _e2678 = storage_0_20_[_e1688];
                                let _e2684 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2534, _e2536, _e2538), u32(bitcast<f32>(_e2678)), _e2564);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2684;
                            }
                        } else {
                            let _e2690 = storage_0_20_[(_e1104 + 20u)];
                            let _e2696 = storage_0_20_[(_e1104 + 24u)];
                            let _e2702 = storage_0_20_[(_e1104 + 28u)];
                            let _e2708 = storage_0_20_[(_e1104 + 32u)];
                            let _e2720 = storage_0_20_[(_e1104 + 21u)];
                            let _e2726 = storage_0_20_[(_e1104 + 25u)];
                            let _e2732 = storage_0_20_[(_e1104 + 29u)];
                            let _e2738 = storage_0_20_[(_e1104 + 33u)];
                            let _e2750 = storage_0_20_[(_e1104 + 22u)];
                            let _e2756 = storage_0_20_[(_e1104 + 26u)];
                            let _e2762 = storage_0_20_[(_e1104 + 30u)];
                            let _e2768 = storage_0_20_[(_e1104 + 34u)];
                            let _e2780 = storage_0_20_[(_e1104 + 23u)];
                            let _e2786 = storage_0_20_[(_e1104 + 27u)];
                            let _e2792 = storage_0_20_[(_e1104 + 31u)];
                            let _e2798 = storage_0_20_[(_e1104 + 35u)];
                            let _e2805 = ((((_e129 * bitcast<f32>(_e2780)) + (_e130 * bitcast<f32>(_e2786))) + (_e131 * bitcast<f32>(_e2792))) + bitcast<f32>(_e2798));
                            let _e2810 = (((((((_e129 * bitcast<f32>(_e2690)) + (_e130 * bitcast<f32>(_e2696))) + (_e131 * bitcast<f32>(_e2702))) + bitcast<f32>(_e2708)) / _e2805) * 0.5f) + 0.5f);
                            let _e2815 = (0.5f - ((((((_e129 * bitcast<f32>(_e2720)) + (_e130 * bitcast<f32>(_e2726))) + (_e131 * bitcast<f32>(_e2732))) + bitcast<f32>(_e2738)) / _e2805) * 0.5f));
                            let _e2820 = storage_0_20_[(_e1104 | 3u)];
                            let _e2821 = bitcast<f32>(_e2820);
                            let _e2824 = storage_0_20_[_e1688];
                            if (_e2821 > 0f) {
                                let _e2833 = storage_0_20_[(_e1104 | 1u)];
                                let _e2839 = storage_0_20_[(_e1104 | 2u)];
                                let _e2843 = storage_0_20_[_e1688];
                                let _e2848 = (((bitcast<f32>(_e2843) - _e2821) * 0.25f) / _e2821);
                                let _e2850 = (1f - _e2848);
                                let _e2852 = select(_e2810, _e2848, (_e2810 < _e2848));
                                let _e2856 = select(_e2815, _e2848, (_e2815 < _e2848));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2856, _e2850, (_e2856 > _e2850)) * _e2821) + bitcast<f32>(_e2839));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2852, _e2850, (_e2852 > _e2850)) * _e2821) + bitcast<f32>(_e2833));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2824));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e2815;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e2810;
                            }
                            let _e2871 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2873 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2875 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2882 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2875, _e2873), _e2871, ((((((_e129 * bitcast<f32>(_e2750)) + (_e130 * bitcast<f32>(_e2756))) + (_e131 * bitcast<f32>(_e2762))) + bitcast<f32>(_e2768)) / _e2805) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2882;
                        }
                    }
                }
                let _e2885 = _0_u002e_sroa_u002e_0_u002e_0_1;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2885, _e1073, (_e1073 < _e2885));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1073;
            }
            let _e2891 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2891;
            let _e2895 = storage_0_20_[_e1110];
            let _e2898 = storage_0_20_[_e1115];
            let _e2901 = storage_0_20_[_e1120];
            let _e2903 = (bitcast<f32>(_e2895) - _e129);
            let _e2905 = (bitcast<f32>(_e2898) - _e130);
            let _e2907 = (bitcast<f32>(_e2901) - _e131);
            let _e2910 = storage_0_20_[_e1104];
            let _e2916 = select(1f, 0f, (bitcast<f32>(_e2910) < 0.5f));
            let _e2919 = storage_0_20_[_e1194];
            let _e2922 = storage_0_20_[_e1199];
            let _e2925 = storage_0_20_[_e1204];
            let _e2926 = bitcast<f32>(_e2919);
            let _e2927 = bitcast<f32>(_e2922);
            let _e2928 = bitcast<f32>(_e2925);
            let _e2932 = (1f / length(vec3<f32>(_e2926, _e2927, _e2928)));
            let _e2939 = (1f / length(vec3<f32>(_e2903, _e2905, _e2907)));
            let _e2943 = mix((_e2932 * _e2926), (_e2903 * _e2939), _e2916);
            let _e2944 = mix((_e2932 * _e2927), (_e2905 * _e2939), _e2916);
            let _e2945 = mix((_e2932 * _e2928), (_e2907 * _e2939), _e2916);
            let _e2949 = (1f / length(vec3<f32>(_e2943, _e2944, _e2945)));
            let _e2950 = (_e2943 * _e2949);
            let _e2951 = (_e2944 * _e2949);
            let _e2952 = (_e2945 * _e2949);
            let _e2957 = ((_e186 + _e2950) + 0f);
            let _e2959 = ((_e187 + _e2951) + 0f);
            let _e2961 = ((_e188 + _e2952) + 0.000001f);
            let _e2965 = (1f / length(vec3<f32>(_e2957, _e2959, _e2961)));
            let _e2966 = (_e2965 * _e2957);
            let _e2967 = (_e2965 * _e2959);
            let _e2968 = (_e2965 * _e2961);
            let _e2971 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2950, _e2951, _e2952));
            let _e2975 = select(_e2971, 0.000001f, (_e2971 < 0.000001f));
            if (_e2975 > 0.000001f) {
                let _e2980 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2966, _e2967, _e2968));
                let _e2984 = select(_e2980, 0.000001f, (_e2980 < 0.000001f));
                let _e2987 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e2966, _e2967, _e2968));
                let _e2991 = select(_e2987, 0.000001f, (_e2987 < 0.000001f));
                let _e2992 = mix(_e925, _e779, _e765);
                let _e2993 = mix(_e925, _e780, _e765);
                let _e2994 = mix(_e925, _e781, _e765);
                let _e2998 = pow(abs(0.85714287f), 5f);
                let _e3002 = select(_e2998, -(_e2998), (0.85714287f < 0f));
                let _e3004 = (1f - _e2992);
                let _e3006 = (_e2992 + (_e3004 * _e3002));
                let _e3008 = (1f - _e2993);
                let _e3010 = (_e2993 + (_e3008 * _e3002));
                let _e3012 = (1f - _e2994);
                let _e3014 = (_e2994 + (_e3012 * _e3002));
                let _e3019 = (1f - _e2991);
                let _e3030 = ((_e2991 * pow(abs(_e3019), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3033 = pow(abs(_e3019), 5f);
                let _e3037 = select(_e3033, -(_e3033), (_e3019 < 0f));
                let _e3059 = mix(_e925, _e779, _e765);
                let _e3060 = mix(_e925, _e780, _e765);
                let _e3061 = mix(_e925, _e781, _e765);
                let _e3065 = pow(abs(0.85714287f), 5f);
                let _e3069 = select(_e3065, -(_e3065), (0.85714287f < 0f));
                let _e3071 = (1f - _e3059);
                let _e3073 = (_e3059 + (_e3071 * _e3069));
                let _e3075 = (1f - _e3060);
                let _e3077 = (_e3060 + (_e3075 * _e3069));
                let _e3079 = (1f - _e3061);
                let _e3081 = (_e3061 + (_e3079 * _e3069));
                let _e3095 = ((_e2991 * pow(abs(_e3019), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3098 = pow(abs(_e3019), 5f);
                let _e3102 = select(_e3098, -(_e3098), (_e3019 < 0f));
                let _e3125 = (_e929 * sqrt(_e936));
                let _e3128 = (_e931 * (_e929 * sqrt(_e936)));
                let _e3131 = dot(vec3<f32>(_e2966, _e2967, _e2968), vec3<f32>(_e549, _e550, _e551));
                let _e3134 = dot(vec3<f32>(_e2966, _e2967, _e2968), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e3136 = (_e3125 * _e3125);
                let _e3139 = (_e3128 * _e3128);
                let _e3142 = (_e2984 * _e2984);
                let _e3143 = (_e3142 + (((_e3131 * _e3131) / _e3136) + ((_e3134 * _e3134) / _e3139)));
                let _e3150 = (1f / (_e3143 * (((_e3125 * 3.1415927f) * _e3128) * _e3143)));
                let _e3153 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                let _e3156 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e3159 = dot(vec3<f32>(_e2950, _e2951, _e2952), vec3<f32>(_e549, _e550, _e551));
                let _e3162 = dot(vec3<f32>(_e2950, _e2951, _e2952), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e3168 = (_e2975 * _e2975);
                let _e3188 = (0.5f / max(((_e195 * sqrt(max((_e3168 + ((_e3136 * (_e3159 * _e3159)) + (_e3139 * (_e3162 * _e3162)))), 0.000001f))) + (_e2975 * sqrt(max((_e695 + ((_e3136 * (_e3153 * _e3153)) + (_e3139 * (_e3156 * _e3156)))), 0.000001f)))), 0.000001f));
                let _e3207 = (1f / length(vec3<f32>(_e942, _e943, _e944)));
                let _e3214 = (_e2950 - (_e164 * _e2975));
                let _e3215 = (_e2951 - (_e165 * _e2975));
                let _e3216 = (_e2952 - (_e166 * _e2975));
                let _e3220 = (1f / length(vec3<f32>(_e3214, _e3215, _e3216)));
                let _e3226 = dot(vec3<f32>((_e942 * _e3207), (_e943 * _e3207), (_e944 * _e3207)), vec3<f32>((_e3214 * _e3220), (_e3215 * _e3220), (_e3216 * _e3220)));
                let _e3231 = acos(max(_e195, 0f));
                let _e3234 = acos(max(_e2975, 0f));
                let _e3258 = (max((1f - dot(vec3<f32>((max(((_e2992 + (_e3004 * _e3037)) - ((_e3006 - (_e3006 * _e926)) * _e3030)), 0f) * _e767), (max(((_e2993 + (_e3008 * _e3037)) - ((_e3010 - (_e3010 * _e927)) * _e3030)), 0f) * _e767), (max(((_e2994 + (_e3012 * _e3037)) - ((_e3014 - (_e3014 * _e928)) * _e3030)), 0f) * _e767)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e953 * 0.5f) / (_e953 + 0.57f))) + (tan(min(_e3231, _e3234)) * ((((_e953 * 0.45f) / (_e953 + 0.09f)) * select(0f, _e3226, (_e3226 > 0f))) * sin(max(_e3231, _e3234))))) * 0.31830987f));
                let _e3271 = (_e862 * ((_e752 * ((((max(((_e3059 + (_e3071 * _e3102)) - ((_e3073 - (_e3073 * _e926)) * _e3095)), 0f) * _e767) * _e3150) * _e3188) * _e766)) + (_e752 * (((_e947 * _e776) * _e3258) * _e766))));
                let _e3272 = (_e864 * ((_e757 * ((((max(((_e3060 + (_e3075 * _e3102)) - ((_e3077 - (_e3077 * _e927)) * _e3095)), 0f) * _e767) * _e3150) * _e3188) * _e766)) + (_e757 * (((_e947 * _e777) * _e3258) * _e766))));
                let _e3273 = (_e866 * ((_e762 * ((((max(((_e3061 + (_e3079 * _e3102)) - ((_e3081 - (_e3081 * _e928)) * _e3095)), 0f) * _e767) * _e3150) * _e3188) * _e766)) + (_e762 * (((_e947 * _e778) * _e3258) * _e766))));
                if (_e869 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1087;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1085;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1083;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1081;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1079;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1077;
                } else {
                    let _e3280 = mix(_e925, _e779, _e765);
                    let _e3281 = mix(_e925, _e780, _e765);
                    let _e3282 = mix(_e925, _e781, _e765);
                    let _e3286 = pow(abs(0.85714287f), 5f);
                    let _e3290 = select(_e3286, -(_e3286), (0.85714287f < 0f));
                    let _e3292 = (1f - _e3280);
                    let _e3294 = (_e3280 + (_e3292 * _e3290));
                    let _e3296 = (1f - _e3281);
                    let _e3298 = (_e3281 + (_e3296 * _e3290));
                    let _e3300 = (1f - _e3282);
                    let _e3302 = (_e3282 + (_e3300 * _e3290));
                    let _e3316 = ((_e2991 * pow(abs(_e3019), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3319 = pow(abs(_e3019), 5f);
                    let _e3323 = select(_e3319, -(_e3319), (_e3019 < 0f));
                    let _e3346 = (_e929 * sqrt(_e936));
                    let _e3349 = (_e931 * (_e929 * sqrt(_e936)));
                    let _e3352 = dot(vec3<f32>(_e2966, _e2967, _e2968), vec3<f32>(_e549, _e550, _e551));
                    let _e3355 = dot(vec3<f32>(_e2966, _e2967, _e2968), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3357 = (_e3346 * _e3346);
                    let _e3360 = (_e3349 * _e3349);
                    let _e3363 = (_e3142 + (((_e3352 * _e3352) / _e3357) + ((_e3355 * _e3355) / _e3360)));
                    let _e3370 = (1f / (_e3363 * (((_e3346 * 3.1415927f) * _e3349) * _e3363)));
                    let _e3373 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3376 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3379 = dot(vec3<f32>(_e2950, _e2951, _e2952), vec3<f32>(_e549, _e550, _e551));
                    let _e3382 = dot(vec3<f32>(_e2950, _e2951, _e2952), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3407 = (0.5f / max(((_e195 * sqrt(max((_e3168 + ((_e3357 * (_e3379 * _e3379)) + (_e3360 * (_e3382 * _e3382)))), 0.000001f))) + (_e2975 * sqrt(max((_e695 + ((_e3357 * (_e3373 * _e3373)) + (_e3360 * (_e3376 * _e3376)))), 0.000001f)))), 0.000001f));
                    let _e3423 = (_e862 * (_e752 * ((((max(((_e3280 + (_e3292 * _e3323)) - ((_e3294 - (_e3294 * _e926)) * _e3316)), 0f) * _e767) * _e3370) * _e3407) * _e766)));
                    let _e3424 = (_e864 * (_e757 * ((((max(((_e3281 + (_e3296 * _e3323)) - ((_e3298 - (_e3298 * _e927)) * _e3316)), 0f) * _e767) * _e3370) * _e3407) * _e766)));
                    let _e3425 = (_e866 * (_e762 * ((((max(((_e3282 + (_e3300 * _e3323)) - ((_e3302 - (_e3302 * _e928)) * _e3316)), 0f) * _e767) * _e3370) * _e3407) * _e766)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1087 + (_e2090 * (_e2975 * _e3423)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1085 + (_e2092 * (_e2975 * _e3424)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1083 + (_e2094 * (_e2975 * _e3425)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1081 + (_e2090 * (_e2975 * (_e3271 - _e3423))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1079 + (_e2092 * (_e2975 * (_e3272 - _e3424))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1077 + (_e2094 * (_e2975 * (_e3273 - _e3425))));
                }
                let _e3454 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3456 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3458 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e3460 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3462 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3464 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e787 {
                    let _e3467 = pow(abs(_e3019), 5f);
                    let _e3475 = (_e975 * sqrt(_e982));
                    let _e3478 = (_e977 * (_e975 * sqrt(_e982)));
                    let _e3481 = dot(vec3<f32>(_e2966, _e2967, _e2968), vec3<f32>(_e549, _e550, _e551));
                    let _e3484 = dot(vec3<f32>(_e2966, _e2967, _e2968), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3486 = (_e3475 * _e3475);
                    let _e3489 = (_e3478 * _e3478);
                    let _e3492 = (_e3142 + (((_e3481 * _e3481) / _e3486) + ((_e3484 * _e3484) / _e3489)));
                    let _e3502 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3505 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3508 = dot(vec3<f32>(_e2950, _e2951, _e2952), vec3<f32>(_e549, _e550, _e551));
                    let _e3511 = dot(vec3<f32>(_e2950, _e2951, _e2952), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3538 = ((_e972 + ((1f - _e972) * select(_e3467, -(_e3467), (_e3019 < 0f)))) * ((1f / (_e3492 * (((_e3475 * 3.1415927f) * _e3478) * _e3492))) * (0.5f / max(((_e195 * sqrt(max((_e3168 + ((_e3486 * (_e3508 * _e3508)) + (_e3489 * (_e3511 * _e3511)))), 0.000001f))) + (_e2975 * sqrt(max((_e695 + ((_e3486 * (_e3502 * _e3502)) + (_e3489 * (_e3505 * _e3505)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3538 * bitcast<f32>(_e452)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3538 * bitcast<f32>(_e457)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3538 * bitcast<f32>(_e462)) * _e763);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3555 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3557 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3559 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e986 <= 0f)) {
                    let _e3562 = (((_e991 + -1f) * _e3142) + 1f);
                    let _e3583 = ((_e2991 * ((1f / ((_e991 * (((1f / _e195) + (1f / _e2975)) + -2f)) + 1f)) * (_e991 / ((_e3562 * _e3562) * 3.1415927f)))) / max(((_e195 * 4f) * _e2975), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3583 * bitcast<f32>(_e417)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3583 * bitcast<f32>(_e422)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3583 * bitcast<f32>(_e427)) * _e986);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3600 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3602 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3604 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1001 <= 0f)) {
                    let _e3606 = (_e929 * sqrt(_e936));
                    if !((_e1002 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e327), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e332), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e337), 0.000001f))) / _e1002);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3626 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3628 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3630 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3633 = pow(abs(_e1023), 5f);
                    let _e3642 = (_e3606 * _e3606);
                    let _e3647 = ((_e3142 * (_e3642 + -1f)) + 1f);
                    let _e3653 = (1f - _e3642);
                    let _e3672 = ((1f - (_e925 + ((1f - _e925) * select(_e3633, -(_e3633), (_e1023 < 0f))))) * ((_e3642 / (_e3647 * (_e3647 * 3.1415927f))) * (0.5f / max(((_e195 * sqrt(max((_e3642 + (_e3168 * _e3653)), 0.000001f))) + (_e2975 * sqrt(max((_e3642 + (_e695 * _e3653)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1002 * -(_e3626))) * _e3672) * bitcast<f32>(_e327)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1002 * -(_e3628))) * _e3672) * bitcast<f32>(_e332)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1002 * -(_e3630))) * _e3672) * bitcast<f32>(_e337)) * _e1001);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3701 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3703 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3705 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e768 <= 0f)) {
                    let _e3710 = length(vec3<f32>((_e942 - _e3214), (_e943 - _e3215), (_e944 - _e3216)));
                    let _e3712 = sqrt(3f);
                    let _e3735 = -(_e3710);
                    let _e3743 = (max(((clamp(((_e195 * _e2975) + (((_e699 + max((1f - _e3168), 0f)) - (_e3710 * _e3710)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e377)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e372)), 0.000001f)) * _e3712) * _e3735)) * _e3743) * _e782) * _e768);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e397)), 0.000001f)) * _e3712) * _e3735)) * _e3743) * _e783) * _e768);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e402)), 0.000001f)) * _e3712) * _e3735)) * _e3743) * _e784) * _e768);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3763 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3765 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3767 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1093 + (_e2090 * (_e2975 * (((_e3271 + _e3555) + (_e3600 + _e3701)) + _e3763))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1091 + (_e2092 * (_e2975 * (((_e3272 + _e3557) + (_e3602 + _e3703)) + _e3765))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1089 + (_e2094 * (_e2975 * (((_e3273 + _e3559) + (_e3604 + _e3705)) + _e3767))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3454;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3456;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3458;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3460;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3462;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3464;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1093;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1091;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1089;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1087;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1085;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1083;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1081;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1079;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1077;
            }
            let _e3808 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3808;
            let _e3811 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3811;
            let _e3814 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3814;
            let _e3817 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3817;
            let _e3820 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3820;
            let _e3823 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3823;
            let _e3826 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3826;
            let _e3829 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3829;
            let _e3832 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3832;
            let _e3835 = (_e1075 + 1u);
            if (_e3835 == _e885) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3808;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3811;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3814;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3817;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3820;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3823;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3826;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3829;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3832;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2891;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2891;
                k_u002e_sroa_u002e_0_u002e_0_ = _e3835;
                diff_acc_u002e_sroa_u002e_9_ = _e3832;
                diff_acc_u002e_sroa_u002e_6_ = _e3829;
                diff_acc_u002e_sroa_u002e_0_ = _e3826;
                spec_acc_u002e_sroa_u002e_9_ = _e3823;
                spec_acc_u002e_sroa_u002e_6_ = _e3820;
                spec_acc_u002e_sroa_u002e_0_ = _e3817;
                lo_u002e_sroa_u002e_9_ = _e3814;
                lo_u002e_sroa_u002e_6_ = _e3811;
                lo_u002e_sroa_u002e_0_ = _e3808;
                continue;
            }
        }
    }
    let _e3879 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3881 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3883 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3885 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3887 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3889 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3891 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3893 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3895 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3897 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3907 = uniform_struct_0_1_.f0_.x;
    let _e3911 = uniform_struct_0_1_.f0_.y;
    let _e3915 = uniform_struct_0_1_.f0_.z;
    let _e3919 = (_e680.x * (mix(_e776, (_e776 * _e767), _e765) * _e3907));
    let _e3920 = (_e680.x * (mix(_e777, (_e777 * _e767), _e765) * _e3911));
    let _e3921 = (_e680.x * (mix(_e778, (_e778 * _e767), _e765) * _e3915));
    let _e3922 = bitcast<f32>(_e487);
    if !((_e3922 <= 0f)) {
        let _e3929 = (_e3922 * bitcast<f32>(_e492));
        let _e3930 = (_e3922 * bitcast<f32>(_e497));
        let _e3931 = (_e3922 * bitcast<f32>(_e502));
        let _e3933 = (1f - _e195);
        let _e3936 = pow(abs(_e3933), 5f);
        let _e3946 = ((1f - _e763) + ((1f - select(_e3936, -(_e3936), (_e3933 < 0f))) * _e763));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3929 + ((((_e3929 * bitcast<f32>(_e452)) * _e3946) - _e3929) * _e763));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e3930 + ((((_e3930 * bitcast<f32>(_e457)) * _e3946) - _e3930) * _e763));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e3931 + ((((_e3931 * bitcast<f32>(_e462)) * _e3946) - _e3931) * _e763));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e3975 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e3977 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e3979 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e3980 = bitcast<f32>(_e282);
    let _e3985 = ((_e3980 + -1f) / (_e3980 + 1f));
    let _e3986 = (_e3985 * _e3985);
    let _e3994 = (dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e186, _e187, _e188)) * 2f);
    let _e4003 = uniform_struct_0_1_.f4_;
    let _e4008 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e164 * _e3994) - _e186), ((_e165 * _e3994) - _e187), ((_e166 * _e3994) - _e188)), (_e274 * _e4003));
    let _e4014 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e164, _e165, _e166));
    let _e4020 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e195, _e274));
    let _e4025 = uniform_struct_0_1_.f3_;
    let _e4027 = (1f - _e765);
    let _e4037 = (_e4008.x * ((mix(_e3986, _e779, _e765) * _e4020.x) + _e4020.y));
    let _e4038 = (_e4008.y * ((mix(_e3986, _e780, _e765) * _e4020.x) + _e4020.y));
    let _e4039 = (_e4008.z * ((mix(_e3986, _e781, _e765) * _e4020.x) + _e4020.y));
    let _e4043 = max((1f - _e4020.y), 0f);
    let _e4056 = (_e680.x * (_e4025 * (_e4037 + (((_e4027 * _e776) * _e4014.x) * _e4043))));
    let _e4057 = (_e680.x * (_e4025 * (_e4038 + (((_e4027 * _e777) * _e4014.y) * _e4043))));
    let _e4058 = (_e680.x * (_e4025 * (_e4039 + (((_e4027 * _e778) * _e4014.z) * _e4043))));
    let _e4071 = !((bitcast<f32>(_e517) >= 0.5f));
    let _e4072 = select(_e3975, (((_e3879 + _e3919) + _e3975) + _e4056), _e4071);
    let _e4073 = select(_e3977, (((_e3881 + _e3920) + _e3977) + _e4057), _e4071);
    let _e4074 = select(_e3979, (((_e3883 + _e3921) + _e3979) + _e4058), _e4071);
    let _e4078 = ((_e4072 <= _e4072) && (0f <= 0f));
    if _e4078 {
        if (abs(_e4072) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4072;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4088 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4092 = ((_e4073 <= _e4073) && (0f <= 0f));
    if _e4092 {
        if (abs(_e4073) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4073;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4102 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4106 = ((_e4074 <= _e4074) && (0f <= 0f));
    if _e4106 {
        if (abs(_e4074) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4074;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4116 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4078 {
        if !((abs(_e4072) < 100000000000000000000f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4128 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4092 {
        if !((abs(_e4073) < 100000000000000000000f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4140 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4106 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4144 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4149 = select(0f, 1f, (_e869 == 7u));
        let _e4169 = select(0f, 1f, (_e869 == 3u));
        let _e4174 = select(0f, 1f, (_e869 == 2u));
        let _e4179 = select(0f, 1f, (_e869 == 1u));
        let _e4184 = select(0f, 1f, (_e869 == 0u));
        let _e4186 = (_e4025 * _e4039);
        let _e4190 = (_e4025 * _e4038);
        let _e4194 = (_e4025 * _e4037);
        let _e4199 = select(_e4144, _e4140, (_e4140 > _e4144));
        let _e4201 = select(_e4199, _e4128, (_e4128 > _e4199));
        let _e4212 = select(0f, 1f, (dot(vec3<f32>(_e4088, _e4102, _e4116), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4246 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e4250 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e4254 = (select(0f, 1f, (_e869 == 6u)) * _e3897);
        fragment_out = vec4<f32>(((_e4254 + (_e4250 + (_e4246 + ((_e4169 * ((_e3891 + _e3919) + (_e4056 - _e4194))) + ((_e4174 * _e4194) + ((_e4179 * _e3885) + (_e4184 * _e4088))))))) + (_e4149 * mix(mix(_e4088, 1f, _e4212), 1f, _e4201))), ((_e4254 + (_e4250 + (_e4246 + ((_e4169 * ((_e3893 + _e3920) + (_e4057 - _e4190))) + ((_e4174 * _e4190) + ((_e4179 * _e3887) + (_e4184 * _e4102))))))) + (_e4149 * mix(mix(_e4102, 0f, _e4212), 0f, _e4201))), ((_e4254 + (_e4250 + (_e4246 + ((_e4169 * ((_e3895 + _e3921) + (_e4058 - _e4186))) + ((_e4174 * _e4186) + ((_e4179 * _e3889) + (_e4184 * _e4116))))))) + (_e4149 * mix(mix(_e4116, 0f, _e4212), 1f, _e4201))), bitcast<f32>(_e507));
        let _e4267 = fragment_out;
        return _e4267;
    }
    if !((abs(_e4074) < 100000000000000000000f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4275 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4280 = select(0f, 1f, (_e869 == 7u));
        let _e4300 = select(0f, 1f, (_e869 == 3u));
        let _e4305 = select(0f, 1f, (_e869 == 2u));
        let _e4310 = select(0f, 1f, (_e869 == 1u));
        let _e4315 = select(0f, 1f, (_e869 == 0u));
        let _e4317 = (_e4025 * _e4039);
        let _e4321 = (_e4025 * _e4038);
        let _e4325 = (_e4025 * _e4037);
        let _e4330 = select(_e4275, _e4140, (_e4140 > _e4275));
        let _e4332 = select(_e4330, _e4128, (_e4128 > _e4330));
        let _e4343 = select(0f, 1f, (dot(vec3<f32>(_e4088, _e4102, _e4116), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4377 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e4381 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e4385 = (select(0f, 1f, (_e869 == 6u)) * _e3897);
        fragment_out = vec4<f32>(((_e4385 + (_e4381 + (_e4377 + ((_e4300 * ((_e3891 + _e3919) + (_e4056 - _e4325))) + ((_e4305 * _e4325) + ((_e4310 * _e3885) + (_e4315 * _e4088))))))) + (_e4280 * mix(mix(_e4088, 1f, _e4343), 1f, _e4332))), ((_e4385 + (_e4381 + (_e4377 + ((_e4300 * ((_e3893 + _e3920) + (_e4057 - _e4321))) + ((_e4305 * _e4321) + ((_e4310 * _e3887) + (_e4315 * _e4102))))))) + (_e4280 * mix(mix(_e4102, 0f, _e4343), 0f, _e4332))), ((_e4385 + (_e4381 + (_e4377 + ((_e4300 * ((_e3895 + _e3921) + (_e4058 - _e4317))) + ((_e4305 * _e4317) + ((_e4310 * _e3889) + (_e4315 * _e4116))))))) + (_e4280 * mix(mix(_e4116, 0f, _e4343), 1f, _e4332))), bitcast<f32>(_e507));
        let _e4398 = fragment_out;
        return _e4398;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4402 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4407 = select(0f, 1f, (_e869 == 7u));
    let _e4427 = select(0f, 1f, (_e869 == 3u));
    let _e4432 = select(0f, 1f, (_e869 == 2u));
    let _e4437 = select(0f, 1f, (_e869 == 1u));
    let _e4442 = select(0f, 1f, (_e869 == 0u));
    let _e4444 = (_e4025 * _e4039);
    let _e4448 = (_e4025 * _e4038);
    let _e4452 = (_e4025 * _e4037);
    let _e4457 = select(_e4402, _e4140, (_e4140 > _e4402));
    let _e4459 = select(_e4457, _e4128, (_e4128 > _e4457));
    let _e4470 = select(0f, 1f, (dot(vec3<f32>(_e4088, _e4102, _e4116), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e4504 = (_e274 * select(0f, 1f, (_e869 == 4u)));
    let _e4508 = (select(0f, 1f, (_e869 == 5u)) * _e765);
    let _e4512 = (select(0f, 1f, (_e869 == 6u)) * _e3897);
    fragment_out = vec4<f32>(((_e4512 + (_e4508 + (_e4504 + ((_e4427 * ((_e3891 + _e3919) + (_e4056 - _e4452))) + ((_e4432 * _e4452) + ((_e4437 * _e3885) + (_e4442 * _e4088))))))) + (_e4407 * mix(mix(_e4088, 1f, _e4470), 1f, _e4459))), ((_e4512 + (_e4508 + (_e4504 + ((_e4427 * ((_e3893 + _e3920) + (_e4057 - _e4448))) + ((_e4432 * _e4448) + ((_e4437 * _e3887) + (_e4442 * _e4102))))))) + (_e4407 * mix(mix(_e4102, 0f, _e4470), 0f, _e4459))), ((_e4512 + (_e4508 + (_e4504 + ((_e4427 * ((_e3895 + _e3921) + (_e4058 - _e4444))) + ((_e4432 * _e4444) + ((_e4437 * _e3889) + (_e4442 * _e4116))))))) + (_e4407 * mix(mix(_e4116, 0f, _e4470), 1f, _e4459))), bitcast<f32>(_e507));
    let _e4525 = fragment_out;
    return _e4525;
}
