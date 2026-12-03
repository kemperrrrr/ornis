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
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((_e1834 * _e1840) + bitcast<f32>(_e1858));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((_e1829 * _e1840) + bitcast<f32>(_e1852));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1843));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1834;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1829;
                    }
                    let _e1872 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1874 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1876 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1883 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e1876, _e1874), _e1872, ((((((_e129 * bitcast<f32>(_e1769)) + (_e130 * bitcast<f32>(_e1775))) + (_e131 * bitcast<f32>(_e1781))) + bitcast<f32>(_e1787)) / _e1824) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1682 * _e1883);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1684 * _e1883);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1686 * _e1883);
                }
                let _e1891 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1893 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e1895 = radiance_u002e_sroa_u002e_20_u002e_1_;
                if (_e1266 > 0.5f) {
                    let _e1900 = storage_0_20_[_e1110];
                    let _e1903 = storage_0_20_[_e1115];
                    let _e1906 = storage_0_20_[_e1120];
                    let _e1908 = (_e129 - bitcast<f32>(_e1900));
                    let _e1910 = (_e130 - bitcast<f32>(_e1903));
                    let _e1912 = (_e131 - bitcast<f32>(_e1906));
                    let _e1913 = abs(_e1908);
                    let _e1914 = abs(_e1910);
                    let _e1916 = select(_e1913, _e1914, (_e1914 > _e1913));
                    let _e1917 = abs(_e1912);
                    let _e1922 = storage_0_20_[_e1138];
                    let _e1928 = select(bitcast<f32>(_e1922), 1f, (bitcast<f32>(_e1922) < 1f));
                    let _e1930 = (_e1928 + -0.1f);
                    let _e1938 = (((_e1928 / _e1930) - ((_e1928 * 0.1f) / (select(_e1916, _e1917, (_e1917 > _e1916)) * _e1930))) + -0.001f);
                    let _e1943 = storage_0_20_[(_e1104 | 3u)];
                    let _e1944 = bitcast<f32>(_e1943);
                    if (_e1944 > 0f) {
                        let _e1947 = abs(_e1908);
                        let _e1948 = abs(_e1910);
                        let _e1949 = abs(_e1912);
                        let _e1951 = select(_e1948, _e1949, (_e1949 > _e1948));
                        let _e1953 = select(_e1947, _e1951, (_e1951 > _e1947));
                        let _e1954 = -(_e1912);
                        let _e1955 = -(_e1910);
                        if ((_e1947 >= _e1948) & (_e1947 >= _e1949)) {
                            if (_e1908 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1955;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1912;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1955;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1954;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e1948 >= _e1949)) {
                                if (_e1912 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1955;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1908);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1955;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1908;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1910 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1954;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1908;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1912;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1908;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e1993 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1995 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1997 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2012 = storage_0_20_[(_e1104 | 1u)];
                        let _e2018 = storage_0_20_[(_e1104 | 2u)];
                        let _e2029 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e1997 + (((_e1995 / _e1953) * 0.5f) + 0.5f)) * _e1944) + bitcast<f32>(_e2012)), (((((_e1993 / _e1953) * 0.5f) + 0.5f) * _e1944) + bitcast<f32>(_e2018))), 0u, _e1938);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2029;
                    } else {
                        let _e2033 = storage_0_20_[_e1688];
                        let _e2039 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e1908, _e1910, _e1912), u32(bitcast<f32>(_e2033)), _e1938);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2039;
                    }
                    let _e2042 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1891 * _e2042);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e1893 * _e2042);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e1895 * _e2042);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1891;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1893;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1895;
                }
            }
            let _e2053 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2055 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e2057 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e869 == 6u) {
                let _e2060 = storage_0_20_[_e1104];
                let _e2061 = bitcast<f32>(_e2060);
                let _e2064 = storage_0_20_[_e1138];
                let _e2068 = storage_0_20_[_e1688];
                let _e2073 = select(1f, 0f, (_e2061 < 0.5f));
                if (((1f - _e2073) * select(1f, 0f, (bitcast<f32>(_e2064) < 0.5f))) > 0.5f) {
                    let _e2090 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2095 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2100 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2103 = dot(vec3<f32>((_e129 - _e170), (_e130 - _e174), (_e131 - _e178)), vec3<f32>(_e2090, _e2095, _e2100));
                    let _e2108 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2113 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2118 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2123 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2127 = uniform_struct_0_1_.f6_.f3_;
                    let _e2131 = select(1f, 0f, (_e2103 < _e2113));
                    let _e2135 = select(1f, 0f, (_e2103 < _e2118));
                    let _e2139 = select(1f, 0f, (_e2103 < _e2123));
                    let _e2142 = u32(((_e2131 + _e2135) + _e2139));
                    let _e2145 = mix(mix(mix(_e2113, _e2118, _e2131), _e2123, _e2135), _e2127, _e2139);
                    let _e2155 = uniform_struct_0_1_.f6_.f0_[_e2142].f0_.x;
                    let _e2162 = uniform_struct_0_1_.f6_.f0_[_e2142].f1_.x;
                    let _e2169 = uniform_struct_0_1_.f6_.f0_[_e2142].f2_.x;
                    let _e2176 = uniform_struct_0_1_.f6_.f0_[_e2142].f3_.x;
                    let _e2189 = uniform_struct_0_1_.f6_.f0_[_e2142].f0_.y;
                    let _e2196 = uniform_struct_0_1_.f6_.f0_[_e2142].f1_.y;
                    let _e2203 = uniform_struct_0_1_.f6_.f0_[_e2142].f2_.y;
                    let _e2210 = uniform_struct_0_1_.f6_.f0_[_e2142].f3_.y;
                    let _e2223 = uniform_struct_0_1_.f6_.f0_[_e2142].f0_.z;
                    let _e2230 = uniform_struct_0_1_.f6_.f0_[_e2142].f1_.z;
                    let _e2237 = uniform_struct_0_1_.f6_.f0_[_e2142].f2_.z;
                    let _e2244 = uniform_struct_0_1_.f6_.f0_[_e2142].f3_.z;
                    let _e2257 = uniform_struct_0_1_.f6_.f0_[_e2142].f0_.w;
                    let _e2264 = uniform_struct_0_1_.f6_.f0_[_e2142].f1_.w;
                    let _e2271 = uniform_struct_0_1_.f6_.f0_[_e2142].f2_.w;
                    let _e2278 = uniform_struct_0_1_.f6_.f0_[_e2142].f3_.w;
                    let _e2284 = (_e2278 + (((_e129 * _e2257) + (_e130 * _e2264)) + (_e131 * _e2271)));
                    let _e2301 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2176 + (((_e129 * _e2155) + (_e130 * _e2162)) + (_e131 * _e2169))) / _e2284) * 0.5f) + 0.5f), (0.5f - (((_e2210 + (((_e129 * _e2189) + (_e130 * _e2196)) + (_e131 * _e2203))) / _e2284) * 0.5f))), _e2142, (((_e2244 + (((_e129 * _e2223) + (_e130 * _e2230)) + (_e131 * _e2237))) / _e2284) + -0.001f));
                    if (_e2142 < 3u) {
                        let _e2306 = ((_e2145 - mix(mix(mix(_e2108, _e2113, _e2131), _e2118, _e2135), _e2123, _e2139)) * 0.08f);
                        let _e2312 = ((_e2145 - _e2103) / select(_e2306, 0.000001f, (_e2306 < 0.000001f)));
                        let _e2316 = select(_e2312, 0f, (_e2312 < 0f));
                        let _e2322 = (_e2142 + 1u);
                        let _e2329 = uniform_struct_0_1_.f6_.f0_[_e2322].f0_.x;
                        let _e2336 = uniform_struct_0_1_.f6_.f0_[_e2322].f1_.x;
                        let _e2343 = uniform_struct_0_1_.f6_.f0_[_e2322].f2_.x;
                        let _e2350 = uniform_struct_0_1_.f6_.f0_[_e2322].f3_.x;
                        let _e2363 = uniform_struct_0_1_.f6_.f0_[_e2322].f0_.y;
                        let _e2370 = uniform_struct_0_1_.f6_.f0_[_e2322].f1_.y;
                        let _e2377 = uniform_struct_0_1_.f6_.f0_[_e2322].f2_.y;
                        let _e2384 = uniform_struct_0_1_.f6_.f0_[_e2322].f3_.y;
                        let _e2397 = uniform_struct_0_1_.f6_.f0_[_e2322].f0_.z;
                        let _e2404 = uniform_struct_0_1_.f6_.f0_[_e2322].f1_.z;
                        let _e2411 = uniform_struct_0_1_.f6_.f0_[_e2322].f2_.z;
                        let _e2418 = uniform_struct_0_1_.f6_.f0_[_e2322].f3_.z;
                        let _e2431 = uniform_struct_0_1_.f6_.f0_[_e2322].f0_.w;
                        let _e2438 = uniform_struct_0_1_.f6_.f0_[_e2322].f1_.w;
                        let _e2445 = uniform_struct_0_1_.f6_.f0_[_e2322].f2_.w;
                        let _e2452 = uniform_struct_0_1_.f6_.f0_[_e2322].f3_.w;
                        let _e2458 = (_e2452 + (((_e129 * _e2431) + (_e130 * _e2438)) + (_e131 * _e2445)));
                        let _e2475 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2350 + (((_e129 * _e2329) + (_e130 * _e2336)) + (_e131 * _e2343))) / _e2458) * 0.5f) + 0.5f), (0.5f - (((_e2384 + (((_e129 * _e2363) + (_e130 * _e2370)) + (_e131 * _e2377))) / _e2458) * 0.5f))), _e2322, (((_e2418 + (((_e129 * _e2397) + (_e130 * _e2404)) + (_e131 * _e2411))) / _e2458) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2475, _e2301, select(_e2316, 1f, (_e2316 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e2301;
                    }
                } else {
                    if (bitcast<f32>(_e2068) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                    } else {
                        if ((_e2061 < 1.5f) & (_e2073 > 0.5f)) {
                            let _e2489 = storage_0_20_[_e1110];
                            let _e2492 = storage_0_20_[_e1115];
                            let _e2495 = storage_0_20_[_e1120];
                            let _e2497 = (_e129 - bitcast<f32>(_e2489));
                            let _e2499 = (_e130 - bitcast<f32>(_e2492));
                            let _e2501 = (_e131 - bitcast<f32>(_e2495));
                            let _e2502 = abs(_e2497);
                            let _e2503 = abs(_e2499);
                            let _e2505 = select(_e2502, _e2503, (_e2503 > _e2502));
                            let _e2506 = abs(_e2501);
                            let _e2511 = storage_0_20_[_e1138];
                            let _e2517 = select(bitcast<f32>(_e2511), 1f, (bitcast<f32>(_e2511) < 1f));
                            let _e2519 = (_e2517 + -0.1f);
                            let _e2527 = (((_e2517 / _e2519) - ((_e2517 * 0.1f) / (select(_e2505, _e2506, (_e2506 > _e2505)) * _e2519))) + -0.001f);
                            let _e2532 = storage_0_20_[(_e1104 | 3u)];
                            let _e2533 = bitcast<f32>(_e2532);
                            if (_e2533 > 0f) {
                                let _e2536 = abs(_e2497);
                                let _e2537 = abs(_e2499);
                                let _e2538 = abs(_e2501);
                                let _e2540 = select(_e2537, _e2538, (_e2538 > _e2537));
                                let _e2542 = select(_e2536, _e2540, (_e2540 > _e2536));
                                let _e2543 = -(_e2501);
                                let _e2544 = -(_e2499);
                                if ((_e2536 >= _e2537) & (_e2536 >= _e2538)) {
                                    if (_e2497 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2544;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2501;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2544;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2543;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2537 >= _e2538)) {
                                        if (_e2501 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2544;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2497);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2544;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2497;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2499 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2543;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2497;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2501;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2497;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2582 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2584 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2586 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2601 = storage_0_20_[(_e1104 | 1u)];
                                let _e2607 = storage_0_20_[(_e1104 | 2u)];
                                let _e2618 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2586 + (((_e2584 / _e2542) * 0.5f) + 0.5f)) * _e2533) + bitcast<f32>(_e2601)), (((((_e2582 / _e2542) * 0.5f) + 0.5f) * _e2533) + bitcast<f32>(_e2607))), 0u, _e2527);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2618;
                            } else {
                                let _e2622 = storage_0_20_[_e1688];
                                let _e2628 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2497, _e2499, _e2501), u32(bitcast<f32>(_e2622)), _e2527);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2628;
                            }
                        } else {
                            let _e2634 = storage_0_20_[(_e1104 + 20u)];
                            let _e2640 = storage_0_20_[(_e1104 + 24u)];
                            let _e2646 = storage_0_20_[(_e1104 + 28u)];
                            let _e2652 = storage_0_20_[(_e1104 + 32u)];
                            let _e2664 = storage_0_20_[(_e1104 + 21u)];
                            let _e2670 = storage_0_20_[(_e1104 + 25u)];
                            let _e2676 = storage_0_20_[(_e1104 + 29u)];
                            let _e2682 = storage_0_20_[(_e1104 + 33u)];
                            let _e2694 = storage_0_20_[(_e1104 + 22u)];
                            let _e2700 = storage_0_20_[(_e1104 + 26u)];
                            let _e2706 = storage_0_20_[(_e1104 + 30u)];
                            let _e2712 = storage_0_20_[(_e1104 + 34u)];
                            let _e2724 = storage_0_20_[(_e1104 + 23u)];
                            let _e2730 = storage_0_20_[(_e1104 + 27u)];
                            let _e2736 = storage_0_20_[(_e1104 + 31u)];
                            let _e2742 = storage_0_20_[(_e1104 + 35u)];
                            let _e2749 = ((((_e129 * bitcast<f32>(_e2724)) + (_e130 * bitcast<f32>(_e2730))) + (_e131 * bitcast<f32>(_e2736))) + bitcast<f32>(_e2742));
                            let _e2754 = (((((((_e129 * bitcast<f32>(_e2634)) + (_e130 * bitcast<f32>(_e2640))) + (_e131 * bitcast<f32>(_e2646))) + bitcast<f32>(_e2652)) / _e2749) * 0.5f) + 0.5f);
                            let _e2759 = (0.5f - ((((((_e129 * bitcast<f32>(_e2664)) + (_e130 * bitcast<f32>(_e2670))) + (_e131 * bitcast<f32>(_e2676))) + bitcast<f32>(_e2682)) / _e2749) * 0.5f));
                            let _e2764 = storage_0_20_[(_e1104 | 3u)];
                            let _e2765 = bitcast<f32>(_e2764);
                            let _e2768 = storage_0_20_[_e1688];
                            if (_e2765 > 0f) {
                                let _e2777 = storage_0_20_[(_e1104 | 1u)];
                                let _e2783 = storage_0_20_[(_e1104 | 2u)];
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((_e2759 * _e2765) + bitcast<f32>(_e2783));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((_e2754 * _e2765) + bitcast<f32>(_e2777));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2768));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e2759;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e2754;
                            }
                            let _e2797 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2799 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2801 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2808 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2801, _e2799), _e2797, ((((((_e129 * bitcast<f32>(_e2694)) + (_e130 * bitcast<f32>(_e2700))) + (_e131 * bitcast<f32>(_e2706))) + bitcast<f32>(_e2712)) / _e2749) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2808;
                        }
                    }
                }
                let _e2811 = _0_u002e_sroa_u002e_0_u002e_0_1;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2811, _e1073, (_e1073 < _e2811));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1073;
            }
            let _e2817 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2817;
            let _e2821 = storage_0_20_[_e1110];
            let _e2824 = storage_0_20_[_e1115];
            let _e2827 = storage_0_20_[_e1120];
            let _e2829 = (bitcast<f32>(_e2821) - _e129);
            let _e2831 = (bitcast<f32>(_e2824) - _e130);
            let _e2833 = (bitcast<f32>(_e2827) - _e131);
            let _e2836 = storage_0_20_[_e1104];
            let _e2842 = select(1f, 0f, (bitcast<f32>(_e2836) < 0.5f));
            let _e2845 = storage_0_20_[_e1194];
            let _e2848 = storage_0_20_[_e1199];
            let _e2851 = storage_0_20_[_e1204];
            let _e2852 = bitcast<f32>(_e2845);
            let _e2853 = bitcast<f32>(_e2848);
            let _e2854 = bitcast<f32>(_e2851);
            let _e2858 = (1f / length(vec3<f32>(_e2852, _e2853, _e2854)));
            let _e2865 = (1f / length(vec3<f32>(_e2829, _e2831, _e2833)));
            let _e2869 = mix((_e2858 * _e2852), (_e2829 * _e2865), _e2842);
            let _e2870 = mix((_e2858 * _e2853), (_e2831 * _e2865), _e2842);
            let _e2871 = mix((_e2858 * _e2854), (_e2833 * _e2865), _e2842);
            let _e2875 = (1f / length(vec3<f32>(_e2869, _e2870, _e2871)));
            let _e2876 = (_e2869 * _e2875);
            let _e2877 = (_e2870 * _e2875);
            let _e2878 = (_e2871 * _e2875);
            let _e2883 = ((_e186 + _e2876) + 0f);
            let _e2885 = ((_e187 + _e2877) + 0f);
            let _e2887 = ((_e188 + _e2878) + 0.000001f);
            let _e2891 = (1f / length(vec3<f32>(_e2883, _e2885, _e2887)));
            let _e2892 = (_e2891 * _e2883);
            let _e2893 = (_e2891 * _e2885);
            let _e2894 = (_e2891 * _e2887);
            let _e2897 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2876, _e2877, _e2878));
            let _e2901 = select(_e2897, 0.000001f, (_e2897 < 0.000001f));
            if (_e2901 > 0.000001f) {
                let _e2906 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2892, _e2893, _e2894));
                let _e2910 = select(_e2906, 0.000001f, (_e2906 < 0.000001f));
                let _e2913 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e2892, _e2893, _e2894));
                let _e2917 = select(_e2913, 0.000001f, (_e2913 < 0.000001f));
                let _e2918 = mix(_e925, _e779, _e765);
                let _e2919 = mix(_e925, _e780, _e765);
                let _e2920 = mix(_e925, _e781, _e765);
                let _e2924 = pow(abs(0.85714287f), 5f);
                let _e2928 = select(_e2924, -(_e2924), (0.85714287f < 0f));
                let _e2930 = (1f - _e2918);
                let _e2932 = (_e2918 + (_e2930 * _e2928));
                let _e2934 = (1f - _e2919);
                let _e2936 = (_e2919 + (_e2934 * _e2928));
                let _e2938 = (1f - _e2920);
                let _e2940 = (_e2920 + (_e2938 * _e2928));
                let _e2945 = (1f - _e2917);
                let _e2956 = ((_e2917 * pow(abs(_e2945), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2959 = pow(abs(_e2945), 5f);
                let _e2963 = select(_e2959, -(_e2959), (_e2945 < 0f));
                let _e2985 = mix(_e925, _e779, _e765);
                let _e2986 = mix(_e925, _e780, _e765);
                let _e2987 = mix(_e925, _e781, _e765);
                let _e2991 = pow(abs(0.85714287f), 5f);
                let _e2995 = select(_e2991, -(_e2991), (0.85714287f < 0f));
                let _e2997 = (1f - _e2985);
                let _e2999 = (_e2985 + (_e2997 * _e2995));
                let _e3001 = (1f - _e2986);
                let _e3003 = (_e2986 + (_e3001 * _e2995));
                let _e3005 = (1f - _e2987);
                let _e3007 = (_e2987 + (_e3005 * _e2995));
                let _e3021 = ((_e2917 * pow(abs(_e2945), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3024 = pow(abs(_e2945), 5f);
                let _e3028 = select(_e3024, -(_e3024), (_e2945 < 0f));
                let _e3051 = (_e929 * sqrt(_e936));
                let _e3054 = (_e931 * (_e929 * sqrt(_e936)));
                let _e3057 = dot(vec3<f32>(_e2892, _e2893, _e2894), vec3<f32>(_e549, _e550, _e551));
                let _e3060 = dot(vec3<f32>(_e2892, _e2893, _e2894), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e3062 = (_e3051 * _e3051);
                let _e3065 = (_e3054 * _e3054);
                let _e3068 = (_e2910 * _e2910);
                let _e3069 = (_e3068 + (((_e3057 * _e3057) / _e3062) + ((_e3060 * _e3060) / _e3065)));
                let _e3076 = (1f / (_e3069 * (((_e3051 * 3.1415927f) * _e3054) * _e3069)));
                let _e3079 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                let _e3082 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e3085 = dot(vec3<f32>(_e2876, _e2877, _e2878), vec3<f32>(_e549, _e550, _e551));
                let _e3088 = dot(vec3<f32>(_e2876, _e2877, _e2878), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e3094 = (_e2901 * _e2901);
                let _e3114 = (0.5f / max(((_e195 * sqrt(max((_e3094 + ((_e3062 * (_e3085 * _e3085)) + (_e3065 * (_e3088 * _e3088)))), 0.000001f))) + (_e2901 * sqrt(max((_e695 + ((_e3062 * (_e3079 * _e3079)) + (_e3065 * (_e3082 * _e3082)))), 0.000001f)))), 0.000001f));
                let _e3133 = (1f / length(vec3<f32>(_e942, _e943, _e944)));
                let _e3140 = (_e2876 - (_e164 * _e2901));
                let _e3141 = (_e2877 - (_e165 * _e2901));
                let _e3142 = (_e2878 - (_e166 * _e2901));
                let _e3146 = (1f / length(vec3<f32>(_e3140, _e3141, _e3142)));
                let _e3152 = dot(vec3<f32>((_e942 * _e3133), (_e943 * _e3133), (_e944 * _e3133)), vec3<f32>((_e3140 * _e3146), (_e3141 * _e3146), (_e3142 * _e3146)));
                let _e3157 = acos(max(_e195, 0f));
                let _e3160 = acos(max(_e2901, 0f));
                let _e3184 = (max((1f - dot(vec3<f32>((max(((_e2918 + (_e2930 * _e2963)) - ((_e2932 - (_e2932 * _e926)) * _e2956)), 0f) * _e767), (max(((_e2919 + (_e2934 * _e2963)) - ((_e2936 - (_e2936 * _e927)) * _e2956)), 0f) * _e767), (max(((_e2920 + (_e2938 * _e2963)) - ((_e2940 - (_e2940 * _e928)) * _e2956)), 0f) * _e767)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e953 * 0.5f) / (_e953 + 0.57f))) + (tan(min(_e3157, _e3160)) * ((((_e953 * 0.45f) / (_e953 + 0.09f)) * select(0f, _e3152, (_e3152 > 0f))) * sin(max(_e3157, _e3160))))) * 0.31830987f));
                let _e3197 = (_e862 * ((_e752 * ((((max(((_e2985 + (_e2997 * _e3028)) - ((_e2999 - (_e2999 * _e926)) * _e3021)), 0f) * _e767) * _e3076) * _e3114) * _e766)) + (_e752 * (((_e947 * _e776) * _e3184) * _e766))));
                let _e3198 = (_e864 * ((_e757 * ((((max(((_e2986 + (_e3001 * _e3028)) - ((_e3003 - (_e3003 * _e927)) * _e3021)), 0f) * _e767) * _e3076) * _e3114) * _e766)) + (_e757 * (((_e947 * _e777) * _e3184) * _e766))));
                let _e3199 = (_e866 * ((_e762 * ((((max(((_e2987 + (_e3005 * _e3028)) - ((_e3007 - (_e3007 * _e928)) * _e3021)), 0f) * _e767) * _e3076) * _e3114) * _e766)) + (_e762 * (((_e947 * _e778) * _e3184) * _e766))));
                if (_e869 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1087;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1085;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1083;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1081;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1079;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1077;
                } else {
                    let _e3206 = mix(_e925, _e779, _e765);
                    let _e3207 = mix(_e925, _e780, _e765);
                    let _e3208 = mix(_e925, _e781, _e765);
                    let _e3212 = pow(abs(0.85714287f), 5f);
                    let _e3216 = select(_e3212, -(_e3212), (0.85714287f < 0f));
                    let _e3218 = (1f - _e3206);
                    let _e3220 = (_e3206 + (_e3218 * _e3216));
                    let _e3222 = (1f - _e3207);
                    let _e3224 = (_e3207 + (_e3222 * _e3216));
                    let _e3226 = (1f - _e3208);
                    let _e3228 = (_e3208 + (_e3226 * _e3216));
                    let _e3242 = ((_e2917 * pow(abs(_e2945), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3245 = pow(abs(_e2945), 5f);
                    let _e3249 = select(_e3245, -(_e3245), (_e2945 < 0f));
                    let _e3272 = (_e929 * sqrt(_e936));
                    let _e3275 = (_e931 * (_e929 * sqrt(_e936)));
                    let _e3278 = dot(vec3<f32>(_e2892, _e2893, _e2894), vec3<f32>(_e549, _e550, _e551));
                    let _e3281 = dot(vec3<f32>(_e2892, _e2893, _e2894), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3283 = (_e3272 * _e3272);
                    let _e3286 = (_e3275 * _e3275);
                    let _e3289 = (_e3068 + (((_e3278 * _e3278) / _e3283) + ((_e3281 * _e3281) / _e3286)));
                    let _e3296 = (1f / (_e3289 * (((_e3272 * 3.1415927f) * _e3275) * _e3289)));
                    let _e3299 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3302 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3305 = dot(vec3<f32>(_e2876, _e2877, _e2878), vec3<f32>(_e549, _e550, _e551));
                    let _e3308 = dot(vec3<f32>(_e2876, _e2877, _e2878), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3333 = (0.5f / max(((_e195 * sqrt(max((_e3094 + ((_e3283 * (_e3305 * _e3305)) + (_e3286 * (_e3308 * _e3308)))), 0.000001f))) + (_e2901 * sqrt(max((_e695 + ((_e3283 * (_e3299 * _e3299)) + (_e3286 * (_e3302 * _e3302)))), 0.000001f)))), 0.000001f));
                    let _e3349 = (_e862 * (_e752 * ((((max(((_e3206 + (_e3218 * _e3249)) - ((_e3220 - (_e3220 * _e926)) * _e3242)), 0f) * _e767) * _e3296) * _e3333) * _e766)));
                    let _e3350 = (_e864 * (_e757 * ((((max(((_e3207 + (_e3222 * _e3249)) - ((_e3224 - (_e3224 * _e927)) * _e3242)), 0f) * _e767) * _e3296) * _e3333) * _e766)));
                    let _e3351 = (_e866 * (_e762 * ((((max(((_e3208 + (_e3226 * _e3249)) - ((_e3228 - (_e3228 * _e928)) * _e3242)), 0f) * _e767) * _e3296) * _e3333) * _e766)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1087 + (_e2053 * (_e2901 * _e3349)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1085 + (_e2055 * (_e2901 * _e3350)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1083 + (_e2057 * (_e2901 * _e3351)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1081 + (_e2053 * (_e2901 * (_e3197 - _e3349))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1079 + (_e2055 * (_e2901 * (_e3198 - _e3350))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1077 + (_e2057 * (_e2901 * (_e3199 - _e3351))));
                }
                let _e3380 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3382 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3384 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e3386 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3388 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3390 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e787 {
                    let _e3393 = pow(abs(_e2945), 5f);
                    let _e3401 = (_e975 * sqrt(_e982));
                    let _e3404 = (_e977 * (_e975 * sqrt(_e982)));
                    let _e3407 = dot(vec3<f32>(_e2892, _e2893, _e2894), vec3<f32>(_e549, _e550, _e551));
                    let _e3410 = dot(vec3<f32>(_e2892, _e2893, _e2894), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3412 = (_e3401 * _e3401);
                    let _e3415 = (_e3404 * _e3404);
                    let _e3418 = (_e3068 + (((_e3407 * _e3407) / _e3412) + ((_e3410 * _e3410) / _e3415)));
                    let _e3428 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3431 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3434 = dot(vec3<f32>(_e2876, _e2877, _e2878), vec3<f32>(_e549, _e550, _e551));
                    let _e3437 = dot(vec3<f32>(_e2876, _e2877, _e2878), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3464 = ((_e972 + ((1f - _e972) * select(_e3393, -(_e3393), (_e2945 < 0f)))) * ((1f / (_e3418 * (((_e3401 * 3.1415927f) * _e3404) * _e3418))) * (0.5f / max(((_e195 * sqrt(max((_e3094 + ((_e3412 * (_e3434 * _e3434)) + (_e3415 * (_e3437 * _e3437)))), 0.000001f))) + (_e2901 * sqrt(max((_e695 + ((_e3412 * (_e3428 * _e3428)) + (_e3415 * (_e3431 * _e3431)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3464 * bitcast<f32>(_e452)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3464 * bitcast<f32>(_e457)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3464 * bitcast<f32>(_e462)) * _e763);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3481 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3483 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3485 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e986 <= 0f)) {
                    let _e3488 = (((_e991 + -1f) * _e3068) + 1f);
                    let _e3509 = ((_e2917 * ((1f / ((_e991 * (((1f / _e195) + (1f / _e2901)) + -2f)) + 1f)) * (_e991 / ((_e3488 * _e3488) * 3.1415927f)))) / max(((_e195 * 4f) * _e2901), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3509 * bitcast<f32>(_e417)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3509 * bitcast<f32>(_e422)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3509 * bitcast<f32>(_e427)) * _e986);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3526 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3528 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3530 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1001 <= 0f)) {
                    let _e3532 = (_e929 * sqrt(_e936));
                    if !((_e1002 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e327), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e332), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e337), 0.000001f))) / _e1002);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3552 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3554 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3556 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3559 = pow(abs(_e1023), 5f);
                    let _e3568 = (_e3532 * _e3532);
                    let _e3573 = ((_e3068 * (_e3568 + -1f)) + 1f);
                    let _e3579 = (1f - _e3568);
                    let _e3598 = ((1f - (_e925 + ((1f - _e925) * select(_e3559, -(_e3559), (_e1023 < 0f))))) * ((_e3568 / (_e3573 * (_e3573 * 3.1415927f))) * (0.5f / max(((_e195 * sqrt(max((_e3568 + (_e3094 * _e3579)), 0.000001f))) + (_e2901 * sqrt(max((_e3568 + (_e695 * _e3579)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1002 * -(_e3552))) * _e3598) * bitcast<f32>(_e327)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1002 * -(_e3554))) * _e3598) * bitcast<f32>(_e332)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1002 * -(_e3556))) * _e3598) * bitcast<f32>(_e337)) * _e1001);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3627 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3629 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3631 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e768 <= 0f)) {
                    let _e3636 = length(vec3<f32>((_e942 - _e3140), (_e943 - _e3141), (_e944 - _e3142)));
                    let _e3638 = sqrt(3f);
                    let _e3661 = -(_e3636);
                    let _e3669 = (max(((clamp(((_e195 * _e2901) + (((_e699 + max((1f - _e3094), 0f)) - (_e3636 * _e3636)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e377)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e372)), 0.000001f)) * _e3638) * _e3661)) * _e3669) * _e782) * _e768);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e397)), 0.000001f)) * _e3638) * _e3661)) * _e3669) * _e783) * _e768);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e402)), 0.000001f)) * _e3638) * _e3661)) * _e3669) * _e784) * _e768);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3689 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3691 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3693 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1093 + (_e2053 * (_e2901 * (((_e3197 + _e3481) + (_e3526 + _e3627)) + _e3689))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1091 + (_e2055 * (_e2901 * (((_e3198 + _e3483) + (_e3528 + _e3629)) + _e3691))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1089 + (_e2057 * (_e2901 * (((_e3199 + _e3485) + (_e3530 + _e3631)) + _e3693))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3380;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3382;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3384;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3386;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3388;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3390;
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
            let _e3734 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3734;
            let _e3737 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3737;
            let _e3740 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3740;
            let _e3743 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3743;
            let _e3746 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3746;
            let _e3749 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3749;
            let _e3752 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3752;
            let _e3755 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3755;
            let _e3758 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3758;
            let _e3761 = (_e1075 + 1u);
            if (_e3761 == _e885) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3734;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3737;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3740;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3743;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3746;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3749;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3752;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3755;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3758;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2817;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2817;
                k_u002e_sroa_u002e_0_u002e_0_ = _e3761;
                diff_acc_u002e_sroa_u002e_9_ = _e3758;
                diff_acc_u002e_sroa_u002e_6_ = _e3755;
                diff_acc_u002e_sroa_u002e_0_ = _e3752;
                spec_acc_u002e_sroa_u002e_9_ = _e3749;
                spec_acc_u002e_sroa_u002e_6_ = _e3746;
                spec_acc_u002e_sroa_u002e_0_ = _e3743;
                lo_u002e_sroa_u002e_9_ = _e3740;
                lo_u002e_sroa_u002e_6_ = _e3737;
                lo_u002e_sroa_u002e_0_ = _e3734;
                continue;
            }
        }
    }
    let _e3805 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3807 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3809 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3811 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3813 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3815 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3817 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3819 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3821 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3823 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3833 = uniform_struct_0_1_.f0_.x;
    let _e3837 = uniform_struct_0_1_.f0_.y;
    let _e3841 = uniform_struct_0_1_.f0_.z;
    let _e3845 = (_e680.x * (mix(_e776, (_e776 * _e767), _e765) * _e3833));
    let _e3846 = (_e680.x * (mix(_e777, (_e777 * _e767), _e765) * _e3837));
    let _e3847 = (_e680.x * (mix(_e778, (_e778 * _e767), _e765) * _e3841));
    let _e3848 = bitcast<f32>(_e487);
    if !((_e3848 <= 0f)) {
        let _e3855 = (_e3848 * bitcast<f32>(_e492));
        let _e3856 = (_e3848 * bitcast<f32>(_e497));
        let _e3857 = (_e3848 * bitcast<f32>(_e502));
        let _e3859 = (1f - _e195);
        let _e3862 = pow(abs(_e3859), 5f);
        let _e3872 = ((1f - _e763) + ((1f - select(_e3862, -(_e3862), (_e3859 < 0f))) * _e763));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3855 + ((((_e3855 * bitcast<f32>(_e452)) * _e3872) - _e3855) * _e763));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e3856 + ((((_e3856 * bitcast<f32>(_e457)) * _e3872) - _e3856) * _e763));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e3857 + ((((_e3857 * bitcast<f32>(_e462)) * _e3872) - _e3857) * _e763));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e3901 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e3903 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e3905 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e3906 = bitcast<f32>(_e282);
    let _e3911 = ((_e3906 + -1f) / (_e3906 + 1f));
    let _e3912 = (_e3911 * _e3911);
    let _e3920 = (dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e186, _e187, _e188)) * 2f);
    let _e3929 = uniform_struct_0_1_.f4_;
    let _e3934 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e164 * _e3920) - _e186), ((_e165 * _e3920) - _e187), ((_e166 * _e3920) - _e188)), (_e274 * _e3929));
    let _e3940 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e164, _e165, _e166));
    let _e3946 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e195, _e274));
    let _e3951 = uniform_struct_0_1_.f3_;
    let _e3953 = (1f - _e765);
    let _e3963 = (_e3934.x * ((mix(_e3912, _e779, _e765) * _e3946.x) + _e3946.y));
    let _e3964 = (_e3934.y * ((mix(_e3912, _e780, _e765) * _e3946.x) + _e3946.y));
    let _e3965 = (_e3934.z * ((mix(_e3912, _e781, _e765) * _e3946.x) + _e3946.y));
    let _e3969 = max((1f - _e3946.y), 0f);
    let _e3982 = (_e680.x * (_e3951 * (_e3963 + (((_e3953 * _e776) * _e3940.x) * _e3969))));
    let _e3983 = (_e680.x * (_e3951 * (_e3964 + (((_e3953 * _e777) * _e3940.y) * _e3969))));
    let _e3984 = (_e680.x * (_e3951 * (_e3965 + (((_e3953 * _e778) * _e3940.z) * _e3969))));
    let _e3997 = !((bitcast<f32>(_e517) >= 0.5f));
    let _e3998 = select(_e3901, (((_e3805 + _e3845) + _e3901) + _e3982), _e3997);
    let _e3999 = select(_e3903, (((_e3807 + _e3846) + _e3903) + _e3983), _e3997);
    let _e4000 = select(_e3905, (((_e3809 + _e3847) + _e3905) + _e3984), _e3997);
    let _e4004 = ((_e3998 <= _e3998) && (0f <= 0f));
    if _e4004 {
        if (abs(_e3998) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e3998;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4014 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4018 = ((_e3999 <= _e3999) && (0f <= 0f));
    if _e4018 {
        if (abs(_e3999) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e3999;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4028 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4032 = ((_e4000 <= _e4000) && (0f <= 0f));
    if _e4032 {
        if (abs(_e4000) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4000;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4042 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4004 {
        if !((abs(_e3998) < 100000000000000000000f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4054 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4018 {
        if !((abs(_e3999) < 100000000000000000000f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4066 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4032 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4070 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4075 = select(0f, 1f, (_e869 == 7u));
        let _e4095 = select(0f, 1f, (_e869 == 3u));
        let _e4100 = select(0f, 1f, (_e869 == 2u));
        let _e4105 = select(0f, 1f, (_e869 == 1u));
        let _e4110 = select(0f, 1f, (_e869 == 0u));
        let _e4112 = (_e3951 * _e3965);
        let _e4116 = (_e3951 * _e3964);
        let _e4120 = (_e3951 * _e3963);
        let _e4125 = select(_e4070, _e4066, (_e4066 > _e4070));
        let _e4127 = select(_e4125, _e4054, (_e4054 > _e4125));
        let _e4138 = select(0f, 1f, (dot(vec3<f32>(_e4014, _e4028, _e4042), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4172 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e4176 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e4180 = (select(0f, 1f, (_e869 == 6u)) * _e3823);
        fragment_out = vec4<f32>(((_e4180 + (_e4176 + (_e4172 + ((_e4095 * ((_e3817 + _e3845) + (_e3982 - _e4120))) + ((_e4100 * _e4120) + ((_e4105 * _e3811) + (_e4110 * _e4014))))))) + (_e4075 * mix(mix(_e4014, 1f, _e4138), 1f, _e4127))), ((_e4180 + (_e4176 + (_e4172 + ((_e4095 * ((_e3819 + _e3846) + (_e3983 - _e4116))) + ((_e4100 * _e4116) + ((_e4105 * _e3813) + (_e4110 * _e4028))))))) + (_e4075 * mix(mix(_e4028, 0f, _e4138), 0f, _e4127))), ((_e4180 + (_e4176 + (_e4172 + ((_e4095 * ((_e3821 + _e3847) + (_e3984 - _e4112))) + ((_e4100 * _e4112) + ((_e4105 * _e3815) + (_e4110 * _e4042))))))) + (_e4075 * mix(mix(_e4042, 0f, _e4138), 1f, _e4127))), bitcast<f32>(_e507));
        let _e4193 = fragment_out;
        return _e4193;
    }
    if !((abs(_e4000) < 100000000000000000000f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4201 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4206 = select(0f, 1f, (_e869 == 7u));
        let _e4226 = select(0f, 1f, (_e869 == 3u));
        let _e4231 = select(0f, 1f, (_e869 == 2u));
        let _e4236 = select(0f, 1f, (_e869 == 1u));
        let _e4241 = select(0f, 1f, (_e869 == 0u));
        let _e4243 = (_e3951 * _e3965);
        let _e4247 = (_e3951 * _e3964);
        let _e4251 = (_e3951 * _e3963);
        let _e4256 = select(_e4201, _e4066, (_e4066 > _e4201));
        let _e4258 = select(_e4256, _e4054, (_e4054 > _e4256));
        let _e4269 = select(0f, 1f, (dot(vec3<f32>(_e4014, _e4028, _e4042), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4303 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e4307 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e4311 = (select(0f, 1f, (_e869 == 6u)) * _e3823);
        fragment_out = vec4<f32>(((_e4311 + (_e4307 + (_e4303 + ((_e4226 * ((_e3817 + _e3845) + (_e3982 - _e4251))) + ((_e4231 * _e4251) + ((_e4236 * _e3811) + (_e4241 * _e4014))))))) + (_e4206 * mix(mix(_e4014, 1f, _e4269), 1f, _e4258))), ((_e4311 + (_e4307 + (_e4303 + ((_e4226 * ((_e3819 + _e3846) + (_e3983 - _e4247))) + ((_e4231 * _e4247) + ((_e4236 * _e3813) + (_e4241 * _e4028))))))) + (_e4206 * mix(mix(_e4028, 0f, _e4269), 0f, _e4258))), ((_e4311 + (_e4307 + (_e4303 + ((_e4226 * ((_e3821 + _e3847) + (_e3984 - _e4243))) + ((_e4231 * _e4243) + ((_e4236 * _e3815) + (_e4241 * _e4042))))))) + (_e4206 * mix(mix(_e4042, 0f, _e4269), 1f, _e4258))), bitcast<f32>(_e507));
        let _e4324 = fragment_out;
        return _e4324;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4328 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4333 = select(0f, 1f, (_e869 == 7u));
    let _e4353 = select(0f, 1f, (_e869 == 3u));
    let _e4358 = select(0f, 1f, (_e869 == 2u));
    let _e4363 = select(0f, 1f, (_e869 == 1u));
    let _e4368 = select(0f, 1f, (_e869 == 0u));
    let _e4370 = (_e3951 * _e3965);
    let _e4374 = (_e3951 * _e3964);
    let _e4378 = (_e3951 * _e3963);
    let _e4383 = select(_e4328, _e4066, (_e4066 > _e4328));
    let _e4385 = select(_e4383, _e4054, (_e4054 > _e4383));
    let _e4396 = select(0f, 1f, (dot(vec3<f32>(_e4014, _e4028, _e4042), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e4430 = (_e274 * select(0f, 1f, (_e869 == 4u)));
    let _e4434 = (select(0f, 1f, (_e869 == 5u)) * _e765);
    let _e4438 = (select(0f, 1f, (_e869 == 6u)) * _e3823);
    fragment_out = vec4<f32>(((_e4438 + (_e4434 + (_e4430 + ((_e4353 * ((_e3817 + _e3845) + (_e3982 - _e4378))) + ((_e4358 * _e4378) + ((_e4363 * _e3811) + (_e4368 * _e4014))))))) + (_e4333 * mix(mix(_e4014, 1f, _e4396), 1f, _e4385))), ((_e4438 + (_e4434 + (_e4430 + ((_e4353 * ((_e3819 + _e3846) + (_e3983 - _e4374))) + ((_e4358 * _e4374) + ((_e4363 * _e3813) + (_e4368 * _e4028))))))) + (_e4333 * mix(mix(_e4028, 0f, _e4396), 0f, _e4385))), ((_e4438 + (_e4434 + (_e4430 + ((_e4353 * ((_e3821 + _e3847) + (_e3984 - _e4370))) + ((_e4358 * _e4370) + ((_e4363 * _e3815) + (_e4368 * _e4042))))))) + (_e4333 * mix(mix(_e4042, 0f, _e4396), 1f, _e4385))), bitcast<f32>(_e507));
    let _e4451 = fragment_out;
    return _e4451;
}
