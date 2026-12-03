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
    var out_u002e_184_: f32;
    var out_u002e_3_: f32;
    var out_u002e_6_: f32;
    var out_u002e_9_: f32;
    var out_u002e_0_: f32;
    var out_u002e_0_1: f32;
    var out_u002e_0_2: f32;
    var out_u002e_183_: f32;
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
                        let _e2103 = (((_e2093 / _e2095) - ((_e2093 * 0.1f) / (select(_e2081, _e2082, (_e2082 > _e2081)) * _e2095))) + -0.001f);
                        let _e2108 = storage_0_20_[(_e1269 | 3u)];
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
                            let _e2177 = storage_0_20_[(_e1269 | 1u)];
                            let _e2183 = storage_0_20_[(_e1269 | 2u)];
                            let _e2194 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2162 + (((_e2160 / _e2118) * 0.5f) + 0.5f)) * _e2109) + bitcast<f32>(_e2177)), (((((_e2158 / _e2118) * 0.5f) + 0.5f) * _e2109) + bitcast<f32>(_e2183))), 0u, _e2103);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2194;
                        } else {
                            let _e2198 = storage_0_20_[_e1853];
                            let _e2204 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2073, _e2075, _e2077), u32(bitcast<f32>(_e2198)), _e2103);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2204;
                        }
                        let _e2207 = _0_u002e_sroa_u002e_0_u002e_0_;
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2056 * _e2207);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2058 * _e2207);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2060 * _e2207);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2056;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2058;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2060;
                    }
                }
                let _e2218 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2220 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2222 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e51 == 6u) {
                    let _e2225 = storage_0_20_[_e1269];
                    let _e2226 = bitcast<f32>(_e2225);
                    let _e2229 = storage_0_20_[_e1303];
                    let _e2233 = storage_0_20_[_e1853];
                    let _e2238 = select(1f, 0f, (_e2226 < 0.5f));
                    if (((1f - _e2238) * select(1f, 0f, (bitcast<f32>(_e2229) < 0.5f))) > 0.5f) {
                        let _e2255 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2260 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2265 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2268 = dot(vec3<f32>((_e367 - _e37), (_e368 - _e41), (_e369 - _e45)), vec3<f32>(_e2255, _e2260, _e2265));
                        let _e2273 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2278 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2283 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2288 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2292 = uniform_struct_0_1_.f6_.f3_;
                        let _e2296 = select(1f, 0f, (_e2268 < _e2278));
                        let _e2300 = select(1f, 0f, (_e2268 < _e2283));
                        let _e2304 = select(1f, 0f, (_e2268 < _e2288));
                        let _e2307 = u32(((_e2296 + _e2300) + _e2304));
                        let _e2310 = mix(mix(mix(_e2278, _e2283, _e2296), _e2288, _e2300), _e2292, _e2304);
                        let _e2320 = uniform_struct_0_1_.f6_.f0_[_e2307].f0_.x;
                        let _e2327 = uniform_struct_0_1_.f6_.f0_[_e2307].f1_.x;
                        let _e2334 = uniform_struct_0_1_.f6_.f0_[_e2307].f2_.x;
                        let _e2341 = uniform_struct_0_1_.f6_.f0_[_e2307].f3_.x;
                        let _e2354 = uniform_struct_0_1_.f6_.f0_[_e2307].f0_.y;
                        let _e2361 = uniform_struct_0_1_.f6_.f0_[_e2307].f1_.y;
                        let _e2368 = uniform_struct_0_1_.f6_.f0_[_e2307].f2_.y;
                        let _e2375 = uniform_struct_0_1_.f6_.f0_[_e2307].f3_.y;
                        let _e2388 = uniform_struct_0_1_.f6_.f0_[_e2307].f0_.z;
                        let _e2395 = uniform_struct_0_1_.f6_.f0_[_e2307].f1_.z;
                        let _e2402 = uniform_struct_0_1_.f6_.f0_[_e2307].f2_.z;
                        let _e2409 = uniform_struct_0_1_.f6_.f0_[_e2307].f3_.z;
                        let _e2422 = uniform_struct_0_1_.f6_.f0_[_e2307].f0_.w;
                        let _e2429 = uniform_struct_0_1_.f6_.f0_[_e2307].f1_.w;
                        let _e2436 = uniform_struct_0_1_.f6_.f0_[_e2307].f2_.w;
                        let _e2443 = uniform_struct_0_1_.f6_.f0_[_e2307].f3_.w;
                        let _e2449 = (_e2443 + (((_e367 * _e2422) + (_e368 * _e2429)) + (_e369 * _e2436)));
                        let _e2466 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2341 + (((_e367 * _e2320) + (_e368 * _e2327)) + (_e369 * _e2334))) / _e2449) * 0.5f) + 0.5f), (0.5f - (((_e2375 + (((_e367 * _e2354) + (_e368 * _e2361)) + (_e369 * _e2368))) / _e2449) * 0.5f))), _e2307, (((_e2409 + (((_e367 * _e2388) + (_e368 * _e2395)) + (_e369 * _e2402))) / _e2449) + -0.001f));
                        if (_e2307 < 3u) {
                            let _e2471 = ((_e2310 - mix(mix(mix(_e2273, _e2278, _e2296), _e2283, _e2300), _e2288, _e2304)) * 0.08f);
                            let _e2477 = ((_e2310 - _e2268) / select(_e2471, 0.000001f, (_e2471 < 0.000001f)));
                            let _e2481 = select(_e2477, 0f, (_e2477 < 0f));
                            let _e2487 = (_e2307 + 1u);
                            let _e2494 = uniform_struct_0_1_.f6_.f0_[_e2487].f0_.x;
                            let _e2501 = uniform_struct_0_1_.f6_.f0_[_e2487].f1_.x;
                            let _e2508 = uniform_struct_0_1_.f6_.f0_[_e2487].f2_.x;
                            let _e2515 = uniform_struct_0_1_.f6_.f0_[_e2487].f3_.x;
                            let _e2528 = uniform_struct_0_1_.f6_.f0_[_e2487].f0_.y;
                            let _e2535 = uniform_struct_0_1_.f6_.f0_[_e2487].f1_.y;
                            let _e2542 = uniform_struct_0_1_.f6_.f0_[_e2487].f2_.y;
                            let _e2549 = uniform_struct_0_1_.f6_.f0_[_e2487].f3_.y;
                            let _e2562 = uniform_struct_0_1_.f6_.f0_[_e2487].f0_.z;
                            let _e2569 = uniform_struct_0_1_.f6_.f0_[_e2487].f1_.z;
                            let _e2576 = uniform_struct_0_1_.f6_.f0_[_e2487].f2_.z;
                            let _e2583 = uniform_struct_0_1_.f6_.f0_[_e2487].f3_.z;
                            let _e2596 = uniform_struct_0_1_.f6_.f0_[_e2487].f0_.w;
                            let _e2603 = uniform_struct_0_1_.f6_.f0_[_e2487].f1_.w;
                            let _e2610 = uniform_struct_0_1_.f6_.f0_[_e2487].f2_.w;
                            let _e2617 = uniform_struct_0_1_.f6_.f0_[_e2487].f3_.w;
                            let _e2623 = (_e2617 + (((_e367 * _e2596) + (_e368 * _e2603)) + (_e369 * _e2610)));
                            let _e2640 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2515 + (((_e367 * _e2494) + (_e368 * _e2501)) + (_e369 * _e2508))) / _e2623) * 0.5f) + 0.5f), (0.5f - (((_e2549 + (((_e367 * _e2528) + (_e368 * _e2535)) + (_e369 * _e2542))) / _e2623) * 0.5f))), _e2487, (((_e2583 + (((_e367 * _e2562) + (_e368 * _e2569)) + (_e369 * _e2576))) / _e2623) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2640, _e2466, select(_e2481, 1f, (_e2481 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2466;
                        }
                    } else {
                        if (bitcast<f32>(_e2233) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                        } else {
                            if ((_e2226 < 1.5f) & (_e2238 > 0.5f)) {
                                let _e2654 = storage_0_20_[_e1275];
                                let _e2657 = storage_0_20_[_e1280];
                                let _e2660 = storage_0_20_[_e1285];
                                let _e2662 = (_e367 - bitcast<f32>(_e2654));
                                let _e2664 = (_e368 - bitcast<f32>(_e2657));
                                let _e2666 = (_e369 - bitcast<f32>(_e2660));
                                let _e2667 = abs(_e2662);
                                let _e2668 = abs(_e2664);
                                let _e2670 = select(_e2667, _e2668, (_e2668 > _e2667));
                                let _e2671 = abs(_e2666);
                                let _e2676 = storage_0_20_[_e1303];
                                let _e2682 = select(bitcast<f32>(_e2676), 1f, (bitcast<f32>(_e2676) < 1f));
                                let _e2684 = (_e2682 + -0.1f);
                                let _e2692 = (((_e2682 / _e2684) - ((_e2682 * 0.1f) / (select(_e2670, _e2671, (_e2671 > _e2670)) * _e2684))) + -0.001f);
                                let _e2697 = storage_0_20_[(_e1269 | 3u)];
                                let _e2698 = bitcast<f32>(_e2697);
                                if (_e2698 > 0f) {
                                    let _e2701 = abs(_e2662);
                                    let _e2702 = abs(_e2664);
                                    let _e2703 = abs(_e2666);
                                    let _e2705 = select(_e2702, _e2703, (_e2703 > _e2702));
                                    let _e2707 = select(_e2701, _e2705, (_e2705 > _e2701));
                                    let _e2708 = -(_e2666);
                                    let _e2709 = -(_e2664);
                                    if ((_e2701 >= _e2702) & (_e2701 >= _e2703)) {
                                        if (_e2662 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2709;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2666;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2709;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2708;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e2702 >= _e2703)) {
                                            if (_e2666 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2709;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2662);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2709;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2662;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e2664 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2708;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2662;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2666;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2662;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e2747 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2749 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2751 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2766 = storage_0_20_[(_e1269 | 1u)];
                                    let _e2772 = storage_0_20_[(_e1269 | 2u)];
                                    let _e2783 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2751 + (((_e2749 / _e2707) * 0.5f) + 0.5f)) * _e2698) + bitcast<f32>(_e2766)), (((((_e2747 / _e2707) * 0.5f) + 0.5f) * _e2698) + bitcast<f32>(_e2772))), 0u, _e2692);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2783;
                                } else {
                                    let _e2787 = storage_0_20_[_e1853];
                                    let _e2793 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2662, _e2664, _e2666), u32(bitcast<f32>(_e2787)), _e2692);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2793;
                                }
                            } else {
                                let _e2799 = storage_0_20_[(_e1269 + 20u)];
                                let _e2805 = storage_0_20_[(_e1269 + 24u)];
                                let _e2811 = storage_0_20_[(_e1269 + 28u)];
                                let _e2817 = storage_0_20_[(_e1269 + 32u)];
                                let _e2829 = storage_0_20_[(_e1269 + 21u)];
                                let _e2835 = storage_0_20_[(_e1269 + 25u)];
                                let _e2841 = storage_0_20_[(_e1269 + 29u)];
                                let _e2847 = storage_0_20_[(_e1269 + 33u)];
                                let _e2859 = storage_0_20_[(_e1269 + 22u)];
                                let _e2865 = storage_0_20_[(_e1269 + 26u)];
                                let _e2871 = storage_0_20_[(_e1269 + 30u)];
                                let _e2877 = storage_0_20_[(_e1269 + 34u)];
                                let _e2889 = storage_0_20_[(_e1269 + 23u)];
                                let _e2895 = storage_0_20_[(_e1269 + 27u)];
                                let _e2901 = storage_0_20_[(_e1269 + 31u)];
                                let _e2907 = storage_0_20_[(_e1269 + 35u)];
                                let _e2914 = ((((_e367 * bitcast<f32>(_e2889)) + (_e368 * bitcast<f32>(_e2895))) + (_e369 * bitcast<f32>(_e2901))) + bitcast<f32>(_e2907));
                                let _e2919 = (((((((_e367 * bitcast<f32>(_e2799)) + (_e368 * bitcast<f32>(_e2805))) + (_e369 * bitcast<f32>(_e2811))) + bitcast<f32>(_e2817)) / _e2914) * 0.5f) + 0.5f);
                                let _e2924 = (0.5f - ((((((_e367 * bitcast<f32>(_e2829)) + (_e368 * bitcast<f32>(_e2835))) + (_e369 * bitcast<f32>(_e2841))) + bitcast<f32>(_e2847)) / _e2914) * 0.5f));
                                let _e2929 = storage_0_20_[(_e1269 | 3u)];
                                let _e2930 = bitcast<f32>(_e2929);
                                let _e2933 = storage_0_20_[_e1853];
                                if (_e2930 > 0f) {
                                    let _e2942 = storage_0_20_[(_e1269 | 1u)];
                                    let _e2948 = storage_0_20_[(_e1269 | 2u)];
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((_e2924 * _e2930) + bitcast<f32>(_e2948));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((_e2919 * _e2930) + bitcast<f32>(_e2942));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2933));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e2924;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e2919;
                                }
                                let _e2962 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2964 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2966 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e2973 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2966, _e2964), _e2962, ((((((_e367 * bitcast<f32>(_e2859)) + (_e368 * bitcast<f32>(_e2865))) + (_e369 * bitcast<f32>(_e2871))) + bitcast<f32>(_e2877)) / _e2914) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e2973;
                            }
                        }
                    }
                    let _e2976 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e2976, _e1238, (_e1238 < _e2976));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1238;
                }
                let _e2982 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e2982;
                let _e2986 = storage_0_20_[_e1275];
                let _e2989 = storage_0_20_[_e1280];
                let _e2992 = storage_0_20_[_e1285];
                let _e2994 = (bitcast<f32>(_e2986) - _e367);
                let _e2996 = (bitcast<f32>(_e2989) - _e368);
                let _e2998 = (bitcast<f32>(_e2992) - _e369);
                let _e3001 = storage_0_20_[_e1269];
                let _e3007 = select(1f, 0f, (bitcast<f32>(_e3001) < 0.5f));
                let _e3010 = storage_0_20_[_e1359];
                let _e3013 = storage_0_20_[_e1364];
                let _e3016 = storage_0_20_[_e1369];
                let _e3017 = bitcast<f32>(_e3010);
                let _e3018 = bitcast<f32>(_e3013);
                let _e3019 = bitcast<f32>(_e3016);
                let _e3023 = (1f / length(vec3<f32>(_e3017, _e3018, _e3019)));
                let _e3030 = (1f / length(vec3<f32>(_e2994, _e2996, _e2998)));
                let _e3034 = mix((_e3023 * _e3017), (_e2994 * _e3030), _e3007);
                let _e3035 = mix((_e3023 * _e3018), (_e2996 * _e3030), _e3007);
                let _e3036 = mix((_e3023 * _e3019), (_e2998 * _e3030), _e3007);
                let _e3040 = (1f / length(vec3<f32>(_e3034, _e3035, _e3036)));
                let _e3041 = (_e3034 * _e3040);
                let _e3042 = (_e3035 * _e3040);
                let _e3043 = (_e3036 * _e3040);
                let _e3048 = ((_e377 + _e3041) + 0f);
                let _e3050 = ((_e378 + _e3042) + 0f);
                let _e3052 = ((_e379 + _e3043) + 0.000001f);
                let _e3056 = (1f / length(vec3<f32>(_e3048, _e3050, _e3052)));
                let _e3057 = (_e3056 * _e3048);
                let _e3058 = (_e3056 * _e3050);
                let _e3059 = (_e3056 * _e3052);
                let _e3062 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e3041, _e3042, _e3043));
                let _e3066 = select(_e3062, 0.000001f, (_e3062 < 0.000001f));
                if (_e3066 > 0.000001f) {
                    let _e3071 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e3057, _e3058, _e3059));
                    let _e3075 = select(_e3071, 0.000001f, (_e3071 < 0.000001f));
                    let _e3078 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e3057, _e3058, _e3059));
                    let _e3082 = select(_e3078, 0.000001f, (_e3078 < 0.000001f));
                    let _e3083 = mix(_e1092, _e956, _e942);
                    let _e3084 = mix(_e1092, _e957, _e942);
                    let _e3085 = mix(_e1092, _e958, _e942);
                    let _e3089 = pow(abs(0.85714287f), 5f);
                    let _e3093 = select(_e3089, -(_e3089), (0.85714287f < 0f));
                    let _e3095 = (1f - _e3083);
                    let _e3097 = (_e3083 + (_e3095 * _e3093));
                    let _e3099 = (1f - _e3084);
                    let _e3101 = (_e3084 + (_e3099 * _e3093));
                    let _e3103 = (1f - _e3085);
                    let _e3105 = (_e3085 + (_e3103 * _e3093));
                    let _e3110 = (1f - _e3082);
                    let _e3121 = ((_e3082 * pow(abs(_e3110), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3124 = pow(abs(_e3110), 5f);
                    let _e3128 = select(_e3124, -(_e3124), (_e3110 < 0f));
                    let _e3150 = mix(_e1092, _e956, _e942);
                    let _e3151 = mix(_e1092, _e957, _e942);
                    let _e3152 = mix(_e1092, _e958, _e942);
                    let _e3156 = pow(abs(0.85714287f), 5f);
                    let _e3160 = select(_e3156, -(_e3156), (0.85714287f < 0f));
                    let _e3162 = (1f - _e3150);
                    let _e3164 = (_e3150 + (_e3162 * _e3160));
                    let _e3166 = (1f - _e3151);
                    let _e3168 = (_e3151 + (_e3166 * _e3160));
                    let _e3170 = (1f - _e3152);
                    let _e3172 = (_e3152 + (_e3170 * _e3160));
                    let _e3186 = ((_e3082 * pow(abs(_e3110), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3189 = pow(abs(_e3110), 5f);
                    let _e3193 = select(_e3189, -(_e3189), (_e3110 < 0f));
                    let _e3216 = (_e1096 * sqrt(_e1103));
                    let _e3219 = (_e1098 * (_e1096 * sqrt(_e1103)));
                    let _e3222 = dot(vec3<f32>(_e3057, _e3058, _e3059), vec3<f32>(_e741, _e742, _e743));
                    let _e3225 = dot(vec3<f32>(_e3057, _e3058, _e3059), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3227 = (_e3216 * _e3216);
                    let _e3230 = (_e3219 * _e3219);
                    let _e3233 = (_e3075 * _e3075);
                    let _e3234 = (_e3233 + (((_e3222 * _e3222) / _e3227) + ((_e3225 * _e3225) / _e3230)));
                    let _e3241 = (1f / (_e3234 * (((_e3216 * 3.1415927f) * _e3219) * _e3234)));
                    let _e3244 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                    let _e3247 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3250 = dot(vec3<f32>(_e3041, _e3042, _e3043), vec3<f32>(_e741, _e742, _e743));
                    let _e3253 = dot(vec3<f32>(_e3041, _e3042, _e3043), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3259 = (_e3066 * _e3066);
                    let _e3279 = (0.5f / max(((_e386 * sqrt(max((_e3259 + ((_e3227 * (_e3250 * _e3250)) + (_e3230 * (_e3253 * _e3253)))), 0.000001f))) + (_e3066 * sqrt(max((_e872 + ((_e3227 * (_e3244 * _e3244)) + (_e3230 * (_e3247 * _e3247)))), 0.000001f)))), 0.000001f));
                    let _e3298 = (1f / length(vec3<f32>(_e1109, _e1110, _e1111)));
                    let _e3305 = (_e3041 - (_e228 * _e3066));
                    let _e3306 = (_e3042 - (_e229 * _e3066));
                    let _e3307 = (_e3043 - (_e230 * _e3066));
                    let _e3311 = (1f / length(vec3<f32>(_e3305, _e3306, _e3307)));
                    let _e3317 = dot(vec3<f32>((_e1109 * _e3298), (_e1110 * _e3298), (_e1111 * _e3298)), vec3<f32>((_e3305 * _e3311), (_e3306 * _e3311), (_e3307 * _e3311)));
                    let _e3322 = acos(max(_e386, 0f));
                    let _e3325 = acos(max(_e3066, 0f));
                    let _e3349 = (max((1f - dot(vec3<f32>((max(((_e3083 + (_e3095 * _e3128)) - ((_e3097 - (_e3097 * _e1093)) * _e3121)), 0f) * _e944), (max(((_e3084 + (_e3099 * _e3128)) - ((_e3101 - (_e3101 * _e1094)) * _e3121)), 0f) * _e944), (max(((_e3085 + (_e3103 * _e3128)) - ((_e3105 - (_e3105 * _e1095)) * _e3121)), 0f) * _e944)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1120 * 0.5f) / (_e1120 + 0.57f))) + (tan(min(_e3322, _e3325)) * ((((_e1120 * 0.45f) / (_e1120 + 0.09f)) * select(0f, _e3317, (_e3317 > 0f))) * sin(max(_e3322, _e3325))))) * 0.31830987f));
                    let _e3362 = (_e1039 * ((_e929 * ((((max(((_e3150 + (_e3162 * _e3193)) - ((_e3164 - (_e3164 * _e1093)) * _e3186)), 0f) * _e944) * _e3241) * _e3279) * _e943)) + (_e929 * (((_e1114 * _e953) * _e3349) * _e943))));
                    let _e3363 = (_e1041 * ((_e934 * ((((max(((_e3151 + (_e3166 * _e3193)) - ((_e3168 - (_e3168 * _e1094)) * _e3186)), 0f) * _e944) * _e3241) * _e3279) * _e943)) + (_e934 * (((_e1114 * _e954) * _e3349) * _e943))));
                    let _e3364 = (_e1043 * ((_e939 * ((((max(((_e3152 + (_e3170 * _e3193)) - ((_e3172 - (_e3172 * _e1095)) * _e3186)), 0f) * _e944) * _e3241) * _e3279) * _e943)) + (_e939 * (((_e1114 * _e955) * _e3349) * _e943))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1252;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1250;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1248;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1246;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1244;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1242;
                    } else {
                        let _e3371 = mix(_e1092, _e956, _e942);
                        let _e3372 = mix(_e1092, _e957, _e942);
                        let _e3373 = mix(_e1092, _e958, _e942);
                        let _e3377 = pow(abs(0.85714287f), 5f);
                        let _e3381 = select(_e3377, -(_e3377), (0.85714287f < 0f));
                        let _e3383 = (1f - _e3371);
                        let _e3385 = (_e3371 + (_e3383 * _e3381));
                        let _e3387 = (1f - _e3372);
                        let _e3389 = (_e3372 + (_e3387 * _e3381));
                        let _e3391 = (1f - _e3373);
                        let _e3393 = (_e3373 + (_e3391 * _e3381));
                        let _e3407 = ((_e3082 * pow(abs(_e3110), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e3410 = pow(abs(_e3110), 5f);
                        let _e3414 = select(_e3410, -(_e3410), (_e3110 < 0f));
                        let _e3437 = (_e1096 * sqrt(_e1103));
                        let _e3440 = (_e1098 * (_e1096 * sqrt(_e1103)));
                        let _e3443 = dot(vec3<f32>(_e3057, _e3058, _e3059), vec3<f32>(_e741, _e742, _e743));
                        let _e3446 = dot(vec3<f32>(_e3057, _e3058, _e3059), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3448 = (_e3437 * _e3437);
                        let _e3451 = (_e3440 * _e3440);
                        let _e3454 = (_e3233 + (((_e3443 * _e3443) / _e3448) + ((_e3446 * _e3446) / _e3451)));
                        let _e3461 = (1f / (_e3454 * (((_e3437 * 3.1415927f) * _e3440) * _e3454)));
                        let _e3464 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3467 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3470 = dot(vec3<f32>(_e3041, _e3042, _e3043), vec3<f32>(_e741, _e742, _e743));
                        let _e3473 = dot(vec3<f32>(_e3041, _e3042, _e3043), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3498 = (0.5f / max(((_e386 * sqrt(max((_e3259 + ((_e3448 * (_e3470 * _e3470)) + (_e3451 * (_e3473 * _e3473)))), 0.000001f))) + (_e3066 * sqrt(max((_e872 + ((_e3448 * (_e3464 * _e3464)) + (_e3451 * (_e3467 * _e3467)))), 0.000001f)))), 0.000001f));
                        let _e3514 = (_e1039 * (_e929 * ((((max(((_e3371 + (_e3383 * _e3414)) - ((_e3385 - (_e3385 * _e1093)) * _e3407)), 0f) * _e944) * _e3461) * _e3498) * _e943)));
                        let _e3515 = (_e1041 * (_e934 * ((((max(((_e3372 + (_e3387 * _e3414)) - ((_e3389 - (_e3389 * _e1094)) * _e3407)), 0f) * _e944) * _e3461) * _e3498) * _e943)));
                        let _e3516 = (_e1043 * (_e939 * ((((max(((_e3373 + (_e3391 * _e3414)) - ((_e3393 - (_e3393 * _e1095)) * _e3407)), 0f) * _e944) * _e3461) * _e3498) * _e943)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1252 + (_e2218 * (_e3066 * _e3514)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1250 + (_e2220 * (_e3066 * _e3515)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1248 + (_e2222 * (_e3066 * _e3516)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1246 + (_e2218 * (_e3066 * (_e3362 - _e3514))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1244 + (_e2220 * (_e3066 * (_e3363 - _e3515))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1242 + (_e2222 * (_e3066 * (_e3364 - _e3516))));
                    }
                    let _e3545 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3547 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3549 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e3551 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3553 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3555 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e964 {
                        let _e3558 = pow(abs(_e3110), 5f);
                        let _e3566 = (_e1140 * sqrt(_e1147));
                        let _e3569 = (_e1142 * (_e1140 * sqrt(_e1147)));
                        let _e3572 = dot(vec3<f32>(_e3057, _e3058, _e3059), vec3<f32>(_e741, _e742, _e743));
                        let _e3575 = dot(vec3<f32>(_e3057, _e3058, _e3059), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3577 = (_e3566 * _e3566);
                        let _e3580 = (_e3569 * _e3569);
                        let _e3583 = (_e3233 + (((_e3572 * _e3572) / _e3577) + ((_e3575 * _e3575) / _e3580)));
                        let _e3593 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3596 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3599 = dot(vec3<f32>(_e3041, _e3042, _e3043), vec3<f32>(_e741, _e742, _e743));
                        let _e3602 = dot(vec3<f32>(_e3041, _e3042, _e3043), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3629 = ((_e1137 + ((1f - _e1137) * select(_e3558, -(_e3558), (_e3110 < 0f)))) * ((1f / (_e3583 * (((_e3566 * 3.1415927f) * _e3569) * _e3583))) * (0.5f / max(((_e386 * sqrt(max((_e3259 + ((_e3577 * (_e3599 * _e3599)) + (_e3580 * (_e3602 * _e3602)))), 0.000001f))) + (_e3066 * sqrt(max((_e872 + ((_e3577 * (_e3593 * _e3593)) + (_e3580 * (_e3596 * _e3596)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3629 * bitcast<f32>(_e643)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3629 * bitcast<f32>(_e648)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3629 * bitcast<f32>(_e653)) * _e940);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3646 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3648 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3650 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1151 <= 0f)) {
                        let _e3653 = (((_e1156 + -1f) * _e3233) + 1f);
                        let _e3674 = ((_e3082 * ((1f / ((_e1156 * (((1f / _e386) + (1f / _e3066)) + -2f)) + 1f)) * (_e1156 / ((_e3653 * _e3653) * 3.1415927f)))) / max(((_e386 * 4f) * _e3066), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3674 * bitcast<f32>(_e608)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3674 * bitcast<f32>(_e613)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3674 * bitcast<f32>(_e618)) * _e1151);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3691 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3693 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3695 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1166 <= 0f)) {
                        let _e3697 = (_e1096 * sqrt(_e1103));
                        if !((_e1167 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e518), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e523), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e528), 0.000001f))) / _e1167);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e3717 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e3719 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e3721 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e3724 = pow(abs(_e1188), 5f);
                        let _e3733 = (_e3697 * _e3697);
                        let _e3738 = ((_e3233 * (_e3733 + -1f)) + 1f);
                        let _e3744 = (1f - _e3733);
                        let _e3763 = ((1f - (_e1092 + ((1f - _e1092) * select(_e3724, -(_e3724), (_e1188 < 0f))))) * ((_e3733 / (_e3738 * (_e3738 * 3.1415927f))) * (0.5f / max(((_e386 * sqrt(max((_e3733 + (_e3259 * _e3744)), 0.000001f))) + (_e3066 * sqrt(max((_e3733 + (_e872 * _e3744)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1167 * -(_e3717))) * _e3763) * bitcast<f32>(_e518)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1167 * -(_e3719))) * _e3763) * bitcast<f32>(_e523)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1167 * -(_e3721))) * _e3763) * bitcast<f32>(_e528)) * _e1166);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3792 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3794 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3796 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e945 <= 0f)) {
                        let _e3801 = length(vec3<f32>((_e1109 - _e3305), (_e1110 - _e3306), (_e1111 - _e3307)));
                        let _e3803 = sqrt(3f);
                        let _e3826 = -(_e3801);
                        let _e3834 = (max(((clamp(((_e386 * _e3066) + (((_e876 + max((1f - _e3259), 0f)) - (_e3801 * _e3801)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e568)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e563)), 0.000001f)) * _e3803) * _e3826)) * _e3834) * _e959) * _e945);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e588)), 0.000001f)) * _e3803) * _e3826)) * _e3834) * _e960) * _e945);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e593)), 0.000001f)) * _e3803) * _e3826)) * _e3834) * _e961) * _e945);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3854 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3856 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3858 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1258 + (_e2218 * (_e3066 * (((_e3362 + _e3646) + (_e3691 + _e3792)) + _e3854))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1256 + (_e2220 * (_e3066 * (((_e3363 + _e3648) + (_e3693 + _e3794)) + _e3856))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1254 + (_e2222 * (_e3066 * (((_e3364 + _e3650) + (_e3695 + _e3796)) + _e3858))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3545;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3547;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3549;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3551;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3553;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3555;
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
                let _e3899 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3899;
                let _e3902 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3902;
                let _e3905 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3905;
                let _e3908 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3908;
                let _e3911 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3911;
                let _e3914 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3914;
                let _e3917 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3917;
                let _e3920 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3920;
                let _e3923 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3923;
                let _e3926 = (_e1240 + 1u);
                if (_e3926 == _e1053) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3899;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3902;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3905;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3908;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3911;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3914;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3917;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3920;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3923;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2982;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e2982;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e3926;
                    diff_acc_u002e_sroa_u002e_9_ = _e3923;
                    diff_acc_u002e_sroa_u002e_6_ = _e3920;
                    diff_acc_u002e_sroa_u002e_0_ = _e3917;
                    spec_acc_u002e_sroa_u002e_9_ = _e3914;
                    spec_acc_u002e_sroa_u002e_6_ = _e3911;
                    spec_acc_u002e_sroa_u002e_0_ = _e3908;
                    lo_u002e_sroa_u002e_9_ = _e3905;
                    lo_u002e_sroa_u002e_6_ = _e3902;
                    lo_u002e_sroa_u002e_0_ = _e3899;
                    continue;
                }
            }
        }
        let _e3988 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3990 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3992 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e3994 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e3996 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e3998 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4000 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4002 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4004 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4006 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4016 = uniform_struct_0_1_.f0_.x;
        let _e4020 = uniform_struct_0_1_.f0_.y;
        let _e4024 = uniform_struct_0_1_.f0_.z;
        let _e4028 = (_e24.x * (mix(_e953, (_e953 * _e944), _e942) * _e4016));
        let _e4029 = (_e24.x * (mix(_e954, (_e954 * _e944), _e942) * _e4020));
        let _e4030 = (_e24.x * (mix(_e955, (_e955 * _e944), _e942) * _e4024));
        let _e4031 = bitcast<f32>(_e678);
        if !((_e4031 <= 0f)) {
            let _e4038 = (_e4031 * bitcast<f32>(_e683));
            let _e4039 = (_e4031 * bitcast<f32>(_e688));
            let _e4040 = (_e4031 * bitcast<f32>(_e693));
            let _e4042 = (1f - _e386);
            let _e4045 = pow(abs(_e4042), 5f);
            let _e4055 = ((1f - _e940) + ((1f - select(_e4045, -(_e4045), (_e4042 < 0f))) * _e940));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4038 + ((((_e4038 * bitcast<f32>(_e643)) * _e4055) - _e4038) * _e940));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4039 + ((((_e4039 * bitcast<f32>(_e648)) * _e4055) - _e4039) * _e940));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4040 + ((((_e4040 * bitcast<f32>(_e653)) * _e4055) - _e4040) * _e940));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4084 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4086 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4088 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4089 = bitcast<f32>(_e473);
        let _e4094 = ((_e4089 + -1f) / (_e4089 + 1f));
        let _e4095 = (_e4094 * _e4094);
        let _e4103 = (dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e377, _e378, _e379)) * 2f);
        let _e4112 = uniform_struct_0_1_.f4_;
        let _e4117 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e228 * _e4103) - _e377), ((_e229 * _e4103) - _e378), ((_e230 * _e4103) - _e379)), (_e465 * _e4112));
        let _e4123 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e228, _e229, _e230));
        let _e4129 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e386, _e465));
        let _e4134 = uniform_struct_0_1_.f3_;
        let _e4136 = (1f - _e942);
        let _e4146 = (_e4117.x * ((mix(_e4095, _e956, _e942) * _e4129.x) + _e4129.y));
        let _e4147 = (_e4117.y * ((mix(_e4095, _e957, _e942) * _e4129.x) + _e4129.y));
        let _e4148 = (_e4117.z * ((mix(_e4095, _e958, _e942) * _e4129.x) + _e4129.y));
        let _e4152 = max((1f - _e4129.y), 0f);
        let _e4165 = (_e24.x * (_e4134 * (_e4146 + (((_e4136 * _e953) * _e4123.x) * _e4152))));
        let _e4166 = (_e24.x * (_e4134 * (_e4147 + (((_e4136 * _e954) * _e4123.y) * _e4152))));
        let _e4167 = (_e24.x * (_e4134 * (_e4148 + (((_e4136 * _e955) * _e4123.z) * _e4152))));
        let _e4168 = (_e4134 * _e4146);
        let _e4169 = (_e4134 * _e4147);
        let _e4170 = (_e4134 * _e4148);
        let _e4183 = !((bitcast<f32>(_e708) >= 0.5f));
        let _e4184 = select(_e4084, (((_e3988 + _e4028) + _e4084) + _e4165), _e4183);
        let _e4185 = select(_e4086, (((_e3990 + _e4029) + _e4086) + _e4166), _e4183);
        let _e4186 = select(_e4088, (((_e3992 + _e4030) + _e4088) + _e4167), _e4183);
        let _e4190 = ((_e4184 <= _e4184) && (0f <= 0f));
        if _e4190 {
            if (abs(_e4184) < 100000000000000000000f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e4184;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4200 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4204 = ((_e4185 <= _e4185) && (0f <= 0f));
        if _e4204 {
            if (abs(_e4185) < 100000000000000000000f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e4185;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4214 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4218 = ((_e4186 <= _e4186) && (0f <= 0f));
        if _e4218 {
            if (abs(_e4186) < 100000000000000000000f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e4186;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4228 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4190 {
            if !((abs(_e4184) < 100000000000000000000f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4249 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4204 {
            if !((abs(_e4185) < 100000000000000000000f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4261 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4218 {
            if !((abs(_e4186) < 100000000000000000000f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4273 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4275 = select(_e4273, _e4261, (_e4261 > _e4273));
        let _e4277 = select(_e4275, _e4249, (_e4249 > _e4275));
        let _e4288 = select(0f, 1f, (dot(vec3<f32>(_e4200, _e4214, _e4228), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4322 = (select(0f, 1f, (_e51 == 4u)) * _e465);
        let _e4326 = (select(0f, 1f, (_e51 == 5u)) * _e942);
        let _e4330 = (select(0f, 1f, (_e51 == 6u)) * _e4006);
        let _e4337 = ((_e4330 + (_e4326 + (_e4322 + ((_e88 * ((_e4000 + _e4028) + (_e4165 - _e4168))) + ((_e83 * _e4168) + ((_e78 * _e3994) + (_e73 * _e4200))))))) + (_e108 * mix(mix(_e4200, 1f, _e4288), 1f, _e4277)));
        let _e4338 = ((_e4330 + (_e4326 + (_e4322 + ((_e88 * ((_e4002 + _e4029) + (_e4166 - _e4169))) + ((_e83 * _e4169) + ((_e78 * _e3996) + (_e73 * _e4214))))))) + (_e108 * mix(mix(_e4214, 0f, _e4288), 0f, _e4277)));
        let _e4339 = ((_e4330 + (_e4326 + (_e4322 + ((_e88 * ((_e4004 + _e4030) + (_e4167 - _e4170))) + ((_e83 * _e4170) + ((_e78 * _e3998) + (_e73 * _e4228))))))) + (_e108 * mix(mix(_e4228, 0f, _e4288), 1f, _e4277)));
        let _e4347 = (((_e4337 * 0.2126f) + (_e4338 * 0.7152f)) + (_e4339 * 0.0722f));
        let _e4354 = (_e235 / (select(_e4347, 0f, (_e4347 < 0f)) + 1f));
        let _e4358 = (_e164 + (_e4337 * _e4354));
        out_u002e_3_ = _e4358;
        let _e4360 = (_e166 + (_e4338 * _e4354));
        out_u002e_6_ = _e4360;
        let _e4362 = (_e168 + (_e4339 * _e4354));
        out_u002e_9_ = _e4362;
        let _e4365 = (_e146 + (_e235 * _e709));
        out_u002e_183_ = _e4365;
        let _e4367 = (_e148 + _e4354);
        out_u002e_184_ = _e4367;
        let _e4373 = select(0f, 1f, (_e162 == 0u));
        let _e4374 = mix(_e170, _e4337, _e4373);
        out_u002e_0_ = _e4374;
        let _e4376 = mix(_e172, _e4338, _e4373);
        out_u002e_0_1 = _e4376;
        let _e4378 = mix(_e174, _e4339, _e4373);
        out_u002e_0_2 = _e4378;
        let _e4382 = (_e150 + (_e4373 * (_e709 - _e150)));
        out_u002e_0_3 = _e4382;
        let _e4385 = (_e162 + 1u);
        if (_e4385 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e4365;
            weight_u002e_sroa_u002e_0_ = _e4367;
            single_alpha_u002e_sroa_u002e_0_ = _e4382;
            covered_count_u002e_sroa_u002e_0_ = _e277;
            have_ref_u002e_sroa_u002e_0_ = select(_e154, _e235, (_e235 > _e154));
            disagree_acc_u002e_sroa_u002e_0_ = _e267;
            ref_depth_u002e_sroa_u002e_0_ = (_e158 + (_e242 * _e241));
            ref_id_u002e_sroa_u002e_0_ = select(_e160, _e190.x, _e238);
            s_u002e_sroa_u002e_0_ = _e4385;
            acc_u002e_sroa_u002e_0_ = _e4358;
            acc_u002e_sroa_u002e_4_ = _e4360;
            acc_u002e_sroa_u002e_7_ = _e4362;
            single_u002e_sroa_u002e_0_ = _e4374;
            single_u002e_sroa_u002e_4_ = _e4376;
            single_u002e_sroa_u002e_7_ = _e4378;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e176, _e228, _e241);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e178, _e229, _e241);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e180, _e230, _e241);
            continue;
        }
    }
    let _e4407 = out_u002e_16_;
    let _e4409 = out_u002e_15_;
    let _e4411 = out_u002e_184_;
    let _e4413 = out_u002e_3_;
    let _e4415 = out_u002e_6_;
    let _e4417 = out_u002e_9_;
    let _e4419 = out_u002e_0_;
    let _e4421 = out_u002e_0_1;
    let _e4423 = out_u002e_0_2;
    let _e4425 = out_u002e_183_;
    let _e4427 = out_u002e_0_3;
    let _e4432 = select(0f, 1f, (_e4407 == 0f));
    let _e4445 = select(0f, 1f, select(false, (select(1f, _e4409, (_e4409 < 1f)) == 0f), (_e4407 == 4f)));
    let _e4449 = (1f - select(_e4432, _e4445, (_e4445 > _e4432)));
    let _e4453 = select(_e4411, 0.000001f, (_e4411 < 0.000001f));
    let _e4455 = (1f / _e4453);
    fragment_out = vec4<f32>(mix(_e4419, (_e4413 * _e4455), _e4449), mix(_e4421, (_e4415 * _e4455), _e4449), mix(_e4423, (_e4417 * _e4455), _e4449), (_e4427 + (((_e4425 / _e4453) - _e4427) * _e4449)));
    let _e4469 = fragment_out;
    return _e4469;
}
