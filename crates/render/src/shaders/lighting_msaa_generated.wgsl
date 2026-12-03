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
    var out_u002e_174_: f32;
    var out_u002e_3_: f32;
    var out_u002e_6_: f32;
    var out_u002e_9_: f32;
    var out_u002e_0_: f32;
    var out_u002e_0_1: f32;
    var out_u002e_0_2: f32;
    var out_u002e_173_: f32;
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
                        let _e1994 = (((((((_e367 * bitcast<f32>(_e1874)) + (_e368 * bitcast<f32>(_e1880))) + (_e369 * bitcast<f32>(_e1886))) + bitcast<f32>(_e1892)) / _e1989) * 0.5f) + 0.5f);
                        let _e1999 = (0.5f - ((((((_e367 * bitcast<f32>(_e1904)) + (_e368 * bitcast<f32>(_e1910))) + (_e369 * bitcast<f32>(_e1916))) + bitcast<f32>(_e1922)) / _e1989) * 0.5f));
                        let _e2004 = storage_0_20_[(_e1269 | 3u)];
                        let _e2005 = bitcast<f32>(_e2004);
                        let _e2008 = storage_0_20_[_e1853];
                        if (_e2005 > 0f) {
                            let _e2017 = storage_0_20_[(_e1269 | 1u)];
                            let _e2023 = storage_0_20_[(_e1269 | 2u)];
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((_e1999 * _e2005) + bitcast<f32>(_e2023));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((_e1994 * _e2005) + bitcast<f32>(_e2017));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2008));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e1999;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e1994;
                        }
                        let _e2037 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2039 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2041 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2048 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2041, _e2039), _e2037, ((((((_e367 * bitcast<f32>(_e1934)) + (_e368 * bitcast<f32>(_e1940))) + (_e369 * bitcast<f32>(_e1946))) + bitcast<f32>(_e1952)) / _e1989) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1847 * _e2048);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1849 * _e2048);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1851 * _e2048);
                    }
                    let _e2056 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2058 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2060 = radiance_u002e_sroa_u002e_20_u002e_1_;
                    if (_e1431 > 0.5f) {
                        let _e2065 = storage_0_20_[_e1275];
                        let _e2068 = storage_0_20_[_e1280];
                        let _e2071 = storage_0_20_[_e1285];
                        let _e2073 = (_e367 - bitcast<f32>(_e2065));
                        let _e2075 = (_e368 - bitcast<f32>(_e2068));
                        let _e2077 = (_e369 - bitcast<f32>(_e2071));
                        let _e2078 = abs(_e2073);
                        let _e2079 = abs(_e2075);
                        let _e2081 = select(_e2078, _e2079, (_e2079 > _e2078));
                        let _e2082 = abs(_e2077);
                        let _e2087 = storage_0_20_[_e1303];
                        let _e2093 = select(bitcast<f32>(_e2087), 1f, (bitcast<f32>(_e2087) < 1f));
                        let _e2095 = (_e2093 + -0.1f);
                        let _e2106 = storage_0_20_[_e1853];
                        let _e2112 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2073, _e2075, _e2077), u32(bitcast<f32>(_e2106)), (((_e2093 / _e2095) - ((_e2093 * 0.1f) / (select(_e2081, _e2082, (_e2082 > _e2081)) * _e2095))) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2056 * _e2112);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2058 * _e2112);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2060 * _e2112);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2056;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2058;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2060;
                    }
                }
                let _e2123 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2125 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2127 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e51 == 6u) {
                    let _e2130 = storage_0_20_[_e1269];
                    let _e2131 = bitcast<f32>(_e2130);
                    let _e2134 = storage_0_20_[_e1303];
                    let _e2138 = storage_0_20_[_e1853];
                    let _e2143 = select(1f, 0f, (_e2131 < 0.5f));
                    if (((1f - _e2143) * select(1f, 0f, (bitcast<f32>(_e2134) < 0.5f))) > 0.5f) {
                        let _e2160 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2165 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2170 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2173 = dot(vec3<f32>((_e367 - _e37), (_e368 - _e41), (_e369 - _e45)), vec3<f32>(_e2160, _e2165, _e2170));
                        let _e2178 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2183 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2188 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2193 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2197 = uniform_struct_0_1_.f6_.f3_;
                        let _e2201 = select(1f, 0f, (_e2173 < _e2183));
                        let _e2205 = select(1f, 0f, (_e2173 < _e2188));
                        let _e2209 = select(1f, 0f, (_e2173 < _e2193));
                        let _e2212 = u32(((_e2201 + _e2205) + _e2209));
                        let _e2215 = mix(mix(mix(_e2183, _e2188, _e2201), _e2193, _e2205), _e2197, _e2209);
                        let _e2225 = uniform_struct_0_1_.f6_.f0_[_e2212].f0_.x;
                        let _e2232 = uniform_struct_0_1_.f6_.f0_[_e2212].f1_.x;
                        let _e2239 = uniform_struct_0_1_.f6_.f0_[_e2212].f2_.x;
                        let _e2246 = uniform_struct_0_1_.f6_.f0_[_e2212].f3_.x;
                        let _e2259 = uniform_struct_0_1_.f6_.f0_[_e2212].f0_.y;
                        let _e2266 = uniform_struct_0_1_.f6_.f0_[_e2212].f1_.y;
                        let _e2273 = uniform_struct_0_1_.f6_.f0_[_e2212].f2_.y;
                        let _e2280 = uniform_struct_0_1_.f6_.f0_[_e2212].f3_.y;
                        let _e2293 = uniform_struct_0_1_.f6_.f0_[_e2212].f0_.z;
                        let _e2300 = uniform_struct_0_1_.f6_.f0_[_e2212].f1_.z;
                        let _e2307 = uniform_struct_0_1_.f6_.f0_[_e2212].f2_.z;
                        let _e2314 = uniform_struct_0_1_.f6_.f0_[_e2212].f3_.z;
                        let _e2327 = uniform_struct_0_1_.f6_.f0_[_e2212].f0_.w;
                        let _e2334 = uniform_struct_0_1_.f6_.f0_[_e2212].f1_.w;
                        let _e2341 = uniform_struct_0_1_.f6_.f0_[_e2212].f2_.w;
                        let _e2348 = uniform_struct_0_1_.f6_.f0_[_e2212].f3_.w;
                        let _e2354 = (_e2348 + (((_e367 * _e2327) + (_e368 * _e2334)) + (_e369 * _e2341)));
                        let _e2371 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2246 + (((_e367 * _e2225) + (_e368 * _e2232)) + (_e369 * _e2239))) / _e2354) * 0.5f) + 0.5f), (0.5f - (((_e2280 + (((_e367 * _e2259) + (_e368 * _e2266)) + (_e369 * _e2273))) / _e2354) * 0.5f))), _e2212, (((_e2314 + (((_e367 * _e2293) + (_e368 * _e2300)) + (_e369 * _e2307))) / _e2354) + -0.001f));
                        if (_e2212 < 3u) {
                            let _e2376 = ((_e2215 - mix(mix(mix(_e2178, _e2183, _e2201), _e2188, _e2205), _e2193, _e2209)) * 0.08f);
                            let _e2382 = ((_e2215 - _e2173) / select(_e2376, 0.000001f, (_e2376 < 0.000001f)));
                            let _e2386 = select(_e2382, 0f, (_e2382 < 0f));
                            let _e2392 = (_e2212 + 1u);
                            let _e2399 = uniform_struct_0_1_.f6_.f0_[_e2392].f0_.x;
                            let _e2406 = uniform_struct_0_1_.f6_.f0_[_e2392].f1_.x;
                            let _e2413 = uniform_struct_0_1_.f6_.f0_[_e2392].f2_.x;
                            let _e2420 = uniform_struct_0_1_.f6_.f0_[_e2392].f3_.x;
                            let _e2433 = uniform_struct_0_1_.f6_.f0_[_e2392].f0_.y;
                            let _e2440 = uniform_struct_0_1_.f6_.f0_[_e2392].f1_.y;
                            let _e2447 = uniform_struct_0_1_.f6_.f0_[_e2392].f2_.y;
                            let _e2454 = uniform_struct_0_1_.f6_.f0_[_e2392].f3_.y;
                            let _e2467 = uniform_struct_0_1_.f6_.f0_[_e2392].f0_.z;
                            let _e2474 = uniform_struct_0_1_.f6_.f0_[_e2392].f1_.z;
                            let _e2481 = uniform_struct_0_1_.f6_.f0_[_e2392].f2_.z;
                            let _e2488 = uniform_struct_0_1_.f6_.f0_[_e2392].f3_.z;
                            let _e2501 = uniform_struct_0_1_.f6_.f0_[_e2392].f0_.w;
                            let _e2508 = uniform_struct_0_1_.f6_.f0_[_e2392].f1_.w;
                            let _e2515 = uniform_struct_0_1_.f6_.f0_[_e2392].f2_.w;
                            let _e2522 = uniform_struct_0_1_.f6_.f0_[_e2392].f3_.w;
                            let _e2528 = (_e2522 + (((_e367 * _e2501) + (_e368 * _e2508)) + (_e369 * _e2515)));
                            let _e2545 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2420 + (((_e367 * _e2399) + (_e368 * _e2406)) + (_e369 * _e2413))) / _e2528) * 0.5f) + 0.5f), (0.5f - (((_e2454 + (((_e367 * _e2433) + (_e368 * _e2440)) + (_e369 * _e2447))) / _e2528) * 0.5f))), _e2392, (((_e2488 + (((_e367 * _e2467) + (_e368 * _e2474)) + (_e369 * _e2481))) / _e2528) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_ = mix(_e2545, _e2371, select(_e2386, 1f, (_e2386 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2371;
                        }
                    } else {
                        if (bitcast<f32>(_e2138) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        } else {
                            if ((_e2131 < 1.5f) & (_e2143 > 0.5f)) {
                                let _e2559 = storage_0_20_[_e1275];
                                let _e2562 = storage_0_20_[_e1280];
                                let _e2565 = storage_0_20_[_e1285];
                                let _e2567 = (_e367 - bitcast<f32>(_e2559));
                                let _e2569 = (_e368 - bitcast<f32>(_e2562));
                                let _e2571 = (_e369 - bitcast<f32>(_e2565));
                                let _e2572 = abs(_e2567);
                                let _e2573 = abs(_e2569);
                                let _e2575 = select(_e2572, _e2573, (_e2573 > _e2572));
                                let _e2576 = abs(_e2571);
                                let _e2581 = storage_0_20_[_e1303];
                                let _e2587 = select(bitcast<f32>(_e2581), 1f, (bitcast<f32>(_e2581) < 1f));
                                let _e2589 = (_e2587 + -0.1f);
                                let _e2600 = storage_0_20_[_e1853];
                                let _e2606 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2567, _e2569, _e2571), u32(bitcast<f32>(_e2600)), (((_e2587 / _e2589) - ((_e2587 * 0.1f) / (select(_e2575, _e2576, (_e2576 > _e2575)) * _e2589))) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_ = _e2606;
                            } else {
                                let _e2612 = storage_0_20_[(_e1269 + 20u)];
                                let _e2618 = storage_0_20_[(_e1269 + 24u)];
                                let _e2624 = storage_0_20_[(_e1269 + 28u)];
                                let _e2630 = storage_0_20_[(_e1269 + 32u)];
                                let _e2642 = storage_0_20_[(_e1269 + 21u)];
                                let _e2648 = storage_0_20_[(_e1269 + 25u)];
                                let _e2654 = storage_0_20_[(_e1269 + 29u)];
                                let _e2660 = storage_0_20_[(_e1269 + 33u)];
                                let _e2672 = storage_0_20_[(_e1269 + 22u)];
                                let _e2678 = storage_0_20_[(_e1269 + 26u)];
                                let _e2684 = storage_0_20_[(_e1269 + 30u)];
                                let _e2690 = storage_0_20_[(_e1269 + 34u)];
                                let _e2702 = storage_0_20_[(_e1269 + 23u)];
                                let _e2708 = storage_0_20_[(_e1269 + 27u)];
                                let _e2714 = storage_0_20_[(_e1269 + 31u)];
                                let _e2720 = storage_0_20_[(_e1269 + 35u)];
                                let _e2727 = ((((_e367 * bitcast<f32>(_e2702)) + (_e368 * bitcast<f32>(_e2708))) + (_e369 * bitcast<f32>(_e2714))) + bitcast<f32>(_e2720));
                                let _e2732 = (((((((_e367 * bitcast<f32>(_e2612)) + (_e368 * bitcast<f32>(_e2618))) + (_e369 * bitcast<f32>(_e2624))) + bitcast<f32>(_e2630)) / _e2727) * 0.5f) + 0.5f);
                                let _e2737 = (0.5f - ((((((_e367 * bitcast<f32>(_e2642)) + (_e368 * bitcast<f32>(_e2648))) + (_e369 * bitcast<f32>(_e2654))) + bitcast<f32>(_e2660)) / _e2727) * 0.5f));
                                let _e2742 = storage_0_20_[(_e1269 | 3u)];
                                let _e2743 = bitcast<f32>(_e2742);
                                let _e2746 = storage_0_20_[_e1853];
                                if (_e2743 > 0f) {
                                    let _e2755 = storage_0_20_[(_e1269 | 1u)];
                                    let _e2761 = storage_0_20_[(_e1269 | 2u)];
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((_e2737 * _e2743) + bitcast<f32>(_e2761));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((_e2732 * _e2743) + bitcast<f32>(_e2755));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2746));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e2737;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e2732;
                                }
                                let _e2775 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2777 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2779 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2786 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2779, _e2777), _e2775, ((((((_e367 * bitcast<f32>(_e2672)) + (_e368 * bitcast<f32>(_e2678))) + (_e369 * bitcast<f32>(_e2684))) + bitcast<f32>(_e2690)) / _e2727) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_ = _e2786;
                            }
                        }
                    }
                    let _e2789 = _0_u002e_sroa_u002e_0_u002e_0_;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2789, _e1238, (_e1238 < _e2789));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1238;
                }
                let _e2795 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2795;
                let _e2799 = storage_0_20_[_e1275];
                let _e2802 = storage_0_20_[_e1280];
                let _e2805 = storage_0_20_[_e1285];
                let _e2807 = (bitcast<f32>(_e2799) - _e367);
                let _e2809 = (bitcast<f32>(_e2802) - _e368);
                let _e2811 = (bitcast<f32>(_e2805) - _e369);
                let _e2814 = storage_0_20_[_e1269];
                let _e2820 = select(1f, 0f, (bitcast<f32>(_e2814) < 0.5f));
                let _e2823 = storage_0_20_[_e1359];
                let _e2826 = storage_0_20_[_e1364];
                let _e2829 = storage_0_20_[_e1369];
                let _e2830 = bitcast<f32>(_e2823);
                let _e2831 = bitcast<f32>(_e2826);
                let _e2832 = bitcast<f32>(_e2829);
                let _e2836 = (1f / length(vec3<f32>(_e2830, _e2831, _e2832)));
                let _e2843 = (1f / length(vec3<f32>(_e2807, _e2809, _e2811)));
                let _e2847 = mix((_e2836 * _e2830), (_e2807 * _e2843), _e2820);
                let _e2848 = mix((_e2836 * _e2831), (_e2809 * _e2843), _e2820);
                let _e2849 = mix((_e2836 * _e2832), (_e2811 * _e2843), _e2820);
                let _e2853 = (1f / length(vec3<f32>(_e2847, _e2848, _e2849)));
                let _e2854 = (_e2847 * _e2853);
                let _e2855 = (_e2848 * _e2853);
                let _e2856 = (_e2849 * _e2853);
                let _e2861 = ((_e377 + _e2854) + 0f);
                let _e2863 = ((_e378 + _e2855) + 0f);
                let _e2865 = ((_e379 + _e2856) + 0.000001f);
                let _e2869 = (1f / length(vec3<f32>(_e2861, _e2863, _e2865)));
                let _e2870 = (_e2869 * _e2861);
                let _e2871 = (_e2869 * _e2863);
                let _e2872 = (_e2869 * _e2865);
                let _e2875 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e2854, _e2855, _e2856));
                let _e2879 = select(_e2875, 0.000001f, (_e2875 < 0.000001f));
                if (_e2879 > 0.000001f) {
                    let _e2884 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e2870, _e2871, _e2872));
                    let _e2888 = select(_e2884, 0.000001f, (_e2884 < 0.000001f));
                    let _e2891 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e2870, _e2871, _e2872));
                    let _e2895 = select(_e2891, 0.000001f, (_e2891 < 0.000001f));
                    let _e2896 = mix(_e1092, _e956, _e942);
                    let _e2897 = mix(_e1092, _e957, _e942);
                    let _e2898 = mix(_e1092, _e958, _e942);
                    let _e2902 = pow(abs(0.85714287f), 5f);
                    let _e2906 = select(_e2902, -(_e2902), (0.85714287f < 0f));
                    let _e2908 = (1f - _e2896);
                    let _e2910 = (_e2896 + (_e2908 * _e2906));
                    let _e2912 = (1f - _e2897);
                    let _e2914 = (_e2897 + (_e2912 * _e2906));
                    let _e2916 = (1f - _e2898);
                    let _e2918 = (_e2898 + (_e2916 * _e2906));
                    let _e2923 = (1f - _e2895);
                    let _e2934 = ((_e2895 * pow(abs(_e2923), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e2937 = pow(abs(_e2923), 5f);
                    let _e2941 = select(_e2937, -(_e2937), (_e2923 < 0f));
                    let _e2963 = mix(_e1092, _e956, _e942);
                    let _e2964 = mix(_e1092, _e957, _e942);
                    let _e2965 = mix(_e1092, _e958, _e942);
                    let _e2969 = pow(abs(0.85714287f), 5f);
                    let _e2973 = select(_e2969, -(_e2969), (0.85714287f < 0f));
                    let _e2975 = (1f - _e2963);
                    let _e2977 = (_e2963 + (_e2975 * _e2973));
                    let _e2979 = (1f - _e2964);
                    let _e2981 = (_e2964 + (_e2979 * _e2973));
                    let _e2983 = (1f - _e2965);
                    let _e2985 = (_e2965 + (_e2983 * _e2973));
                    let _e2999 = ((_e2895 * pow(abs(_e2923), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3002 = pow(abs(_e2923), 5f);
                    let _e3006 = select(_e3002, -(_e3002), (_e2923 < 0f));
                    let _e3029 = (_e1096 * sqrt(_e1103));
                    let _e3032 = (_e1098 * (_e1096 * sqrt(_e1103)));
                    let _e3035 = dot(vec3<f32>(_e2870, _e2871, _e2872), vec3<f32>(_e741, _e742, _e743));
                    let _e3038 = dot(vec3<f32>(_e2870, _e2871, _e2872), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3040 = (_e3029 * _e3029);
                    let _e3043 = (_e3032 * _e3032);
                    let _e3046 = (_e2888 * _e2888);
                    let _e3047 = (_e3046 + (((_e3035 * _e3035) / _e3040) + ((_e3038 * _e3038) / _e3043)));
                    let _e3054 = (1f / (_e3047 * (((_e3029 * 3.1415927f) * _e3032) * _e3047)));
                    let _e3057 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                    let _e3060 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3063 = dot(vec3<f32>(_e2854, _e2855, _e2856), vec3<f32>(_e741, _e742, _e743));
                    let _e3066 = dot(vec3<f32>(_e2854, _e2855, _e2856), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3072 = (_e2879 * _e2879);
                    let _e3092 = (0.5f / max(((_e386 * sqrt(max((_e3072 + ((_e3040 * (_e3063 * _e3063)) + (_e3043 * (_e3066 * _e3066)))), 0.000001f))) + (_e2879 * sqrt(max((_e872 + ((_e3040 * (_e3057 * _e3057)) + (_e3043 * (_e3060 * _e3060)))), 0.000001f)))), 0.000001f));
                    let _e3111 = (1f / length(vec3<f32>(_e1109, _e1110, _e1111)));
                    let _e3118 = (_e2854 - (_e228 * _e2879));
                    let _e3119 = (_e2855 - (_e229 * _e2879));
                    let _e3120 = (_e2856 - (_e230 * _e2879));
                    let _e3124 = (1f / length(vec3<f32>(_e3118, _e3119, _e3120)));
                    let _e3130 = dot(vec3<f32>((_e1109 * _e3111), (_e1110 * _e3111), (_e1111 * _e3111)), vec3<f32>((_e3118 * _e3124), (_e3119 * _e3124), (_e3120 * _e3124)));
                    let _e3135 = acos(max(_e386, 0f));
                    let _e3138 = acos(max(_e2879, 0f));
                    let _e3162 = (max((1f - dot(vec3<f32>((max(((_e2896 + (_e2908 * _e2941)) - ((_e2910 - (_e2910 * _e1093)) * _e2934)), 0f) * _e944), (max(((_e2897 + (_e2912 * _e2941)) - ((_e2914 - (_e2914 * _e1094)) * _e2934)), 0f) * _e944), (max(((_e2898 + (_e2916 * _e2941)) - ((_e2918 - (_e2918 * _e1095)) * _e2934)), 0f) * _e944)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1120 * 0.5f) / (_e1120 + 0.57f))) + (tan(min(_e3135, _e3138)) * ((((_e1120 * 0.45f) / (_e1120 + 0.09f)) * select(0f, _e3130, (_e3130 > 0f))) * sin(max(_e3135, _e3138))))) * 0.31830987f));
                    let _e3175 = (_e1039 * ((_e929 * ((((max(((_e2963 + (_e2975 * _e3006)) - ((_e2977 - (_e2977 * _e1093)) * _e2999)), 0f) * _e944) * _e3054) * _e3092) * _e943)) + (_e929 * (((_e1114 * _e953) * _e3162) * _e943))));
                    let _e3176 = (_e1041 * ((_e934 * ((((max(((_e2964 + (_e2979 * _e3006)) - ((_e2981 - (_e2981 * _e1094)) * _e2999)), 0f) * _e944) * _e3054) * _e3092) * _e943)) + (_e934 * (((_e1114 * _e954) * _e3162) * _e943))));
                    let _e3177 = (_e1043 * ((_e939 * ((((max(((_e2965 + (_e2983 * _e3006)) - ((_e2985 - (_e2985 * _e1095)) * _e2999)), 0f) * _e944) * _e3054) * _e3092) * _e943)) + (_e939 * (((_e1114 * _e955) * _e3162) * _e943))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1252;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1250;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1248;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1246;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1244;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1242;
                    } else {
                        let _e3184 = mix(_e1092, _e956, _e942);
                        let _e3185 = mix(_e1092, _e957, _e942);
                        let _e3186 = mix(_e1092, _e958, _e942);
                        let _e3190 = pow(abs(0.85714287f), 5f);
                        let _e3194 = select(_e3190, -(_e3190), (0.85714287f < 0f));
                        let _e3196 = (1f - _e3184);
                        let _e3198 = (_e3184 + (_e3196 * _e3194));
                        let _e3200 = (1f - _e3185);
                        let _e3202 = (_e3185 + (_e3200 * _e3194));
                        let _e3204 = (1f - _e3186);
                        let _e3206 = (_e3186 + (_e3204 * _e3194));
                        let _e3220 = ((_e2895 * pow(abs(_e2923), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e3223 = pow(abs(_e2923), 5f);
                        let _e3227 = select(_e3223, -(_e3223), (_e2923 < 0f));
                        let _e3250 = (_e1096 * sqrt(_e1103));
                        let _e3253 = (_e1098 * (_e1096 * sqrt(_e1103)));
                        let _e3256 = dot(vec3<f32>(_e2870, _e2871, _e2872), vec3<f32>(_e741, _e742, _e743));
                        let _e3259 = dot(vec3<f32>(_e2870, _e2871, _e2872), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3261 = (_e3250 * _e3250);
                        let _e3264 = (_e3253 * _e3253);
                        let _e3267 = (_e3046 + (((_e3256 * _e3256) / _e3261) + ((_e3259 * _e3259) / _e3264)));
                        let _e3274 = (1f / (_e3267 * (((_e3250 * 3.1415927f) * _e3253) * _e3267)));
                        let _e3277 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3280 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3283 = dot(vec3<f32>(_e2854, _e2855, _e2856), vec3<f32>(_e741, _e742, _e743));
                        let _e3286 = dot(vec3<f32>(_e2854, _e2855, _e2856), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3311 = (0.5f / max(((_e386 * sqrt(max((_e3072 + ((_e3261 * (_e3283 * _e3283)) + (_e3264 * (_e3286 * _e3286)))), 0.000001f))) + (_e2879 * sqrt(max((_e872 + ((_e3261 * (_e3277 * _e3277)) + (_e3264 * (_e3280 * _e3280)))), 0.000001f)))), 0.000001f));
                        let _e3327 = (_e1039 * (_e929 * ((((max(((_e3184 + (_e3196 * _e3227)) - ((_e3198 - (_e3198 * _e1093)) * _e3220)), 0f) * _e944) * _e3274) * _e3311) * _e943)));
                        let _e3328 = (_e1041 * (_e934 * ((((max(((_e3185 + (_e3200 * _e3227)) - ((_e3202 - (_e3202 * _e1094)) * _e3220)), 0f) * _e944) * _e3274) * _e3311) * _e943)));
                        let _e3329 = (_e1043 * (_e939 * ((((max(((_e3186 + (_e3204 * _e3227)) - ((_e3206 - (_e3206 * _e1095)) * _e3220)), 0f) * _e944) * _e3274) * _e3311) * _e943)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1252 + (_e2123 * (_e2879 * _e3327)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1250 + (_e2125 * (_e2879 * _e3328)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1248 + (_e2127 * (_e2879 * _e3329)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1246 + (_e2123 * (_e2879 * (_e3175 - _e3327))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1244 + (_e2125 * (_e2879 * (_e3176 - _e3328))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1242 + (_e2127 * (_e2879 * (_e3177 - _e3329))));
                    }
                    let _e3358 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3360 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3362 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e3364 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3366 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3368 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e964 {
                        let _e3371 = pow(abs(_e2923), 5f);
                        let _e3379 = (_e1140 * sqrt(_e1147));
                        let _e3382 = (_e1142 * (_e1140 * sqrt(_e1147)));
                        let _e3385 = dot(vec3<f32>(_e2870, _e2871, _e2872), vec3<f32>(_e741, _e742, _e743));
                        let _e3388 = dot(vec3<f32>(_e2870, _e2871, _e2872), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3390 = (_e3379 * _e3379);
                        let _e3393 = (_e3382 * _e3382);
                        let _e3396 = (_e3046 + (((_e3385 * _e3385) / _e3390) + ((_e3388 * _e3388) / _e3393)));
                        let _e3406 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3409 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3412 = dot(vec3<f32>(_e2854, _e2855, _e2856), vec3<f32>(_e741, _e742, _e743));
                        let _e3415 = dot(vec3<f32>(_e2854, _e2855, _e2856), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3442 = ((_e1137 + ((1f - _e1137) * select(_e3371, -(_e3371), (_e2923 < 0f)))) * ((1f / (_e3396 * (((_e3379 * 3.1415927f) * _e3382) * _e3396))) * (0.5f / max(((_e386 * sqrt(max((_e3072 + ((_e3390 * (_e3412 * _e3412)) + (_e3393 * (_e3415 * _e3415)))), 0.000001f))) + (_e2879 * sqrt(max((_e872 + ((_e3390 * (_e3406 * _e3406)) + (_e3393 * (_e3409 * _e3409)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3442 * bitcast<f32>(_e643)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3442 * bitcast<f32>(_e648)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3442 * bitcast<f32>(_e653)) * _e940);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3459 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3461 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3463 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1151 <= 0f)) {
                        let _e3466 = (((_e1156 + -1f) * _e3046) + 1f);
                        let _e3487 = ((_e2895 * ((1f / ((_e1156 * (((1f / _e386) + (1f / _e2879)) + -2f)) + 1f)) * (_e1156 / ((_e3466 * _e3466) * 3.1415927f)))) / max(((_e386 * 4f) * _e2879), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3487 * bitcast<f32>(_e608)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3487 * bitcast<f32>(_e613)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3487 * bitcast<f32>(_e618)) * _e1151);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3504 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3506 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3508 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1166 <= 0f)) {
                        let _e3510 = (_e1096 * sqrt(_e1103));
                        if !((_e1167 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e518), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e523), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e528), 0.000001f))) / _e1167);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e3530 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e3532 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e3534 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e3537 = pow(abs(_e1188), 5f);
                        let _e3546 = (_e3510 * _e3510);
                        let _e3551 = ((_e3046 * (_e3546 + -1f)) + 1f);
                        let _e3557 = (1f - _e3546);
                        let _e3576 = ((1f - (_e1092 + ((1f - _e1092) * select(_e3537, -(_e3537), (_e1188 < 0f))))) * ((_e3546 / (_e3551 * (_e3551 * 3.1415927f))) * (0.5f / max(((_e386 * sqrt(max((_e3546 + (_e3072 * _e3557)), 0.000001f))) + (_e2879 * sqrt(max((_e3546 + (_e872 * _e3557)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1167 * -(_e3530))) * _e3576) * bitcast<f32>(_e518)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1167 * -(_e3532))) * _e3576) * bitcast<f32>(_e523)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1167 * -(_e3534))) * _e3576) * bitcast<f32>(_e528)) * _e1166);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3605 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3607 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3609 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e945 <= 0f)) {
                        let _e3614 = length(vec3<f32>((_e1109 - _e3118), (_e1110 - _e3119), (_e1111 - _e3120)));
                        let _e3616 = sqrt(3f);
                        let _e3639 = -(_e3614);
                        let _e3647 = (max(((clamp(((_e386 * _e2879) + (((_e876 + max((1f - _e3072), 0f)) - (_e3614 * _e3614)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e568)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e563)), 0.000001f)) * _e3616) * _e3639)) * _e3647) * _e959) * _e945);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e588)), 0.000001f)) * _e3616) * _e3639)) * _e3647) * _e960) * _e945);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e593)), 0.000001f)) * _e3616) * _e3639)) * _e3647) * _e961) * _e945);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3667 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3669 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3671 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1258 + (_e2123 * (_e2879 * (((_e3175 + _e3459) + (_e3504 + _e3605)) + _e3667))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1256 + (_e2125 * (_e2879 * (((_e3176 + _e3461) + (_e3506 + _e3607)) + _e3669))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1254 + (_e2127 * (_e2879 * (((_e3177 + _e3463) + (_e3508 + _e3609)) + _e3671))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3358;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3360;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3362;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3364;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3366;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3368;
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
                let _e3712 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3712;
                let _e3715 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3715;
                let _e3718 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3718;
                let _e3721 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3721;
                let _e3724 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3724;
                let _e3727 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3727;
                let _e3730 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3730;
                let _e3733 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3733;
                let _e3736 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3736;
                let _e3739 = (_e1240 + 1u);
                if (_e3739 == _e1053) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3712;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3715;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3718;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3721;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3724;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3727;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3730;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3733;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3736;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2795;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2795;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e3739;
                    diff_acc_u002e_sroa_u002e_9_ = _e3736;
                    diff_acc_u002e_sroa_u002e_6_ = _e3733;
                    diff_acc_u002e_sroa_u002e_0_ = _e3730;
                    spec_acc_u002e_sroa_u002e_9_ = _e3727;
                    spec_acc_u002e_sroa_u002e_6_ = _e3724;
                    spec_acc_u002e_sroa_u002e_0_ = _e3721;
                    lo_u002e_sroa_u002e_9_ = _e3718;
                    lo_u002e_sroa_u002e_6_ = _e3715;
                    lo_u002e_sroa_u002e_0_ = _e3712;
                    continue;
                }
            }
        }
        let _e3801 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3803 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3805 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e3807 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3809 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3811 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e3813 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3815 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3817 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e3819 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3829 = uniform_struct_0_1_.f0_.x;
        let _e3833 = uniform_struct_0_1_.f0_.y;
        let _e3837 = uniform_struct_0_1_.f0_.z;
        let _e3841 = (_e24.x * (mix(_e953, (_e953 * _e944), _e942) * _e3829));
        let _e3842 = (_e24.x * (mix(_e954, (_e954 * _e944), _e942) * _e3833));
        let _e3843 = (_e24.x * (mix(_e955, (_e955 * _e944), _e942) * _e3837));
        let _e3844 = bitcast<f32>(_e678);
        if !((_e3844 <= 0f)) {
            let _e3851 = (_e3844 * bitcast<f32>(_e683));
            let _e3852 = (_e3844 * bitcast<f32>(_e688));
            let _e3853 = (_e3844 * bitcast<f32>(_e693));
            let _e3855 = (1f - _e386);
            let _e3858 = pow(abs(_e3855), 5f);
            let _e3868 = ((1f - _e940) + ((1f - select(_e3858, -(_e3858), (_e3855 < 0f))) * _e940));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e3851 + ((((_e3851 * bitcast<f32>(_e643)) * _e3868) - _e3851) * _e940));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e3852 + ((((_e3852 * bitcast<f32>(_e648)) * _e3868) - _e3852) * _e940));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e3853 + ((((_e3853 * bitcast<f32>(_e653)) * _e3868) - _e3853) * _e940));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e3897 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e3899 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e3901 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e3902 = bitcast<f32>(_e473);
        let _e3907 = ((_e3902 + -1f) / (_e3902 + 1f));
        let _e3908 = (_e3907 * _e3907);
        let _e3916 = (dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e377, _e378, _e379)) * 2f);
        let _e3925 = uniform_struct_0_1_.f4_;
        let _e3930 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e228 * _e3916) - _e377), ((_e229 * _e3916) - _e378), ((_e230 * _e3916) - _e379)), (_e465 * _e3925));
        let _e3936 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e228, _e229, _e230));
        let _e3942 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e386, _e465));
        let _e3947 = uniform_struct_0_1_.f3_;
        let _e3949 = (1f - _e942);
        let _e3959 = (_e3930.x * ((mix(_e3908, _e956, _e942) * _e3942.x) + _e3942.y));
        let _e3960 = (_e3930.y * ((mix(_e3908, _e957, _e942) * _e3942.x) + _e3942.y));
        let _e3961 = (_e3930.z * ((mix(_e3908, _e958, _e942) * _e3942.x) + _e3942.y));
        let _e3965 = max((1f - _e3942.y), 0f);
        let _e3978 = (_e24.x * (_e3947 * (_e3959 + (((_e3949 * _e953) * _e3936.x) * _e3965))));
        let _e3979 = (_e24.x * (_e3947 * (_e3960 + (((_e3949 * _e954) * _e3936.y) * _e3965))));
        let _e3980 = (_e24.x * (_e3947 * (_e3961 + (((_e3949 * _e955) * _e3936.z) * _e3965))));
        let _e3981 = (_e3947 * _e3959);
        let _e3982 = (_e3947 * _e3960);
        let _e3983 = (_e3947 * _e3961);
        let _e3996 = !((bitcast<f32>(_e708) >= 0.5f));
        let _e3997 = select(_e3897, (((_e3801 + _e3841) + _e3897) + _e3978), _e3996);
        let _e3998 = select(_e3899, (((_e3803 + _e3842) + _e3899) + _e3979), _e3996);
        let _e3999 = select(_e3901, (((_e3805 + _e3843) + _e3901) + _e3980), _e3996);
        let _e4003 = ((_e3997 <= _e3997) && (0f <= 0f));
        if _e4003 {
            if (abs(_e3997) < 100000000000000000000f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e3997;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4013 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4017 = ((_e3998 <= _e3998) && (0f <= 0f));
        if _e4017 {
            if (abs(_e3998) < 100000000000000000000f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e3998;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4027 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4031 = ((_e3999 <= _e3999) && (0f <= 0f));
        if _e4031 {
            if (abs(_e3999) < 100000000000000000000f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e3999;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4041 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4003 {
            if !((abs(_e3997) < 100000000000000000000f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4062 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4017 {
            if !((abs(_e3998) < 100000000000000000000f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4074 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4031 {
            if !((abs(_e3999) < 100000000000000000000f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4086 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4088 = select(_e4086, _e4074, (_e4074 > _e4086));
        let _e4090 = select(_e4088, _e4062, (_e4062 > _e4088));
        let _e4101 = select(0f, 1f, (dot(vec3<f32>(_e4013, _e4027, _e4041), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4135 = (select(0f, 1f, (_e51 == 4u)) * _e465);
        let _e4139 = (select(0f, 1f, (_e51 == 5u)) * _e942);
        let _e4143 = (select(0f, 1f, (_e51 == 6u)) * _e3819);
        let _e4150 = ((_e4143 + (_e4139 + (_e4135 + ((_e88 * ((_e3813 + _e3841) + (_e3978 - _e3981))) + ((_e83 * _e3981) + ((_e78 * _e3807) + (_e73 * _e4013))))))) + (_e108 * mix(mix(_e4013, 1f, _e4101), 1f, _e4090)));
        let _e4151 = ((_e4143 + (_e4139 + (_e4135 + ((_e88 * ((_e3815 + _e3842) + (_e3979 - _e3982))) + ((_e83 * _e3982) + ((_e78 * _e3809) + (_e73 * _e4027))))))) + (_e108 * mix(mix(_e4027, 0f, _e4101), 0f, _e4090)));
        let _e4152 = ((_e4143 + (_e4139 + (_e4135 + ((_e88 * ((_e3817 + _e3843) + (_e3980 - _e3983))) + ((_e83 * _e3983) + ((_e78 * _e3811) + (_e73 * _e4041))))))) + (_e108 * mix(mix(_e4041, 0f, _e4101), 1f, _e4090)));
        let _e4160 = (((_e4150 * 0.2126f) + (_e4151 * 0.7152f)) + (_e4152 * 0.0722f));
        let _e4167 = (_e235 / (select(_e4160, 0f, (_e4160 < 0f)) + 1f));
        let _e4171 = (_e164 + (_e4150 * _e4167));
        out_u002e_3_ = _e4171;
        let _e4173 = (_e166 + (_e4151 * _e4167));
        out_u002e_6_ = _e4173;
        let _e4175 = (_e168 + (_e4152 * _e4167));
        out_u002e_9_ = _e4175;
        let _e4178 = (_e146 + (_e235 * _e709));
        out_u002e_173_ = _e4178;
        let _e4180 = (_e148 + _e4167);
        out_u002e_174_ = _e4180;
        let _e4186 = select(0f, 1f, (_e162 == 0u));
        let _e4187 = mix(_e170, _e4150, _e4186);
        out_u002e_0_ = _e4187;
        let _e4189 = mix(_e172, _e4151, _e4186);
        out_u002e_0_1 = _e4189;
        let _e4191 = mix(_e174, _e4152, _e4186);
        out_u002e_0_2 = _e4191;
        let _e4195 = (_e150 + (_e4186 * (_e709 - _e150)));
        out_u002e_0_3 = _e4195;
        let _e4198 = (_e162 + 1u);
        if (_e4198 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e4178;
            weight_u002e_sroa_u002e_0_ = _e4180;
            single_alpha_u002e_sroa_u002e_0_ = _e4195;
            covered_count_u002e_sroa_u002e_0_ = _e277;
            have_ref_u002e_sroa_u002e_0_ = select(_e154, _e235, (_e235 > _e154));
            disagree_acc_u002e_sroa_u002e_0_ = _e267;
            ref_depth_u002e_sroa_u002e_0_ = (_e158 + (_e242 * _e241));
            ref_id_u002e_sroa_u002e_0_ = select(_e160, _e190.x, _e238);
            s_u002e_sroa_u002e_0_ = _e4198;
            acc_u002e_sroa_u002e_0_ = _e4171;
            acc_u002e_sroa_u002e_4_ = _e4173;
            acc_u002e_sroa_u002e_7_ = _e4175;
            single_u002e_sroa_u002e_0_ = _e4187;
            single_u002e_sroa_u002e_4_ = _e4189;
            single_u002e_sroa_u002e_7_ = _e4191;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e176, _e228, _e241);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e178, _e229, _e241);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e180, _e230, _e241);
            continue;
        }
    }
    let _e4220 = out_u002e_16_;
    let _e4222 = out_u002e_15_;
    let _e4224 = out_u002e_174_;
    let _e4226 = out_u002e_3_;
    let _e4228 = out_u002e_6_;
    let _e4230 = out_u002e_9_;
    let _e4232 = out_u002e_0_;
    let _e4234 = out_u002e_0_1;
    let _e4236 = out_u002e_0_2;
    let _e4238 = out_u002e_173_;
    let _e4240 = out_u002e_0_3;
    let _e4245 = select(0f, 1f, (_e4220 == 0f));
    let _e4258 = select(0f, 1f, select(false, (select(1f, _e4222, (_e4222 < 1f)) == 0f), (_e4220 == 4f)));
    let _e4262 = (1f - select(_e4245, _e4258, (_e4258 > _e4245)));
    let _e4266 = select(_e4224, 0.000001f, (_e4224 < 0.000001f));
    let _e4268 = (1f / _e4266);
    fragment_out = vec4<f32>(mix(_e4232, (_e4226 * _e4268), _e4262), mix(_e4234, (_e4228 * _e4268), _e4262), mix(_e4236, (_e4230 * _e4268), _e4262), (_e4240 + (((_e4238 / _e4266) - _e4240) * _e4262)));
    let _e4282 = fragment_out;
    return _e4282;
}
