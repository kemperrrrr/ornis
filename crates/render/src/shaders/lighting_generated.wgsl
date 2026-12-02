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
                    let _e1837 = storage_0_20_[_e1688];
                    let _e1846 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((((((_e129 * bitcast<f32>(_e1709)) + (_e130 * bitcast<f32>(_e1715))) + (_e131 * bitcast<f32>(_e1721))) + bitcast<f32>(_e1727)) / _e1824) * 0.5f) + 0.5f), (0.5f - ((((((_e129 * bitcast<f32>(_e1739)) + (_e130 * bitcast<f32>(_e1745))) + (_e131 * bitcast<f32>(_e1751))) + bitcast<f32>(_e1757)) / _e1824) * 0.5f))), u32(bitcast<f32>(_e1837)), ((((((_e129 * bitcast<f32>(_e1769)) + (_e130 * bitcast<f32>(_e1775))) + (_e131 * bitcast<f32>(_e1781))) + bitcast<f32>(_e1787)) / _e1824) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1682 * _e1846);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1684 * _e1846);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1686 * _e1846);
                }
                let _e1854 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1856 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e1858 = radiance_u002e_sroa_u002e_20_u002e_1_;
                if (_e1266 > 0.5f) {
                    let _e1863 = storage_0_20_[_e1110];
                    let _e1866 = storage_0_20_[_e1115];
                    let _e1869 = storage_0_20_[_e1120];
                    let _e1871 = (_e129 - bitcast<f32>(_e1863));
                    let _e1873 = (_e130 - bitcast<f32>(_e1866));
                    let _e1875 = (_e131 - bitcast<f32>(_e1869));
                    let _e1876 = abs(_e1871);
                    let _e1877 = abs(_e1873);
                    let _e1879 = select(_e1876, _e1877, (_e1877 > _e1876));
                    let _e1880 = abs(_e1875);
                    let _e1885 = storage_0_20_[_e1138];
                    let _e1891 = select(bitcast<f32>(_e1885), 1f, (bitcast<f32>(_e1885) < 1f));
                    let _e1893 = (_e1891 + -0.1f);
                    let _e1904 = storage_0_20_[_e1688];
                    let _e1910 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e1871, _e1873, _e1875), u32(bitcast<f32>(_e1904)), (((_e1891 / _e1893) - ((_e1891 * 0.1f) / (select(_e1879, _e1880, (_e1880 > _e1879)) * _e1893))) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1854 * _e1910);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e1856 * _e1910);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e1858 * _e1910);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1854;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1856;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1858;
                }
            }
            let _e1921 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e1923 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e1925 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e869 == 6u) {
                let _e1928 = storage_0_20_[_e1104];
                let _e1929 = bitcast<f32>(_e1928);
                let _e1932 = storage_0_20_[_e1138];
                let _e1936 = storage_0_20_[_e1688];
                let _e1941 = select(1f, 0f, (_e1929 < 0.5f));
                if (((1f - _e1941) * select(1f, 0f, (bitcast<f32>(_e1932) < 0.5f))) > 0.5f) {
                    let _e1958 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1963 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1968 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1971 = dot(vec3<f32>((_e129 - _e170), (_e130 - _e174), (_e131 - _e178)), vec3<f32>(_e1958, _e1963, _e1968));
                    let _e1976 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1981 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1986 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1991 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1995 = uniform_struct_0_1_.f6_.f3_;
                    let _e1999 = select(1f, 0f, (_e1971 < _e1981));
                    let _e2003 = select(1f, 0f, (_e1971 < _e1986));
                    let _e2007 = select(1f, 0f, (_e1971 < _e1991));
                    let _e2010 = u32(((_e1999 + _e2003) + _e2007));
                    let _e2013 = mix(mix(mix(_e1981, _e1986, _e1999), _e1991, _e2003), _e1995, _e2007);
                    let _e2023 = uniform_struct_0_1_.f6_.f0_[_e2010].f0_.x;
                    let _e2030 = uniform_struct_0_1_.f6_.f0_[_e2010].f1_.x;
                    let _e2037 = uniform_struct_0_1_.f6_.f0_[_e2010].f2_.x;
                    let _e2044 = uniform_struct_0_1_.f6_.f0_[_e2010].f3_.x;
                    let _e2057 = uniform_struct_0_1_.f6_.f0_[_e2010].f0_.y;
                    let _e2064 = uniform_struct_0_1_.f6_.f0_[_e2010].f1_.y;
                    let _e2071 = uniform_struct_0_1_.f6_.f0_[_e2010].f2_.y;
                    let _e2078 = uniform_struct_0_1_.f6_.f0_[_e2010].f3_.y;
                    let _e2091 = uniform_struct_0_1_.f6_.f0_[_e2010].f0_.z;
                    let _e2098 = uniform_struct_0_1_.f6_.f0_[_e2010].f1_.z;
                    let _e2105 = uniform_struct_0_1_.f6_.f0_[_e2010].f2_.z;
                    let _e2112 = uniform_struct_0_1_.f6_.f0_[_e2010].f3_.z;
                    let _e2125 = uniform_struct_0_1_.f6_.f0_[_e2010].f0_.w;
                    let _e2132 = uniform_struct_0_1_.f6_.f0_[_e2010].f1_.w;
                    let _e2139 = uniform_struct_0_1_.f6_.f0_[_e2010].f2_.w;
                    let _e2146 = uniform_struct_0_1_.f6_.f0_[_e2010].f3_.w;
                    let _e2152 = (_e2146 + (((_e129 * _e2125) + (_e130 * _e2132)) + (_e131 * _e2139)));
                    let _e2169 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2044 + (((_e129 * _e2023) + (_e130 * _e2030)) + (_e131 * _e2037))) / _e2152) * 0.5f) + 0.5f), (0.5f - (((_e2078 + (((_e129 * _e2057) + (_e130 * _e2064)) + (_e131 * _e2071))) / _e2152) * 0.5f))), _e2010, (((_e2112 + (((_e129 * _e2091) + (_e130 * _e2098)) + (_e131 * _e2105))) / _e2152) + -0.001f));
                    if (_e2010 < 3u) {
                        let _e2174 = ((_e2013 - mix(mix(mix(_e1976, _e1981, _e1999), _e1986, _e2003), _e1991, _e2007)) * 0.08f);
                        let _e2180 = ((_e2013 - _e1971) / select(_e2174, 0.000001f, (_e2174 < 0.000001f)));
                        let _e2184 = select(_e2180, 0f, (_e2180 < 0f));
                        let _e2190 = (_e2010 + 1u);
                        let _e2197 = uniform_struct_0_1_.f6_.f0_[_e2190].f0_.x;
                        let _e2204 = uniform_struct_0_1_.f6_.f0_[_e2190].f1_.x;
                        let _e2211 = uniform_struct_0_1_.f6_.f0_[_e2190].f2_.x;
                        let _e2218 = uniform_struct_0_1_.f6_.f0_[_e2190].f3_.x;
                        let _e2231 = uniform_struct_0_1_.f6_.f0_[_e2190].f0_.y;
                        let _e2238 = uniform_struct_0_1_.f6_.f0_[_e2190].f1_.y;
                        let _e2245 = uniform_struct_0_1_.f6_.f0_[_e2190].f2_.y;
                        let _e2252 = uniform_struct_0_1_.f6_.f0_[_e2190].f3_.y;
                        let _e2265 = uniform_struct_0_1_.f6_.f0_[_e2190].f0_.z;
                        let _e2272 = uniform_struct_0_1_.f6_.f0_[_e2190].f1_.z;
                        let _e2279 = uniform_struct_0_1_.f6_.f0_[_e2190].f2_.z;
                        let _e2286 = uniform_struct_0_1_.f6_.f0_[_e2190].f3_.z;
                        let _e2299 = uniform_struct_0_1_.f6_.f0_[_e2190].f0_.w;
                        let _e2306 = uniform_struct_0_1_.f6_.f0_[_e2190].f1_.w;
                        let _e2313 = uniform_struct_0_1_.f6_.f0_[_e2190].f2_.w;
                        let _e2320 = uniform_struct_0_1_.f6_.f0_[_e2190].f3_.w;
                        let _e2326 = (_e2320 + (((_e129 * _e2299) + (_e130 * _e2306)) + (_e131 * _e2313)));
                        let _e2343 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2218 + (((_e129 * _e2197) + (_e130 * _e2204)) + (_e131 * _e2211))) / _e2326) * 0.5f) + 0.5f), (0.5f - (((_e2252 + (((_e129 * _e2231) + (_e130 * _e2238)) + (_e131 * _e2245))) / _e2326) * 0.5f))), _e2190, (((_e2286 + (((_e129 * _e2265) + (_e130 * _e2272)) + (_e131 * _e2279))) / _e2326) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_ = mix(_e2343, _e2169, select(_e2184, 1f, (_e2184 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2169;
                    }
                } else {
                    if (bitcast<f32>(_e1936) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_ = 1f;
                    } else {
                        if ((_e1929 < 1.5f) & (_e1941 > 0.5f)) {
                            let _e2357 = storage_0_20_[_e1110];
                            let _e2360 = storage_0_20_[_e1115];
                            let _e2363 = storage_0_20_[_e1120];
                            let _e2365 = (_e129 - bitcast<f32>(_e2357));
                            let _e2367 = (_e130 - bitcast<f32>(_e2360));
                            let _e2369 = (_e131 - bitcast<f32>(_e2363));
                            let _e2370 = abs(_e2365);
                            let _e2371 = abs(_e2367);
                            let _e2373 = select(_e2370, _e2371, (_e2371 > _e2370));
                            let _e2374 = abs(_e2369);
                            let _e2379 = storage_0_20_[_e1138];
                            let _e2385 = select(bitcast<f32>(_e2379), 1f, (bitcast<f32>(_e2379) < 1f));
                            let _e2387 = (_e2385 + -0.1f);
                            let _e2398 = storage_0_20_[_e1688];
                            let _e2404 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2365, _e2367, _e2369), u32(bitcast<f32>(_e2398)), (((_e2385 / _e2387) - ((_e2385 * 0.1f) / (select(_e2373, _e2374, (_e2374 > _e2373)) * _e2387))) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2404;
                        } else {
                            let _e2410 = storage_0_20_[(_e1104 + 20u)];
                            let _e2416 = storage_0_20_[(_e1104 + 24u)];
                            let _e2422 = storage_0_20_[(_e1104 + 28u)];
                            let _e2428 = storage_0_20_[(_e1104 + 32u)];
                            let _e2440 = storage_0_20_[(_e1104 + 21u)];
                            let _e2446 = storage_0_20_[(_e1104 + 25u)];
                            let _e2452 = storage_0_20_[(_e1104 + 29u)];
                            let _e2458 = storage_0_20_[(_e1104 + 33u)];
                            let _e2470 = storage_0_20_[(_e1104 + 22u)];
                            let _e2476 = storage_0_20_[(_e1104 + 26u)];
                            let _e2482 = storage_0_20_[(_e1104 + 30u)];
                            let _e2488 = storage_0_20_[(_e1104 + 34u)];
                            let _e2500 = storage_0_20_[(_e1104 + 23u)];
                            let _e2506 = storage_0_20_[(_e1104 + 27u)];
                            let _e2512 = storage_0_20_[(_e1104 + 31u)];
                            let _e2518 = storage_0_20_[(_e1104 + 35u)];
                            let _e2525 = ((((_e129 * bitcast<f32>(_e2500)) + (_e130 * bitcast<f32>(_e2506))) + (_e131 * bitcast<f32>(_e2512))) + bitcast<f32>(_e2518));
                            let _e2538 = storage_0_20_[_e1688];
                            let _e2547 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((((((_e129 * bitcast<f32>(_e2410)) + (_e130 * bitcast<f32>(_e2416))) + (_e131 * bitcast<f32>(_e2422))) + bitcast<f32>(_e2428)) / _e2525) * 0.5f) + 0.5f), (0.5f - ((((((_e129 * bitcast<f32>(_e2440)) + (_e130 * bitcast<f32>(_e2446))) + (_e131 * bitcast<f32>(_e2452))) + bitcast<f32>(_e2458)) / _e2525) * 0.5f))), u32(bitcast<f32>(_e2538)), ((((((_e129 * bitcast<f32>(_e2470)) + (_e130 * bitcast<f32>(_e2476))) + (_e131 * bitcast<f32>(_e2482))) + bitcast<f32>(_e2488)) / _e2525) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2547;
                        }
                    }
                }
                let _e2550 = _0_u002e_sroa_u002e_0_u002e_0_;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2550, _e1073, (_e1073 < _e2550));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1073;
            }
            let _e2556 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2556;
            let _e2560 = storage_0_20_[_e1110];
            let _e2563 = storage_0_20_[_e1115];
            let _e2566 = storage_0_20_[_e1120];
            let _e2568 = (bitcast<f32>(_e2560) - _e129);
            let _e2570 = (bitcast<f32>(_e2563) - _e130);
            let _e2572 = (bitcast<f32>(_e2566) - _e131);
            let _e2575 = storage_0_20_[_e1104];
            let _e2581 = select(1f, 0f, (bitcast<f32>(_e2575) < 0.5f));
            let _e2584 = storage_0_20_[_e1194];
            let _e2587 = storage_0_20_[_e1199];
            let _e2590 = storage_0_20_[_e1204];
            let _e2591 = bitcast<f32>(_e2584);
            let _e2592 = bitcast<f32>(_e2587);
            let _e2593 = bitcast<f32>(_e2590);
            let _e2597 = (1f / length(vec3<f32>(_e2591, _e2592, _e2593)));
            let _e2604 = (1f / length(vec3<f32>(_e2568, _e2570, _e2572)));
            let _e2608 = mix((_e2597 * _e2591), (_e2568 * _e2604), _e2581);
            let _e2609 = mix((_e2597 * _e2592), (_e2570 * _e2604), _e2581);
            let _e2610 = mix((_e2597 * _e2593), (_e2572 * _e2604), _e2581);
            let _e2614 = (1f / length(vec3<f32>(_e2608, _e2609, _e2610)));
            let _e2615 = (_e2608 * _e2614);
            let _e2616 = (_e2609 * _e2614);
            let _e2617 = (_e2610 * _e2614);
            let _e2622 = ((_e186 + _e2615) + 0f);
            let _e2624 = ((_e187 + _e2616) + 0f);
            let _e2626 = ((_e188 + _e2617) + 0.000001f);
            let _e2630 = (1f / length(vec3<f32>(_e2622, _e2624, _e2626)));
            let _e2631 = (_e2630 * _e2622);
            let _e2632 = (_e2630 * _e2624);
            let _e2633 = (_e2630 * _e2626);
            let _e2636 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2615, _e2616, _e2617));
            let _e2640 = select(_e2636, 0.000001f, (_e2636 < 0.000001f));
            if (_e2640 > 0.000001f) {
                let _e2645 = dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e2631, _e2632, _e2633));
                let _e2649 = select(_e2645, 0.000001f, (_e2645 < 0.000001f));
                let _e2652 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e2631, _e2632, _e2633));
                let _e2656 = select(_e2652, 0.000001f, (_e2652 < 0.000001f));
                let _e2657 = mix(_e925, _e779, _e765);
                let _e2658 = mix(_e925, _e780, _e765);
                let _e2659 = mix(_e925, _e781, _e765);
                let _e2662 = pow(0.85714287f, 5f);
                let _e2664 = (1f - _e2657);
                let _e2666 = (_e2657 + (_e2664 * _e2662));
                let _e2668 = (1f - _e2658);
                let _e2670 = (_e2658 + (_e2668 * _e2662));
                let _e2672 = (1f - _e2659);
                let _e2674 = (_e2659 + (_e2672 * _e2662));
                let _e2679 = (1f - _e2656);
                let _e2689 = ((_e2656 * pow(abs(_e2679), 6f)) / (pow(0.85714287f, 6f) * 0.14285715f));
                let _e2692 = pow(abs(_e2679), 5f);
                let _e2696 = select(_e2692, -(_e2692), (_e2679 < 0f));
                let _e2718 = mix(_e925, _e779, _e765);
                let _e2719 = mix(_e925, _e780, _e765);
                let _e2720 = mix(_e925, _e781, _e765);
                let _e2723 = pow(0.85714287f, 5f);
                let _e2725 = (1f - _e2718);
                let _e2727 = (_e2718 + (_e2725 * _e2723));
                let _e2729 = (1f - _e2719);
                let _e2731 = (_e2719 + (_e2729 * _e2723));
                let _e2733 = (1f - _e2720);
                let _e2735 = (_e2720 + (_e2733 * _e2723));
                let _e2748 = ((_e2656 * pow(abs(_e2679), 6f)) / (pow(0.85714287f, 6f) * 0.14285715f));
                let _e2751 = pow(abs(_e2679), 5f);
                let _e2755 = select(_e2751, -(_e2751), (_e2679 < 0f));
                let _e2778 = (_e929 * sqrt(_e936));
                let _e2781 = (_e931 * (_e929 * sqrt(_e936)));
                let _e2784 = dot(vec3<f32>(_e2631, _e2632, _e2633), vec3<f32>(_e549, _e550, _e551));
                let _e2787 = dot(vec3<f32>(_e2631, _e2632, _e2633), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e2789 = (_e2778 * _e2778);
                let _e2792 = (_e2781 * _e2781);
                let _e2795 = (_e2649 * _e2649);
                let _e2796 = (_e2795 + (((_e2784 * _e2784) / _e2789) + ((_e2787 * _e2787) / _e2792)));
                let _e2803 = (1f / (_e2796 * (((_e2778 * 3.1415927f) * _e2781) * _e2796)));
                let _e2806 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                let _e2809 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e2812 = dot(vec3<f32>(_e2615, _e2616, _e2617), vec3<f32>(_e549, _e550, _e551));
                let _e2815 = dot(vec3<f32>(_e2615, _e2616, _e2617), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                let _e2821 = (_e2640 * _e2640);
                let _e2841 = (0.5f / max(((_e195 * sqrt(max((_e2821 + ((_e2789 * (_e2812 * _e2812)) + (_e2792 * (_e2815 * _e2815)))), 0.000001f))) + (_e2640 * sqrt(max((_e695 + ((_e2789 * (_e2806 * _e2806)) + (_e2792 * (_e2809 * _e2809)))), 0.000001f)))), 0.000001f));
                let _e2860 = (1f / length(vec3<f32>(_e942, _e943, _e944)));
                let _e2867 = (_e2615 - (_e164 * _e2640));
                let _e2868 = (_e2616 - (_e165 * _e2640));
                let _e2869 = (_e2617 - (_e166 * _e2640));
                let _e2873 = (1f / length(vec3<f32>(_e2867, _e2868, _e2869)));
                let _e2879 = dot(vec3<f32>((_e942 * _e2860), (_e943 * _e2860), (_e944 * _e2860)), vec3<f32>((_e2867 * _e2873), (_e2868 * _e2873), (_e2869 * _e2873)));
                let _e2884 = acos(max(_e195, 0f));
                let _e2887 = acos(max(_e2640, 0f));
                let _e2911 = (max((1f - dot(vec3<f32>((max(((_e2657 + (_e2664 * _e2696)) - ((_e2666 - (_e2666 * _e926)) * _e2689)), 0f) * _e767), (max(((_e2658 + (_e2668 * _e2696)) - ((_e2670 - (_e2670 * _e927)) * _e2689)), 0f) * _e767), (max(((_e2659 + (_e2672 * _e2696)) - ((_e2674 - (_e2674 * _e928)) * _e2689)), 0f) * _e767)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e953 * 0.5f) / (_e953 + 0.57f))) + (tan(min(_e2884, _e2887)) * ((((_e953 * 0.45f) / (_e953 + 0.09f)) * select(0f, _e2879, (_e2879 > 0f))) * sin(max(_e2884, _e2887))))) * 0.31830987f));
                let _e2924 = (_e862 * ((_e752 * ((((max(((_e2718 + (_e2725 * _e2755)) - ((_e2727 - (_e2727 * _e926)) * _e2748)), 0f) * _e767) * _e2803) * _e2841) * _e766)) + (_e752 * (((_e947 * _e776) * _e2911) * _e766))));
                let _e2925 = (_e864 * ((_e757 * ((((max(((_e2719 + (_e2729 * _e2755)) - ((_e2731 - (_e2731 * _e927)) * _e2748)), 0f) * _e767) * _e2803) * _e2841) * _e766)) + (_e757 * (((_e947 * _e777) * _e2911) * _e766))));
                let _e2926 = (_e866 * ((_e762 * ((((max(((_e2720 + (_e2733 * _e2755)) - ((_e2735 - (_e2735 * _e928)) * _e2748)), 0f) * _e767) * _e2803) * _e2841) * _e766)) + (_e762 * (((_e947 * _e778) * _e2911) * _e766))));
                if (_e869 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1087;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1085;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1083;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1081;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1079;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1077;
                } else {
                    let _e2933 = mix(_e925, _e779, _e765);
                    let _e2934 = mix(_e925, _e780, _e765);
                    let _e2935 = mix(_e925, _e781, _e765);
                    let _e2938 = pow(0.85714287f, 5f);
                    let _e2940 = (1f - _e2933);
                    let _e2942 = (_e2933 + (_e2940 * _e2938));
                    let _e2944 = (1f - _e2934);
                    let _e2946 = (_e2934 + (_e2944 * _e2938));
                    let _e2948 = (1f - _e2935);
                    let _e2950 = (_e2935 + (_e2948 * _e2938));
                    let _e2963 = ((_e2656 * pow(abs(_e2679), 6f)) / (pow(0.85714287f, 6f) * 0.14285715f));
                    let _e2966 = pow(abs(_e2679), 5f);
                    let _e2970 = select(_e2966, -(_e2966), (_e2679 < 0f));
                    let _e2993 = (_e929 * sqrt(_e936));
                    let _e2996 = (_e931 * (_e929 * sqrt(_e936)));
                    let _e2999 = dot(vec3<f32>(_e2631, _e2632, _e2633), vec3<f32>(_e549, _e550, _e551));
                    let _e3002 = dot(vec3<f32>(_e2631, _e2632, _e2633), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3004 = (_e2993 * _e2993);
                    let _e3007 = (_e2996 * _e2996);
                    let _e3010 = (_e2795 + (((_e2999 * _e2999) / _e3004) + ((_e3002 * _e3002) / _e3007)));
                    let _e3017 = (1f / (_e3010 * (((_e2993 * 3.1415927f) * _e2996) * _e3010)));
                    let _e3020 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3023 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3026 = dot(vec3<f32>(_e2615, _e2616, _e2617), vec3<f32>(_e549, _e550, _e551));
                    let _e3029 = dot(vec3<f32>(_e2615, _e2616, _e2617), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3054 = (0.5f / max(((_e195 * sqrt(max((_e2821 + ((_e3004 * (_e3026 * _e3026)) + (_e3007 * (_e3029 * _e3029)))), 0.000001f))) + (_e2640 * sqrt(max((_e695 + ((_e3004 * (_e3020 * _e3020)) + (_e3007 * (_e3023 * _e3023)))), 0.000001f)))), 0.000001f));
                    let _e3070 = (_e862 * (_e752 * ((((max(((_e2933 + (_e2940 * _e2970)) - ((_e2942 - (_e2942 * _e926)) * _e2963)), 0f) * _e767) * _e3017) * _e3054) * _e766)));
                    let _e3071 = (_e864 * (_e757 * ((((max(((_e2934 + (_e2944 * _e2970)) - ((_e2946 - (_e2946 * _e927)) * _e2963)), 0f) * _e767) * _e3017) * _e3054) * _e766)));
                    let _e3072 = (_e866 * (_e762 * ((((max(((_e2935 + (_e2948 * _e2970)) - ((_e2950 - (_e2950 * _e928)) * _e2963)), 0f) * _e767) * _e3017) * _e3054) * _e766)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1087 + (_e1921 * (_e2640 * _e3070)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1085 + (_e1923 * (_e2640 * _e3071)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1083 + (_e1925 * (_e2640 * _e3072)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1081 + (_e1921 * (_e2640 * (_e2924 - _e3070))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1079 + (_e1923 * (_e2640 * (_e2925 - _e3071))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1077 + (_e1925 * (_e2640 * (_e2926 - _e3072))));
                }
                let _e3101 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3103 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3105 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e3107 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3109 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3111 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e787 {
                    let _e3114 = pow(abs(_e2679), 5f);
                    let _e3122 = (_e975 * sqrt(_e982));
                    let _e3125 = (_e977 * (_e975 * sqrt(_e982)));
                    let _e3128 = dot(vec3<f32>(_e2631, _e2632, _e2633), vec3<f32>(_e549, _e550, _e551));
                    let _e3131 = dot(vec3<f32>(_e2631, _e2632, _e2633), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3133 = (_e3122 * _e3122);
                    let _e3136 = (_e3125 * _e3125);
                    let _e3139 = (_e2795 + (((_e3128 * _e3128) / _e3133) + ((_e3131 * _e3131) / _e3136)));
                    let _e3149 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(_e549, _e550, _e551));
                    let _e3152 = dot(vec3<f32>(_e186, _e187, _e188), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3155 = dot(vec3<f32>(_e2615, _e2616, _e2617), vec3<f32>(_e549, _e550, _e551));
                    let _e3158 = dot(vec3<f32>(_e2615, _e2616, _e2617), vec3<f32>(cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).x, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).y, cross(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e549, _e550, _e551)).z));
                    let _e3185 = ((_e972 + ((1f - _e972) * select(_e3114, -(_e3114), (_e2679 < 0f)))) * ((1f / (_e3139 * (((_e3122 * 3.1415927f) * _e3125) * _e3139))) * (0.5f / max(((_e195 * sqrt(max((_e2821 + ((_e3133 * (_e3155 * _e3155)) + (_e3136 * (_e3158 * _e3158)))), 0.000001f))) + (_e2640 * sqrt(max((_e695 + ((_e3133 * (_e3149 * _e3149)) + (_e3136 * (_e3152 * _e3152)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3185 * bitcast<f32>(_e452)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3185 * bitcast<f32>(_e457)) * _e763);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3185 * bitcast<f32>(_e462)) * _e763);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3202 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3204 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3206 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e986 <= 0f)) {
                    let _e3209 = (((_e991 + -1f) * _e2795) + 1f);
                    let _e3230 = ((_e2656 * ((1f / ((_e991 * (((1f / _e195) + (1f / _e2640)) + -2f)) + 1f)) * (_e991 / ((_e3209 * _e3209) * 3.1415927f)))) / max(((_e195 * 4f) * _e2640), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3230 * bitcast<f32>(_e417)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3230 * bitcast<f32>(_e422)) * _e986);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3230 * bitcast<f32>(_e427)) * _e986);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3247 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3249 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3251 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1001 <= 0f)) {
                    let _e3253 = (_e929 * sqrt(_e936));
                    if !((_e1002 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e327), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e332), 0.000001f))) / _e1002);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e337), 0.000001f))) / _e1002);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3273 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3275 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3277 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3280 = pow(abs(_e1023), 5f);
                    let _e3289 = (_e3253 * _e3253);
                    let _e3294 = ((_e2795 * (_e3289 + -1f)) + 1f);
                    let _e3300 = (1f - _e3289);
                    let _e3319 = ((1f - (_e925 + ((1f - _e925) * select(_e3280, -(_e3280), (_e1023 < 0f))))) * ((_e3289 / (_e3294 * (_e3294 * 3.1415927f))) * (0.5f / max(((_e195 * sqrt(max((_e3289 + (_e2821 * _e3300)), 0.000001f))) + (_e2640 * sqrt(max((_e3289 + (_e695 * _e3300)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1002 * -(_e3273))) * _e3319) * bitcast<f32>(_e327)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1002 * -(_e3275))) * _e3319) * bitcast<f32>(_e332)) * _e1001);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1002 * -(_e3277))) * _e3319) * bitcast<f32>(_e337)) * _e1001);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3348 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3350 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3352 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e768 <= 0f)) {
                    let _e3357 = length(vec3<f32>((_e942 - _e2867), (_e943 - _e2868), (_e944 - _e2869)));
                    let _e3359 = sqrt(3f);
                    let _e3382 = -(_e3357);
                    let _e3390 = (max(((clamp(((_e195 * _e2640) + (((_e699 + max((1f - _e2821), 0f)) - (_e3357 * _e3357)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e377)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e372)), 0.000001f)) * _e3359) * _e3382)) * _e3390) * _e782) * _e768);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e397)), 0.000001f)) * _e3359) * _e3382)) * _e3390) * _e783) * _e768);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1034 * bitcast<f32>(_e402)), 0.000001f)) * _e3359) * _e3382)) * _e3390) * _e784) * _e768);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3410 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3412 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3414 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1093 + (_e1921 * (_e2640 * (((_e2924 + _e3202) + (_e3247 + _e3348)) + _e3410))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1091 + (_e1923 * (_e2640 * (((_e2925 + _e3204) + (_e3249 + _e3350)) + _e3412))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1089 + (_e1925 * (_e2640 * (((_e2926 + _e3206) + (_e3251 + _e3352)) + _e3414))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3101;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3103;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3105;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3107;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3109;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3111;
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
            let _e3455 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3455;
            let _e3458 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3458;
            let _e3461 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3461;
            let _e3464 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3464;
            let _e3467 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3467;
            let _e3470 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3470;
            let _e3473 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3473;
            let _e3476 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3476;
            let _e3479 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3479;
            let _e3482 = (_e1075 + 1u);
            if (_e3482 == _e885) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3455;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3458;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3461;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3464;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3467;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3470;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3473;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3476;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3479;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2556;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2556;
                k_u002e_sroa_u002e_0_u002e_0_ = _e3482;
                diff_acc_u002e_sroa_u002e_9_ = _e3479;
                diff_acc_u002e_sroa_u002e_6_ = _e3476;
                diff_acc_u002e_sroa_u002e_0_ = _e3473;
                spec_acc_u002e_sroa_u002e_9_ = _e3470;
                spec_acc_u002e_sroa_u002e_6_ = _e3467;
                spec_acc_u002e_sroa_u002e_0_ = _e3464;
                lo_u002e_sroa_u002e_9_ = _e3461;
                lo_u002e_sroa_u002e_6_ = _e3458;
                lo_u002e_sroa_u002e_0_ = _e3455;
                continue;
            }
        }
    }
    let _e3526 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3528 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3530 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3532 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3534 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3536 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3538 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3540 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3542 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3544 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3554 = uniform_struct_0_1_.f0_.x;
    let _e3558 = uniform_struct_0_1_.f0_.y;
    let _e3562 = uniform_struct_0_1_.f0_.z;
    let _e3566 = (_e680.x * (mix(_e776, (_e776 * _e767), _e765) * _e3554));
    let _e3567 = (_e680.x * (mix(_e777, (_e777 * _e767), _e765) * _e3558));
    let _e3568 = (_e680.x * (mix(_e778, (_e778 * _e767), _e765) * _e3562));
    let _e3569 = bitcast<f32>(_e487);
    if !((_e3569 <= 0f)) {
        let _e3576 = (_e3569 * bitcast<f32>(_e492));
        let _e3577 = (_e3569 * bitcast<f32>(_e497));
        let _e3578 = (_e3569 * bitcast<f32>(_e502));
        let _e3580 = (1f - _e195);
        let _e3583 = pow(abs(_e3580), 5f);
        let _e3593 = ((1f - _e763) + ((1f - select(_e3583, -(_e3583), (_e3580 < 0f))) * _e763));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3576 + ((((_e3576 * bitcast<f32>(_e452)) * _e3593) - _e3576) * _e763));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e3577 + ((((_e3577 * bitcast<f32>(_e457)) * _e3593) - _e3577) * _e763));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e3578 + ((((_e3578 * bitcast<f32>(_e462)) * _e3593) - _e3578) * _e763));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e3622 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e3624 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e3626 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e3627 = bitcast<f32>(_e282);
    let _e3632 = ((_e3627 + -1f) / (_e3627 + 1f));
    let _e3633 = (_e3632 * _e3632);
    let _e3641 = (dot(vec3<f32>(_e164, _e165, _e166), vec3<f32>(_e186, _e187, _e188)) * 2f);
    let _e3650 = uniform_struct_0_1_.f4_;
    let _e3655 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e164 * _e3641) - _e186), ((_e165 * _e3641) - _e187), ((_e166 * _e3641) - _e188)), (_e274 * _e3650));
    let _e3661 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e164, _e165, _e166));
    let _e3667 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e195, _e274));
    let _e3672 = uniform_struct_0_1_.f3_;
    let _e3674 = (1f - _e765);
    let _e3684 = (_e3655.x * ((mix(_e3633, _e779, _e765) * _e3667.x) + _e3667.y));
    let _e3685 = (_e3655.y * ((mix(_e3633, _e780, _e765) * _e3667.x) + _e3667.y));
    let _e3686 = (_e3655.z * ((mix(_e3633, _e781, _e765) * _e3667.x) + _e3667.y));
    let _e3690 = max((1f - _e3667.y), 0f);
    let _e3703 = (_e680.x * (_e3672 * (_e3684 + (((_e3674 * _e776) * _e3661.x) * _e3690))));
    let _e3704 = (_e680.x * (_e3672 * (_e3685 + (((_e3674 * _e777) * _e3661.y) * _e3690))));
    let _e3705 = (_e680.x * (_e3672 * (_e3686 + (((_e3674 * _e778) * _e3661.z) * _e3690))));
    let _e3718 = !((bitcast<f32>(_e517) >= 0.5f));
    let _e3719 = select(_e3622, (((_e3526 + _e3566) + _e3622) + _e3703), _e3718);
    let _e3720 = select(_e3624, (((_e3528 + _e3567) + _e3624) + _e3704), _e3718);
    let _e3721 = select(_e3626, (((_e3530 + _e3568) + _e3626) + _e3705), _e3718);
    let _e3725 = ((_e3719 <= _e3719) && (0f <= 0f));
    if _e3725 {
        if (abs(_e3719) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e3719;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3735 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e3739 = ((_e3720 <= _e3720) && (0f <= 0f));
    if _e3739 {
        if (abs(_e3720) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e3720;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3749 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e3753 = ((_e3721 <= _e3721) && (0f <= 0f));
    if _e3753 {
        if (abs(_e3721) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e3721;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3763 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e3725 {
        if !((abs(_e3719) < 100000000000000000000f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e3775 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e3739 {
        if !((abs(_e3720) < 100000000000000000000f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e3787 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e3753 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e3791 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e3796 = select(0f, 1f, (_e869 == 7u));
        let _e3816 = select(0f, 1f, (_e869 == 3u));
        let _e3821 = select(0f, 1f, (_e869 == 2u));
        let _e3826 = select(0f, 1f, (_e869 == 1u));
        let _e3831 = select(0f, 1f, (_e869 == 0u));
        let _e3833 = (_e3672 * _e3686);
        let _e3837 = (_e3672 * _e3685);
        let _e3841 = (_e3672 * _e3684);
        let _e3846 = select(_e3791, _e3787, (_e3787 > _e3791));
        let _e3848 = select(_e3846, _e3775, (_e3775 > _e3846));
        let _e3859 = select(0f, 1f, (dot(vec3<f32>(_e3735, _e3749, _e3763), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e3893 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e3897 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e3901 = (select(0f, 1f, (_e869 == 6u)) * _e3544);
        fragment_out = vec4<f32>(((_e3901 + (_e3897 + (_e3893 + ((_e3816 * ((_e3538 + _e3566) + (_e3703 - _e3841))) + ((_e3821 * _e3841) + ((_e3826 * _e3532) + (_e3831 * _e3735))))))) + (_e3796 * mix(mix(_e3735, 1f, _e3859), 1f, _e3848))), ((_e3901 + (_e3897 + (_e3893 + ((_e3816 * ((_e3540 + _e3567) + (_e3704 - _e3837))) + ((_e3821 * _e3837) + ((_e3826 * _e3534) + (_e3831 * _e3749))))))) + (_e3796 * mix(mix(_e3749, 0f, _e3859), 0f, _e3848))), ((_e3901 + (_e3897 + (_e3893 + ((_e3816 * ((_e3542 + _e3568) + (_e3705 - _e3833))) + ((_e3821 * _e3833) + ((_e3826 * _e3536) + (_e3831 * _e3763))))))) + (_e3796 * mix(mix(_e3763, 0f, _e3859), 1f, _e3848))), bitcast<f32>(_e507));
        let _e3914 = fragment_out;
        return _e3914;
    }
    if !((abs(_e3721) < 100000000000000000000f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e3922 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e3927 = select(0f, 1f, (_e869 == 7u));
        let _e3947 = select(0f, 1f, (_e869 == 3u));
        let _e3952 = select(0f, 1f, (_e869 == 2u));
        let _e3957 = select(0f, 1f, (_e869 == 1u));
        let _e3962 = select(0f, 1f, (_e869 == 0u));
        let _e3964 = (_e3672 * _e3686);
        let _e3968 = (_e3672 * _e3685);
        let _e3972 = (_e3672 * _e3684);
        let _e3977 = select(_e3922, _e3787, (_e3787 > _e3922));
        let _e3979 = select(_e3977, _e3775, (_e3775 > _e3977));
        let _e3990 = select(0f, 1f, (dot(vec3<f32>(_e3735, _e3749, _e3763), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4024 = (_e274 * select(0f, 1f, (_e869 == 4u)));
        let _e4028 = (select(0f, 1f, (_e869 == 5u)) * _e765);
        let _e4032 = (select(0f, 1f, (_e869 == 6u)) * _e3544);
        fragment_out = vec4<f32>(((_e4032 + (_e4028 + (_e4024 + ((_e3947 * ((_e3538 + _e3566) + (_e3703 - _e3972))) + ((_e3952 * _e3972) + ((_e3957 * _e3532) + (_e3962 * _e3735))))))) + (_e3927 * mix(mix(_e3735, 1f, _e3990), 1f, _e3979))), ((_e4032 + (_e4028 + (_e4024 + ((_e3947 * ((_e3540 + _e3567) + (_e3704 - _e3968))) + ((_e3952 * _e3968) + ((_e3957 * _e3534) + (_e3962 * _e3749))))))) + (_e3927 * mix(mix(_e3749, 0f, _e3990), 0f, _e3979))), ((_e4032 + (_e4028 + (_e4024 + ((_e3947 * ((_e3542 + _e3568) + (_e3705 - _e3964))) + ((_e3952 * _e3964) + ((_e3957 * _e3536) + (_e3962 * _e3763))))))) + (_e3927 * mix(mix(_e3763, 0f, _e3990), 1f, _e3979))), bitcast<f32>(_e507));
        let _e4045 = fragment_out;
        return _e4045;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4049 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4054 = select(0f, 1f, (_e869 == 7u));
    let _e4074 = select(0f, 1f, (_e869 == 3u));
    let _e4079 = select(0f, 1f, (_e869 == 2u));
    let _e4084 = select(0f, 1f, (_e869 == 1u));
    let _e4089 = select(0f, 1f, (_e869 == 0u));
    let _e4091 = (_e3672 * _e3686);
    let _e4095 = (_e3672 * _e3685);
    let _e4099 = (_e3672 * _e3684);
    let _e4104 = select(_e4049, _e3787, (_e3787 > _e4049));
    let _e4106 = select(_e4104, _e3775, (_e3775 > _e4104));
    let _e4117 = select(0f, 1f, (dot(vec3<f32>(_e3735, _e3749, _e3763), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e4151 = (_e274 * select(0f, 1f, (_e869 == 4u)));
    let _e4155 = (select(0f, 1f, (_e869 == 5u)) * _e765);
    let _e4159 = (select(0f, 1f, (_e869 == 6u)) * _e3544);
    fragment_out = vec4<f32>(((_e4159 + (_e4155 + (_e4151 + ((_e4074 * ((_e3538 + _e3566) + (_e3703 - _e4099))) + ((_e4079 * _e4099) + ((_e4084 * _e3532) + (_e4089 * _e3735))))))) + (_e4054 * mix(mix(_e3735, 1f, _e4117), 1f, _e4106))), ((_e4159 + (_e4155 + (_e4151 + ((_e4074 * ((_e3540 + _e3567) + (_e3704 - _e4095))) + ((_e4079 * _e4095) + ((_e4084 * _e3534) + (_e4089 * _e3749))))))) + (_e4054 * mix(mix(_e3749, 0f, _e4117), 0f, _e4106))), ((_e4159 + (_e4155 + (_e4151 + ((_e4074 * ((_e3542 + _e3568) + (_e3705 - _e4091))) + ((_e4079 * _e4091) + ((_e4084 * _e3536) + (_e4089 * _e3763))))))) + (_e4054 * mix(mix(_e3763, 0f, _e4117), 1f, _e4106))), bitcast<f32>(_e507));
    let _e4172 = fragment_out;
    return _e4172;
}
