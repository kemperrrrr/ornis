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
var tex_0_8_: texture_depth_multisampled_2d;
@group(0) @binding(3) 
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(9) 
var sampler_0_9_: sampler;
@group(0) @binding(17) 
var tex_0_17_: texture_2d<f32>;
@group(0) @binding(6) 
var tex_0_6_: texture_2d<f32>;
@group(0) @binding(7) 
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(0) 
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(19) 
var<uniform> uniform_struct_0_19_: UniformStruct5_;
@group(0) @binding(1) 
var<uniform> uniform_struct_0_1_: UniformStruct4_;
@group(0) @binding(5) 
var tex_0_5_: texture_multisampled_2d<u32>;
@group(0) @binding(4) 
var tex_0_4_: texture_multisampled_2d<f32>;
@group(0) @binding(2) 
var<storage> storage_0_2_: array<u32>;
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
fn fs_main_lighting_msaa(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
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
    var alpha_acc_u002e_sroa_u002e_0_: f32;
    var weight_u002e_sroa_u002e_0_: f32;
    var single_alpha_u002e_sroa_u002e_0_: f32;
    var covered_count_u002e_sroa_u002e_0_: f32;
    var have_ref_u002e_sroa_u002e_0_: f32;
    var disagree_acc_u002e_sroa_u002e_0_: f32;
    var ref_depth_u002e_sroa_u002e_0_: f32;
    var ref_id_u002e_sroa_u002e_0_: u32;
    var s_u002e_sroa_u002e_0_: u32;
    var acc_u002e_sroa_u002e_0_: f32;
    var acc_u002e_sroa_u002e_4_: f32;
    var acc_u002e_sroa_u002e_7_: f32;
    var single_u002e_sroa_u002e_0_: f32;
    var single_u002e_sroa_u002e_4_: f32;
    var single_u002e_sroa_u002e_7_: f32;
    var ref_normal_u002e_sroa_u002e_0_: f32;
    var ref_normal_u002e_sroa_u002e_4_: f32;
    var ref_normal_u002e_sroa_u002e_6_: f32;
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
    var out_u002e_16_: f32;
    var out_u002e_15_: f32;
    var out_u002e_164_: f32;
    var out_u002e_3_: f32;
    var out_u002e_6_: f32;
    var out_u002e_9_: f32;
    var out_u002e_0_: f32;
    var out_u002e_0_1: f32;
    var out_u002e_0_2: f32;
    var out_u002e_163_: f32;
    var out_u002e_0_3: f32;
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
    let _e16 = vec2<f32>(uv.x, uv.y);
    let _e20 = textureSampleLevel(tex_0_3_, sampler_0_9_, _e16, 0f);
    let _e24 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e16, 0f);
    let _e28 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e16, 0f);
    let _e32 = textureSampleLevel(tex_0_7_, sampler_0_9_, _e16, 0f);
    let _e37 = uniform_struct_0_0_.f8_.x;
    let _e41 = uniform_struct_0_0_.f8_.y;
    let _e45 = uniform_struct_0_0_.f8_.z;
    let _e48 = uniform_struct_0_19_.f2_;
    let _e51 = uniform_struct_0_1_.f5_;
    let _e54 = uniform_struct_0_1_.f2_;
    if (_e20.w < 0.001f) {
        discard;
    }
    let _e60 = ((uv.x * 2f) + -1f);
    let _e64 = (1f - (uv.y * 2f));
    let _e73 = select(0f, 1f, (_e51 == 0u));
    let _e78 = select(0f, 1f, (_e51 == 1u));
    let _e83 = select(0f, 1f, (_e51 == 2u));
    let _e88 = select(0f, 1f, (_e51 == 3u));
    let _e108 = select(0f, 1f, (_e51 == 7u));
    alpha_acc_u002e_sroa_u002e_0_ = 0f;
    weight_u002e_sroa_u002e_0_ = 0f;
    single_alpha_u002e_sroa_u002e_0_ = 0f;
    covered_count_u002e_sroa_u002e_0_ = 0f;
    have_ref_u002e_sroa_u002e_0_ = 0f;
    disagree_acc_u002e_sroa_u002e_0_ = 0f;
    ref_depth_u002e_sroa_u002e_0_ = 1f;
    ref_id_u002e_sroa_u002e_0_ = 0u;
    s_u002e_sroa_u002e_0_ = 0u;
    acc_u002e_sroa_u002e_0_ = 0f;
    acc_u002e_sroa_u002e_4_ = 0f;
    acc_u002e_sroa_u002e_7_ = 0f;
    single_u002e_sroa_u002e_0_ = 0f;
    single_u002e_sroa_u002e_4_ = 0f;
    single_u002e_sroa_u002e_7_ = 0f;
    ref_normal_u002e_sroa_u002e_0_ = 0f;
    ref_normal_u002e_sroa_u002e_4_ = 0f;
    ref_normal_u002e_sroa_u002e_6_ = 1f;
    loop {
        let _e146 = alpha_acc_u002e_sroa_u002e_0_;
        let _e148 = weight_u002e_sroa_u002e_0_;
        let _e150 = single_alpha_u002e_sroa_u002e_0_;
        let _e152 = covered_count_u002e_sroa_u002e_0_;
        let _e154 = have_ref_u002e_sroa_u002e_0_;
        let _e156 = disagree_acc_u002e_sroa_u002e_0_;
        let _e158 = ref_depth_u002e_sroa_u002e_0_;
        let _e160 = ref_id_u002e_sroa_u002e_0_;
        let _e162 = s_u002e_sroa_u002e_0_;
        let _e164 = acc_u002e_sroa_u002e_0_;
        let _e166 = acc_u002e_sroa_u002e_4_;
        let _e168 = acc_u002e_sroa_u002e_7_;
        let _e170 = single_u002e_sroa_u002e_0_;
        let _e172 = single_u002e_sroa_u002e_4_;
        let _e174 = single_u002e_sroa_u002e_7_;
        let _e176 = ref_normal_u002e_sroa_u002e_0_;
        let _e178 = ref_normal_u002e_sroa_u002e_4_;
        let _e180 = ref_normal_u002e_sroa_u002e_6_;
        let _e185 = textureLoad(tex_0_8_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e162);
        let _e190 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e162);
        let _e196 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e162);
        let _e201 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e162);
        let _e207 = ((1f - abs(_e196.x)) - abs(_e201.y));
        let _e212 = select(0f, -(_e207), (_e207 < 0f));
        let _e216 = -(_e212);
        let _e222 = (_e196.x + select(_e216, _e212, !((_e196.x >= 0f))));
        let _e223 = (_e201.y + select(_e216, _e212, !((_e201.y >= 0f))));
        let _e227 = (1f / length(vec3<f32>(_e222, _e223, _e207)));
        let _e228 = (_e227 * _e222);
        let _e229 = (_e227 * _e223);
        let _e230 = (_e207 * _e227);
        let _e232 = (_e185 < 1f);
        let _e235 = select(0f, 1f, _e232);
        let _e238 = ((_e154 == 0f) & _e232);
        let _e241 = select(0f, 1f, _e238);
        let _e242 = (_e185 - _e158);
        let _e248 = select(0f, 1f, (abs(_e242) > 0.002f));
        let _e256 = select(0f, 1f, (dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e176, _e178, _e180)) < 0.999f));
        let _e260 = select(1f, 0f, (_e190.x == _e160));
        let _e262 = select(_e256, _e260, (_e260 > _e256));
        let _e267 = (_e156 + (_e154 * (_e235 * select(_e248, _e262, (_e262 > _e248)))));
        out_u002e_15_ = _e267;
        let _e277 = (_e152 + _e235);
        out_u002e_16_ = _e277;
        let _e282 = uniform_struct_0_0_.f4_.w;
        let _e286 = uniform_struct_0_0_.f5_.w;
        let _e290 = uniform_struct_0_0_.f6_.w;
        let _e294 = uniform_struct_0_0_.f7_.w;
        let _e300 = (_e294 + (((_e60 * _e282) + (_e64 * _e286)) + (_e185 * _e290)));
        let _e304 = uniform_struct_0_0_.f4_.x;
        let _e308 = uniform_struct_0_0_.f5_.x;
        let _e312 = uniform_struct_0_0_.f6_.x;
        let _e316 = uniform_struct_0_0_.f7_.x;
        let _e326 = uniform_struct_0_0_.f4_.y;
        let _e330 = uniform_struct_0_0_.f5_.y;
        let _e334 = uniform_struct_0_0_.f6_.y;
        let _e338 = uniform_struct_0_0_.f7_.y;
        let _e348 = uniform_struct_0_0_.f4_.z;
        let _e352 = uniform_struct_0_0_.f5_.z;
        let _e356 = uniform_struct_0_0_.f6_.z;
        let _e360 = uniform_struct_0_0_.f7_.z;
        let _e367 = ((_e316 + (((_e60 * _e304) + (_e64 * _e308)) + (_e185 * _e312))) / _e300);
        let _e368 = ((_e338 + (((_e60 * _e326) + (_e64 * _e330)) + (_e185 * _e334))) / _e300);
        let _e369 = ((_e360 + (((_e60 * _e348) + (_e64 * _e352)) + (_e185 * _e356))) / _e300);
        let _e370 = (_e37 - _e367);
        let _e371 = (_e41 - _e368);
        let _e372 = (_e45 - _e369);
        let _e376 = (1f / length(vec3<f32>(_e370, _e371, _e372)));
        let _e377 = (_e370 * _e376);
        let _e378 = (_e371 * _e376);
        let _e379 = (_e376 * _e372);
        let _e382 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e377, _e378, _e379));
        let _e384 = (_e382 > 0.000001f);
        let _e386 = select(0.000001f, _e382, _e384);
        let _e388 = (_e190.x * 80u);
        let _e391 = storage_0_2_[_e388];
        let _e396 = storage_0_2_[(_e388 | 1u)];
        let _e401 = storage_0_2_[(_e388 | 2u)];
        let _e406 = storage_0_2_[(_e388 | 4u)];
        let _e411 = storage_0_2_[(_e388 | 5u)];
        let _e416 = storage_0_2_[(_e388 | 6u)];
        let _e421 = storage_0_2_[(_e388 | 8u)];
        let _e423 = (_e388 | 9u);
        let _e426 = storage_0_2_[_e423];
        let _e427 = bitcast<f32>(_e426);
        let _e428 = dpdx(_e228);
        let _e429 = dpdx(_e229);
        let _e430 = dpdx(_e230);
        let _e431 = dpdy(_e228);
        let _e432 = dpdy(_e229);
        let _e433 = dpdy(_e230);
        let _e444 = (((dot(vec3<f32>(_e428, _e429, _e430), vec3<f32>(_e428, _e429, _e430)) + dot(vec3<f32>(_e431, _e432, _e433), vec3<f32>(_e431, _e432, _e433))) * 0.15f) * 2f);
        let _e449 = (_e427 * _e427);
        let _e451 = ((_e449 * _e449) + select(0.2f, _e444, (_e444 < 0.2f)));
        let _e455 = select(_e451, 0f, (_e451 < 0f));
        let _e459 = select(_e455, 1f, (_e455 > 1f));
        let _e465 = sqrt(sqrt(select(0f, _e459, (_e459 > 0f))));
        let _e473 = storage_0_2_[(_e388 | 10u)];
        let _e478 = storage_0_2_[(_e388 | 11u)];
        let _e483 = storage_0_2_[(_e388 | 12u)];
        let _e488 = storage_0_2_[(_e388 | 13u)];
        let _e493 = storage_0_2_[(_e388 | 14u)];
        let _e498 = storage_0_2_[(_e388 + 16u)];
        let _e503 = storage_0_2_[(_e388 + 17u)];
        let _e518 = storage_0_2_[(_e388 + 20u)];
        let _e523 = storage_0_2_[(_e388 + 21u)];
        let _e528 = storage_0_2_[(_e388 + 22u)];
        let _e553 = storage_0_2_[(_e388 + 28u)];
        let _e558 = storage_0_2_[(_e388 + 29u)];
        let _e563 = storage_0_2_[(_e388 + 30u)];
        let _e568 = storage_0_2_[(_e388 + 31u)];
        let _e573 = storage_0_2_[(_e388 + 32u)];
        let _e578 = storage_0_2_[(_e388 + 33u)];
        let _e583 = storage_0_2_[(_e388 + 34u)];
        let _e588 = storage_0_2_[(_e388 + 36u)];
        let _e593 = storage_0_2_[(_e388 + 37u)];
        let _e598 = storage_0_2_[(_e388 + 40u)];
        let _e603 = storage_0_2_[(_e388 + 41u)];
        let _e608 = storage_0_2_[(_e388 + 44u)];
        let _e613 = storage_0_2_[(_e388 + 45u)];
        let _e618 = storage_0_2_[(_e388 + 46u)];
        let _e623 = storage_0_2_[(_e388 + 48u)];
        let _e628 = storage_0_2_[(_e388 + 49u)];
        let _e633 = storage_0_2_[(_e388 + 50u)];
        let _e638 = storage_0_2_[(_e388 + 51u)];
        let _e643 = storage_0_2_[(_e388 + 52u)];
        let _e648 = storage_0_2_[(_e388 + 53u)];
        let _e653 = storage_0_2_[(_e388 + 54u)];
        let _e658 = storage_0_2_[(_e388 + 56u)];
        let _e663 = storage_0_2_[(_e388 + 60u)];
        let _e668 = storage_0_2_[(_e388 + 61u)];
        let _e673 = storage_0_2_[(_e388 + 62u)];
        let _e678 = storage_0_2_[(_e388 + 64u)];
        let _e683 = storage_0_2_[(_e388 + 68u)];
        let _e688 = storage_0_2_[(_e388 + 69u)];
        let _e693 = storage_0_2_[(_e388 + 70u)];
        let _e698 = storage_0_2_[(_e388 + 72u)];
        let _e708 = storage_0_2_[(_e388 + 74u)];
        let _e709 = bitcast<f32>(_e698);
        let _e732 = (cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e734 = (cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e736 = (cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e740 = (1f / length(vec3<f32>(_e732, _e734, _e736)));
        let _e741 = (_e732 * _e740);
        let _e742 = (_e734 * _e740);
        let _e743 = (_e736 * _e740);
        let _e759 = uniform_struct_0_0_.f0_.x;
        let _e763 = uniform_struct_0_0_.f1_.x;
        let _e767 = uniform_struct_0_0_.f2_.x;
        let _e771 = uniform_struct_0_0_.f3_.x;
        let _e781 = uniform_struct_0_0_.f0_.y;
        let _e785 = uniform_struct_0_0_.f1_.y;
        let _e789 = uniform_struct_0_0_.f2_.y;
        let _e793 = uniform_struct_0_0_.f3_.y;
        let _e803 = uniform_struct_0_0_.f0_.w;
        let _e807 = uniform_struct_0_0_.f1_.w;
        let _e811 = uniform_struct_0_0_.f2_.w;
        let _e815 = uniform_struct_0_0_.f3_.w;
        let _e821 = (_e815 + (((_e367 * _e803) + (_e368 * _e807)) + (_e369 * _e811)));
        let _e825 = select(0.5f, _e821, (_e821 > 0.5f));
        let _e866 = ((((min(u32(floor((((((_e793 + (((_e367 * _e781) + (_e368 * _e785)) + (_e369 * _e789))) / _e825) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e771 + (((_e367 * _e759) + (_e368 * _e763)) + (_e369 * _e767))) / _e825) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e825 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e868 = bitcast<f32>(_e673);
        let _e872 = (_e386 * _e386);
        let _e876 = max((1f - _e872), 0f);
        let _e878 = (sqrt(_e876) / _e868);
        let _e889 = ((_e868 + -1f) / (_e868 + 1f));
        let _e891 = (_e889 * _e889);
        let _e895 = (((bitcast<f32>(_e668) * 1000f) * (_e868 * 12.566371f)) * sqrt(max((1f - (_e878 * _e878)), 0f)));
        let _e906 = (_e891 * 2f);
        let _e912 = (1f - (_e891 * _e891));
        let _e924 = clamp(bitcast<f32>(_e663), 0f, 1f);
        let _e929 = ((_e924 * ((((_e906 * cos((_e895 / 650f))) / _e912) + 1f) + -1f)) + 1f);
        let _e934 = ((_e924 * ((((_e906 * cos((_e895 / 550f))) / _e912) + 1f) + -1f)) + 1f);
        let _e939 = ((_e924 * ((((_e906 * cos((_e895 / 450f))) / _e912) + 1f) + -1f)) + 1f);
        let _e940 = bitcast<f32>(_e623);
        let _e941 = bitcast<f32>(_e658);
        let _e942 = bitcast<f32>(_e401);
        let _e943 = bitcast<f32>(_e391);
        let _e944 = bitcast<f32>(_e421);
        let _e945 = bitcast<f32>(_e553);
        let _e950 = ((_e941 + -1f) / (_e941 + 1f));
        let _e953 = bitcast<f32>(_e406);
        let _e954 = bitcast<f32>(_e411);
        let _e955 = bitcast<f32>(_e416);
        let _e956 = (_e943 * _e953);
        let _e957 = (_e943 * _e954);
        let _e958 = (_e943 * _e955);
        let _e959 = bitcast<f32>(_e573);
        let _e960 = bitcast<f32>(_e578);
        let _e961 = bitcast<f32>(_e583);
        let _e964 = !((_e940 <= 0f));
        if _e964 {
            let _e970 = (1f - ((1f - (_e950 * _e950)) / (_e941 * _e941)));
            let _e972 = (1f - _e970);
            let _e973 = (_e958 * _e944);
            let _e986 = (_e957 * _e944);
            let _e999 = (_e956 * _e944);
            let _e1013 = (_e940 * bitcast<f32>(_e638));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1013 * ((_e972 / max((1f - ((_e999 + (((((_e953 - _e959) * _e945) + _e959) - _e999) * _e942)) * _e970)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1013 * ((_e972 / max((1f - ((_e986 + (((((_e954 - _e960) * _e945) + _e960) - _e986) * _e942)) * _e970)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1013 * ((_e972 / max((1f - ((_e973 + (((((_e955 - _e961) * _e945) + _e961) - _e973) * _e942)) * _e970)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1039 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1041 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1043 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1046 = storage_0_22_[_e866];
        let _e1051 = storage_0_22_[(_e866 | 1u)];
        let _e1053 = ((_e1051 * _e48) + _e54);
        if (_e1053 == 0u) {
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
            let _e1084 = bitcast<f32>(_e396);
            let _e1085 = bitcast<f32>(_e473);
            let _e1091 = ((_e1085 + -1f) / (_e1085 + 1f));
            let _e1092 = (_e1091 * _e1091);
            let _e1093 = bitcast<f32>(_e483);
            let _e1094 = bitcast<f32>(_e488);
            let _e1095 = bitcast<f32>(_e493);
            let _e1096 = (_e465 * _e465);
            let _e1098 = (1f - bitcast<f32>(_e478));
            let _e1103 = (2f / ((_e1098 * _e1098) + 1f));
            let _e1105 = select(_e465, _e1084, (_e465 < _e1084));
            let _e1109 = (_e377 - (_e228 * _e386));
            let _e1110 = (_e378 - (_e229 * _e386));
            let _e1111 = (_e379 - (_e230 * _e386));
            let _e1114 = (1f - _e942);
            let _e1119 = max((_e1105 * _e1105), 0.000001f);
            let _e1120 = (_e1119 * _e1119);
            let _e1136 = bitcast<f32>(_e628);
            let _e1137 = (_e950 * _e950);
            let _e1140 = (_e1136 * _e1136);
            let _e1142 = (1f - bitcast<f32>(_e633));
            let _e1147 = (2f / ((_e1142 * _e1142) + 1f));
            let _e1151 = bitcast<f32>(_e598);
            let _e1155 = bitcast<f32>(_e603);
            let _e1156 = (_e1155 * _e1155);
            let _e1166 = bitcast<f32>(_e498);
            let _e1167 = bitcast<f32>(_e503);
            let _e1188 = select(0.999999f, (1f - _e382), _e384);
            let _e1199 = bitcast<f32>(_e558);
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
                let _e1238 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1240 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1242 = diff_acc_u002e_sroa_u002e_9_;
                let _e1244 = diff_acc_u002e_sroa_u002e_6_;
                let _e1246 = diff_acc_u002e_sroa_u002e_0_;
                let _e1248 = spec_acc_u002e_sroa_u002e_9_;
                let _e1250 = spec_acc_u002e_sroa_u002e_6_;
                let _e1252 = spec_acc_u002e_sroa_u002e_0_;
                let _e1254 = lo_u002e_sroa_u002e_9_;
                let _e1256 = lo_u002e_sroa_u002e_6_;
                let _e1258 = lo_u002e_sroa_u002e_0_;
                if (_e1240 < _e54) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1240;
                } else {
                    let _e1264 = storage_0_21_[(((_e1046 * _e48) - _e54) + _e1240)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1264;
                }
                let _e1267 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1269 = (_e1267 * 36u);
                let _e1272 = storage_0_20_[_e1269];
                let _e1273 = bitcast<f32>(_e1272);
                let _e1275 = (_e1269 + 8u);
                let _e1278 = storage_0_20_[_e1275];
                let _e1280 = (_e1269 + 9u);
                let _e1283 = storage_0_20_[_e1280];
                let _e1285 = (_e1269 + 10u);
                let _e1288 = storage_0_20_[_e1285];
                let _e1296 = length(vec3<f32>((bitcast<f32>(_e1278) - _e367), (bitcast<f32>(_e1283) - _e368), (bitcast<f32>(_e1288) - _e369)));
                let _e1298 = (_e1273 < 0.5f);
                let _e1301 = select(1f, 0f, _e1298);
                let _e1303 = (_e1269 + 16u);
                let _e1306 = storage_0_20_[_e1303];
                let _e1307 = bitcast<f32>(_e1306);
                let _e1319 = storage_0_20_[(_e1269 + 12u)];
                let _e1324 = storage_0_20_[(_e1269 + 13u)];
                let _e1329 = storage_0_20_[(_e1269 + 14u)];
                let _e1334 = storage_0_20_[(_e1269 + 15u)];
                let _e1335 = bitcast<f32>(_e1334);
                let _e1338 = storage_0_20_[_e1275];
                let _e1341 = storage_0_20_[_e1280];
                let _e1344 = storage_0_20_[_e1285];
                let _e1346 = (_e367 - bitcast<f32>(_e1338));
                let _e1348 = (_e368 - bitcast<f32>(_e1341));
                let _e1350 = (_e369 - bitcast<f32>(_e1344));
                let _e1354 = (1f / length(vec3<f32>(_e1346, _e1348, _e1350)));
                let _e1359 = (_e1269 + 4u);
                let _e1362 = storage_0_20_[_e1359];
                let _e1364 = (_e1269 + 5u);
                let _e1367 = storage_0_20_[_e1364];
                let _e1369 = (_e1269 + 6u);
                let _e1372 = storage_0_20_[_e1369];
                let _e1373 = bitcast<f32>(_e1362);
                let _e1374 = bitcast<f32>(_e1367);
                let _e1375 = bitcast<f32>(_e1372);
                let _e1379 = (1f / length(vec3<f32>(_e1373, _e1374, _e1375)));
                let _e1390 = storage_0_20_[(_e1269 + 18u)];
                let _e1396 = storage_0_20_[(_e1269 + 17u)];
                let _e1403 = select(1f, 0f, (_e1273 < 1.5f));
                let _e1405 = mix(1f, smoothstep(bitcast<f32>(_e1390), bitcast<f32>(_e1396), dot(vec3<f32>((_e1379 * _e1373), (_e1379 * _e1374), (_e1379 * _e1375)), vec3<f32>((_e1346 * _e1354), (_e1348 * _e1354), (_e1350 * _e1354)))), _e1403);
                let _e1406 = (_e1296 * _e1296);
                let _e1421 = (mix(1f, (1f - smoothstep((_e1307 * 0.99f), _e1307, _e1296)), _e1301) * mix(1f, (1f / select(_e1406, 0.000001f, (_e1406 < 0.000001f))), _e1301));
                let _e1425 = (_e1405 * ((bitcast<f32>(_e1319) * _e1335) * _e1421));
                let _e1426 = (_e1405 * ((bitcast<f32>(_e1324) * _e1335) * _e1421));
                let _e1427 = (_e1405 * ((bitcast<f32>(_e1329) * _e1335) * _e1421));
                let _e1431 = select((1f - _e1403), 0f, _e1298);
                if (((1f - _e1301) * select(1f, 0f, (_e1307 < 0.5f))) > 0.5f) {
                    let _e1446 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1451 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1456 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1459 = dot(vec3<f32>((_e367 - _e37), (_e368 - _e41), (_e369 - _e45)), vec3<f32>(_e1446, _e1451, _e1456));
                    let _e1464 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1469 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1474 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1479 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1483 = uniform_struct_0_1_.f6_.f3_;
                    let _e1487 = select(1f, 0f, (_e1459 < _e1469));
                    let _e1491 = select(1f, 0f, (_e1459 < _e1474));
                    let _e1495 = select(1f, 0f, (_e1459 < _e1479));
                    let _e1498 = u32(((_e1487 + _e1491) + _e1495));
                    let _e1501 = mix(mix(mix(_e1469, _e1474, _e1487), _e1479, _e1491), _e1483, _e1495);
                    let _e1511 = uniform_struct_0_1_.f6_.f0_[_e1498].f0_.x;
                    let _e1518 = uniform_struct_0_1_.f6_.f0_[_e1498].f1_.x;
                    let _e1525 = uniform_struct_0_1_.f6_.f0_[_e1498].f2_.x;
                    let _e1532 = uniform_struct_0_1_.f6_.f0_[_e1498].f3_.x;
                    let _e1545 = uniform_struct_0_1_.f6_.f0_[_e1498].f0_.y;
                    let _e1552 = uniform_struct_0_1_.f6_.f0_[_e1498].f1_.y;
                    let _e1559 = uniform_struct_0_1_.f6_.f0_[_e1498].f2_.y;
                    let _e1566 = uniform_struct_0_1_.f6_.f0_[_e1498].f3_.y;
                    let _e1579 = uniform_struct_0_1_.f6_.f0_[_e1498].f0_.z;
                    let _e1586 = uniform_struct_0_1_.f6_.f0_[_e1498].f1_.z;
                    let _e1593 = uniform_struct_0_1_.f6_.f0_[_e1498].f2_.z;
                    let _e1600 = uniform_struct_0_1_.f6_.f0_[_e1498].f3_.z;
                    let _e1613 = uniform_struct_0_1_.f6_.f0_[_e1498].f0_.w;
                    let _e1620 = uniform_struct_0_1_.f6_.f0_[_e1498].f1_.w;
                    let _e1627 = uniform_struct_0_1_.f6_.f0_[_e1498].f2_.w;
                    let _e1634 = uniform_struct_0_1_.f6_.f0_[_e1498].f3_.w;
                    let _e1640 = (_e1634 + (((_e367 * _e1613) + (_e368 * _e1620)) + (_e369 * _e1627)));
                    let _e1657 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1532 + (((_e367 * _e1511) + (_e368 * _e1518)) + (_e369 * _e1525))) / _e1640) * 0.5f) + 0.5f), (0.5f - (((_e1566 + (((_e367 * _e1545) + (_e368 * _e1552)) + (_e369 * _e1559))) / _e1640) * 0.5f))), _e1498, (((_e1600 + (((_e367 * _e1579) + (_e368 * _e1586)) + (_e369 * _e1593))) / _e1640) + -0.001f));
                    if (_e1498 < 3u) {
                        let _e1662 = ((_e1501 - mix(mix(mix(_e1464, _e1469, _e1487), _e1474, _e1491), _e1479, _e1495)) * 0.08f);
                        let _e1668 = ((_e1501 - _e1459) / select(_e1662, 0.000001f, (_e1662 < 0.000001f)));
                        let _e1672 = select(_e1668, 0f, (_e1668 < 0f));
                        let _e1678 = (_e1498 + 1u);
                        let _e1685 = uniform_struct_0_1_.f6_.f0_[_e1678].f0_.x;
                        let _e1692 = uniform_struct_0_1_.f6_.f0_[_e1678].f1_.x;
                        let _e1699 = uniform_struct_0_1_.f6_.f0_[_e1678].f2_.x;
                        let _e1706 = uniform_struct_0_1_.f6_.f0_[_e1678].f3_.x;
                        let _e1719 = uniform_struct_0_1_.f6_.f0_[_e1678].f0_.y;
                        let _e1726 = uniform_struct_0_1_.f6_.f0_[_e1678].f1_.y;
                        let _e1733 = uniform_struct_0_1_.f6_.f0_[_e1678].f2_.y;
                        let _e1740 = uniform_struct_0_1_.f6_.f0_[_e1678].f3_.y;
                        let _e1753 = uniform_struct_0_1_.f6_.f0_[_e1678].f0_.z;
                        let _e1760 = uniform_struct_0_1_.f6_.f0_[_e1678].f1_.z;
                        let _e1767 = uniform_struct_0_1_.f6_.f0_[_e1678].f2_.z;
                        let _e1774 = uniform_struct_0_1_.f6_.f0_[_e1678].f3_.z;
                        let _e1787 = uniform_struct_0_1_.f6_.f0_[_e1678].f0_.w;
                        let _e1794 = uniform_struct_0_1_.f6_.f0_[_e1678].f1_.w;
                        let _e1801 = uniform_struct_0_1_.f6_.f0_[_e1678].f2_.w;
                        let _e1808 = uniform_struct_0_1_.f6_.f0_[_e1678].f3_.w;
                        let _e1814 = (_e1808 + (((_e367 * _e1787) + (_e368 * _e1794)) + (_e369 * _e1801)));
                        let _e1831 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1706 + (((_e367 * _e1685) + (_e368 * _e1692)) + (_e369 * _e1699))) / _e1814) * 0.5f) + 0.5f), (0.5f - (((_e1740 + (((_e367 * _e1719) + (_e368 * _e1726)) + (_e369 * _e1733))) / _e1814) * 0.5f))), _e1678, (((_e1774 + (((_e367 * _e1753) + (_e368 * _e1760)) + (_e369 * _e1767))) / _e1814) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1831, _e1657, select(_e1672, 1f, (_e1672 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1657;
                    }
                    let _e1836 = vis_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1425 * _e1836);
                    radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1426 * _e1836);
                    radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1427 * _e1836);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_0_ = _e1425;
                    radiance_u002e_sroa_u002e_12_u002e_0_ = _e1426;
                    radiance_u002e_sroa_u002e_20_u002e_0_ = _e1427;
                }
                let _e1847 = radiance_u002e_sroa_u002e_0_u002e_0_;
                let _e1849 = radiance_u002e_sroa_u002e_12_u002e_0_;
                let _e1851 = radiance_u002e_sroa_u002e_20_u002e_0_;
                let _e1853 = (_e1269 + 19u);
                let _e1856 = storage_0_20_[_e1853];
                if !((bitcast<f32>(_e1856) >= 0f)) {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1847;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1849;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1851;
                } else {
                    if !((_e1431 <= 0.5f)) {
                        radiance_u002e_sroa_u002e_0_u002e_1_ = _e1847;
                        radiance_u002e_sroa_u002e_12_u002e_1_ = _e1849;
                        radiance_u002e_sroa_u002e_20_u002e_1_ = _e1851;
                    } else {
                        let _e1874 = storage_0_20_[(_e1269 + 20u)];
                        let _e1880 = storage_0_20_[(_e1269 + 24u)];
                        let _e1886 = storage_0_20_[(_e1269 + 28u)];
                        let _e1892 = storage_0_20_[(_e1269 + 32u)];
                        let _e1904 = storage_0_20_[(_e1269 + 21u)];
                        let _e1910 = storage_0_20_[(_e1269 + 25u)];
                        let _e1916 = storage_0_20_[(_e1269 + 29u)];
                        let _e1922 = storage_0_20_[(_e1269 + 33u)];
                        let _e1934 = storage_0_20_[(_e1269 + 22u)];
                        let _e1940 = storage_0_20_[(_e1269 + 26u)];
                        let _e1946 = storage_0_20_[(_e1269 + 30u)];
                        let _e1952 = storage_0_20_[(_e1269 + 34u)];
                        let _e1964 = storage_0_20_[(_e1269 + 23u)];
                        let _e1970 = storage_0_20_[(_e1269 + 27u)];
                        let _e1976 = storage_0_20_[(_e1269 + 31u)];
                        let _e1982 = storage_0_20_[(_e1269 + 35u)];
                        let _e1989 = ((((_e367 * bitcast<f32>(_e1964)) + (_e368 * bitcast<f32>(_e1970))) + (_e369 * bitcast<f32>(_e1976))) + bitcast<f32>(_e1982));
                        let _e2002 = storage_0_20_[_e1853];
                        let _e2011 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((((((_e367 * bitcast<f32>(_e1874)) + (_e368 * bitcast<f32>(_e1880))) + (_e369 * bitcast<f32>(_e1886))) + bitcast<f32>(_e1892)) / _e1989) * 0.5f) + 0.5f), (0.5f - ((((((_e367 * bitcast<f32>(_e1904)) + (_e368 * bitcast<f32>(_e1910))) + (_e369 * bitcast<f32>(_e1916))) + bitcast<f32>(_e1922)) / _e1989) * 0.5f))), u32(bitcast<f32>(_e2002)), ((((((_e367 * bitcast<f32>(_e1934)) + (_e368 * bitcast<f32>(_e1940))) + (_e369 * bitcast<f32>(_e1946))) + bitcast<f32>(_e1952)) / _e1989) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1847 * _e2011);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1849 * _e2011);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1851 * _e2011);
                    }
                    let _e2019 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2021 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2023 = radiance_u002e_sroa_u002e_20_u002e_1_;
                    if (_e1431 > 0.5f) {
                        let _e2028 = storage_0_20_[_e1275];
                        let _e2031 = storage_0_20_[_e1280];
                        let _e2034 = storage_0_20_[_e1285];
                        let _e2036 = (_e367 - bitcast<f32>(_e2028));
                        let _e2038 = (_e368 - bitcast<f32>(_e2031));
                        let _e2040 = (_e369 - bitcast<f32>(_e2034));
                        let _e2041 = abs(_e2036);
                        let _e2042 = abs(_e2038);
                        let _e2044 = select(_e2041, _e2042, (_e2042 > _e2041));
                        let _e2045 = abs(_e2040);
                        let _e2050 = storage_0_20_[_e1303];
                        let _e2056 = select(bitcast<f32>(_e2050), 1f, (bitcast<f32>(_e2050) < 1f));
                        let _e2058 = (_e2056 + -0.1f);
                        let _e2069 = storage_0_20_[_e1853];
                        let _e2075 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2036, _e2038, _e2040), u32(bitcast<f32>(_e2069)), (((_e2056 / _e2058) - ((_e2056 * 0.1f) / (select(_e2044, _e2045, (_e2045 > _e2044)) * _e2058))) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2019 * _e2075);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2021 * _e2075);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2023 * _e2075);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2019;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2021;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2023;
                    }
                }
                let _e2086 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2088 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2090 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e51 == 6u) {
                    let _e2093 = storage_0_20_[_e1269];
                    let _e2094 = bitcast<f32>(_e2093);
                    let _e2097 = storage_0_20_[_e1303];
                    let _e2101 = storage_0_20_[_e1853];
                    let _e2106 = select(1f, 0f, (_e2094 < 0.5f));
                    if (((1f - _e2106) * select(1f, 0f, (bitcast<f32>(_e2097) < 0.5f))) > 0.5f) {
                        let _e2123 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2128 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2133 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2136 = dot(vec3<f32>((_e367 - _e37), (_e368 - _e41), (_e369 - _e45)), vec3<f32>(_e2123, _e2128, _e2133));
                        let _e2141 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2146 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2151 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2156 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2160 = uniform_struct_0_1_.f6_.f3_;
                        let _e2164 = select(1f, 0f, (_e2136 < _e2146));
                        let _e2168 = select(1f, 0f, (_e2136 < _e2151));
                        let _e2172 = select(1f, 0f, (_e2136 < _e2156));
                        let _e2175 = u32(((_e2164 + _e2168) + _e2172));
                        let _e2178 = mix(mix(mix(_e2146, _e2151, _e2164), _e2156, _e2168), _e2160, _e2172);
                        let _e2188 = uniform_struct_0_1_.f6_.f0_[_e2175].f0_.x;
                        let _e2195 = uniform_struct_0_1_.f6_.f0_[_e2175].f1_.x;
                        let _e2202 = uniform_struct_0_1_.f6_.f0_[_e2175].f2_.x;
                        let _e2209 = uniform_struct_0_1_.f6_.f0_[_e2175].f3_.x;
                        let _e2222 = uniform_struct_0_1_.f6_.f0_[_e2175].f0_.y;
                        let _e2229 = uniform_struct_0_1_.f6_.f0_[_e2175].f1_.y;
                        let _e2236 = uniform_struct_0_1_.f6_.f0_[_e2175].f2_.y;
                        let _e2243 = uniform_struct_0_1_.f6_.f0_[_e2175].f3_.y;
                        let _e2256 = uniform_struct_0_1_.f6_.f0_[_e2175].f0_.z;
                        let _e2263 = uniform_struct_0_1_.f6_.f0_[_e2175].f1_.z;
                        let _e2270 = uniform_struct_0_1_.f6_.f0_[_e2175].f2_.z;
                        let _e2277 = uniform_struct_0_1_.f6_.f0_[_e2175].f3_.z;
                        let _e2290 = uniform_struct_0_1_.f6_.f0_[_e2175].f0_.w;
                        let _e2297 = uniform_struct_0_1_.f6_.f0_[_e2175].f1_.w;
                        let _e2304 = uniform_struct_0_1_.f6_.f0_[_e2175].f2_.w;
                        let _e2311 = uniform_struct_0_1_.f6_.f0_[_e2175].f3_.w;
                        let _e2317 = (_e2311 + (((_e367 * _e2290) + (_e368 * _e2297)) + (_e369 * _e2304)));
                        let _e2334 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2209 + (((_e367 * _e2188) + (_e368 * _e2195)) + (_e369 * _e2202))) / _e2317) * 0.5f) + 0.5f), (0.5f - (((_e2243 + (((_e367 * _e2222) + (_e368 * _e2229)) + (_e369 * _e2236))) / _e2317) * 0.5f))), _e2175, (((_e2277 + (((_e367 * _e2256) + (_e368 * _e2263)) + (_e369 * _e2270))) / _e2317) + -0.001f));
                        if (_e2175 < 3u) {
                            let _e2339 = ((_e2178 - mix(mix(mix(_e2141, _e2146, _e2164), _e2151, _e2168), _e2156, _e2172)) * 0.08f);
                            let _e2345 = ((_e2178 - _e2136) / select(_e2339, 0.000001f, (_e2339 < 0.000001f)));
                            let _e2349 = select(_e2345, 0f, (_e2345 < 0f));
                            let _e2355 = (_e2175 + 1u);
                            let _e2362 = uniform_struct_0_1_.f6_.f0_[_e2355].f0_.x;
                            let _e2369 = uniform_struct_0_1_.f6_.f0_[_e2355].f1_.x;
                            let _e2376 = uniform_struct_0_1_.f6_.f0_[_e2355].f2_.x;
                            let _e2383 = uniform_struct_0_1_.f6_.f0_[_e2355].f3_.x;
                            let _e2396 = uniform_struct_0_1_.f6_.f0_[_e2355].f0_.y;
                            let _e2403 = uniform_struct_0_1_.f6_.f0_[_e2355].f1_.y;
                            let _e2410 = uniform_struct_0_1_.f6_.f0_[_e2355].f2_.y;
                            let _e2417 = uniform_struct_0_1_.f6_.f0_[_e2355].f3_.y;
                            let _e2430 = uniform_struct_0_1_.f6_.f0_[_e2355].f0_.z;
                            let _e2437 = uniform_struct_0_1_.f6_.f0_[_e2355].f1_.z;
                            let _e2444 = uniform_struct_0_1_.f6_.f0_[_e2355].f2_.z;
                            let _e2451 = uniform_struct_0_1_.f6_.f0_[_e2355].f3_.z;
                            let _e2464 = uniform_struct_0_1_.f6_.f0_[_e2355].f0_.w;
                            let _e2471 = uniform_struct_0_1_.f6_.f0_[_e2355].f1_.w;
                            let _e2478 = uniform_struct_0_1_.f6_.f0_[_e2355].f2_.w;
                            let _e2485 = uniform_struct_0_1_.f6_.f0_[_e2355].f3_.w;
                            let _e2491 = (_e2485 + (((_e367 * _e2464) + (_e368 * _e2471)) + (_e369 * _e2478)));
                            let _e2508 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2383 + (((_e367 * _e2362) + (_e368 * _e2369)) + (_e369 * _e2376))) / _e2491) * 0.5f) + 0.5f), (0.5f - (((_e2417 + (((_e367 * _e2396) + (_e368 * _e2403)) + (_e369 * _e2410))) / _e2491) * 0.5f))), _e2355, (((_e2451 + (((_e367 * _e2430) + (_e368 * _e2437)) + (_e369 * _e2444))) / _e2491) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_ = mix(_e2508, _e2334, select(_e2349, 1f, (_e2349 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2334;
                        }
                    } else {
                        if (bitcast<f32>(_e2101) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        } else {
                            if ((_e2094 < 1.5f) & (_e2106 > 0.5f)) {
                                let _e2522 = storage_0_20_[_e1275];
                                let _e2525 = storage_0_20_[_e1280];
                                let _e2528 = storage_0_20_[_e1285];
                                let _e2530 = (_e367 - bitcast<f32>(_e2522));
                                let _e2532 = (_e368 - bitcast<f32>(_e2525));
                                let _e2534 = (_e369 - bitcast<f32>(_e2528));
                                let _e2535 = abs(_e2530);
                                let _e2536 = abs(_e2532);
                                let _e2538 = select(_e2535, _e2536, (_e2536 > _e2535));
                                let _e2539 = abs(_e2534);
                                let _e2544 = storage_0_20_[_e1303];
                                let _e2550 = select(bitcast<f32>(_e2544), 1f, (bitcast<f32>(_e2544) < 1f));
                                let _e2552 = (_e2550 + -0.1f);
                                let _e2563 = storage_0_20_[_e1853];
                                let _e2569 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2530, _e2532, _e2534), u32(bitcast<f32>(_e2563)), (((_e2550 / _e2552) - ((_e2550 * 0.1f) / (select(_e2538, _e2539, (_e2539 > _e2538)) * _e2552))) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_ = _e2569;
                            } else {
                                let _e2575 = storage_0_20_[(_e1269 + 20u)];
                                let _e2581 = storage_0_20_[(_e1269 + 24u)];
                                let _e2587 = storage_0_20_[(_e1269 + 28u)];
                                let _e2593 = storage_0_20_[(_e1269 + 32u)];
                                let _e2605 = storage_0_20_[(_e1269 + 21u)];
                                let _e2611 = storage_0_20_[(_e1269 + 25u)];
                                let _e2617 = storage_0_20_[(_e1269 + 29u)];
                                let _e2623 = storage_0_20_[(_e1269 + 33u)];
                                let _e2635 = storage_0_20_[(_e1269 + 22u)];
                                let _e2641 = storage_0_20_[(_e1269 + 26u)];
                                let _e2647 = storage_0_20_[(_e1269 + 30u)];
                                let _e2653 = storage_0_20_[(_e1269 + 34u)];
                                let _e2665 = storage_0_20_[(_e1269 + 23u)];
                                let _e2671 = storage_0_20_[(_e1269 + 27u)];
                                let _e2677 = storage_0_20_[(_e1269 + 31u)];
                                let _e2683 = storage_0_20_[(_e1269 + 35u)];
                                let _e2690 = ((((_e367 * bitcast<f32>(_e2665)) + (_e368 * bitcast<f32>(_e2671))) + (_e369 * bitcast<f32>(_e2677))) + bitcast<f32>(_e2683));
                                let _e2703 = storage_0_20_[_e1853];
                                let _e2712 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((((((_e367 * bitcast<f32>(_e2575)) + (_e368 * bitcast<f32>(_e2581))) + (_e369 * bitcast<f32>(_e2587))) + bitcast<f32>(_e2593)) / _e2690) * 0.5f) + 0.5f), (0.5f - ((((((_e367 * bitcast<f32>(_e2605)) + (_e368 * bitcast<f32>(_e2611))) + (_e369 * bitcast<f32>(_e2617))) + bitcast<f32>(_e2623)) / _e2690) * 0.5f))), u32(bitcast<f32>(_e2703)), ((((((_e367 * bitcast<f32>(_e2635)) + (_e368 * bitcast<f32>(_e2641))) + (_e369 * bitcast<f32>(_e2647))) + bitcast<f32>(_e2653)) / _e2690) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_ = _e2712;
                            }
                        }
                    }
                    let _e2715 = _0_u002e_sroa_u002e_0_u002e_0_;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2715, _e1238, (_e1238 < _e2715));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1238;
                }
                let _e2721 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2721;
                let _e2725 = storage_0_20_[_e1275];
                let _e2728 = storage_0_20_[_e1280];
                let _e2731 = storage_0_20_[_e1285];
                let _e2733 = (bitcast<f32>(_e2725) - _e367);
                let _e2735 = (bitcast<f32>(_e2728) - _e368);
                let _e2737 = (bitcast<f32>(_e2731) - _e369);
                let _e2740 = storage_0_20_[_e1269];
                let _e2746 = select(1f, 0f, (bitcast<f32>(_e2740) < 0.5f));
                let _e2749 = storage_0_20_[_e1359];
                let _e2752 = storage_0_20_[_e1364];
                let _e2755 = storage_0_20_[_e1369];
                let _e2756 = bitcast<f32>(_e2749);
                let _e2757 = bitcast<f32>(_e2752);
                let _e2758 = bitcast<f32>(_e2755);
                let _e2762 = (1f / length(vec3<f32>(_e2756, _e2757, _e2758)));
                let _e2769 = (1f / length(vec3<f32>(_e2733, _e2735, _e2737)));
                let _e2773 = mix((_e2762 * _e2756), (_e2733 * _e2769), _e2746);
                let _e2774 = mix((_e2762 * _e2757), (_e2735 * _e2769), _e2746);
                let _e2775 = mix((_e2762 * _e2758), (_e2737 * _e2769), _e2746);
                let _e2779 = (1f / length(vec3<f32>(_e2773, _e2774, _e2775)));
                let _e2780 = (_e2773 * _e2779);
                let _e2781 = (_e2774 * _e2779);
                let _e2782 = (_e2775 * _e2779);
                let _e2787 = ((_e377 + _e2780) + 0f);
                let _e2789 = ((_e378 + _e2781) + 0f);
                let _e2791 = ((_e379 + _e2782) + 0.000001f);
                let _e2795 = (1f / length(vec3<f32>(_e2787, _e2789, _e2791)));
                let _e2796 = (_e2795 * _e2787);
                let _e2797 = (_e2795 * _e2789);
                let _e2798 = (_e2795 * _e2791);
                let _e2801 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e2780, _e2781, _e2782));
                let _e2805 = select(_e2801, 0.000001f, (_e2801 < 0.000001f));
                if (_e2805 > 0.000001f) {
                    let _e2810 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e2796, _e2797, _e2798));
                    let _e2814 = select(_e2810, 0.000001f, (_e2810 < 0.000001f));
                    let _e2817 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e2796, _e2797, _e2798));
                    let _e2821 = select(_e2817, 0.000001f, (_e2817 < 0.000001f));
                    let _e2822 = mix(_e1092, _e956, _e942);
                    let _e2823 = mix(_e1092, _e957, _e942);
                    let _e2824 = mix(_e1092, _e958, _e942);
                    let _e2828 = pow(abs(0.85714287f), 5f);
                    let _e2832 = select(_e2828, -(_e2828), (0.85714287f < 0f));
                    let _e2834 = (1f - _e2822);
                    let _e2836 = (_e2822 + (_e2834 * _e2832));
                    let _e2838 = (1f - _e2823);
                    let _e2840 = (_e2823 + (_e2838 * _e2832));
                    let _e2842 = (1f - _e2824);
                    let _e2844 = (_e2824 + (_e2842 * _e2832));
                    let _e2849 = (1f - _e2821);
                    let _e2860 = ((_e2821 * pow(abs(_e2849), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e2863 = pow(abs(_e2849), 5f);
                    let _e2867 = select(_e2863, -(_e2863), (_e2849 < 0f));
                    let _e2889 = mix(_e1092, _e956, _e942);
                    let _e2890 = mix(_e1092, _e957, _e942);
                    let _e2891 = mix(_e1092, _e958, _e942);
                    let _e2895 = pow(abs(0.85714287f), 5f);
                    let _e2899 = select(_e2895, -(_e2895), (0.85714287f < 0f));
                    let _e2901 = (1f - _e2889);
                    let _e2903 = (_e2889 + (_e2901 * _e2899));
                    let _e2905 = (1f - _e2890);
                    let _e2907 = (_e2890 + (_e2905 * _e2899));
                    let _e2909 = (1f - _e2891);
                    let _e2911 = (_e2891 + (_e2909 * _e2899));
                    let _e2925 = ((_e2821 * pow(abs(_e2849), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e2928 = pow(abs(_e2849), 5f);
                    let _e2932 = select(_e2928, -(_e2928), (_e2849 < 0f));
                    let _e2955 = (_e1096 * sqrt(_e1103));
                    let _e2958 = (_e1098 * (_e1096 * sqrt(_e1103)));
                    let _e2961 = dot(vec3<f32>(_e2796, _e2797, _e2798), vec3<f32>(_e741, _e742, _e743));
                    let _e2964 = dot(vec3<f32>(_e2796, _e2797, _e2798), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e2966 = (_e2955 * _e2955);
                    let _e2969 = (_e2958 * _e2958);
                    let _e2972 = (_e2814 * _e2814);
                    let _e2973 = (_e2972 + (((_e2961 * _e2961) / _e2966) + ((_e2964 * _e2964) / _e2969)));
                    let _e2980 = (1f / (_e2973 * (((_e2955 * 3.1415927f) * _e2958) * _e2973)));
                    let _e2983 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                    let _e2986 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e2989 = dot(vec3<f32>(_e2780, _e2781, _e2782), vec3<f32>(_e741, _e742, _e743));
                    let _e2992 = dot(vec3<f32>(_e2780, _e2781, _e2782), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e2998 = (_e2805 * _e2805);
                    let _e3018 = (0.5f / max(((_e386 * sqrt(max((_e2998 + ((_e2966 * (_e2989 * _e2989)) + (_e2969 * (_e2992 * _e2992)))), 0.000001f))) + (_e2805 * sqrt(max((_e872 + ((_e2966 * (_e2983 * _e2983)) + (_e2969 * (_e2986 * _e2986)))), 0.000001f)))), 0.000001f));
                    let _e3037 = (1f / length(vec3<f32>(_e1109, _e1110, _e1111)));
                    let _e3044 = (_e2780 - (_e228 * _e2805));
                    let _e3045 = (_e2781 - (_e229 * _e2805));
                    let _e3046 = (_e2782 - (_e230 * _e2805));
                    let _e3050 = (1f / length(vec3<f32>(_e3044, _e3045, _e3046)));
                    let _e3056 = dot(vec3<f32>((_e1109 * _e3037), (_e1110 * _e3037), (_e1111 * _e3037)), vec3<f32>((_e3044 * _e3050), (_e3045 * _e3050), (_e3046 * _e3050)));
                    let _e3061 = acos(max(_e386, 0f));
                    let _e3064 = acos(max(_e2805, 0f));
                    let _e3088 = (max((1f - dot(vec3<f32>((max(((_e2822 + (_e2834 * _e2867)) - ((_e2836 - (_e2836 * _e1093)) * _e2860)), 0f) * _e944), (max(((_e2823 + (_e2838 * _e2867)) - ((_e2840 - (_e2840 * _e1094)) * _e2860)), 0f) * _e944), (max(((_e2824 + (_e2842 * _e2867)) - ((_e2844 - (_e2844 * _e1095)) * _e2860)), 0f) * _e944)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1120 * 0.5f) / (_e1120 + 0.57f))) + (tan(min(_e3061, _e3064)) * ((((_e1120 * 0.45f) / (_e1120 + 0.09f)) * select(0f, _e3056, (_e3056 > 0f))) * sin(max(_e3061, _e3064))))) * 0.31830987f));
                    let _e3101 = (_e1039 * ((_e929 * ((((max(((_e2889 + (_e2901 * _e2932)) - ((_e2903 - (_e2903 * _e1093)) * _e2925)), 0f) * _e944) * _e2980) * _e3018) * _e943)) + (_e929 * (((_e1114 * _e953) * _e3088) * _e943))));
                    let _e3102 = (_e1041 * ((_e934 * ((((max(((_e2890 + (_e2905 * _e2932)) - ((_e2907 - (_e2907 * _e1094)) * _e2925)), 0f) * _e944) * _e2980) * _e3018) * _e943)) + (_e934 * (((_e1114 * _e954) * _e3088) * _e943))));
                    let _e3103 = (_e1043 * ((_e939 * ((((max(((_e2891 + (_e2909 * _e2932)) - ((_e2911 - (_e2911 * _e1095)) * _e2925)), 0f) * _e944) * _e2980) * _e3018) * _e943)) + (_e939 * (((_e1114 * _e955) * _e3088) * _e943))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1252;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1250;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1248;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1246;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1244;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1242;
                    } else {
                        let _e3110 = mix(_e1092, _e956, _e942);
                        let _e3111 = mix(_e1092, _e957, _e942);
                        let _e3112 = mix(_e1092, _e958, _e942);
                        let _e3116 = pow(abs(0.85714287f), 5f);
                        let _e3120 = select(_e3116, -(_e3116), (0.85714287f < 0f));
                        let _e3122 = (1f - _e3110);
                        let _e3124 = (_e3110 + (_e3122 * _e3120));
                        let _e3126 = (1f - _e3111);
                        let _e3128 = (_e3111 + (_e3126 * _e3120));
                        let _e3130 = (1f - _e3112);
                        let _e3132 = (_e3112 + (_e3130 * _e3120));
                        let _e3146 = ((_e2821 * pow(abs(_e2849), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e3149 = pow(abs(_e2849), 5f);
                        let _e3153 = select(_e3149, -(_e3149), (_e2849 < 0f));
                        let _e3176 = (_e1096 * sqrt(_e1103));
                        let _e3179 = (_e1098 * (_e1096 * sqrt(_e1103)));
                        let _e3182 = dot(vec3<f32>(_e2796, _e2797, _e2798), vec3<f32>(_e741, _e742, _e743));
                        let _e3185 = dot(vec3<f32>(_e2796, _e2797, _e2798), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3187 = (_e3176 * _e3176);
                        let _e3190 = (_e3179 * _e3179);
                        let _e3193 = (_e2972 + (((_e3182 * _e3182) / _e3187) + ((_e3185 * _e3185) / _e3190)));
                        let _e3200 = (1f / (_e3193 * (((_e3176 * 3.1415927f) * _e3179) * _e3193)));
                        let _e3203 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3206 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3209 = dot(vec3<f32>(_e2780, _e2781, _e2782), vec3<f32>(_e741, _e742, _e743));
                        let _e3212 = dot(vec3<f32>(_e2780, _e2781, _e2782), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3237 = (0.5f / max(((_e386 * sqrt(max((_e2998 + ((_e3187 * (_e3209 * _e3209)) + (_e3190 * (_e3212 * _e3212)))), 0.000001f))) + (_e2805 * sqrt(max((_e872 + ((_e3187 * (_e3203 * _e3203)) + (_e3190 * (_e3206 * _e3206)))), 0.000001f)))), 0.000001f));
                        let _e3253 = (_e1039 * (_e929 * ((((max(((_e3110 + (_e3122 * _e3153)) - ((_e3124 - (_e3124 * _e1093)) * _e3146)), 0f) * _e944) * _e3200) * _e3237) * _e943)));
                        let _e3254 = (_e1041 * (_e934 * ((((max(((_e3111 + (_e3126 * _e3153)) - ((_e3128 - (_e3128 * _e1094)) * _e3146)), 0f) * _e944) * _e3200) * _e3237) * _e943)));
                        let _e3255 = (_e1043 * (_e939 * ((((max(((_e3112 + (_e3130 * _e3153)) - ((_e3132 - (_e3132 * _e1095)) * _e3146)), 0f) * _e944) * _e3200) * _e3237) * _e943)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1252 + (_e2086 * (_e2805 * _e3253)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1250 + (_e2088 * (_e2805 * _e3254)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1248 + (_e2090 * (_e2805 * _e3255)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1246 + (_e2086 * (_e2805 * (_e3101 - _e3253))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1244 + (_e2088 * (_e2805 * (_e3102 - _e3254))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1242 + (_e2090 * (_e2805 * (_e3103 - _e3255))));
                    }
                    let _e3284 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3286 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3288 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e3290 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3292 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3294 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e964 {
                        let _e3297 = pow(abs(_e2849), 5f);
                        let _e3305 = (_e1140 * sqrt(_e1147));
                        let _e3308 = (_e1142 * (_e1140 * sqrt(_e1147)));
                        let _e3311 = dot(vec3<f32>(_e2796, _e2797, _e2798), vec3<f32>(_e741, _e742, _e743));
                        let _e3314 = dot(vec3<f32>(_e2796, _e2797, _e2798), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3316 = (_e3305 * _e3305);
                        let _e3319 = (_e3308 * _e3308);
                        let _e3322 = (_e2972 + (((_e3311 * _e3311) / _e3316) + ((_e3314 * _e3314) / _e3319)));
                        let _e3332 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3335 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3338 = dot(vec3<f32>(_e2780, _e2781, _e2782), vec3<f32>(_e741, _e742, _e743));
                        let _e3341 = dot(vec3<f32>(_e2780, _e2781, _e2782), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3368 = ((_e1137 + ((1f - _e1137) * select(_e3297, -(_e3297), (_e2849 < 0f)))) * ((1f / (_e3322 * (((_e3305 * 3.1415927f) * _e3308) * _e3322))) * (0.5f / max(((_e386 * sqrt(max((_e2998 + ((_e3316 * (_e3338 * _e3338)) + (_e3319 * (_e3341 * _e3341)))), 0.000001f))) + (_e2805 * sqrt(max((_e872 + ((_e3316 * (_e3332 * _e3332)) + (_e3319 * (_e3335 * _e3335)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3368 * bitcast<f32>(_e643)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3368 * bitcast<f32>(_e648)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3368 * bitcast<f32>(_e653)) * _e940);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3385 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3387 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3389 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1151 <= 0f)) {
                        let _e3392 = (((_e1156 + -1f) * _e2972) + 1f);
                        let _e3413 = ((_e2821 * ((1f / ((_e1156 * (((1f / _e386) + (1f / _e2805)) + -2f)) + 1f)) * (_e1156 / ((_e3392 * _e3392) * 3.1415927f)))) / max(((_e386 * 4f) * _e2805), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3413 * bitcast<f32>(_e608)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3413 * bitcast<f32>(_e613)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3413 * bitcast<f32>(_e618)) * _e1151);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3430 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3432 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3434 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1166 <= 0f)) {
                        let _e3436 = (_e1096 * sqrt(_e1103));
                        if !((_e1167 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e518), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e523), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e528), 0.000001f))) / _e1167);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e3456 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e3458 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e3460 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e3463 = pow(abs(_e1188), 5f);
                        let _e3472 = (_e3436 * _e3436);
                        let _e3477 = ((_e2972 * (_e3472 + -1f)) + 1f);
                        let _e3483 = (1f - _e3472);
                        let _e3502 = ((1f - (_e1092 + ((1f - _e1092) * select(_e3463, -(_e3463), (_e1188 < 0f))))) * ((_e3472 / (_e3477 * (_e3477 * 3.1415927f))) * (0.5f / max(((_e386 * sqrt(max((_e3472 + (_e2998 * _e3483)), 0.000001f))) + (_e2805 * sqrt(max((_e3472 + (_e872 * _e3483)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1167 * -(_e3456))) * _e3502) * bitcast<f32>(_e518)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1167 * -(_e3458))) * _e3502) * bitcast<f32>(_e523)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1167 * -(_e3460))) * _e3502) * bitcast<f32>(_e528)) * _e1166);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3531 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3533 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3535 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e945 <= 0f)) {
                        let _e3540 = length(vec3<f32>((_e1109 - _e3044), (_e1110 - _e3045), (_e1111 - _e3046)));
                        let _e3542 = sqrt(3f);
                        let _e3565 = -(_e3540);
                        let _e3573 = (max(((clamp(((_e386 * _e2805) + (((_e876 + max((1f - _e2998), 0f)) - (_e3540 * _e3540)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e568)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e563)), 0.000001f)) * _e3542) * _e3565)) * _e3573) * _e959) * _e945);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e588)), 0.000001f)) * _e3542) * _e3565)) * _e3573) * _e960) * _e945);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e593)), 0.000001f)) * _e3542) * _e3565)) * _e3573) * _e961) * _e945);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3593 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3595 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3597 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1258 + (_e2086 * (_e2805 * (((_e3101 + _e3385) + (_e3430 + _e3531)) + _e3593))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1256 + (_e2088 * (_e2805 * (((_e3102 + _e3387) + (_e3432 + _e3533)) + _e3595))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1254 + (_e2090 * (_e2805 * (((_e3103 + _e3389) + (_e3434 + _e3535)) + _e3597))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3284;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3286;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3288;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3290;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3292;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3294;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1258;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1256;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1254;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1252;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1250;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1248;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1246;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1244;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1242;
                }
                let _e3638 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3638;
                let _e3641 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3641;
                let _e3644 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3644;
                let _e3647 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3647;
                let _e3650 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3650;
                let _e3653 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3653;
                let _e3656 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3656;
                let _e3659 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3659;
                let _e3662 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3662;
                let _e3665 = (_e1240 + 1u);
                if (_e3665 == _e1053) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3638;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3641;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3644;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3647;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3650;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3653;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3656;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3659;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3662;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2721;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2721;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e3665;
                    diff_acc_u002e_sroa_u002e_9_ = _e3662;
                    diff_acc_u002e_sroa_u002e_6_ = _e3659;
                    diff_acc_u002e_sroa_u002e_0_ = _e3656;
                    spec_acc_u002e_sroa_u002e_9_ = _e3653;
                    spec_acc_u002e_sroa_u002e_6_ = _e3650;
                    spec_acc_u002e_sroa_u002e_0_ = _e3647;
                    lo_u002e_sroa_u002e_9_ = _e3644;
                    lo_u002e_sroa_u002e_6_ = _e3641;
                    lo_u002e_sroa_u002e_0_ = _e3638;
                    continue;
                }
            }
        }
        let _e3727 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3729 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3731 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e3733 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3735 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3737 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e3739 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3741 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3743 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e3745 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3755 = uniform_struct_0_1_.f0_.x;
        let _e3759 = uniform_struct_0_1_.f0_.y;
        let _e3763 = uniform_struct_0_1_.f0_.z;
        let _e3767 = (_e24.x * (mix(_e953, (_e953 * _e944), _e942) * _e3755));
        let _e3768 = (_e24.x * (mix(_e954, (_e954 * _e944), _e942) * _e3759));
        let _e3769 = (_e24.x * (mix(_e955, (_e955 * _e944), _e942) * _e3763));
        let _e3770 = bitcast<f32>(_e678);
        if !((_e3770 <= 0f)) {
            let _e3777 = (_e3770 * bitcast<f32>(_e683));
            let _e3778 = (_e3770 * bitcast<f32>(_e688));
            let _e3779 = (_e3770 * bitcast<f32>(_e693));
            let _e3781 = (1f - _e386);
            let _e3784 = pow(abs(_e3781), 5f);
            let _e3794 = ((1f - _e940) + ((1f - select(_e3784, -(_e3784), (_e3781 < 0f))) * _e940));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e3777 + ((((_e3777 * bitcast<f32>(_e643)) * _e3794) - _e3777) * _e940));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e3778 + ((((_e3778 * bitcast<f32>(_e648)) * _e3794) - _e3778) * _e940));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e3779 + ((((_e3779 * bitcast<f32>(_e653)) * _e3794) - _e3779) * _e940));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e3823 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e3825 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e3827 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e3828 = bitcast<f32>(_e473);
        let _e3833 = ((_e3828 + -1f) / (_e3828 + 1f));
        let _e3834 = (_e3833 * _e3833);
        let _e3842 = (dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e377, _e378, _e379)) * 2f);
        let _e3851 = uniform_struct_0_1_.f4_;
        let _e3856 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e228 * _e3842) - _e377), ((_e229 * _e3842) - _e378), ((_e230 * _e3842) - _e379)), (_e465 * _e3851));
        let _e3862 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e228, _e229, _e230));
        let _e3868 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e386, _e465));
        let _e3873 = uniform_struct_0_1_.f3_;
        let _e3875 = (1f - _e942);
        let _e3885 = (_e3856.x * ((mix(_e3834, _e956, _e942) * _e3868.x) + _e3868.y));
        let _e3886 = (_e3856.y * ((mix(_e3834, _e957, _e942) * _e3868.x) + _e3868.y));
        let _e3887 = (_e3856.z * ((mix(_e3834, _e958, _e942) * _e3868.x) + _e3868.y));
        let _e3891 = max((1f - _e3868.y), 0f);
        let _e3904 = (_e24.x * (_e3873 * (_e3885 + (((_e3875 * _e953) * _e3862.x) * _e3891))));
        let _e3905 = (_e24.x * (_e3873 * (_e3886 + (((_e3875 * _e954) * _e3862.y) * _e3891))));
        let _e3906 = (_e24.x * (_e3873 * (_e3887 + (((_e3875 * _e955) * _e3862.z) * _e3891))));
        let _e3907 = (_e3873 * _e3885);
        let _e3908 = (_e3873 * _e3886);
        let _e3909 = (_e3873 * _e3887);
        let _e3922 = !((bitcast<f32>(_e708) >= 0.5f));
        let _e3923 = select(_e3823, (((_e3727 + _e3767) + _e3823) + _e3904), _e3922);
        let _e3924 = select(_e3825, (((_e3729 + _e3768) + _e3825) + _e3905), _e3922);
        let _e3925 = select(_e3827, (((_e3731 + _e3769) + _e3827) + _e3906), _e3922);
        let _e3929 = ((_e3923 <= _e3923) && (0f <= 0f));
        if _e3929 {
            if (abs(_e3923) < 100000000000000000000f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e3923;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e3939 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e3943 = ((_e3924 <= _e3924) && (0f <= 0f));
        if _e3943 {
            if (abs(_e3924) < 100000000000000000000f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e3924;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e3953 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e3957 = ((_e3925 <= _e3925) && (0f <= 0f));
        if _e3957 {
            if (abs(_e3925) < 100000000000000000000f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e3925;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e3967 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e3929 {
            if !((abs(_e3923) < 100000000000000000000f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e3988 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e3943 {
            if !((abs(_e3924) < 100000000000000000000f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4000 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e3957 {
            if !((abs(_e3925) < 100000000000000000000f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4012 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4014 = select(_e4012, _e4000, (_e4000 > _e4012));
        let _e4016 = select(_e4014, _e3988, (_e3988 > _e4014));
        let _e4027 = select(0f, 1f, (dot(vec3<f32>(_e3939, _e3953, _e3967), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4061 = (select(0f, 1f, (_e51 == 4u)) * _e465);
        let _e4065 = (select(0f, 1f, (_e51 == 5u)) * _e942);
        let _e4069 = (select(0f, 1f, (_e51 == 6u)) * _e3745);
        let _e4076 = ((_e4069 + (_e4065 + (_e4061 + ((_e88 * ((_e3739 + _e3767) + (_e3904 - _e3907))) + ((_e83 * _e3907) + ((_e78 * _e3733) + (_e73 * _e3939))))))) + (_e108 * mix(mix(_e3939, 1f, _e4027), 1f, _e4016)));
        let _e4077 = ((_e4069 + (_e4065 + (_e4061 + ((_e88 * ((_e3741 + _e3768) + (_e3905 - _e3908))) + ((_e83 * _e3908) + ((_e78 * _e3735) + (_e73 * _e3953))))))) + (_e108 * mix(mix(_e3953, 0f, _e4027), 0f, _e4016)));
        let _e4078 = ((_e4069 + (_e4065 + (_e4061 + ((_e88 * ((_e3743 + _e3769) + (_e3906 - _e3909))) + ((_e83 * _e3909) + ((_e78 * _e3737) + (_e73 * _e3967))))))) + (_e108 * mix(mix(_e3967, 0f, _e4027), 1f, _e4016)));
        let _e4086 = (((_e4076 * 0.2126f) + (_e4077 * 0.7152f)) + (_e4078 * 0.0722f));
        let _e4093 = (_e235 / (select(_e4086, 0f, (_e4086 < 0f)) + 1f));
        let _e4097 = (_e164 + (_e4076 * _e4093));
        out_u002e_3_ = _e4097;
        let _e4099 = (_e166 + (_e4077 * _e4093));
        out_u002e_6_ = _e4099;
        let _e4101 = (_e168 + (_e4078 * _e4093));
        out_u002e_9_ = _e4101;
        let _e4104 = (_e146 + (_e235 * _e709));
        out_u002e_163_ = _e4104;
        let _e4106 = (_e148 + _e4093);
        out_u002e_164_ = _e4106;
        let _e4112 = select(0f, 1f, (_e162 == 0u));
        let _e4113 = mix(_e170, _e4076, _e4112);
        out_u002e_0_ = _e4113;
        let _e4115 = mix(_e172, _e4077, _e4112);
        out_u002e_0_1 = _e4115;
        let _e4117 = mix(_e174, _e4078, _e4112);
        out_u002e_0_2 = _e4117;
        let _e4121 = (_e150 + (_e4112 * (_e709 - _e150)));
        out_u002e_0_3 = _e4121;
        let _e4124 = (_e162 + 1u);
        if (_e4124 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e4104;
            weight_u002e_sroa_u002e_0_ = _e4106;
            single_alpha_u002e_sroa_u002e_0_ = _e4121;
            covered_count_u002e_sroa_u002e_0_ = _e277;
            have_ref_u002e_sroa_u002e_0_ = select(_e154, _e235, (_e235 > _e154));
            disagree_acc_u002e_sroa_u002e_0_ = _e267;
            ref_depth_u002e_sroa_u002e_0_ = (_e158 + (_e242 * _e241));
            ref_id_u002e_sroa_u002e_0_ = select(_e160, _e190.x, _e238);
            s_u002e_sroa_u002e_0_ = _e4124;
            acc_u002e_sroa_u002e_0_ = _e4097;
            acc_u002e_sroa_u002e_4_ = _e4099;
            acc_u002e_sroa_u002e_7_ = _e4101;
            single_u002e_sroa_u002e_0_ = _e4113;
            single_u002e_sroa_u002e_4_ = _e4115;
            single_u002e_sroa_u002e_7_ = _e4117;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e176, _e228, _e241);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e178, _e229, _e241);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e180, _e230, _e241);
            continue;
        }
    }
    let _e4146 = out_u002e_16_;
    let _e4148 = out_u002e_15_;
    let _e4150 = out_u002e_164_;
    let _e4152 = out_u002e_3_;
    let _e4154 = out_u002e_6_;
    let _e4156 = out_u002e_9_;
    let _e4158 = out_u002e_0_;
    let _e4160 = out_u002e_0_1;
    let _e4162 = out_u002e_0_2;
    let _e4164 = out_u002e_163_;
    let _e4166 = out_u002e_0_3;
    let _e4171 = select(0f, 1f, (_e4146 == 0f));
    let _e4184 = select(0f, 1f, select(false, (select(1f, _e4148, (_e4148 < 1f)) == 0f), (_e4146 == 4f)));
    let _e4188 = (1f - select(_e4171, _e4184, (_e4184 > _e4171)));
    let _e4192 = select(_e4150, 0.000001f, (_e4150 < 0.000001f));
    let _e4194 = (1f / _e4192);
    fragment_out = vec4<f32>(mix(_e4158, (_e4152 * _e4194), _e4188), mix(_e4160, (_e4154 * _e4194), _e4188), mix(_e4162, (_e4156 * _e4194), _e4188), (_e4166 + (((_e4164 / _e4192) - _e4166) * _e4188)));
    let _e4208 = fragment_out;
    return _e4208;
}
