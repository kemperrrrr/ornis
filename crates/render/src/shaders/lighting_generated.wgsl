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
    var vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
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
                    let _e1941 = storage_0_20_[_e1688];
                    let _e1947 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e1908, _e1910, _e1912), u32(bitcast<f32>(_e1941)), (((_e1928 / _e1930) - ((_e1928 * 0.1f) / (select(_e1916, _e1917, (_e1917 > _e1916)) * _e1930))) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1891 * _e1947);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e1893 * _e1947);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e1895 * _e1947);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1891;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1893;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1895;
                }
            }
            let _e1958 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e1960 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e1962 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e869 == 6u) {
                let _e1965 = storage_0_20_[_e1104];
                let _e1966 = bitcast<f32>(_e1965);
                let _e1969 = storage_0_20_[_e1138];
                let _e1973 = storage_0_20_[_e1688];
                let _e1978 = select(1f, 0f, (_e1966 < 0.5f));
                if (((1f - _e1978) * select(1f, 0f, (bitcast<f32>(_e1969) < 0.5f))) > 0.5f) {
                    let _e1995 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2000 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2005 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2008 = dot(vec3<f32>((_e129 - _e170), (_e130 - _e174), (_e131 - _e178)), vec3<f32>(_e1995, _e2000, _e2005));
                    let _e2013 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2018 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2023 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2028 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2032 = uniform_struct_0_1_.f6_.f3_;
                    let _e2036 = select(1f, 0f, (_e2008 < _e2018));
                    let _e2040 = select(1f, 0f, (_e2008 < _e2023));
                    let _e2044 = select(1f, 0f, (_e2008 < _e2028));
                    let _e2047 = u32(((_e2036 + _e2040) + _e2044));
                    let _e2050 = mix(mix(mix(_e2018, _e2023, _e2036), _e2028, _e2040), _e2032, _e2044);
                    let _e2060 = uniform_struct_0_1_.f6_.f0_[_e2047].f0_.x;
                    let _e2067 = uniform_struct_0_1_.f6_.f0_[_e2047].f1_.x;
                    let _e2074 = uniform_struct_0_1_.f6_.f0_[_e2047].f2_.x;
                    let _e2081 = uniform_struct_0_1_.f6_.f0_[_e2047].f3_.x;
                    let _e2094 = uniform_struct_0_1_.f6_.f0_[_e2047].f0_.y;
                    let _e2101 = uniform_struct_0_1_.f6_.f0_[_e2047].f1_.y;
                    let _e2108 = uniform_struct_0_1_.f6_.f0_[_e2047].f2_.y;
                    let _e2115 = uniform_struct_0_1_.f6_.f0_[_e2047].f3_.y;
                    let _e2128 = uniform_struct_0_1_.f6_.f0_[_e2047].f0_.z;
                    let _e2135 = uniform_struct_0_1_.f6_.f0_[_e2047].f1_.z;
                    let _e2142 = uniform_struct_0_1_.f6_.f0_[_e2047].f2_.z;
                    let _e2149 = uniform_struct_0_1_.f6_.f0_[_e2047].f3_.z;
                    let _e2162 = uniform_struct_0_1_.f6_.f0_[_e2047].f0_.w;
                    let _e2169 = uniform_struct_0_1_.f6_.f0_[_e2047].f1_.w;
                    let _e2176 = uniform_struct_0_1_.f6_.f0_[_e2047].f2_.w;
                    let _e2183 = uniform_struct_0_1_.f6_.f0_[_e2047].f3_.w;
                    let _e2189 = (_e2183 + (((_e129 * _e2162) + (_e130 * _e2169)) + (_e131 * _e2176)));
                    let _e2206 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2081 + (((_e129 * _e2060) + (_e130 * _e2067)) + (_e131 * _e2074))) / _e2189) * 0.5f) + 0.5f), (0.5f - (((_e2115 + (((_e129 * _e2094) + (_e130 * _e2101)) + (_e131 * _e2108))) / _e2189) * 0.5f))), _e2047, (((_e2149 + (((_e129 * _e2128) + (_e130 * _e2135)) + (_e131 * _e2142))) / _e2189) + -0.001f));
                    if (_e2047 < 3u) {
                        let _e2211 = ((_e2050 - mix(mix(mix(_e2013, _e2018, _e2036), _e2023, _e2040), _e2028, _e2044)) * 0.08f);
                        let _e2217 = ((_e2050 - _e2008) / select(_e2211, 0.000001f, (_e2211 < 0.000001f)));
                        let _e2221 = select(_e2217, 0f, (_e2217 < 0f));
                        let _e2227 = (_e2047 + 1u);
                        let _e2234 = uniform_struct_0_1_.f6_.f0_[_e2227].f0_.x;
                        let _e2241 = uniform_struct_0_1_.f6_.f0_[_e2227].f1_.x;
                        let _e2248 = uniform_struct_0_1_.f6_.f0_[_e2227].f2_.x;
                        let _e2255 = uniform_struct_0_1_.f6_.f0_[_e2227].f3_.x;
                        let _e2268 = uniform_struct_0_1_.f6_.f0_[_e2227].f0_.y;
                        let _e2275 = uniform_struct_0_1_.f6_.f0_[_e2227].f1_.y;
                        let _e2282 = uniform_struct_0_1_.f6_.f0_[_e2227].f2_.y;
                        let _e2289 = uniform_struct_0_1_.f6_.f0_[_e2227].f3_.y;
                        let _e2302 = uniform_struct_0_1_.f6_.f0_[_e2227].f0_.z;
                        let _e2309 = uniform_struct_0_1_.f6_.f0_[_e2227].f1_.z;
                        let _e2316 = uniform_struct_0_1_.f6_.f0_[_e2227].f2_.z;
                        let _e2323 = uniform_struct_0_1_.f6_.f0_[_e2227].f3_.z;
                        let _e2336 = uniform_struct_0_1_.f6_.f0_[_e2227].f0_.w;
                        let _e2343 = uniform_struct_0_1_.f6_.f0_[_e2227].f1_.w;
                        let _e2350 = uniform_struct_0_1_.f6_.f0_[_e2227].f2_.w;
                        let _e2357 = uniform_struct_0_1_.f6_.f0_[_e2227].f3_.w;
                        let _e2363 = (_e2357 + (((_e129 * _e2336) + (_e130 * _e2343)) + (_e131 * _e2350)));
                        let _e2380 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2255 + (((_e129 * _e2234) + (_e130 * _e2241)) + (_e131 * _e2248))) / _e2363) * 0.5f) + 0.5f), (0.5f - (((_e2289 + (((_e129 * _e2268) + (_e130 * _e2275)) + (_e131 * _e2282))) / _e2363) * 0.5f))), _e2227, (((_e2323 + (((_e129 * _e2302) + (_e130 * _e2309)) + (_e131 * _e2316))) / _e2363) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_ = mix(_e2380, _e2206, select(_e2221, 1f, (_e2221 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2206;
                    }
                } else {
                    if (bitcast<f32>(_e1973) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_ = 1f;
                    } else {
                        if ((_e1966 < 1.5f) & (_e1978 > 0.5f)) {
                            let _e2394 = storage_0_20_[_e1110];
                            let _e2397 = storage_0_20_[_e1115];
                            let _e2400 = storage_0_20_[_e1120];
                            let _e2402 = (_e129 - bitcast<f32>(_e2394));
                            let _e2404 = (_e130 - bitcast<f32>(_e2397));
                            let _e2406 = (_e131 - bitcast<f32>(_e2400));
                            let _e2407 = abs(_e2402);
                            let _e2408 = abs(_e2404);
                            let _e2410 = select(_e2407, _e2408, (_e2408 > _e2407));
                            let _e2411 = abs(_e2406);
                            let _e2416 = storage_0_20_[_e1138];
                            let _e2422 = select(bitcast<f32>(_e2416), 1f, (bitcast<f32>(_e2416) < 1f));
                            let _e2424 = (_e2422 + -0.1f);
                            let _e2435 = storage_0_20_[_e1688];
                            let _e2441 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2402, _e2404, _e2406), u32(bitcast<f32>(_e2435)), (((_e2422 / _e2424) - ((_e2422 * 0.1f) / (select(_e2410, _e2411, (_e2411 > _e2410)) * _e2424))) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2441;
                        } else {
                            let _e2447 = storage_0_20_[(_e1104 + 20u)];
                            let _e2453 = storage_0_20_[(_e1104 + 24u)];
                            let _e2459 = storage_0_20_[(_e1104 + 28u)];
                            let _e2465 = storage_0_20_[(_e1104 + 32u)];
                            let _e2477 = storage_0_20_[(_e1104 + 21u)];
                            let _e2483 = storage_0_20_[(_e1104 + 25u)];
                            let _e2489 = storage_0_20_[(_e1104 + 29u)];
                            let _e2495 = storage_0_20_[(_e1104 + 33u)];
                            let _e2507 = storage_0_20_[(_e1104 + 22u)];
                            let _e2513 = storage_0_20_[(_e1104 + 26u)];
                            let _e2519 = storage_0_20_[(_e1104 + 30u)];
                            let _e2525 = storage_0_20_[(_e1104 + 34u)];
                            let _e2537 = storage_0_20_[(_e1104 + 23u)];
                            let _e2543 = storage_0_20_[(_e1104 + 27u)];
                            let _e2549 = storage_0_20_[(_e1104 + 31u)];
                            let _e2555 = storage_0_20_[(_e1104 + 35u)];
                            let _e2562 = ((((_e129 * bitcast<f32>(_e2537)) + (_e130 * bitcast<f32>(_e2543))) + (_e131 * bitcast<f32>(_e2549))) + bitcast<f32>(_e2555));
                            let _e2567 = (((((((_e129 * bitcast<f32>(_e2447)) + (_e130 * bitcast<f32>(_e2453))) + (_e131 * bitcast<f32>(_e2459))) + bitcast<f32>(_e2465)) / _e2562) * 0.5f) + 0.5f);
                            let _e2572 = (0.5f - ((((((_e129 * bitcast<f32>(_e2477)) + (_e130 * bitcast<f32>(_e2483))) + (_e131 * bitcast<f32>(_e2489))) + bitcast<f32>(_e2495)) / _e2562) * 0.5f));
                            let _e2577 = storage_0_20_[(_e1104 | 3u)];
                            let _e2578 = bitcast<f32>(_e2577);
                            let _e2581 = storage_0_20_[_e1688];
                            if (_e2578 > 0f) {
                                let _e2590 = storage_0_20_[(_e1104 | 1u)];
                                let _e2596 = storage_0_20_[(_e1104 | 2u)];
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((_e2572 * _e2578) + bitcast<f32>(_e2596));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((_e2567 * _e2578) + bitcast<f32>(_e2590));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2581));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e2572;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e2567;
                            }
                            let _e2610 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2612 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2614 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2621 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2614, _e2612), _e2610, ((((((_e129 * bitcast<f32>(_e2507)) + (_e130 * bitcast<f32>(_e2513))) + (_e131 * bitcast<f32>(_e2519))) + bitcast<f32>(_e2525)) / _e2562) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2621;
                        }
                    }
                }
                let _e2624 = _0_u002e_sroa_u002e_0_u002e_0_;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2624, _e1073, (_e1073 < _e2624));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1073;
            }
            let _e2630 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2630;
            let _e2634 = storage_0_20_[_e1110];
            let _e2637 = storage_0_20_[_e1115];
            let _e2640 = storage_0_20_[_e1120];
            let _e2642 = (bitcast<f32>(_e2634) - _e129);
            let _e2644 = (bitcast<f32>(_e2637) - _e130);
            let _e2646 = (bitcast<f32>(_e2640) - _e131);
            let _e2649 = storage_0_20_[_e1104];
            let _e2655 = select(1f, 0f, (bitcast<f32>(_e2649) < 0.5f));
            let _e2658 = storage_0_20_[_e1194];
            let _e2661 = storage_0_20_[_e1199];
            let _e2664 = storage_0_20_[_e1204];
            let _e2665 = bitcast<f32>(_e2658);
            let _e2666 = bitcast<f32>(_e2661);
            let _e2667 = bitcast<f32>(_e2664);
            let _e2671 = (1f / length(vec3<f32>(_e2665, _e2666, _e2667)));
            let _e2678 = (1f / length(vec3<f32>(_e2642, _e2644, _e2646)));
            let _e2682 = mix((_e2671 * _e2665), (_e2642 * _e2678), _e2655);
            let _e2683 = mix((_e2671 * _e2666), (_e2644 * _e2678), _e2655);
            let _e2684 = mix((_e2671 * _e2667), (_e2646 * _e2678), _e2655);
            let _e2688 = (1f / length(vec3<f32>(_e2682, _e2683, _e2684)));
            let _e2689 = (_e2682 * _e2688);
            let _e2690 = (_e2683 * _e2688);
            let _e2691 = (_e2684 * _e2688);
            let _e2696 = ((_e186 + _e2689) + 0f);
            let _e2698 = ((_e187 + _e2690) + 0f);
            let _e2700 = ((_e188 + _e2691) + 0.000001f);
            let _e2704 = (1f / length(vec3<f32>(_e2696, _e2698, _e2700)));
            let _e2705 = (_e2704 * _e2696);
            let _e2706 = (_e2704 * _e2698);
            let _e2707 = (_e2704 * _e2700);
            let _e2710 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2689, _e2690, _e2691));
            let _e2714 = select(_e2710, 0.000001f, (_e2710 < 0.000001f));
            if (_e2714 > 0.000001f) {
                let _e2719 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2705, _e2706, _e2707));
                let _e2723 = select(_e2719, 0.000001f, (_e2719 < 0.000001f));
                let _e2726 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e2705, _e2706, _e2707));
                let _e2730 = select(_e2726, 0.000001f, (_e2726 < 0.000001f));
                let _e2731 = mix(_e925, _e779, _e765);
                let _e2732 = mix(_e925, _e780, _e765);
                let _e2733 = mix(_e925, _e781, _e765);
                let _e2737 = pow(abs(0.85714287f), 5f);
                let _e2741 = select(_e2737, -(_e2737), (0.85714287f < 0f));
                let _e2743 = (1f - _e2731);
                let _e2745 = (_e2731 + (_e2743 * _e2741));
                let _e2747 = (1f - _e2732);
                let _e2749 = (_e2732 + (_e2747 * _e2741));
                let _e2751 = (1f - _e2733);
                let _e2753 = (_e2733 + (_e2751 * _e2741));
                let _e2758 = (1f - _e2730);
                let _e2769 = ((_e2730 * pow(abs(_e2758), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2772 = pow(abs(_e2758), 5f);
                let _e2776 = select(_e2772, -(_e2772), (_e2758 < 0f));
                let _e2798 = mix(_e925, _e779, _e765);
                let _e2799 = mix(_e925, _e780, _e765);
                let _e2800 = mix(_e925, _e781, _e765);
                let _e2804 = pow(abs(0.85714287f), 5f);
                let _e2808 = select(_e2804, -(_e2804), (0.85714287f < 0f));
                let _e2810 = (1f - _e2798);
                let _e2812 = (_e2798 + (_e2810 * _e2808));
                let _e2814 = (1f - _e2799);
                let _e2816 = (_e2799 + (_e2814 * _e2808));
                let _e2818 = (1f - _e2800);
                let _e2820 = (_e2800 + (_e2818 * _e2808));
                let _e2834 = ((_e2730 * pow(abs(_e2758), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2837 = pow(abs(_e2758), 5f);
                let _e2841 = select(_e2837, -(_e2837), (_e2758 < 0f));
                let _e2864 = (_e929 * sqrt(_e936));
                let _e2867 = (_e931 * (_e929 * sqrt(_e936)));
                let _e2870 = dot(vec3<f32>(_e2705, _e2706, _e2707), vec3<f32>(_e549, _e550, _e551));
                let _e2873 = dot(vec3<f32>(_e2705, _e2706, _e2707), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e2875 = (_e2864 * _e2864);
                let _e2878 = (_e2867 * _e2867);
                let _e2881 = (_e2723 * _e2723);
                let _e2882 = (_e2881 + (((_e2870 * _e2870) / _e2875) + ((_e2873 * _e2873) / _e2878)));
                let _e2889 = (1f / (_e2882 * (((_e2864 * 3.1415927f) * _e2867) * _e2882)));
                let _e2892 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                let _e2895 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e2898 = dot(vec3<f32>(_e2689, _e2690, _e2691), vec3<f32>(_e549, _e550, _e551));
                let _e2901 = dot(vec3<f32>(_e2689, _e2690, _e2691), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e2907 = (_e2714 * _e2714);
                let _e2927 = (0.5f / max(((_e195 * sqrt(max((_e2907 + ((_e2875 * (_e2898 * _e2898)) + (_e2878 * (_e2901 * _e2901)))), 0.000001f))) + (_e2714 * sqrt(max((_e695 + ((_e2875 * (_e2892 * _e2892)) + (_e2878 * (_e2895 * _e2895)))), 0.000001f)))), 0.000001f));
                let _e2946 = (1f / length(vec3<f32>(_e942, _e943, _e944)));
                let _e2953 = (_e2689 - (_e164 * _e2714));
                let _e2954 = (_e2690 - (_e165 * _e2714));
                let _e2955 = (_e2691 - (_e166 * _e2714));
                let _e2959 = (1f / length(vec3<f32>(_e2953, _e2954, _e2955)));
                let _e2965 = dot(vec3<f32>((_e942 * _e2946), (_e943 * _e2946), (_e944 * _e2946)), vec3<f32>((_e2953 * _e2959), (_e2954 * _e2959), (_e2955 * _e2959)));
                let _e2970 = acos(max(_e195, 0f));
                let _e2973 = acos(max(_e2714, 0f));
                let _e2997 = (max((1f - dot(vec3<f32>((max(((_e2731 + (_e2743 * _e2776)) - ((_e2745 - (_e2745 * _e926)) * _e2769)), 0f) * _e767), (max(((_e2732 + (_e2747 * _e2776)) - ((_e2749 - (_e2749 * _e927)) * _e2769)), 0f) * _e767), (max(((_e2733 + (_e2751 * _e2776)) - ((_e2753 - (_e2753 * _e928)) * _e2769)), 0f) * _e767)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e953 * 0.5f) / (_e953 + 0.57f))) + (tan(min(_e2970, _e2973)) * ((((_e953 * 0.45f) / (_e953 + 0.09f)) * select(0f, _e2965, (_e2965 > 0f))) * sin(max(_e2970, _e2973))))) * 0.31830987f));
                let _e3010 = (_e862 * ((_e752 * ((((max(((_e2798 + (_e2810 * _e2841)) - ((_e2812 - (_e2812 * _e926)) * _e2834)), 0f) * _e767) * _e2889) * _e2927) * _e766)) + (_e752 * (((_e947 * _e776) * _e2997) * _e766))));
                let _e3011 = (_e864 * ((_e757 * ((((max(((_e2799 + (_e2814 * _e2841)) - ((_e2816 - (_e2816 * _e927)) * _e2834)), 0f) * _e767) * _e2889) * _e2927) * _e766)) + (_e757 * (((_e947 * _e777) * _e2997) * _e766))));
                let _e3012 = (_e866 * ((_e762 * ((((max(((_e2800 + (_e2818 * _e2841)) - ((_e2820 - (_e2820 * _e928)) * _e2834)), 0f) * _e767) * _e2889) * _e2927) * _e766)) + (_e762 * (((_e947 * _e778) * _e2997) * _e766))));
                if (_e869 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1087;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1085;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1083;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1081;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1079;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1077;
                } else {
                    let _e3019 = mix(_e925, _e779, _e765);
                    let _e3020 = mix(_e925, _e780, _e765);
                    let _e3021 = mix(_e925, _e781, _e765);
                    let _e3025 = pow(abs(0.85714287f), 5f);
                    let _e3029 = select(_e3025, -(_e3025), (0.85714287f < 0f));
                    let _e3031 = (1f - _e3019);
                    let _e3033 = (_e3019 + (_e3031 * _e3029));
                    let _e3035 = (1f - _e3020);
                    let _e3037 = (_e3020 + (_e3035 * _e3029));
                    let _e3039 = (1f - _e3021);
                    let _e3041 = (_e3021 + (_e3039 * _e3029));
                    let _e3055 = ((_e2730 * pow(abs(_e2758), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3058 = pow(abs(_e2758), 5f);
                    let _e3062 = select(_e3058, -(_e3058), (_e2758 < 0f));
                    let _e3085 = (_e929 * sqrt(_e936));
                    let _e3088 = (_e931 * (_e929 * sqrt(_e936)));
                    let _e3091 = dot(vec3<f32>(_e2705, _e2706, _e2707), vec3<f32>(_e549, _e550, _e551));
                    let _e3094 = dot(vec3<f32>(_e2705, _e2706, _e2707), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3096 = (_e3085 * _e3085);
                    let _e3099 = (_e3088 * _e3088);
                    let _e3102 = (_e2881 + (((_e3091 * _e3091) / _e3096) + ((_e3094 * _e3094) / _e3099)));
                    let _e3109 = (1f / (_e3102 * (((_e3085 * 3.1415927f) * _e3088) * _e3102)));
                    let _e3112 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3115 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3118 = dot(vec3<f32>(_e2689, _e2690, _e2691), vec3<f32>(_e549, _e550, _e551));
                    let _e3121 = dot(vec3<f32>(_e2689, _e2690, _e2691), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3146 = (0.5f / max(((_e195 * sqrt(max((_e2907 + ((_e3096 * (_e3118 * _e3118)) + (_e3099 * (_e3121 * _e3121)))), 0.000001f))) + (_e2714 * sqrt(max((_e695 + ((_e3096 * (_e3112 * _e3112)) + (_e3099 * (_e3115 * _e3115)))), 0.000001f)))), 0.000001f));
                    let _e3162 = (_e862 * (_e752 * ((((max(((_e3019 + (_e3031 * _e3062)) - ((_e3033 - (_e3033 * _e926)) * _e3055)), 0f) * _e767) * _e3109) * _e3146) * _e766)));
                    let _e3163 = (_e864 * (_e757 * ((((max(((_e3020 + (_e3035 * _e3062)) - ((_e3037 - (_e3037 * _e927)) * _e3055)), 0f) * _e767) * _e3109) * _e3146) * _e766)));
                    let _e3164 = (_e866 * (_e762 * ((((max(((_e3021 + (_e3039 * _e3062)) - ((_e3041 - (_e3041 * _e928)) * _e3055)), 0f) * _e767) * _e3109) * _e3146) * _e766)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1087 + (_e1958 * (_e2714 * _e3162)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1085 + (_e1960 * (_e2714 * _e3163)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1083 + (_e1962 * (_e2714 * _e3164)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1081 + (_e1958 * (_e2714 * (_e3010 - _e3162))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1079 + (_e1960 * (_e2714 * (_e3011 - _e3163))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1077 + (_e1962 * (_e2714 * (_e3012 - _e3164))));
                }
                let _e3193 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3195 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3197 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e3199 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3201 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3203 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e787 {
                    let _e3206 = pow(abs(_e2758), 5f);
                    let _e3214 = (_e975 * sqrt(_e982));
                    let _e3217 = (_e977 * (_e975 * sqrt(_e982)));
                    let _e3220 = dot(vec3<f32>(_e2705, _e2706, _e2707), vec3<f32>(_e549, _e550, _e551));
                    let _e3223 = dot(vec3<f32>(_e2705, _e2706, _e2707), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3225 = (_e3214 * _e3214);
                    let _e3228 = (_e3217 * _e3217);
                    let _e3231 = (_e2881 + (((_e3220 * _e3220) / _e3225) + ((_e3223 * _e3223) / _e3228)));
                    let _e3241 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3244 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3247 = dot(vec3<f32>(_e2689, _e2690, _e2691), vec3<f32>(_e549, _e550, _e551));
                    let _e3250 = dot(vec3<f32>(_e2689, _e2690, _e2691), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3277 = ((_e972 + ((1f - _e972) * select(_e3206, -(_e3206), (_e2758 < 0f)))) * ((1f / (_e3231 * (((_e3214 * 3.1415927f) * _e3217) * _e3231))) * (0.5f / max(((_e195 * sqrt(max((_e2907 + ((_e3225 * (_e3247 * _e3247)) + (_e3228 * (_e3250 * _e3250)))), 0.000001f))) + (_e2714 * sqrt(max((_e695 + ((_e3225 * (_e3241 * _e3241)) + (_e3228 * (_e3244 * _e3244)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3277 * bitcast<f32>(_e452)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3277 * bitcast<f32>(_e457)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3277 * bitcast<f32>(_e462)) * _e763);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3294 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3296 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3298 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e986 <= 0f)) {
                    let _e3301 = (((_e991 + -1f) * _e2881) + 1f);
                    let _e3322 = ((_e2730 * ((1f / ((_e991 * (((1f / _e195) + (1f / _e2714)) + -2f)) + 1f)) * (_e991 / ((_e3301 * _e3301) * 3.1415927f)))) / max(((_e195 * 4f) * _e2714), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3322 * bitcast<f32>(_e417)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3322 * bitcast<f32>(_e422)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3322 * bitcast<f32>(_e427)) * _e986);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3339 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3341 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3343 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1001 <= 0f)) {
                    let _e3345 = (_e929 * sqrt(_e936));
                    if !((_e1002 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e327), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e332), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e337), 0.000001f))) / _e1002);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3365 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3367 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3369 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3372 = pow(abs(_e1023), 5f);
                    let _e3381 = (_e3345 * _e3345);
                    let _e3386 = ((_e2881 * (_e3381 + -1f)) + 1f);
                    let _e3392 = (1f - _e3381);
                    let _e3411 = ((1f - (_e925 + ((1f - _e925) * select(_e3372, -(_e3372), (_e1023 < 0f))))) * ((_e3381 / (_e3386 * (_e3386 * 3.1415927f))) * (0.5f / max(((_e195 * sqrt(max((_e3381 + (_e2907 * _e3392)), 0.000001f))) + (_e2714 * sqrt(max((_e3381 + (_e695 * _e3392)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1002 * -(_e3365))) * _e3411) * bitcast<f32>(_e327)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1002 * -(_e3367))) * _e3411) * bitcast<f32>(_e332)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1002 * -(_e3369))) * _e3411) * bitcast<f32>(_e337)) * _e1001);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3440 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3442 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3444 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e768 <= 0f)) {
                    let _e3449 = length(vec3<f32>((_e942 - _e2953), (_e943 - _e2954), (_e944 - _e2955)));
                    let _e3451 = sqrt(3f);
                    let _e3474 = -(_e3449);
                    let _e3482 = (max(((clamp(((_e195 * _e2714) + (((_e699 + max((1f - _e2907), 0f)) - (_e3449 * _e3449)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e377)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e372)), 0.000001f)) * _e3451) * _e3474)) * _e3482) * _e782) * _e768);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e397)), 0.000001f)) * _e3451) * _e3474)) * _e3482) * _e783) * _e768);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e402)), 0.000001f)) * _e3451) * _e3474)) * _e3482) * _e784) * _e768);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3502 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3504 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3506 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1093 + (_e1958 * (_e2714 * (((_e3010 + _e3294) + (_e3339 + _e3440)) + _e3502))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1091 + (_e1960 * (_e2714 * (((_e3011 + _e3296) + (_e3341 + _e3442)) + _e3504))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1089 + (_e1962 * (_e2714 * (((_e3012 + _e3298) + (_e3343 + _e3444)) + _e3506))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3193;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3195;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3197;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3199;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3201;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3203;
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
            let _e3547 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3547;
            let _e3550 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3550;
            let _e3553 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3553;
            let _e3556 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3556;
            let _e3559 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3559;
            let _e3562 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3562;
            let _e3565 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3565;
            let _e3568 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3568;
            let _e3571 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3571;
            let _e3574 = (_e1075 + 1u);
            if (_e3574 == _e885) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3547;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3550;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3553;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3556;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3559;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3562;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3565;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3568;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3571;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2630;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2630;
                k_u002e_sroa_u002e_0_u002e_0_ = _e3574;
                diff_acc_u002e_sroa_u002e_9_ = _e3571;
                diff_acc_u002e_sroa_u002e_6_ = _e3568;
                diff_acc_u002e_sroa_u002e_0_ = _e3565;
                spec_acc_u002e_sroa_u002e_9_ = _e3562;
                spec_acc_u002e_sroa_u002e_6_ = _e3559;
                spec_acc_u002e_sroa_u002e_0_ = _e3556;
                lo_u002e_sroa_u002e_9_ = _e3553;
                lo_u002e_sroa_u002e_6_ = _e3550;
                lo_u002e_sroa_u002e_0_ = _e3547;
                continue;
            }
        }
    }
    let _e3618 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3620 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3622 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3624 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3626 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3628 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3630 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3632 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3634 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3636 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3646 = uniform_struct_0_1_.f0_.x;
    let _e3650 = uniform_struct_0_1_.f0_.y;
    let _e3654 = uniform_struct_0_1_.f0_.z;
    let _e3658 = (_e680.x * (mix(_e776, (_e776 * _e767), _e765) * _e3646));
    let _e3659 = (_e680.x * (mix(_e777, (_e777 * _e767), _e765) * _e3650));
    let _e3660 = (_e680.x * (mix(_e778, (_e778 * _e767), _e765) * _e3654));
    let _e3661 = bitcast<f32>(_e487);
    if !((_e3661 <= 0f)) {
        let _e3668 = (_e3661 * bitcast<f32>(_e492));
        let _e3669 = (_e3661 * bitcast<f32>(_e497));
        let _e3670 = (_e3661 * bitcast<f32>(_e502));
        let _e3672 = (1f - _e195);
        let _e3675 = pow(abs(_e3672), 5f);
        let _e3685 = ((1f - _e763) + ((1f - select(_e3675, -(_e3675), (_e3672 < 0f))) * _e763));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3668 + ((((_e3668 * bitcast<f32>(_e452)) * _e3685) - _e3668) * _e763));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e3669 + ((((_e3669 * bitcast<f32>(_e457)) * _e3685) - _e3669) * _e763));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e3670 + ((((_e3670 * bitcast<f32>(_e462)) * _e3685) - _e3670) * _e763));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e3714 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e3716 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e3718 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e3719 = bitcast<f32>(_e282);
    let _e3724 = ((_e3719 + -1f) / (_e3719 + 1f));
    let _e3725 = (_e3724 * _e3724);
    let _e3733 = (dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e186, _e187, _e188)) * 2f);
    let _e3742 = uniform_struct_0_1_.f4_;
    let _e3747 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e164 * _e3733) - _e186), ((_e165 * _e3733) - _e187), ((_e166 * _e3733) - _e188)), (_e274 * _e3742));
    let _e3753 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e164, _e165, _e166));
    let _e3759 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e195, _e274));
    let _e3764 = uniform_struct_0_1_.f3_;
    let _e3766 = (1f - _e765);
    let _e3776 = (_e3747.x * ((mix(_e3725, _e779, _e765) * _e3759.x) + _e3759.y));
    let _e3777 = (_e3747.y * ((mix(_e3725, _e780, _e765) * _e3759.x) + _e3759.y));
    let _e3778 = (_e3747.z * ((mix(_e3725, _e781, _e765) * _e3759.x) + _e3759.y));
    let _e3782 = max((1f - _e3759.y), 0f);
    let _e3795 = (_e680.x * (_e3764 * (_e3776 + (((_e3766 * _e776) * _e3753.x) * _e3782))));
    let _e3796 = (_e680.x * (_e3764 * (_e3777 + (((_e3766 * _e777) * _e3753.y) * _e3782))));
    let _e3797 = (_e680.x * (_e3764 * (_e3778 + (((_e3766 * _e778) * _e3753.z) * _e3782))));
    let _e3810 = !((bitcast<f32>(_e517) >= 0.5f));
    let _e3811 = select(_e3714, (((_e3618 + _e3658) + _e3714) + _e3795), _e3810);
    let _e3812 = select(_e3716, (((_e3620 + _e3659) + _e3716) + _e3796), _e3810);
    let _e3813 = select(_e3718, (((_e3622 + _e3660) + _e3718) + _e3797), _e3810);
    let _e3817 = ((_e3811 <= _e3811) && (0f <= 0f));
    if _e3817 {
        if (abs(_e3811) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e3811;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3827 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e3831 = ((_e3812 <= _e3812) && (0f <= 0f));
    if _e3831 {
        if (abs(_e3812) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e3812;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3841 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e3845 = ((_e3813 <= _e3813) && (0f <= 0f));
    if _e3845 {
        if (abs(_e3813) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e3813;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3855 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e3817 {
        if !((abs(_e3811) < 100000000000000000000f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e3867 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e3831 {
        if !((abs(_e3812) < 100000000000000000000f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e3879 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e3845 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e3883 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e3888 = select(0f, 1f, (_e869 == 7u));
        let _e3908 = select(0f, 1f, (_e869 == 3u));
        let _e3913 = select(0f, 1f, (_e869 == 2u));
        let _e3918 = select(0f, 1f, (_e869 == 1u));
        let _e3923 = select(0f, 1f, (_e869 == 0u));
        let _e3925 = (_e3764 * _e3778);
        let _e3929 = (_e3764 * _e3777);
        let _e3933 = (_e3764 * _e3776);
        let _e3938 = select(_e3883, _e3879, (_e3879 > _e3883));
        let _e3940 = select(_e3938, _e3867, (_e3867 > _e3938));
        let _e3951 = select(0f, 1f, (dot(vec3<f32>(_e3827, _e3841, _e3855), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e3985 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e3989 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e3993 = (select(0f, 1f, (_e869 == 6u)) * _e3636);
        fragment_out = vec4<f32>(((_e3993 + (_e3989 + (_e3985 + ((_e3908 * ((_e3630 + _e3658) + (_e3795 - _e3933))) + ((_e3913 * _e3933) + ((_e3918 * _e3624) + (_e3923 * _e3827))))))) + (_e3888 * mix(mix(_e3827, 1f, _e3951), 1f, _e3940))), ((_e3993 + (_e3989 + (_e3985 + ((_e3908 * ((_e3632 + _e3659) + (_e3796 - _e3929))) + ((_e3913 * _e3929) + ((_e3918 * _e3626) + (_e3923 * _e3841))))))) + (_e3888 * mix(mix(_e3841, 0f, _e3951), 0f, _e3940))), ((_e3993 + (_e3989 + (_e3985 + ((_e3908 * ((_e3634 + _e3660) + (_e3797 - _e3925))) + ((_e3913 * _e3925) + ((_e3918 * _e3628) + (_e3923 * _e3855))))))) + (_e3888 * mix(mix(_e3855, 0f, _e3951), 1f, _e3940))), bitcast<f32>(_e507));
        let _e4006 = fragment_out;
        return _e4006;
    }
    if !((abs(_e3813) < 100000000000000000000f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4014 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4019 = select(0f, 1f, (_e869 == 7u));
        let _e4039 = select(0f, 1f, (_e869 == 3u));
        let _e4044 = select(0f, 1f, (_e869 == 2u));
        let _e4049 = select(0f, 1f, (_e869 == 1u));
        let _e4054 = select(0f, 1f, (_e869 == 0u));
        let _e4056 = (_e3764 * _e3778);
        let _e4060 = (_e3764 * _e3777);
        let _e4064 = (_e3764 * _e3776);
        let _e4069 = select(_e4014, _e3879, (_e3879 > _e4014));
        let _e4071 = select(_e4069, _e3867, (_e3867 > _e4069));
        let _e4082 = select(0f, 1f, (dot(vec3<f32>(_e3827, _e3841, _e3855), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4116 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e4120 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e4124 = (select(0f, 1f, (_e869 == 6u)) * _e3636);
        fragment_out = vec4<f32>(((_e4124 + (_e4120 + (_e4116 + ((_e4039 * ((_e3630 + _e3658) + (_e3795 - _e4064))) + ((_e4044 * _e4064) + ((_e4049 * _e3624) + (_e4054 * _e3827))))))) + (_e4019 * mix(mix(_e3827, 1f, _e4082), 1f, _e4071))), ((_e4124 + (_e4120 + (_e4116 + ((_e4039 * ((_e3632 + _e3659) + (_e3796 - _e4060))) + ((_e4044 * _e4060) + ((_e4049 * _e3626) + (_e4054 * _e3841))))))) + (_e4019 * mix(mix(_e3841, 0f, _e4082), 0f, _e4071))), ((_e4124 + (_e4120 + (_e4116 + ((_e4039 * ((_e3634 + _e3660) + (_e3797 - _e4056))) + ((_e4044 * _e4056) + ((_e4049 * _e3628) + (_e4054 * _e3855))))))) + (_e4019 * mix(mix(_e3855, 0f, _e4082), 1f, _e4071))), bitcast<f32>(_e507));
        let _e4137 = fragment_out;
        return _e4137;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4141 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4146 = select(0f, 1f, (_e869 == 7u));
    let _e4166 = select(0f, 1f, (_e869 == 3u));
    let _e4171 = select(0f, 1f, (_e869 == 2u));
    let _e4176 = select(0f, 1f, (_e869 == 1u));
    let _e4181 = select(0f, 1f, (_e869 == 0u));
    let _e4183 = (_e3764 * _e3778);
    let _e4187 = (_e3764 * _e3777);
    let _e4191 = (_e3764 * _e3776);
    let _e4196 = select(_e4141, _e3879, (_e3879 > _e4141));
    let _e4198 = select(_e4196, _e3867, (_e3867 > _e4196));
    let _e4209 = select(0f, 1f, (dot(vec3<f32>(_e3827, _e3841, _e3855), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e4243 = (_e274 * select(0f, 1f, (_e869 == 4u)));
    let _e4247 = (select(0f, 1f, (_e869 == 5u)) * _e765);
    let _e4251 = (select(0f, 1f, (_e869 == 6u)) * _e3636);
    fragment_out = vec4<f32>(((_e4251 + (_e4247 + (_e4243 + ((_e4166 * ((_e3630 + _e3658) + (_e3795 - _e4191))) + ((_e4171 * _e4191) + ((_e4176 * _e3624) + (_e4181 * _e3827))))))) + (_e4146 * mix(mix(_e3827, 1f, _e4209), 1f, _e4198))), ((_e4251 + (_e4247 + (_e4243 + ((_e4166 * ((_e3632 + _e3659) + (_e3796 - _e4187))) + ((_e4171 * _e4187) + ((_e4176 * _e3626) + (_e4181 * _e3841))))))) + (_e4146 * mix(mix(_e3841, 0f, _e4209), 0f, _e4198))), ((_e4251 + (_e4247 + (_e4243 + ((_e4166 * ((_e3634 + _e3660) + (_e3797 - _e4183))) + ((_e4171 * _e4183) + ((_e4176 * _e3628) + (_e4181 * _e3855))))))) + (_e4146 * mix(mix(_e3855, 0f, _e4209), 1f, _e4198))), bitcast<f32>(_e507));
    let _e4264 = fragment_out;
    return _e4264;
}
