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
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_: f32;
    var face_u002e_sroa_u002e_0_u002e_0_: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var face_u002e_sroa_u002e_0_u002e_0_1: f32;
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
    let _e163 = ((1f - abs(_e49.x)) - abs(_e49.y));
    let _e168 = select(0f, -(_e163), (_e163 < 0f));
    let _e172 = -(_e168);
    let _e178 = (_e49.x + select(_e172, _e168, !((_e49.x >= 0f))));
    let _e179 = (_e49.y + select(_e172, _e168, !((_e49.y >= 0f))));
    let _e183 = (1f / length(vec3<f32>(_e178, _e179, _e163)));
    let _e184 = (_e183 * _e178);
    let _e185 = (_e183 * _e179);
    let _e186 = (_e163 * _e183);
    let _e190 = uniform_struct_0_0_.f8_.x;
    let _e194 = uniform_struct_0_0_.f8_.y;
    let _e198 = uniform_struct_0_0_.f8_.z;
    let _e199 = (_e190 - _e149);
    let _e200 = (_e194 - _e150);
    let _e201 = (_e198 - _e151);
    let _e205 = (1f / length(vec3<f32>(_e199, _e200, _e201)));
    let _e206 = (_e199 * _e205);
    let _e207 = (_e200 * _e205);
    let _e208 = (_e201 * _e205);
    let _e211 = dot(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e206, _e207, _e208));
    let _e213 = (_e211 > 0.000001f);
    let _e215 = select(0.000001f, _e211, _e213);
    let _e217 = (_e157.x * 80u);
    let _e220 = storage_0_2_[_e217];
    let _e225 = storage_0_2_[(_e217 | 1u)];
    let _e250 = storage_0_2_[(_e217 | 8u)];
    let _e252 = (_e217 | 9u);
    let _e255 = storage_0_2_[_e252];
    let _e256 = bitcast<f32>(_e255);
    let _e257 = dpdx(_e184);
    let _e258 = dpdx(_e185);
    let _e259 = dpdx(_e186);
    let _e260 = dpdy(_e184);
    let _e261 = dpdy(_e185);
    let _e262 = dpdy(_e186);
    let _e273 = (((dot(vec3<f32>(_e257, _e258, _e259), vec3<f32>(_e257, _e258, _e259)) + dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e260, _e261, _e262))) * 0.15f) * 2f);
    let _e278 = (_e256 * _e256);
    let _e280 = ((_e278 * _e278) + select(0.2f, _e273, (_e273 < 0.2f)));
    let _e284 = select(_e280, 0f, (_e280 < 0f));
    let _e288 = select(_e284, 1f, (_e284 > 1f));
    let _e302 = storage_0_2_[(_e217 | 10u)];
    let _e307 = storage_0_2_[(_e217 | 11u)];
    let _e312 = storage_0_2_[(_e217 | 12u)];
    let _e317 = storage_0_2_[(_e217 | 13u)];
    let _e322 = storage_0_2_[(_e217 | 14u)];
    let _e327 = storage_0_2_[(_e217 + 16u)];
    let _e332 = storage_0_2_[(_e217 + 17u)];
    let _e347 = storage_0_2_[(_e217 + 20u)];
    let _e352 = storage_0_2_[(_e217 + 21u)];
    let _e357 = storage_0_2_[(_e217 + 22u)];
    let _e382 = storage_0_2_[(_e217 + 28u)];
    let _e387 = storage_0_2_[(_e217 + 29u)];
    let _e392 = storage_0_2_[(_e217 + 30u)];
    let _e397 = storage_0_2_[(_e217 + 31u)];
    let _e402 = storage_0_2_[(_e217 + 32u)];
    let _e407 = storage_0_2_[(_e217 + 33u)];
    let _e412 = storage_0_2_[(_e217 + 34u)];
    let _e417 = storage_0_2_[(_e217 + 36u)];
    let _e422 = storage_0_2_[(_e217 + 37u)];
    let _e427 = storage_0_2_[(_e217 + 40u)];
    let _e432 = storage_0_2_[(_e217 + 41u)];
    let _e437 = storage_0_2_[(_e217 + 44u)];
    let _e442 = storage_0_2_[(_e217 + 45u)];
    let _e447 = storage_0_2_[(_e217 + 46u)];
    let _e452 = storage_0_2_[(_e217 + 48u)];
    let _e457 = storage_0_2_[(_e217 + 49u)];
    let _e462 = storage_0_2_[(_e217 + 50u)];
    let _e467 = storage_0_2_[(_e217 + 51u)];
    let _e472 = storage_0_2_[(_e217 + 52u)];
    let _e477 = storage_0_2_[(_e217 + 53u)];
    let _e482 = storage_0_2_[(_e217 + 54u)];
    let _e487 = storage_0_2_[(_e217 + 56u)];
    let _e492 = storage_0_2_[(_e217 + 60u)];
    let _e497 = storage_0_2_[(_e217 + 61u)];
    let _e502 = storage_0_2_[(_e217 + 62u)];
    let _e507 = storage_0_2_[(_e217 + 64u)];
    let _e512 = storage_0_2_[(_e217 + 68u)];
    let _e517 = storage_0_2_[(_e217 + 69u)];
    let _e522 = storage_0_2_[(_e217 + 70u)];
    let _e527 = storage_0_2_[(_e217 + 72u)];
    let _e537 = storage_0_2_[(_e217 + 74u)];
    let _e544 = dpdx(_e184);
    let _e545 = dpdx(_e185);
    let _e546 = dpdx(_e186);
    let _e547 = dpdy(_e184);
    let _e548 = dpdy(_e185);
    let _e549 = dpdy(_e186);
    let _e560 = (((dot(vec3<f32>(_e544, _e545, _e546), vec3<f32>(_e544, _e545, _e546)) + dot(vec3<f32>(_e547, _e548, _e549), vec3<f32>(_e547, _e548, _e549))) * 0.15f) * 2f);
    let _e565 = (_e35.x * _e35.x);
    let _e567 = ((_e565 * _e565) + select(0.2f, _e560, (_e560 < 0.2f)));
    let _e571 = select(_e567, 0f, (_e567 < 0f));
    let _e575 = select(_e571, 1f, (_e571 > 1f));
    let _e581 = sqrt(sqrt(select(0f, _e575, (_e575 > 0f))));
    let _e604 = (cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(0f, 1f, 0f)).x + 0f);
    let _e606 = (cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(0f, 1f, 0f)).y + 0f);
    let _e608 = (cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
    let _e612 = (1f / length(vec3<f32>(_e604, _e606, _e608)));
    let _e613 = (_e604 * _e612);
    let _e614 = (_e606 * _e612);
    let _e615 = (_e608 * _e612);
    let _e631 = uniform_struct_0_0_.f0_.x;
    let _e635 = uniform_struct_0_0_.f1_.x;
    let _e639 = uniform_struct_0_0_.f2_.x;
    let _e643 = uniform_struct_0_0_.f3_.x;
    let _e653 = uniform_struct_0_0_.f0_.y;
    let _e657 = uniform_struct_0_0_.f1_.y;
    let _e661 = uniform_struct_0_0_.f2_.y;
    let _e665 = uniform_struct_0_0_.f3_.y;
    let _e675 = uniform_struct_0_0_.f0_.w;
    let _e679 = uniform_struct_0_0_.f1_.w;
    let _e683 = uniform_struct_0_0_.f2_.w;
    let _e687 = uniform_struct_0_0_.f3_.w;
    let _e693 = (_e687 + (((_e149 * _e675) + (_e150 * _e679)) + (_e151 * _e683)));
    let _e697 = select(0.5f, _e693, (_e693 > 0.5f));
    let _e738 = ((((min(u32(floor((((((_e665 + (((_e149 * _e653) + (_e150 * _e657)) + (_e151 * _e661))) / _e697) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e643 + (((_e149 * _e631) + (_e150 * _e635)) + (_e151 * _e639))) / _e697) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e697 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e741 = uniform_struct_0_19_.f2_;
    let _e744 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e21, 0f);
    let _e748 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e21, 0f);
    let _e750 = (_e744.x * _e748.x);
    let _e752 = bitcast<f32>(_e502);
    let _e756 = (_e215 * _e215);
    let _e760 = max((1f - _e756), 0f);
    let _e762 = (sqrt(_e760) / _e752);
    let _e773 = ((_e752 + -1f) / (_e752 + 1f));
    let _e775 = (_e773 * _e773);
    let _e779 = (((bitcast<f32>(_e497) * 1000f) * (_e752 * 12.566371f)) * sqrt(max((1f - (_e762 * _e762)), 0f)));
    let _e790 = (_e775 * 2f);
    let _e796 = (1f - (_e775 * _e775));
    let _e808 = clamp(bitcast<f32>(_e492), 0f, 1f);
    let _e813 = ((_e808 * ((((_e790 * cos((_e779 / 650f))) / _e796) + 1f) + -1f)) + 1f);
    let _e818 = ((_e808 * ((((_e790 * cos((_e779 / 550f))) / _e796) + 1f) + -1f)) + 1f);
    let _e823 = ((_e808 * ((((_e790 * cos((_e779 / 450f))) / _e796) + 1f) + -1f)) + 1f);
    let _e824 = bitcast<f32>(_e452);
    let _e825 = bitcast<f32>(_e487);
    let _e826 = bitcast<f32>(_e220);
    let _e827 = bitcast<f32>(_e250);
    let _e828 = bitcast<f32>(_e382);
    let _e833 = ((_e825 + -1f) / (_e825 + 1f));
    let _e836 = (_e25.x * _e826);
    let _e837 = (_e25.y * _e826);
    let _e838 = (_e25.z * _e826);
    let _e839 = bitcast<f32>(_e402);
    let _e840 = bitcast<f32>(_e407);
    let _e841 = bitcast<f32>(_e412);
    let _e844 = !((_e824 <= 0f));
    if _e844 {
        let _e850 = (1f - ((1f - (_e833 * _e833)) / (_e825 * _e825)));
        let _e852 = (1f - _e850);
        let _e853 = (_e838 * _e827);
        let _e866 = (_e837 * _e827);
        let _e879 = (_e836 * _e827);
        let _e893 = (_e824 * bitcast<f32>(_e467));
        _15_u002e_sroa_u002e_0_u002e_0_ = ((_e893 * ((_e852 / max((1f - ((_e879 + (_e35.y * ((((_e25.x - _e839) * _e828) + _e839) - _e879))) * _e850)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_5_u002e_0_ = ((_e893 * ((_e852 / max((1f - ((_e866 + (_e35.y * ((((_e25.y - _e840) * _e828) + _e840) - _e866))) * _e850)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_8_u002e_0_ = ((_e893 * ((_e852 / max((1f - ((_e853 + (_e35.y * ((((_e25.z - _e841) * _e828) + _e841) - _e853))) * _e850)), 0.000001f)) + -1f)) + 1f);
    } else {
        _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e919 = _15_u002e_sroa_u002e_0_u002e_0_;
    let _e921 = _15_u002e_sroa_u002e_5_u002e_0_;
    let _e923 = _15_u002e_sroa_u002e_8_u002e_0_;
    let _e926 = uniform_struct_0_1_.f5_;
    let _e929 = uniform_struct_0_1_.f2_;
    let _e932 = storage_0_22_[_e738];
    let _e938 = storage_0_22_[(_e738 | 1u)];
    if (_e25.w < 0.001f) {
        discard;
    }
    let _e942 = ((_e938 * _e741) + _e929);
    if (_e942 == 0u) {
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
        let _e974 = bitcast<f32>(_e225);
        let _e975 = bitcast<f32>(_e302);
        let _e981 = ((_e975 + -1f) / (_e975 + 1f));
        let _e982 = (_e981 * _e981);
        let _e983 = bitcast<f32>(_e312);
        let _e984 = bitcast<f32>(_e317);
        let _e985 = bitcast<f32>(_e322);
        let _e986 = (_e581 * _e581);
        let _e988 = (1f - bitcast<f32>(_e307));
        let _e993 = (2f / ((_e988 * _e988) + 1f));
        let _e995 = select(_e581, _e974, (_e581 < _e974));
        let _e999 = (_e206 - (_e184 * _e215));
        let _e1000 = (_e207 - (_e185 * _e215));
        let _e1001 = (_e208 - (_e186 * _e215));
        let _e1004 = (1f - _e35.y);
        let _e1009 = max((_e995 * _e995), 0.000001f);
        let _e1010 = (_e1009 * _e1009);
        let _e1028 = bitcast<f32>(_e457);
        let _e1029 = (_e833 * _e833);
        let _e1032 = (_e1028 * _e1028);
        let _e1034 = (1f - bitcast<f32>(_e462));
        let _e1039 = (2f / ((_e1034 * _e1034) + 1f));
        let _e1043 = bitcast<f32>(_e427);
        let _e1047 = bitcast<f32>(_e432);
        let _e1048 = (_e1047 * _e1047);
        let _e1058 = bitcast<f32>(_e327);
        let _e1059 = bitcast<f32>(_e332);
        let _e1080 = select(0.999999f, (1f - _e211), _e213);
        let _e1091 = bitcast<f32>(_e387);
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
            let _e1130 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1132 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1134 = diff_acc_u002e_sroa_u002e_9_;
            let _e1136 = diff_acc_u002e_sroa_u002e_6_;
            let _e1138 = diff_acc_u002e_sroa_u002e_0_;
            let _e1140 = spec_acc_u002e_sroa_u002e_9_;
            let _e1142 = spec_acc_u002e_sroa_u002e_6_;
            let _e1144 = spec_acc_u002e_sroa_u002e_0_;
            let _e1146 = lo_u002e_sroa_u002e_9_;
            let _e1148 = lo_u002e_sroa_u002e_6_;
            let _e1150 = lo_u002e_sroa_u002e_0_;
            if (_e1132 < _e929) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1132;
            } else {
                let _e1156 = storage_0_21_[(((_e932 * _e741) - _e929) + _e1132)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1156;
            }
            let _e1159 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1161 = (_e1159 * 36u);
            let _e1164 = storage_0_20_[_e1161];
            let _e1165 = bitcast<f32>(_e1164);
            let _e1167 = (_e1161 + 8u);
            let _e1170 = storage_0_20_[_e1167];
            let _e1172 = (_e1161 + 9u);
            let _e1175 = storage_0_20_[_e1172];
            let _e1177 = (_e1161 + 10u);
            let _e1180 = storage_0_20_[_e1177];
            let _e1188 = length(vec3<f32>((bitcast<f32>(_e1170) - _e149), (bitcast<f32>(_e1175) - _e150), (bitcast<f32>(_e1180) - _e151)));
            let _e1190 = (_e1165 < 0.5f);
            let _e1193 = select(1f, 0f, _e1190);
            let _e1195 = (_e1161 + 16u);
            let _e1198 = storage_0_20_[_e1195];
            let _e1199 = bitcast<f32>(_e1198);
            let _e1211 = storage_0_20_[(_e1161 + 12u)];
            let _e1216 = storage_0_20_[(_e1161 + 13u)];
            let _e1221 = storage_0_20_[(_e1161 + 14u)];
            let _e1226 = storage_0_20_[(_e1161 + 15u)];
            let _e1227 = bitcast<f32>(_e1226);
            let _e1230 = storage_0_20_[_e1167];
            let _e1233 = storage_0_20_[_e1172];
            let _e1236 = storage_0_20_[_e1177];
            let _e1238 = (_e149 - bitcast<f32>(_e1230));
            let _e1240 = (_e150 - bitcast<f32>(_e1233));
            let _e1242 = (_e151 - bitcast<f32>(_e1236));
            let _e1246 = (1f / length(vec3<f32>(_e1238, _e1240, _e1242)));
            let _e1251 = (_e1161 + 4u);
            let _e1254 = storage_0_20_[_e1251];
            let _e1256 = (_e1161 + 5u);
            let _e1259 = storage_0_20_[_e1256];
            let _e1261 = (_e1161 + 6u);
            let _e1264 = storage_0_20_[_e1261];
            let _e1265 = bitcast<f32>(_e1254);
            let _e1266 = bitcast<f32>(_e1259);
            let _e1267 = bitcast<f32>(_e1264);
            let _e1271 = (1f / length(vec3<f32>(_e1265, _e1266, _e1267)));
            let _e1282 = storage_0_20_[(_e1161 + 18u)];
            let _e1288 = storage_0_20_[(_e1161 + 17u)];
            let _e1295 = select(1f, 0f, (_e1165 < 1.5f));
            let _e1297 = mix(1f, smoothstep(bitcast<f32>(_e1282), bitcast<f32>(_e1288), dot(vec3<f32>((_e1271 * _e1265), (_e1271 * _e1266), (_e1271 * _e1267)), vec3<f32>((_e1238 * _e1246), (_e1240 * _e1246), (_e1242 * _e1246)))), _e1295);
            let _e1298 = (_e1188 * _e1188);
            let _e1313 = (mix(1f, (1f - smoothstep((_e1199 * 0.99f), _e1199, _e1188)), _e1193) * mix(1f, (1f / select(_e1298, 0.000001f, (_e1298 < 0.000001f))), _e1193));
            let _e1317 = (_e1297 * ((bitcast<f32>(_e1211) * _e1227) * _e1313));
            let _e1318 = (_e1297 * ((bitcast<f32>(_e1216) * _e1227) * _e1313));
            let _e1319 = (_e1297 * ((bitcast<f32>(_e1221) * _e1227) * _e1313));
            let _e1323 = select((1f - _e1295), 0f, _e1190);
            if (((1f - _e1193) * select(1f, 0f, (_e1199 < 0.5f))) > 0.5f) {
                let _e1338 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1343 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1348 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1351 = dot(vec3<f32>((_e149 - _e190), (_e150 - _e194), (_e151 - _e198)), vec3<f32>(_e1338, _e1343, _e1348));
                let _e1356 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1361 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1366 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1371 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1375 = uniform_struct_0_1_.f6_.f3_;
                let _e1379 = select(1f, 0f, (_e1351 < _e1361));
                let _e1383 = select(1f, 0f, (_e1351 < _e1366));
                let _e1387 = select(1f, 0f, (_e1351 < _e1371));
                let _e1390 = u32(((_e1379 + _e1383) + _e1387));
                let _e1393 = mix(mix(mix(_e1361, _e1366, _e1379), _e1371, _e1383), _e1375, _e1387);
                let _e1403 = uniform_struct_0_1_.f6_.f0_[_e1390].f0_.x;
                let _e1410 = uniform_struct_0_1_.f6_.f0_[_e1390].f1_.x;
                let _e1417 = uniform_struct_0_1_.f6_.f0_[_e1390].f2_.x;
                let _e1424 = uniform_struct_0_1_.f6_.f0_[_e1390].f3_.x;
                let _e1437 = uniform_struct_0_1_.f6_.f0_[_e1390].f0_.y;
                let _e1444 = uniform_struct_0_1_.f6_.f0_[_e1390].f1_.y;
                let _e1451 = uniform_struct_0_1_.f6_.f0_[_e1390].f2_.y;
                let _e1458 = uniform_struct_0_1_.f6_.f0_[_e1390].f3_.y;
                let _e1471 = uniform_struct_0_1_.f6_.f0_[_e1390].f0_.z;
                let _e1478 = uniform_struct_0_1_.f6_.f0_[_e1390].f1_.z;
                let _e1485 = uniform_struct_0_1_.f6_.f0_[_e1390].f2_.z;
                let _e1492 = uniform_struct_0_1_.f6_.f0_[_e1390].f3_.z;
                let _e1505 = uniform_struct_0_1_.f6_.f0_[_e1390].f0_.w;
                let _e1512 = uniform_struct_0_1_.f6_.f0_[_e1390].f1_.w;
                let _e1519 = uniform_struct_0_1_.f6_.f0_[_e1390].f2_.w;
                let _e1526 = uniform_struct_0_1_.f6_.f0_[_e1390].f3_.w;
                let _e1532 = (_e1526 + (((_e149 * _e1505) + (_e150 * _e1512)) + (_e151 * _e1519)));
                let _e1549 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1424 + (((_e149 * _e1403) + (_e150 * _e1410)) + (_e151 * _e1417))) / _e1532) * 0.5f) + 0.5f), (0.5f - (((_e1458 + (((_e149 * _e1437) + (_e150 * _e1444)) + (_e151 * _e1451))) / _e1532) * 0.5f))), _e1390, (((_e1492 + (((_e149 * _e1471) + (_e150 * _e1478)) + (_e151 * _e1485))) / _e1532) + -0.001f));
                if (_e1390 < 3u) {
                    let _e1554 = ((_e1393 - mix(mix(mix(_e1356, _e1361, _e1379), _e1366, _e1383), _e1371, _e1387)) * 0.08f);
                    let _e1560 = ((_e1393 - _e1351) / select(_e1554, 0.000001f, (_e1554 < 0.000001f)));
                    let _e1564 = select(_e1560, 0f, (_e1560 < 0f));
                    let _e1570 = (_e1390 + 1u);
                    let _e1577 = uniform_struct_0_1_.f6_.f0_[_e1570].f0_.x;
                    let _e1584 = uniform_struct_0_1_.f6_.f0_[_e1570].f1_.x;
                    let _e1591 = uniform_struct_0_1_.f6_.f0_[_e1570].f2_.x;
                    let _e1598 = uniform_struct_0_1_.f6_.f0_[_e1570].f3_.x;
                    let _e1611 = uniform_struct_0_1_.f6_.f0_[_e1570].f0_.y;
                    let _e1618 = uniform_struct_0_1_.f6_.f0_[_e1570].f1_.y;
                    let _e1625 = uniform_struct_0_1_.f6_.f0_[_e1570].f2_.y;
                    let _e1632 = uniform_struct_0_1_.f6_.f0_[_e1570].f3_.y;
                    let _e1645 = uniform_struct_0_1_.f6_.f0_[_e1570].f0_.z;
                    let _e1652 = uniform_struct_0_1_.f6_.f0_[_e1570].f1_.z;
                    let _e1659 = uniform_struct_0_1_.f6_.f0_[_e1570].f2_.z;
                    let _e1666 = uniform_struct_0_1_.f6_.f0_[_e1570].f3_.z;
                    let _e1679 = uniform_struct_0_1_.f6_.f0_[_e1570].f0_.w;
                    let _e1686 = uniform_struct_0_1_.f6_.f0_[_e1570].f1_.w;
                    let _e1693 = uniform_struct_0_1_.f6_.f0_[_e1570].f2_.w;
                    let _e1700 = uniform_struct_0_1_.f6_.f0_[_e1570].f3_.w;
                    let _e1706 = (_e1700 + (((_e149 * _e1679) + (_e150 * _e1686)) + (_e151 * _e1693)));
                    let _e1723 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1598 + (((_e149 * _e1577) + (_e150 * _e1584)) + (_e151 * _e1591))) / _e1706) * 0.5f) + 0.5f), (0.5f - (((_e1632 + (((_e149 * _e1611) + (_e150 * _e1618)) + (_e151 * _e1625))) / _e1706) * 0.5f))), _e1570, (((_e1666 + (((_e149 * _e1645) + (_e150 * _e1652)) + (_e151 * _e1659))) / _e1706) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1723, _e1549, select(_e1564, 1f, (_e1564 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1549;
                }
                let _e1728 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1317 * _e1728);
                radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1318 * _e1728);
                radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1319 * _e1728);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1317;
                radiance_u002e_sroa_u002e_12_u002e_0_ = _e1318;
                radiance_u002e_sroa_u002e_20_u002e_0_ = _e1319;
            }
            let _e1739 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1741 = radiance_u002e_sroa_u002e_12_u002e_0_;
            let _e1743 = radiance_u002e_sroa_u002e_20_u002e_0_;
            let _e1745 = (_e1161 + 19u);
            let _e1748 = storage_0_20_[_e1745];
            if !((bitcast<f32>(_e1748) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1739;
                radiance_u002e_sroa_u002e_12_u002e_2_ = _e1741;
                radiance_u002e_sroa_u002e_20_u002e_2_ = _e1743;
            } else {
                if !((_e1323 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1739;
                    radiance_u002e_sroa_u002e_12_u002e_1_ = _e1741;
                    radiance_u002e_sroa_u002e_20_u002e_1_ = _e1743;
                } else {
                    let _e1766 = storage_0_20_[(_e1161 + 20u)];
                    let _e1772 = storage_0_20_[(_e1161 + 24u)];
                    let _e1778 = storage_0_20_[(_e1161 + 28u)];
                    let _e1784 = storage_0_20_[(_e1161 + 32u)];
                    let _e1796 = storage_0_20_[(_e1161 + 21u)];
                    let _e1802 = storage_0_20_[(_e1161 + 25u)];
                    let _e1808 = storage_0_20_[(_e1161 + 29u)];
                    let _e1814 = storage_0_20_[(_e1161 + 33u)];
                    let _e1826 = storage_0_20_[(_e1161 + 22u)];
                    let _e1832 = storage_0_20_[(_e1161 + 26u)];
                    let _e1838 = storage_0_20_[(_e1161 + 30u)];
                    let _e1844 = storage_0_20_[(_e1161 + 34u)];
                    let _e1856 = storage_0_20_[(_e1161 + 23u)];
                    let _e1862 = storage_0_20_[(_e1161 + 27u)];
                    let _e1868 = storage_0_20_[(_e1161 + 31u)];
                    let _e1874 = storage_0_20_[(_e1161 + 35u)];
                    let _e1881 = ((((_e149 * bitcast<f32>(_e1856)) + (_e150 * bitcast<f32>(_e1862))) + (_e151 * bitcast<f32>(_e1868))) + bitcast<f32>(_e1874));
                    let _e1886 = (((((((_e149 * bitcast<f32>(_e1766)) + (_e150 * bitcast<f32>(_e1772))) + (_e151 * bitcast<f32>(_e1778))) + bitcast<f32>(_e1784)) / _e1881) * 0.5f) + 0.5f);
                    let _e1891 = (0.5f - ((((((_e149 * bitcast<f32>(_e1796)) + (_e150 * bitcast<f32>(_e1802))) + (_e151 * bitcast<f32>(_e1808))) + bitcast<f32>(_e1814)) / _e1881) * 0.5f));
                    let _e1896 = storage_0_20_[(_e1161 | 3u)];
                    let _e1897 = bitcast<f32>(_e1896);
                    let _e1900 = storage_0_20_[_e1745];
                    if (_e1897 > 0f) {
                        let _e1909 = storage_0_20_[(_e1161 | 1u)];
                        let _e1915 = storage_0_20_[(_e1161 | 2u)];
                        let _e1919 = storage_0_20_[_e1745];
                        let _e1924 = (((bitcast<f32>(_e1919) - _e1897) * 0.25f) / _e1897);
                        let _e1926 = (1f - _e1924);
                        let _e1928 = select(_e1886, _e1924, (_e1886 < _e1924));
                        let _e1932 = select(_e1891, _e1924, (_e1891 < _e1924));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1932, _e1926, (_e1932 > _e1926)) * _e1897) + bitcast<f32>(_e1915));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1928, _e1926, (_e1928 > _e1926)) * _e1897) + bitcast<f32>(_e1909));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1900));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1891;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1886;
                    }
                    let _e1947 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1949 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1951 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1958 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e1951, _e1949), _e1947, ((((((_e149 * bitcast<f32>(_e1826)) + (_e150 * bitcast<f32>(_e1832))) + (_e151 * bitcast<f32>(_e1838))) + bitcast<f32>(_e1844)) / _e1881) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1739 * _e1958);
                    radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1741 * _e1958);
                    radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1743 * _e1958);
                }
                let _e1966 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1968 = radiance_u002e_sroa_u002e_12_u002e_1_;
                let _e1970 = radiance_u002e_sroa_u002e_20_u002e_1_;
                if (_e1323 > 0.5f) {
                    let _e1975 = storage_0_20_[_e1167];
                    let _e1978 = storage_0_20_[_e1172];
                    let _e1981 = storage_0_20_[_e1177];
                    let _e1983 = (_e149 - bitcast<f32>(_e1975));
                    let _e1985 = (_e150 - bitcast<f32>(_e1978));
                    let _e1987 = (_e151 - bitcast<f32>(_e1981));
                    let _e1988 = abs(_e1983);
                    let _e1989 = abs(_e1985);
                    let _e1991 = select(_e1988, _e1989, (_e1989 > _e1988));
                    let _e1992 = abs(_e1987);
                    let _e1997 = storage_0_20_[_e1195];
                    let _e2003 = select(bitcast<f32>(_e1997), 1f, (bitcast<f32>(_e1997) < 1f));
                    let _e2005 = (_e2003 + -0.1f);
                    let _e2013 = (((_e2003 / _e2005) - ((_e2003 * 0.1f) / (select(_e1991, _e1992, (_e1992 > _e1991)) * _e2005))) + -0.001f);
                    let _e2018 = storage_0_20_[(_e1161 | 3u)];
                    let _e2019 = bitcast<f32>(_e2018);
                    if (_e2019 > 0f) {
                        let _e2022 = abs(_e1983);
                        let _e2023 = abs(_e1985);
                        let _e2024 = abs(_e1987);
                        let _e2026 = select(_e2023, _e2024, (_e2024 > _e2023));
                        let _e2028 = select(_e2022, _e2026, (_e2026 > _e2022));
                        let _e2029 = -(_e1987);
                        let _e2030 = -(_e1985);
                        if ((_e2022 >= _e2023) & (_e2022 >= _e2024)) {
                            if (_e1983 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2030;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1987;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2030;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2029;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e2023 >= _e2024)) {
                                if (_e1987 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2030;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1983);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2030;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1983;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1985 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2029;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1983;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1987;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1983;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2068 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2070 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2072 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2077 = (((_e2070 / _e2028) * 0.5f) + 0.5f);
                        let _e2082 = (((_e2068 / _e2028) * 0.5f) + 0.5f);
                        let _e2087 = storage_0_20_[(_e1161 | 1u)];
                        let _e2093 = storage_0_20_[(_e1161 | 2u)];
                        let _e2097 = storage_0_20_[_e1745];
                        let _e2098 = bitcast<f32>(_e2097);
                        let _e2102 = (((_e2098 - _e2019) * 0.25f) / _e2019);
                        let _e2104 = (1f - _e2102);
                        let _e2106 = select(_e2077, _e2102, (_e2077 < _e2102));
                        let _e2110 = select(_e2082, _e2102, (_e2082 < _e2102));
                        let _e2123 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2072 * _e2098) + bitcast<f32>(_e2087)) + (select(_e2106, _e2104, (_e2106 > _e2104)) * _e2019)), ((select(_e2110, _e2104, (_e2110 > _e2104)) * _e2019) + bitcast<f32>(_e2093))), 0u, _e2013);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2123;
                    } else {
                        let _e2127 = storage_0_20_[_e1745];
                        let _e2133 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e1983, _e1985, _e1987), u32(bitcast<f32>(_e2127)), _e2013);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e2133;
                    }
                    let _e2136 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1966 * _e2136);
                    radiance_u002e_sroa_u002e_12_u002e_2_ = (_e1968 * _e2136);
                    radiance_u002e_sroa_u002e_20_u002e_2_ = (_e1970 * _e2136);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1966;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1968;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1970;
                }
            }
            let _e2147 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2149 = radiance_u002e_sroa_u002e_12_u002e_2_;
            let _e2151 = radiance_u002e_sroa_u002e_20_u002e_2_;
            if (_e926 == 6u) {
                let _e2154 = storage_0_20_[_e1161];
                let _e2155 = bitcast<f32>(_e2154);
                let _e2158 = storage_0_20_[_e1195];
                let _e2162 = storage_0_20_[_e1745];
                let _e2167 = select(1f, 0f, (_e2155 < 0.5f));
                if (((1f - _e2167) * select(1f, 0f, (bitcast<f32>(_e2158) < 0.5f))) > 0.5f) {
                    let _e2184 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2189 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2194 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2197 = dot(vec3<f32>((_e149 - _e190), (_e150 - _e194), (_e151 - _e198)), vec3<f32>(_e2184, _e2189, _e2194));
                    let _e2202 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2207 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2212 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2217 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2221 = uniform_struct_0_1_.f6_.f3_;
                    let _e2225 = select(1f, 0f, (_e2197 < _e2207));
                    let _e2229 = select(1f, 0f, (_e2197 < _e2212));
                    let _e2233 = select(1f, 0f, (_e2197 < _e2217));
                    let _e2236 = u32(((_e2225 + _e2229) + _e2233));
                    let _e2239 = mix(mix(mix(_e2207, _e2212, _e2225), _e2217, _e2229), _e2221, _e2233);
                    let _e2249 = uniform_struct_0_1_.f6_.f0_[_e2236].f0_.x;
                    let _e2256 = uniform_struct_0_1_.f6_.f0_[_e2236].f1_.x;
                    let _e2263 = uniform_struct_0_1_.f6_.f0_[_e2236].f2_.x;
                    let _e2270 = uniform_struct_0_1_.f6_.f0_[_e2236].f3_.x;
                    let _e2283 = uniform_struct_0_1_.f6_.f0_[_e2236].f0_.y;
                    let _e2290 = uniform_struct_0_1_.f6_.f0_[_e2236].f1_.y;
                    let _e2297 = uniform_struct_0_1_.f6_.f0_[_e2236].f2_.y;
                    let _e2304 = uniform_struct_0_1_.f6_.f0_[_e2236].f3_.y;
                    let _e2317 = uniform_struct_0_1_.f6_.f0_[_e2236].f0_.z;
                    let _e2324 = uniform_struct_0_1_.f6_.f0_[_e2236].f1_.z;
                    let _e2331 = uniform_struct_0_1_.f6_.f0_[_e2236].f2_.z;
                    let _e2338 = uniform_struct_0_1_.f6_.f0_[_e2236].f3_.z;
                    let _e2351 = uniform_struct_0_1_.f6_.f0_[_e2236].f0_.w;
                    let _e2358 = uniform_struct_0_1_.f6_.f0_[_e2236].f1_.w;
                    let _e2365 = uniform_struct_0_1_.f6_.f0_[_e2236].f2_.w;
                    let _e2372 = uniform_struct_0_1_.f6_.f0_[_e2236].f3_.w;
                    let _e2378 = (_e2372 + (((_e149 * _e2351) + (_e150 * _e2358)) + (_e151 * _e2365)));
                    let _e2395 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2270 + (((_e149 * _e2249) + (_e150 * _e2256)) + (_e151 * _e2263))) / _e2378) * 0.5f) + 0.5f), (0.5f - (((_e2304 + (((_e149 * _e2283) + (_e150 * _e2290)) + (_e151 * _e2297))) / _e2378) * 0.5f))), _e2236, (((_e2338 + (((_e149 * _e2317) + (_e150 * _e2324)) + (_e151 * _e2331))) / _e2378) + -0.001f));
                    if (_e2236 < 3u) {
                        let _e2400 = ((_e2239 - mix(mix(mix(_e2202, _e2207, _e2225), _e2212, _e2229), _e2217, _e2233)) * 0.08f);
                        let _e2406 = ((_e2239 - _e2197) / select(_e2400, 0.000001f, (_e2400 < 0.000001f)));
                        let _e2410 = select(_e2406, 0f, (_e2406 < 0f));
                        let _e2416 = (_e2236 + 1u);
                        let _e2423 = uniform_struct_0_1_.f6_.f0_[_e2416].f0_.x;
                        let _e2430 = uniform_struct_0_1_.f6_.f0_[_e2416].f1_.x;
                        let _e2437 = uniform_struct_0_1_.f6_.f0_[_e2416].f2_.x;
                        let _e2444 = uniform_struct_0_1_.f6_.f0_[_e2416].f3_.x;
                        let _e2457 = uniform_struct_0_1_.f6_.f0_[_e2416].f0_.y;
                        let _e2464 = uniform_struct_0_1_.f6_.f0_[_e2416].f1_.y;
                        let _e2471 = uniform_struct_0_1_.f6_.f0_[_e2416].f2_.y;
                        let _e2478 = uniform_struct_0_1_.f6_.f0_[_e2416].f3_.y;
                        let _e2491 = uniform_struct_0_1_.f6_.f0_[_e2416].f0_.z;
                        let _e2498 = uniform_struct_0_1_.f6_.f0_[_e2416].f1_.z;
                        let _e2505 = uniform_struct_0_1_.f6_.f0_[_e2416].f2_.z;
                        let _e2512 = uniform_struct_0_1_.f6_.f0_[_e2416].f3_.z;
                        let _e2525 = uniform_struct_0_1_.f6_.f0_[_e2416].f0_.w;
                        let _e2532 = uniform_struct_0_1_.f6_.f0_[_e2416].f1_.w;
                        let _e2539 = uniform_struct_0_1_.f6_.f0_[_e2416].f2_.w;
                        let _e2546 = uniform_struct_0_1_.f6_.f0_[_e2416].f3_.w;
                        let _e2552 = (_e2546 + (((_e149 * _e2525) + (_e150 * _e2532)) + (_e151 * _e2539)));
                        let _e2569 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2444 + (((_e149 * _e2423) + (_e150 * _e2430)) + (_e151 * _e2437))) / _e2552) * 0.5f) + 0.5f), (0.5f - (((_e2478 + (((_e149 * _e2457) + (_e150 * _e2464)) + (_e151 * _e2471))) / _e2552) * 0.5f))), _e2416, (((_e2512 + (((_e149 * _e2491) + (_e150 * _e2498)) + (_e151 * _e2505))) / _e2552) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2569, _e2395, select(_e2410, 1f, (_e2410 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e2395;
                    }
                } else {
                    if (bitcast<f32>(_e2162) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                    } else {
                        if ((_e2155 < 1.5f) & (_e2167 > 0.5f)) {
                            let _e2583 = storage_0_20_[_e1167];
                            let _e2586 = storage_0_20_[_e1172];
                            let _e2589 = storage_0_20_[_e1177];
                            let _e2591 = (_e149 - bitcast<f32>(_e2583));
                            let _e2593 = (_e150 - bitcast<f32>(_e2586));
                            let _e2595 = (_e151 - bitcast<f32>(_e2589));
                            let _e2596 = abs(_e2591);
                            let _e2597 = abs(_e2593);
                            let _e2599 = select(_e2596, _e2597, (_e2597 > _e2596));
                            let _e2600 = abs(_e2595);
                            let _e2605 = storage_0_20_[_e1195];
                            let _e2611 = select(bitcast<f32>(_e2605), 1f, (bitcast<f32>(_e2605) < 1f));
                            let _e2613 = (_e2611 + -0.1f);
                            let _e2621 = (((_e2611 / _e2613) - ((_e2611 * 0.1f) / (select(_e2599, _e2600, (_e2600 > _e2599)) * _e2613))) + -0.001f);
                            let _e2626 = storage_0_20_[(_e1161 | 3u)];
                            let _e2627 = bitcast<f32>(_e2626);
                            if (_e2627 > 0f) {
                                let _e2630 = abs(_e2591);
                                let _e2631 = abs(_e2593);
                                let _e2632 = abs(_e2595);
                                let _e2634 = select(_e2631, _e2632, (_e2632 > _e2631));
                                let _e2636 = select(_e2630, _e2634, (_e2634 > _e2630));
                                let _e2637 = -(_e2595);
                                let _e2638 = -(_e2593);
                                if ((_e2630 >= _e2631) & (_e2630 >= _e2632)) {
                                    if (_e2591 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2638;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2595;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2638;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2637;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2631 >= _e2632)) {
                                        if (_e2595 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2638;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2591);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2638;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2591;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2593 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2637;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2591;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2595;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2591;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e2676 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2678 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2680 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2685 = (((_e2678 / _e2636) * 0.5f) + 0.5f);
                                let _e2690 = (((_e2676 / _e2636) * 0.5f) + 0.5f);
                                let _e2695 = storage_0_20_[(_e1161 | 1u)];
                                let _e2701 = storage_0_20_[(_e1161 | 2u)];
                                let _e2705 = storage_0_20_[_e1745];
                                let _e2706 = bitcast<f32>(_e2705);
                                let _e2710 = (((_e2706 - _e2627) * 0.25f) / _e2627);
                                let _e2712 = (1f - _e2710);
                                let _e2714 = select(_e2685, _e2710, (_e2685 < _e2710));
                                let _e2718 = select(_e2690, _e2710, (_e2690 < _e2710));
                                let _e2731 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2680 * _e2706) + bitcast<f32>(_e2695)) + (select(_e2714, _e2712, (_e2714 > _e2712)) * _e2627)), ((select(_e2718, _e2712, (_e2718 > _e2712)) * _e2627) + bitcast<f32>(_e2701))), 0u, _e2621);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2731;
                            } else {
                                let _e2735 = storage_0_20_[_e1745];
                                let _e2741 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2591, _e2593, _e2595), u32(bitcast<f32>(_e2735)), _e2621);
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2741;
                            }
                        } else {
                            let _e2747 = storage_0_20_[(_e1161 + 20u)];
                            let _e2753 = storage_0_20_[(_e1161 + 24u)];
                            let _e2759 = storage_0_20_[(_e1161 + 28u)];
                            let _e2765 = storage_0_20_[(_e1161 + 32u)];
                            let _e2777 = storage_0_20_[(_e1161 + 21u)];
                            let _e2783 = storage_0_20_[(_e1161 + 25u)];
                            let _e2789 = storage_0_20_[(_e1161 + 29u)];
                            let _e2795 = storage_0_20_[(_e1161 + 33u)];
                            let _e2807 = storage_0_20_[(_e1161 + 22u)];
                            let _e2813 = storage_0_20_[(_e1161 + 26u)];
                            let _e2819 = storage_0_20_[(_e1161 + 30u)];
                            let _e2825 = storage_0_20_[(_e1161 + 34u)];
                            let _e2837 = storage_0_20_[(_e1161 + 23u)];
                            let _e2843 = storage_0_20_[(_e1161 + 27u)];
                            let _e2849 = storage_0_20_[(_e1161 + 31u)];
                            let _e2855 = storage_0_20_[(_e1161 + 35u)];
                            let _e2862 = ((((_e149 * bitcast<f32>(_e2837)) + (_e150 * bitcast<f32>(_e2843))) + (_e151 * bitcast<f32>(_e2849))) + bitcast<f32>(_e2855));
                            let _e2867 = (((((((_e149 * bitcast<f32>(_e2747)) + (_e150 * bitcast<f32>(_e2753))) + (_e151 * bitcast<f32>(_e2759))) + bitcast<f32>(_e2765)) / _e2862) * 0.5f) + 0.5f);
                            let _e2872 = (0.5f - ((((((_e149 * bitcast<f32>(_e2777)) + (_e150 * bitcast<f32>(_e2783))) + (_e151 * bitcast<f32>(_e2789))) + bitcast<f32>(_e2795)) / _e2862) * 0.5f));
                            let _e2877 = storage_0_20_[(_e1161 | 3u)];
                            let _e2878 = bitcast<f32>(_e2877);
                            let _e2881 = storage_0_20_[_e1745];
                            if (_e2878 > 0f) {
                                let _e2890 = storage_0_20_[(_e1161 | 1u)];
                                let _e2896 = storage_0_20_[(_e1161 | 2u)];
                                let _e2900 = storage_0_20_[_e1745];
                                let _e2905 = (((bitcast<f32>(_e2900) - _e2878) * 0.25f) / _e2878);
                                let _e2907 = (1f - _e2905);
                                let _e2909 = select(_e2867, _e2905, (_e2867 < _e2905));
                                let _e2913 = select(_e2872, _e2905, (_e2872 < _e2905));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2913, _e2907, (_e2913 > _e2907)) * _e2878) + bitcast<f32>(_e2896));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e2909, _e2907, (_e2909 > _e2907)) * _e2878) + bitcast<f32>(_e2890));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2881));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e2872;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e2867;
                            }
                            let _e2928 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2930 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2932 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e2939 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2932, _e2930), _e2928, ((((((_e149 * bitcast<f32>(_e2807)) + (_e150 * bitcast<f32>(_e2813))) + (_e151 * bitcast<f32>(_e2819))) + bitcast<f32>(_e2825)) / _e2862) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2939;
                        }
                    }
                }
                let _e2942 = _0_u002e_sroa_u002e_0_u002e_0_1;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2942, _e1130, (_e1130 < _e2942));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1130;
            }
            let _e2948 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2948;
            let _e2952 = storage_0_20_[_e1167];
            let _e2955 = storage_0_20_[_e1172];
            let _e2958 = storage_0_20_[_e1177];
            let _e2960 = (bitcast<f32>(_e2952) - _e149);
            let _e2962 = (bitcast<f32>(_e2955) - _e150);
            let _e2964 = (bitcast<f32>(_e2958) - _e151);
            let _e2967 = storage_0_20_[_e1161];
            let _e2973 = select(1f, 0f, (bitcast<f32>(_e2967) < 0.5f));
            let _e2976 = storage_0_20_[_e1251];
            let _e2979 = storage_0_20_[_e1256];
            let _e2982 = storage_0_20_[_e1261];
            let _e2983 = bitcast<f32>(_e2976);
            let _e2984 = bitcast<f32>(_e2979);
            let _e2985 = bitcast<f32>(_e2982);
            let _e2989 = (1f / length(vec3<f32>(_e2983, _e2984, _e2985)));
            let _e2996 = (1f / length(vec3<f32>(_e2960, _e2962, _e2964)));
            let _e3000 = mix((_e2989 * _e2983), (_e2960 * _e2996), _e2973);
            let _e3001 = mix((_e2989 * _e2984), (_e2962 * _e2996), _e2973);
            let _e3002 = mix((_e2989 * _e2985), (_e2964 * _e2996), _e2973);
            let _e3006 = (1f / length(vec3<f32>(_e3000, _e3001, _e3002)));
            let _e3007 = (_e3000 * _e3006);
            let _e3008 = (_e3001 * _e3006);
            let _e3009 = (_e3002 * _e3006);
            let _e3014 = ((_e206 + _e3007) + 0f);
            let _e3016 = ((_e207 + _e3008) + 0f);
            let _e3018 = ((_e208 + _e3009) + 0.000001f);
            let _e3022 = (1f / length(vec3<f32>(_e3014, _e3016, _e3018)));
            let _e3023 = (_e3022 * _e3014);
            let _e3024 = (_e3022 * _e3016);
            let _e3025 = (_e3022 * _e3018);
            let _e3028 = dot(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e3007, _e3008, _e3009));
            let _e3032 = select(_e3028, 0.000001f, (_e3028 < 0.000001f));
            if (_e3032 > 0.000001f) {
                let _e3037 = dot(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e3023, _e3024, _e3025));
                let _e3041 = select(_e3037, 0.000001f, (_e3037 < 0.000001f));
                let _e3044 = dot(vec3<f32>(_e206, _e207, _e208), vec3<f32>(_e3023, _e3024, _e3025));
                let _e3048 = select(_e3044, 0.000001f, (_e3044 < 0.000001f));
                let _e3049 = mix(_e982, _e836, _e35.y);
                let _e3050 = mix(_e982, _e837, _e35.y);
                let _e3051 = mix(_e982, _e838, _e35.y);
                let _e3055 = pow(abs(0.85714287f), 5f);
                let _e3059 = select(_e3055, -(_e3055), (0.85714287f < 0f));
                let _e3061 = (1f - _e3049);
                let _e3063 = (_e3049 + (_e3061 * _e3059));
                let _e3065 = (1f - _e3050);
                let _e3067 = (_e3050 + (_e3065 * _e3059));
                let _e3069 = (1f - _e3051);
                let _e3071 = (_e3051 + (_e3069 * _e3059));
                let _e3076 = (1f - _e3048);
                let _e3087 = ((_e3048 * pow(abs(_e3076), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3090 = pow(abs(_e3076), 5f);
                let _e3094 = select(_e3090, -(_e3090), (_e3076 < 0f));
                let _e3116 = mix(_e982, _e836, _e35.y);
                let _e3117 = mix(_e982, _e837, _e35.y);
                let _e3118 = mix(_e982, _e838, _e35.y);
                let _e3122 = pow(abs(0.85714287f), 5f);
                let _e3126 = select(_e3122, -(_e3122), (0.85714287f < 0f));
                let _e3128 = (1f - _e3116);
                let _e3130 = (_e3116 + (_e3128 * _e3126));
                let _e3132 = (1f - _e3117);
                let _e3134 = (_e3117 + (_e3132 * _e3126));
                let _e3136 = (1f - _e3118);
                let _e3138 = (_e3118 + (_e3136 * _e3126));
                let _e3152 = ((_e3048 * pow(abs(_e3076), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3155 = pow(abs(_e3076), 5f);
                let _e3159 = select(_e3155, -(_e3155), (_e3076 < 0f));
                let _e3182 = (_e986 * sqrt(_e993));
                let _e3185 = (_e988 * (_e986 * sqrt(_e993)));
                let _e3188 = dot(vec3<f32>(_e3023, _e3024, _e3025), vec3<f32>(_e613, _e614, _e615));
                let _e3191 = dot(vec3<f32>(_e3023, _e3024, _e3025), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                let _e3193 = (_e3182 * _e3182);
                let _e3196 = (_e3185 * _e3185);
                let _e3199 = (_e3041 * _e3041);
                let _e3200 = (_e3199 + (((_e3188 * _e3188) / _e3193) + ((_e3191 * _e3191) / _e3196)));
                let _e3207 = (1f / (_e3200 * (((_e3182 * 3.1415927f) * _e3185) * _e3200)));
                let _e3210 = dot(vec3<f32>(_e206, _e207, _e208), vec3<f32>(_e613, _e614, _e615));
                let _e3213 = dot(vec3<f32>(_e206, _e207, _e208), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                let _e3216 = dot(vec3<f32>(_e3007, _e3008, _e3009), vec3<f32>(_e613, _e614, _e615));
                let _e3219 = dot(vec3<f32>(_e3007, _e3008, _e3009), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                let _e3225 = (_e3032 * _e3032);
                let _e3245 = (0.5f / max(((_e215 * sqrt(max((_e3225 + ((_e3193 * (_e3216 * _e3216)) + (_e3196 * (_e3219 * _e3219)))), 0.000001f))) + (_e3032 * sqrt(max((_e756 + ((_e3193 * (_e3210 * _e3210)) + (_e3196 * (_e3213 * _e3213)))), 0.000001f)))), 0.000001f));
                let _e3264 = (1f / length(vec3<f32>(_e999, _e1000, _e1001)));
                let _e3271 = (_e3007 - (_e184 * _e3032));
                let _e3272 = (_e3008 - (_e185 * _e3032));
                let _e3273 = (_e3009 - (_e186 * _e3032));
                let _e3277 = (1f / length(vec3<f32>(_e3271, _e3272, _e3273)));
                let _e3283 = dot(vec3<f32>((_e999 * _e3264), (_e1000 * _e3264), (_e1001 * _e3264)), vec3<f32>((_e3271 * _e3277), (_e3272 * _e3277), (_e3273 * _e3277)));
                let _e3288 = acos(max(_e215, 0f));
                let _e3291 = acos(max(_e3032, 0f));
                let _e3315 = (max((1f - dot(vec3<f32>((max(((_e3049 + (_e3061 * _e3094)) - ((_e3063 - (_e3063 * _e983)) * _e3087)), 0f) * _e827), (max(((_e3050 + (_e3065 * _e3094)) - ((_e3067 - (_e3067 * _e984)) * _e3087)), 0f) * _e827), (max(((_e3051 + (_e3069 * _e3094)) - ((_e3071 - (_e3071 * _e985)) * _e3087)), 0f) * _e827)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1010 * 0.5f) / (_e1010 + 0.57f))) + (tan(min(_e3288, _e3291)) * ((((_e1010 * 0.45f) / (_e1010 + 0.09f)) * select(0f, _e3283, (_e3283 > 0f))) * sin(max(_e3288, _e3291))))) * 0.31830987f));
                let _e3328 = (_e919 * ((_e813 * ((((max(((_e3116 + (_e3128 * _e3159)) - ((_e3130 - (_e3130 * _e983)) * _e3152)), 0f) * _e827) * _e3207) * _e3245) * _e826)) + (_e813 * (((_e25.x * _e1004) * _e3315) * _e826))));
                let _e3329 = (_e921 * ((_e818 * ((((max(((_e3117 + (_e3132 * _e3159)) - ((_e3134 - (_e3134 * _e984)) * _e3152)), 0f) * _e827) * _e3207) * _e3245) * _e826)) + (_e818 * (((_e25.y * _e1004) * _e3315) * _e826))));
                let _e3330 = (_e923 * ((_e823 * ((((max(((_e3118 + (_e3136 * _e3159)) - ((_e3138 - (_e3138 * _e985)) * _e3152)), 0f) * _e827) * _e3207) * _e3245) * _e826)) + (_e823 * (((_e25.z * _e1004) * _e3315) * _e826))));
                if (_e926 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1144;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1142;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1140;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1138;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1136;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1134;
                } else {
                    let _e3337 = mix(_e982, _e836, _e35.y);
                    let _e3338 = mix(_e982, _e837, _e35.y);
                    let _e3339 = mix(_e982, _e838, _e35.y);
                    let _e3343 = pow(abs(0.85714287f), 5f);
                    let _e3347 = select(_e3343, -(_e3343), (0.85714287f < 0f));
                    let _e3349 = (1f - _e3337);
                    let _e3351 = (_e3337 + (_e3349 * _e3347));
                    let _e3353 = (1f - _e3338);
                    let _e3355 = (_e3338 + (_e3353 * _e3347));
                    let _e3357 = (1f - _e3339);
                    let _e3359 = (_e3339 + (_e3357 * _e3347));
                    let _e3373 = ((_e3048 * pow(abs(_e3076), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3376 = pow(abs(_e3076), 5f);
                    let _e3380 = select(_e3376, -(_e3376), (_e3076 < 0f));
                    let _e3403 = (_e986 * sqrt(_e993));
                    let _e3406 = (_e988 * (_e986 * sqrt(_e993)));
                    let _e3409 = dot(vec3<f32>(_e3023, _e3024, _e3025), vec3<f32>(_e613, _e614, _e615));
                    let _e3412 = dot(vec3<f32>(_e3023, _e3024, _e3025), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                    let _e3414 = (_e3403 * _e3403);
                    let _e3417 = (_e3406 * _e3406);
                    let _e3420 = (_e3199 + (((_e3409 * _e3409) / _e3414) + ((_e3412 * _e3412) / _e3417)));
                    let _e3427 = (1f / (_e3420 * (((_e3403 * 3.1415927f) * _e3406) * _e3420)));
                    let _e3430 = dot(vec3<f32>(_e206, _e207, _e208), vec3<f32>(_e613, _e614, _e615));
                    let _e3433 = dot(vec3<f32>(_e206, _e207, _e208), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                    let _e3436 = dot(vec3<f32>(_e3007, _e3008, _e3009), vec3<f32>(_e613, _e614, _e615));
                    let _e3439 = dot(vec3<f32>(_e3007, _e3008, _e3009), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                    let _e3464 = (0.5f / max(((_e215 * sqrt(max((_e3225 + ((_e3414 * (_e3436 * _e3436)) + (_e3417 * (_e3439 * _e3439)))), 0.000001f))) + (_e3032 * sqrt(max((_e756 + ((_e3414 * (_e3430 * _e3430)) + (_e3417 * (_e3433 * _e3433)))), 0.000001f)))), 0.000001f));
                    let _e3480 = (_e919 * (_e813 * ((((max(((_e3337 + (_e3349 * _e3380)) - ((_e3351 - (_e3351 * _e983)) * _e3373)), 0f) * _e827) * _e3427) * _e3464) * _e826)));
                    let _e3481 = (_e921 * (_e818 * ((((max(((_e3338 + (_e3353 * _e3380)) - ((_e3355 - (_e3355 * _e984)) * _e3373)), 0f) * _e827) * _e3427) * _e3464) * _e826)));
                    let _e3482 = (_e923 * (_e823 * ((((max(((_e3339 + (_e3357 * _e3380)) - ((_e3359 - (_e3359 * _e985)) * _e3373)), 0f) * _e827) * _e3427) * _e3464) * _e826)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1144 + (_e2147 * (_e3032 * _e3480)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1142 + (_e2149 * (_e3032 * _e3481)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1140 + (_e2151 * (_e3032 * _e3482)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1138 + (_e2147 * (_e3032 * (_e3328 - _e3480))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1136 + (_e2149 * (_e3032 * (_e3329 - _e3481))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1134 + (_e2151 * (_e3032 * (_e3330 - _e3482))));
                }
                let _e3511 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3513 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3515 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e3517 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e3519 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e3521 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e844 {
                    let _e3524 = pow(abs(_e3076), 5f);
                    let _e3532 = (_e1032 * sqrt(_e1039));
                    let _e3535 = (_e1034 * (_e1032 * sqrt(_e1039)));
                    let _e3538 = dot(vec3<f32>(_e3023, _e3024, _e3025), vec3<f32>(_e613, _e614, _e615));
                    let _e3541 = dot(vec3<f32>(_e3023, _e3024, _e3025), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                    let _e3543 = (_e3532 * _e3532);
                    let _e3546 = (_e3535 * _e3535);
                    let _e3549 = (_e3199 + (((_e3538 * _e3538) / _e3543) + ((_e3541 * _e3541) / _e3546)));
                    let _e3559 = dot(vec3<f32>(_e206, _e207, _e208), vec3<f32>(_e613, _e614, _e615));
                    let _e3562 = dot(vec3<f32>(_e206, _e207, _e208), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                    let _e3565 = dot(vec3<f32>(_e3007, _e3008, _e3009), vec3<f32>(_e613, _e614, _e615));
                    let _e3568 = dot(vec3<f32>(_e3007, _e3008, _e3009), vec3<f32>(cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).x, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).y, cross(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e613, _e614, _e615)).z));
                    let _e3595 = ((_e1029 + ((1f - _e1029) * select(_e3524, -(_e3524), (_e3076 < 0f)))) * ((1f / (_e3549 * (((_e3532 * 3.1415927f) * _e3535) * _e3549))) * (0.5f / max(((_e215 * sqrt(max((_e3225 + ((_e3543 * (_e3565 * _e3565)) + (_e3546 * (_e3568 * _e3568)))), 0.000001f))) + (_e3032 * sqrt(max((_e756 + ((_e3543 * (_e3559 * _e3559)) + (_e3546 * (_e3562 * _e3562)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3595 * bitcast<f32>(_e472)) * _e824);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3595 * bitcast<f32>(_e477)) * _e824);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3595 * bitcast<f32>(_e482)) * _e824);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3612 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3614 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3616 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1043 <= 0f)) {
                    let _e3619 = (((_e1048 + -1f) * _e3199) + 1f);
                    let _e3640 = ((_e3048 * ((1f / ((_e1048 * (((1f / _e215) + (1f / _e3032)) + -2f)) + 1f)) * (_e1048 / ((_e3619 * _e3619) * 3.1415927f)))) / max(((_e215 * 4f) * _e3032), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3640 * bitcast<f32>(_e437)) * _e1043);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3640 * bitcast<f32>(_e442)) * _e1043);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3640 * bitcast<f32>(_e447)) * _e1043);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3657 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3659 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3661 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1058 <= 0f)) {
                    let _e3663 = (_e986 * sqrt(_e993));
                    if !((_e1059 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e347), 0.000001f))) / _e1059);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e352), 0.000001f))) / _e1059);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e357), 0.000001f))) / _e1059);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3683 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3685 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3687 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3690 = pow(abs(_e1080), 5f);
                    let _e3699 = (_e3663 * _e3663);
                    let _e3704 = ((_e3199 * (_e3699 + -1f)) + 1f);
                    let _e3710 = (1f - _e3699);
                    let _e3729 = ((1f - (_e982 + ((1f - _e982) * select(_e3690, -(_e3690), (_e1080 < 0f))))) * ((_e3699 / (_e3704 * (_e3704 * 3.1415927f))) * (0.5f / max(((_e215 * sqrt(max((_e3699 + (_e3225 * _e3710)), 0.000001f))) + (_e3032 * sqrt(max((_e3699 + (_e756 * _e3710)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1059 * -(_e3683))) * _e3729) * bitcast<f32>(_e347)) * _e1058);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1059 * -(_e3685))) * _e3729) * bitcast<f32>(_e352)) * _e1058);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1059 * -(_e3687))) * _e3729) * bitcast<f32>(_e357)) * _e1058);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3758 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3760 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3762 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e828 <= 0f)) {
                    let _e3767 = length(vec3<f32>((_e999 - _e3271), (_e1000 - _e3272), (_e1001 - _e3273)));
                    let _e3769 = sqrt(3f);
                    let _e3792 = -(_e3767);
                    let _e3800 = (max(((clamp(((_e215 * _e3032) + (((_e760 + max((1f - _e3225), 0f)) - (_e3767 * _e3767)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e397)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1091 * bitcast<f32>(_e392)), 0.000001f)) * _e3769) * _e3792)) * _e3800) * _e839) * _e828);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1091 * bitcast<f32>(_e417)), 0.000001f)) * _e3769) * _e3792)) * _e3800) * _e840) * _e828);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1091 * bitcast<f32>(_e422)), 0.000001f)) * _e3769) * _e3792)) * _e3800) * _e841) * _e828);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3820 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e3822 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e3824 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1150 + (_e2147 * (_e3032 * (((_e3328 + _e3612) + (_e3657 + _e3758)) + _e3820))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1148 + (_e2149 * (_e3032 * (((_e3329 + _e3614) + (_e3659 + _e3760)) + _e3822))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1146 + (_e2151 * (_e3032 * (((_e3330 + _e3616) + (_e3661 + _e3762)) + _e3824))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3511;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3513;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3515;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3517;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3519;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3521;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1150;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1148;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1146;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1144;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1142;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1140;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1138;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1136;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1134;
            }
            let _e3865 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3865;
            let _e3868 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3868;
            let _e3871 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3871;
            let _e3874 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3874;
            let _e3877 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3877;
            let _e3880 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3880;
            let _e3883 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3883;
            let _e3886 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3886;
            let _e3889 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3889;
            let _e3892 = (_e1132 + 1u);
            if (_e3892 == _e942) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3865;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3868;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3871;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3874;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3877;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3880;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3883;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3886;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3889;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2948;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2948;
                k_u002e_sroa_u002e_0_u002e_0_ = _e3892;
                diff_acc_u002e_sroa_u002e_9_ = _e3889;
                diff_acc_u002e_sroa_u002e_6_ = _e3886;
                diff_acc_u002e_sroa_u002e_0_ = _e3883;
                spec_acc_u002e_sroa_u002e_9_ = _e3880;
                spec_acc_u002e_sroa_u002e_6_ = _e3877;
                spec_acc_u002e_sroa_u002e_0_ = _e3874;
                lo_u002e_sroa_u002e_9_ = _e3871;
                lo_u002e_sroa_u002e_6_ = _e3868;
                lo_u002e_sroa_u002e_0_ = _e3865;
                continue;
            }
        }
    }
    let _e3936 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3938 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3940 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3942 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3944 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3946 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3948 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3950 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3952 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3954 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3964 = uniform_struct_0_1_.f0_.x;
    let _e3968 = uniform_struct_0_1_.f0_.y;
    let _e3972 = uniform_struct_0_1_.f0_.z;
    let _e3976 = (_e750 * (mix(_e25.x, (_e25.x * _e827), _e35.y) * _e3964));
    let _e3977 = (_e750 * (mix(_e25.y, (_e25.y * _e827), _e35.y) * _e3968));
    let _e3978 = (_e750 * (mix(_e25.z, (_e25.z * _e827), _e35.y) * _e3972));
    let _e3979 = bitcast<f32>(_e507);
    if !((_e3979 <= 0f)) {
        let _e3983 = ((_e41.x * bitcast<f32>(_e512)) * _e3979);
        let _e3984 = ((_e41.y * bitcast<f32>(_e517)) * _e3979);
        let _e3985 = ((_e35.z * bitcast<f32>(_e522)) * _e3979);
        let _e3987 = (1f - _e215);
        let _e3990 = pow(abs(_e3987), 5f);
        let _e4000 = ((1f - _e824) + ((1f - select(_e3990, -(_e3990), (_e3987 < 0f))) * _e824));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3983 + ((((_e3983 * bitcast<f32>(_e472)) * _e4000) - _e3983) * _e824));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e3984 + ((((_e3984 * bitcast<f32>(_e477)) * _e4000) - _e3984) * _e824));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e3985 + ((((_e3985 * bitcast<f32>(_e482)) * _e4000) - _e3985) * _e824));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4029 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4031 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4033 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4034 = bitcast<f32>(_e302);
    let _e4039 = ((_e4034 + -1f) / (_e4034 + 1f));
    let _e4040 = (_e4039 * _e4039);
    let _e4048 = (dot(vec3<f32>(_e184, _e185, _e186), vec3<f32>(_e206, _e207, _e208)) * 2f);
    let _e4057 = uniform_struct_0_1_.f4_;
    let _e4062 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e184 * _e4048) - _e206), ((_e185 * _e4048) - _e207), ((_e186 * _e4048) - _e208)), (_e581 * _e4057));
    let _e4068 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e184, _e185, _e186));
    let _e4074 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e215, _e581));
    let _e4079 = uniform_struct_0_1_.f3_;
    let _e4081 = (1f - _e35.y);
    let _e4091 = (_e4062.x * ((mix(_e4040, _e836, _e35.y) * _e4074.x) + _e4074.y));
    let _e4092 = (_e4062.y * ((mix(_e4040, _e837, _e35.y) * _e4074.x) + _e4074.y));
    let _e4093 = (_e4062.z * ((mix(_e4040, _e838, _e35.y) * _e4074.x) + _e4074.y));
    let _e4097 = max((1f - _e4074.y), 0f);
    let _e4110 = (_e750 * (_e4079 * (_e4091 + (((_e25.x * _e4081) * _e4068.x) * _e4097))));
    let _e4111 = (_e750 * (_e4079 * (_e4092 + (((_e25.y * _e4081) * _e4068.y) * _e4097))));
    let _e4112 = (_e750 * (_e4079 * (_e4093 + (((_e25.z * _e4081) * _e4068.z) * _e4097))));
    let _e4125 = !((bitcast<f32>(_e537) >= 0.5f));
    let _e4126 = select(_e4029, (((_e3936 + _e3976) + _e4029) + _e4110), _e4125);
    let _e4127 = select(_e4031, (((_e3938 + _e3977) + _e4031) + _e4111), _e4125);
    let _e4128 = select(_e4033, (((_e3940 + _e3978) + _e4033) + _e4112), _e4125);
    let _e4132 = ((_e4126 <= _e4126) && (0f <= 0f));
    if _e4132 {
        if (abs(_e4126) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4126;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4142 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4146 = ((_e4127 <= _e4127) && (0f <= 0f));
    if _e4146 {
        if (abs(_e4127) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4127;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4156 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4160 = ((_e4128 <= _e4128) && (0f <= 0f));
    if _e4160 {
        if (abs(_e4128) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4128;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4170 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4132 {
        if !((abs(_e4126) < 100000000000000000000f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4182 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4146 {
        if !((abs(_e4127) < 100000000000000000000f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4194 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4160 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4198 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4203 = select(0f, 1f, (_e926 == 7u));
        let _e4223 = select(0f, 1f, (_e926 == 3u));
        let _e4228 = select(0f, 1f, (_e926 == 2u));
        let _e4233 = select(0f, 1f, (_e926 == 1u));
        let _e4238 = select(0f, 1f, (_e926 == 0u));
        let _e4240 = (_e4079 * _e4093);
        let _e4244 = (_e4079 * _e4092);
        let _e4248 = (_e4079 * _e4091);
        let _e4253 = select(_e4198, _e4194, (_e4194 > _e4198));
        let _e4255 = select(_e4253, _e4182, (_e4182 > _e4253));
        let _e4266 = select(0f, 1f, (dot(vec3<f32>(_e4142, _e4156, _e4170), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4300 = (_e581 * select(0f, 1f, (_e926 == 4u)));
        let _e4304 = (_e35.y * select(0f, 1f, (_e926 == 5u)));
        let _e4308 = (select(0f, 1f, (_e926 == 6u)) * _e3954);
        fragment_out = vec4<f32>(((_e4308 + (_e4304 + (_e4300 + ((_e4223 * ((_e3948 + _e3976) + (_e4110 - _e4248))) + ((_e4228 * _e4248) + ((_e4233 * _e3942) + (_e4238 * _e4142))))))) + (_e4203 * mix(mix(_e4142, 1f, _e4266), 1f, _e4255))), ((_e4308 + (_e4304 + (_e4300 + ((_e4223 * ((_e3950 + _e3977) + (_e4111 - _e4244))) + ((_e4228 * _e4244) + ((_e4233 * _e3944) + (_e4238 * _e4156))))))) + (_e4203 * mix(mix(_e4156, 0f, _e4266), 0f, _e4255))), ((_e4308 + (_e4304 + (_e4300 + ((_e4223 * ((_e3952 + _e3978) + (_e4112 - _e4240))) + ((_e4228 * _e4240) + ((_e4233 * _e3946) + (_e4238 * _e4170))))))) + (_e4203 * mix(mix(_e4170, 0f, _e4266), 1f, _e4255))), bitcast<f32>(_e527));
        let _e4321 = fragment_out;
        return _e4321;
    }
    if !((abs(_e4128) < 100000000000000000000f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4329 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4334 = select(0f, 1f, (_e926 == 7u));
        let _e4354 = select(0f, 1f, (_e926 == 3u));
        let _e4359 = select(0f, 1f, (_e926 == 2u));
        let _e4364 = select(0f, 1f, (_e926 == 1u));
        let _e4369 = select(0f, 1f, (_e926 == 0u));
        let _e4371 = (_e4079 * _e4093);
        let _e4375 = (_e4079 * _e4092);
        let _e4379 = (_e4079 * _e4091);
        let _e4384 = select(_e4329, _e4194, (_e4194 > _e4329));
        let _e4386 = select(_e4384, _e4182, (_e4182 > _e4384));
        let _e4397 = select(0f, 1f, (dot(vec3<f32>(_e4142, _e4156, _e4170), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4431 = (_e581 * select(0f, 1f, (_e926 == 4u)));
        let _e4435 = (_e35.y * select(0f, 1f, (_e926 == 5u)));
        let _e4439 = (select(0f, 1f, (_e926 == 6u)) * _e3954);
        fragment_out = vec4<f32>(((_e4439 + (_e4435 + (_e4431 + ((_e4354 * ((_e3948 + _e3976) + (_e4110 - _e4379))) + ((_e4359 * _e4379) + ((_e4364 * _e3942) + (_e4369 * _e4142))))))) + (_e4334 * mix(mix(_e4142, 1f, _e4397), 1f, _e4386))), ((_e4439 + (_e4435 + (_e4431 + ((_e4354 * ((_e3950 + _e3977) + (_e4111 - _e4375))) + ((_e4359 * _e4375) + ((_e4364 * _e3944) + (_e4369 * _e4156))))))) + (_e4334 * mix(mix(_e4156, 0f, _e4397), 0f, _e4386))), ((_e4439 + (_e4435 + (_e4431 + ((_e4354 * ((_e3952 + _e3978) + (_e4112 - _e4371))) + ((_e4359 * _e4371) + ((_e4364 * _e3946) + (_e4369 * _e4170))))))) + (_e4334 * mix(mix(_e4170, 0f, _e4397), 1f, _e4386))), bitcast<f32>(_e527));
        let _e4452 = fragment_out;
        return _e4452;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e4456 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e4461 = select(0f, 1f, (_e926 == 7u));
    let _e4481 = select(0f, 1f, (_e926 == 3u));
    let _e4486 = select(0f, 1f, (_e926 == 2u));
    let _e4491 = select(0f, 1f, (_e926 == 1u));
    let _e4496 = select(0f, 1f, (_e926 == 0u));
    let _e4498 = (_e4079 * _e4093);
    let _e4502 = (_e4079 * _e4092);
    let _e4506 = (_e4079 * _e4091);
    let _e4511 = select(_e4456, _e4194, (_e4194 > _e4456));
    let _e4513 = select(_e4511, _e4182, (_e4182 > _e4511));
    let _e4524 = select(0f, 1f, (dot(vec3<f32>(_e4142, _e4156, _e4170), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e4558 = (_e581 * select(0f, 1f, (_e926 == 4u)));
    let _e4562 = (_e35.y * select(0f, 1f, (_e926 == 5u)));
    let _e4566 = (select(0f, 1f, (_e926 == 6u)) * _e3954);
    fragment_out = vec4<f32>(((_e4566 + (_e4562 + (_e4558 + ((_e4481 * ((_e3948 + _e3976) + (_e4110 - _e4506))) + ((_e4486 * _e4506) + ((_e4491 * _e3942) + (_e4496 * _e4142))))))) + (_e4461 * mix(mix(_e4142, 1f, _e4524), 1f, _e4513))), ((_e4566 + (_e4562 + (_e4558 + ((_e4481 * ((_e3950 + _e3977) + (_e4111 - _e4502))) + ((_e4486 * _e4502) + ((_e4491 * _e3944) + (_e4496 * _e4156))))))) + (_e4461 * mix(mix(_e4156, 0f, _e4524), 0f, _e4513))), ((_e4566 + (_e4562 + (_e4558 + ((_e4481 * ((_e3952 + _e3978) + (_e4112 - _e4498))) + ((_e4486 * _e4498) + ((_e4491 * _e3946) + (_e4496 * _e4170))))))) + (_e4461 * mix(mix(_e4170, 0f, _e4524), 1f, _e4513))), bitcast<f32>(_e527));
    let _e4579 = fragment_out;
    return _e4579;
}
