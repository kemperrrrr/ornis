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
    var out_u002e_192_: f32;
    var out_u002e_3_: f32;
    var out_u002e_6_: f32;
    var out_u002e_9_: f32;
    var out_u002e_0_: f32;
    var out_u002e_0_1: f32;
    var out_u002e_0_2: f32;
    var out_u002e_191_: f32;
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
                            let _e2027 = storage_0_20_[_e1853];
                            let _e2032 = (((bitcast<f32>(_e2027) - _e2005) * 0.25f) / _e2005);
                            let _e2034 = (1f - _e2032);
                            let _e2036 = select(_e1994, _e2032, (_e1994 < _e2032));
                            let _e2040 = select(_e1999, _e2032, (_e1999 < _e2032));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2040, _e2034, (_e2040 > _e2034)) * _e2005) + bitcast<f32>(_e2023));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2036, _e2034, (_e2036 > _e2034)) * _e2005) + bitcast<f32>(_e2017));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2008));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e1999;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e1994;
                        }
                        let _e2055 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2057 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2059 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2066 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2059, _e2057), _e2055, ((((((_e367 * bitcast<f32>(_e1934)) + (_e368 * bitcast<f32>(_e1940))) + (_e369 * bitcast<f32>(_e1946))) + bitcast<f32>(_e1952)) / _e1989) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1847 * _e2066);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1849 * _e2066);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1851 * _e2066);
                    }
                    let _e2074 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2076 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2078 = radiance_u002e_sroa_u002e_20_u002e_1_;
                    if (_e1431 > 0.5f) {
                        let _e2083 = storage_0_20_[_e1275];
                        let _e2086 = storage_0_20_[_e1280];
                        let _e2089 = storage_0_20_[_e1285];
                        let _e2091 = (_e367 - bitcast<f32>(_e2083));
                        let _e2093 = (_e368 - bitcast<f32>(_e2086));
                        let _e2095 = (_e369 - bitcast<f32>(_e2089));
                        let _e2096 = abs(_e2091);
                        let _e2097 = abs(_e2093);
                        let _e2099 = select(_e2096, _e2097, (_e2097 > _e2096));
                        let _e2100 = abs(_e2095);
                        let _e2105 = storage_0_20_[_e1303];
                        let _e2111 = select(bitcast<f32>(_e2105), 1f, (bitcast<f32>(_e2105) < 1f));
                        let _e2113 = (_e2111 + -0.1f);
                        let _e2121 = (((_e2111 / _e2113) - ((_e2111 * 0.1f) / (select(_e2099, _e2100, (_e2100 > _e2099)) * _e2113))) + -0.001f);
                        let _e2126 = storage_0_20_[(_e1269 | 3u)];
                        let _e2127 = bitcast<f32>(_e2126);
                        if (_e2127 > 0f) {
                            let _e2130 = abs(_e2091);
                            let _e2131 = abs(_e2093);
                            let _e2132 = abs(_e2095);
                            let _e2134 = select(_e2131, _e2132, (_e2132 > _e2131));
                            let _e2136 = select(_e2130, _e2134, (_e2134 > _e2130));
                            let _e2137 = -(_e2095);
                            let _e2138 = -(_e2093);
                            if ((_e2130 >= _e2131) & (_e2130 >= _e2132)) {
                                if (_e2091 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2138;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2095;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2138;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2137;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2131 >= _e2132)) {
                                    if (_e2095 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2138;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2091);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2138;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2091;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2093 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2137;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2091;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2095;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2091;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2176 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2178 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2180 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2185 = (((_e2178 / _e2136) * 0.5f) + 0.5f);
                            let _e2190 = (((_e2176 / _e2136) * 0.5f) + 0.5f);
                            let _e2195 = storage_0_20_[(_e1269 | 1u)];
                            let _e2201 = storage_0_20_[(_e1269 | 2u)];
                            let _e2205 = storage_0_20_[_e1853];
                            let _e2206 = bitcast<f32>(_e2205);
                            let _e2210 = (((_e2206 - _e2127) * 0.25f) / _e2127);
                            let _e2212 = (1f - _e2210);
                            let _e2214 = select(_e2185, _e2210, (_e2185 < _e2210));
                            let _e2218 = select(_e2190, _e2210, (_e2190 < _e2210));
                            let _e2231 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2180 * _e2206) + bitcast<f32>(_e2195)) + (select(_e2214, _e2212, (_e2214 > _e2212)) * _e2127)), ((select(_e2218, _e2212, (_e2218 > _e2212)) * _e2127) + bitcast<f32>(_e2201))), 0u, _e2121);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2231;
                        } else {
                            let _e2235 = storage_0_20_[_e1853];
                            let _e2241 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2091, _e2093, _e2095), u32(bitcast<f32>(_e2235)), _e2121);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2241;
                        }
                        let _e2244 = _0_u002e_sroa_u002e_0_u002e_0_;
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2074 * _e2244);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2076 * _e2244);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2078 * _e2244);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2074;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2076;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2078;
                    }
                }
                let _e2255 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2257 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2259 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e51 == 6u) {
                    let _e2262 = storage_0_20_[_e1269];
                    let _e2263 = bitcast<f32>(_e2262);
                    let _e2266 = storage_0_20_[_e1303];
                    let _e2270 = storage_0_20_[_e1853];
                    let _e2275 = select(1f, 0f, (_e2263 < 0.5f));
                    if (((1f - _e2275) * select(1f, 0f, (bitcast<f32>(_e2266) < 0.5f))) > 0.5f) {
                        let _e2292 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2297 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2302 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2305 = dot(vec3<f32>((_e367 - _e37), (_e368 - _e41), (_e369 - _e45)), vec3<f32>(_e2292, _e2297, _e2302));
                        let _e2310 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2315 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2320 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2325 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2329 = uniform_struct_0_1_.f6_.f3_;
                        let _e2333 = select(1f, 0f, (_e2305 < _e2315));
                        let _e2337 = select(1f, 0f, (_e2305 < _e2320));
                        let _e2341 = select(1f, 0f, (_e2305 < _e2325));
                        let _e2344 = u32(((_e2333 + _e2337) + _e2341));
                        let _e2347 = mix(mix(mix(_e2315, _e2320, _e2333), _e2325, _e2337), _e2329, _e2341);
                        let _e2357 = uniform_struct_0_1_.f6_.f0_[_e2344].f0_.x;
                        let _e2364 = uniform_struct_0_1_.f6_.f0_[_e2344].f1_.x;
                        let _e2371 = uniform_struct_0_1_.f6_.f0_[_e2344].f2_.x;
                        let _e2378 = uniform_struct_0_1_.f6_.f0_[_e2344].f3_.x;
                        let _e2391 = uniform_struct_0_1_.f6_.f0_[_e2344].f0_.y;
                        let _e2398 = uniform_struct_0_1_.f6_.f0_[_e2344].f1_.y;
                        let _e2405 = uniform_struct_0_1_.f6_.f0_[_e2344].f2_.y;
                        let _e2412 = uniform_struct_0_1_.f6_.f0_[_e2344].f3_.y;
                        let _e2425 = uniform_struct_0_1_.f6_.f0_[_e2344].f0_.z;
                        let _e2432 = uniform_struct_0_1_.f6_.f0_[_e2344].f1_.z;
                        let _e2439 = uniform_struct_0_1_.f6_.f0_[_e2344].f2_.z;
                        let _e2446 = uniform_struct_0_1_.f6_.f0_[_e2344].f3_.z;
                        let _e2459 = uniform_struct_0_1_.f6_.f0_[_e2344].f0_.w;
                        let _e2466 = uniform_struct_0_1_.f6_.f0_[_e2344].f1_.w;
                        let _e2473 = uniform_struct_0_1_.f6_.f0_[_e2344].f2_.w;
                        let _e2480 = uniform_struct_0_1_.f6_.f0_[_e2344].f3_.w;
                        let _e2486 = (_e2480 + (((_e367 * _e2459) + (_e368 * _e2466)) + (_e369 * _e2473)));
                        let _e2503 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2378 + (((_e367 * _e2357) + (_e368 * _e2364)) + (_e369 * _e2371))) / _e2486) * 0.5f) + 0.5f), (0.5f - (((_e2412 + (((_e367 * _e2391) + (_e368 * _e2398)) + (_e369 * _e2405))) / _e2486) * 0.5f))), _e2344, (((_e2446 + (((_e367 * _e2425) + (_e368 * _e2432)) + (_e369 * _e2439))) / _e2486) + -0.001f));
                        if (_e2344 < 3u) {
                            let _e2508 = ((_e2347 - mix(mix(mix(_e2310, _e2315, _e2333), _e2320, _e2337), _e2325, _e2341)) * 0.08f);
                            let _e2514 = ((_e2347 - _e2305) / select(_e2508, 0.000001f, (_e2508 < 0.000001f)));
                            let _e2518 = select(_e2514, 0f, (_e2514 < 0f));
                            let _e2524 = (_e2344 + 1u);
                            let _e2531 = uniform_struct_0_1_.f6_.f0_[_e2524].f0_.x;
                            let _e2538 = uniform_struct_0_1_.f6_.f0_[_e2524].f1_.x;
                            let _e2545 = uniform_struct_0_1_.f6_.f0_[_e2524].f2_.x;
                            let _e2552 = uniform_struct_0_1_.f6_.f0_[_e2524].f3_.x;
                            let _e2565 = uniform_struct_0_1_.f6_.f0_[_e2524].f0_.y;
                            let _e2572 = uniform_struct_0_1_.f6_.f0_[_e2524].f1_.y;
                            let _e2579 = uniform_struct_0_1_.f6_.f0_[_e2524].f2_.y;
                            let _e2586 = uniform_struct_0_1_.f6_.f0_[_e2524].f3_.y;
                            let _e2599 = uniform_struct_0_1_.f6_.f0_[_e2524].f0_.z;
                            let _e2606 = uniform_struct_0_1_.f6_.f0_[_e2524].f1_.z;
                            let _e2613 = uniform_struct_0_1_.f6_.f0_[_e2524].f2_.z;
                            let _e2620 = uniform_struct_0_1_.f6_.f0_[_e2524].f3_.z;
                            let _e2633 = uniform_struct_0_1_.f6_.f0_[_e2524].f0_.w;
                            let _e2640 = uniform_struct_0_1_.f6_.f0_[_e2524].f1_.w;
                            let _e2647 = uniform_struct_0_1_.f6_.f0_[_e2524].f2_.w;
                            let _e2654 = uniform_struct_0_1_.f6_.f0_[_e2524].f3_.w;
                            let _e2660 = (_e2654 + (((_e367 * _e2633) + (_e368 * _e2640)) + (_e369 * _e2647)));
                            let _e2677 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2552 + (((_e367 * _e2531) + (_e368 * _e2538)) + (_e369 * _e2545))) / _e2660) * 0.5f) + 0.5f), (0.5f - (((_e2586 + (((_e367 * _e2565) + (_e368 * _e2572)) + (_e369 * _e2579))) / _e2660) * 0.5f))), _e2524, (((_e2620 + (((_e367 * _e2599) + (_e368 * _e2606)) + (_e369 * _e2613))) / _e2660) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2677, _e2503, select(_e2518, 1f, (_e2518 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2503;
                        }
                    } else {
                        if (bitcast<f32>(_e2270) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                        } else {
                            if ((_e2263 < 1.5f) & (_e2275 > 0.5f)) {
                                let _e2691 = storage_0_20_[_e1275];
                                let _e2694 = storage_0_20_[_e1280];
                                let _e2697 = storage_0_20_[_e1285];
                                let _e2699 = (_e367 - bitcast<f32>(_e2691));
                                let _e2701 = (_e368 - bitcast<f32>(_e2694));
                                let _e2703 = (_e369 - bitcast<f32>(_e2697));
                                let _e2704 = abs(_e2699);
                                let _e2705 = abs(_e2701);
                                let _e2707 = select(_e2704, _e2705, (_e2705 > _e2704));
                                let _e2708 = abs(_e2703);
                                let _e2713 = storage_0_20_[_e1303];
                                let _e2719 = select(bitcast<f32>(_e2713), 1f, (bitcast<f32>(_e2713) < 1f));
                                let _e2721 = (_e2719 + -0.1f);
                                let _e2729 = (((_e2719 / _e2721) - ((_e2719 * 0.1f) / (select(_e2707, _e2708, (_e2708 > _e2707)) * _e2721))) + -0.001f);
                                let _e2734 = storage_0_20_[(_e1269 | 3u)];
                                let _e2735 = bitcast<f32>(_e2734);
                                if (_e2735 > 0f) {
                                    let _e2738 = abs(_e2699);
                                    let _e2739 = abs(_e2701);
                                    let _e2740 = abs(_e2703);
                                    let _e2742 = select(_e2739, _e2740, (_e2740 > _e2739));
                                    let _e2744 = select(_e2738, _e2742, (_e2742 > _e2738));
                                    let _e2745 = -(_e2703);
                                    let _e2746 = -(_e2701);
                                    if ((_e2738 >= _e2739) & (_e2738 >= _e2740)) {
                                        if (_e2699 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2746;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2703;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2746;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2745;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e2739 >= _e2740)) {
                                            if (_e2703 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2746;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2699);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2746;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2699;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e2701 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2745;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2699;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2703;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2699;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e2784 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2786 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2788 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2793 = (((_e2786 / _e2744) * 0.5f) + 0.5f);
                                    let _e2798 = (((_e2784 / _e2744) * 0.5f) + 0.5f);
                                    let _e2803 = storage_0_20_[(_e1269 | 1u)];
                                    let _e2809 = storage_0_20_[(_e1269 | 2u)];
                                    let _e2813 = storage_0_20_[_e1853];
                                    let _e2814 = bitcast<f32>(_e2813);
                                    let _e2818 = (((_e2814 - _e2735) * 0.25f) / _e2735);
                                    let _e2820 = (1f - _e2818);
                                    let _e2822 = select(_e2793, _e2818, (_e2793 < _e2818));
                                    let _e2826 = select(_e2798, _e2818, (_e2798 < _e2818));
                                    let _e2839 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2788 * _e2814) + bitcast<f32>(_e2803)) + (select(_e2822, _e2820, (_e2822 > _e2820)) * _e2735)), ((select(_e2826, _e2820, (_e2826 > _e2820)) * _e2735) + bitcast<f32>(_e2809))), 0u, _e2729);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2839;
                                } else {
                                    let _e2843 = storage_0_20_[_e1853];
                                    let _e2849 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2699, _e2701, _e2703), u32(bitcast<f32>(_e2843)), _e2729);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2849;
                                }
                            } else {
                                let _e2855 = storage_0_20_[(_e1269 + 20u)];
                                let _e2861 = storage_0_20_[(_e1269 + 24u)];
                                let _e2867 = storage_0_20_[(_e1269 + 28u)];
                                let _e2873 = storage_0_20_[(_e1269 + 32u)];
                                let _e2885 = storage_0_20_[(_e1269 + 21u)];
                                let _e2891 = storage_0_20_[(_e1269 + 25u)];
                                let _e2897 = storage_0_20_[(_e1269 + 29u)];
                                let _e2903 = storage_0_20_[(_e1269 + 33u)];
                                let _e2915 = storage_0_20_[(_e1269 + 22u)];
                                let _e2921 = storage_0_20_[(_e1269 + 26u)];
                                let _e2927 = storage_0_20_[(_e1269 + 30u)];
                                let _e2933 = storage_0_20_[(_e1269 + 34u)];
                                let _e2945 = storage_0_20_[(_e1269 + 23u)];
                                let _e2951 = storage_0_20_[(_e1269 + 27u)];
                                let _e2957 = storage_0_20_[(_e1269 + 31u)];
                                let _e2963 = storage_0_20_[(_e1269 + 35u)];
                                let _e2970 = ((((_e367 * bitcast<f32>(_e2945)) + (_e368 * bitcast<f32>(_e2951))) + (_e369 * bitcast<f32>(_e2957))) + bitcast<f32>(_e2963));
                                let _e2975 = (((((((_e367 * bitcast<f32>(_e2855)) + (_e368 * bitcast<f32>(_e2861))) + (_e369 * bitcast<f32>(_e2867))) + bitcast<f32>(_e2873)) / _e2970) * 0.5f) + 0.5f);
                                let _e2980 = (0.5f - ((((((_e367 * bitcast<f32>(_e2885)) + (_e368 * bitcast<f32>(_e2891))) + (_e369 * bitcast<f32>(_e2897))) + bitcast<f32>(_e2903)) / _e2970) * 0.5f));
                                let _e2985 = storage_0_20_[(_e1269 | 3u)];
                                let _e2986 = bitcast<f32>(_e2985);
                                let _e2989 = storage_0_20_[_e1853];
                                if (_e2986 > 0f) {
                                    let _e2998 = storage_0_20_[(_e1269 | 1u)];
                                    let _e3004 = storage_0_20_[(_e1269 | 2u)];
                                    let _e3008 = storage_0_20_[_e1853];
                                    let _e3013 = (((bitcast<f32>(_e3008) - _e2986) * 0.25f) / _e2986);
                                    let _e3015 = (1f - _e3013);
                                    let _e3017 = select(_e2975, _e3013, (_e2975 < _e3013));
                                    let _e3021 = select(_e2980, _e3013, (_e2980 < _e3013));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3021, _e3015, (_e3021 > _e3015)) * _e2986) + bitcast<f32>(_e3004));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3017, _e3015, (_e3017 > _e3015)) * _e2986) + bitcast<f32>(_e2998));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2989));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e2980;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e2975;
                                }
                                let _e3036 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3038 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3040 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3047 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3040, _e3038), _e3036, ((((((_e367 * bitcast<f32>(_e2915)) + (_e368 * bitcast<f32>(_e2921))) + (_e369 * bitcast<f32>(_e2927))) + bitcast<f32>(_e2933)) / _e2970) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e3047;
                            }
                        }
                    }
                    let _e3050 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3050, _e1238, (_e1238 < _e3050));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1238;
                }
                let _e3056 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3056;
                let _e3060 = storage_0_20_[_e1275];
                let _e3063 = storage_0_20_[_e1280];
                let _e3066 = storage_0_20_[_e1285];
                let _e3068 = (bitcast<f32>(_e3060) - _e367);
                let _e3070 = (bitcast<f32>(_e3063) - _e368);
                let _e3072 = (bitcast<f32>(_e3066) - _e369);
                let _e3075 = storage_0_20_[_e1269];
                let _e3081 = select(1f, 0f, (bitcast<f32>(_e3075) < 0.5f));
                let _e3084 = storage_0_20_[_e1359];
                let _e3087 = storage_0_20_[_e1364];
                let _e3090 = storage_0_20_[_e1369];
                let _e3091 = bitcast<f32>(_e3084);
                let _e3092 = bitcast<f32>(_e3087);
                let _e3093 = bitcast<f32>(_e3090);
                let _e3097 = (1f / length(vec3<f32>(_e3091, _e3092, _e3093)));
                let _e3104 = (1f / length(vec3<f32>(_e3068, _e3070, _e3072)));
                let _e3108 = mix((_e3097 * _e3091), (_e3068 * _e3104), _e3081);
                let _e3109 = mix((_e3097 * _e3092), (_e3070 * _e3104), _e3081);
                let _e3110 = mix((_e3097 * _e3093), (_e3072 * _e3104), _e3081);
                let _e3114 = (1f / length(vec3<f32>(_e3108, _e3109, _e3110)));
                let _e3115 = (_e3108 * _e3114);
                let _e3116 = (_e3109 * _e3114);
                let _e3117 = (_e3110 * _e3114);
                let _e3122 = ((_e377 + _e3115) + 0f);
                let _e3124 = ((_e378 + _e3116) + 0f);
                let _e3126 = ((_e379 + _e3117) + 0.000001f);
                let _e3130 = (1f / length(vec3<f32>(_e3122, _e3124, _e3126)));
                let _e3131 = (_e3130 * _e3122);
                let _e3132 = (_e3130 * _e3124);
                let _e3133 = (_e3130 * _e3126);
                let _e3136 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e3115, _e3116, _e3117));
                let _e3140 = select(_e3136, 0.000001f, (_e3136 < 0.000001f));
                if (_e3140 > 0.000001f) {
                    let _e3145 = dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e3131, _e3132, _e3133));
                    let _e3149 = select(_e3145, 0.000001f, (_e3145 < 0.000001f));
                    let _e3152 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e3131, _e3132, _e3133));
                    let _e3156 = select(_e3152, 0.000001f, (_e3152 < 0.000001f));
                    let _e3157 = mix(_e1092, _e956, _e942);
                    let _e3158 = mix(_e1092, _e957, _e942);
                    let _e3159 = mix(_e1092, _e958, _e942);
                    let _e3163 = pow(abs(0.85714287f), 5f);
                    let _e3167 = select(_e3163, -(_e3163), (0.85714287f < 0f));
                    let _e3169 = (1f - _e3157);
                    let _e3171 = (_e3157 + (_e3169 * _e3167));
                    let _e3173 = (1f - _e3158);
                    let _e3175 = (_e3158 + (_e3173 * _e3167));
                    let _e3177 = (1f - _e3159);
                    let _e3179 = (_e3159 + (_e3177 * _e3167));
                    let _e3184 = (1f - _e3156);
                    let _e3195 = ((_e3156 * pow(abs(_e3184), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3198 = pow(abs(_e3184), 5f);
                    let _e3202 = select(_e3198, -(_e3198), (_e3184 < 0f));
                    let _e3224 = mix(_e1092, _e956, _e942);
                    let _e3225 = mix(_e1092, _e957, _e942);
                    let _e3226 = mix(_e1092, _e958, _e942);
                    let _e3230 = pow(abs(0.85714287f), 5f);
                    let _e3234 = select(_e3230, -(_e3230), (0.85714287f < 0f));
                    let _e3236 = (1f - _e3224);
                    let _e3238 = (_e3224 + (_e3236 * _e3234));
                    let _e3240 = (1f - _e3225);
                    let _e3242 = (_e3225 + (_e3240 * _e3234));
                    let _e3244 = (1f - _e3226);
                    let _e3246 = (_e3226 + (_e3244 * _e3234));
                    let _e3260 = ((_e3156 * pow(abs(_e3184), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3263 = pow(abs(_e3184), 5f);
                    let _e3267 = select(_e3263, -(_e3263), (_e3184 < 0f));
                    let _e3290 = (_e1096 * sqrt(_e1103));
                    let _e3293 = (_e1098 * (_e1096 * sqrt(_e1103)));
                    let _e3296 = dot(vec3<f32>(_e3131, _e3132, _e3133), vec3<f32>(_e741, _e742, _e743));
                    let _e3299 = dot(vec3<f32>(_e3131, _e3132, _e3133), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3301 = (_e3290 * _e3290);
                    let _e3304 = (_e3293 * _e3293);
                    let _e3307 = (_e3149 * _e3149);
                    let _e3308 = (_e3307 + (((_e3296 * _e3296) / _e3301) + ((_e3299 * _e3299) / _e3304)));
                    let _e3315 = (1f / (_e3308 * (((_e3290 * 3.1415927f) * _e3293) * _e3308)));
                    let _e3318 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                    let _e3321 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3324 = dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(_e741, _e742, _e743));
                    let _e3327 = dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                    let _e3333 = (_e3140 * _e3140);
                    let _e3353 = (0.5f / max(((_e386 * sqrt(max((_e3333 + ((_e3301 * (_e3324 * _e3324)) + (_e3304 * (_e3327 * _e3327)))), 0.000001f))) + (_e3140 * sqrt(max((_e872 + ((_e3301 * (_e3318 * _e3318)) + (_e3304 * (_e3321 * _e3321)))), 0.000001f)))), 0.000001f));
                    let _e3372 = (1f / length(vec3<f32>(_e1109, _e1110, _e1111)));
                    let _e3379 = (_e3115 - (_e228 * _e3140));
                    let _e3380 = (_e3116 - (_e229 * _e3140));
                    let _e3381 = (_e3117 - (_e230 * _e3140));
                    let _e3385 = (1f / length(vec3<f32>(_e3379, _e3380, _e3381)));
                    let _e3391 = dot(vec3<f32>((_e1109 * _e3372), (_e1110 * _e3372), (_e1111 * _e3372)), vec3<f32>((_e3379 * _e3385), (_e3380 * _e3385), (_e3381 * _e3385)));
                    let _e3396 = acos(max(_e386, 0f));
                    let _e3399 = acos(max(_e3140, 0f));
                    let _e3423 = (max((1f - dot(vec3<f32>((max(((_e3157 + (_e3169 * _e3202)) - ((_e3171 - (_e3171 * _e1093)) * _e3195)), 0f) * _e944), (max(((_e3158 + (_e3173 * _e3202)) - ((_e3175 - (_e3175 * _e1094)) * _e3195)), 0f) * _e944), (max(((_e3159 + (_e3177 * _e3202)) - ((_e3179 - (_e3179 * _e1095)) * _e3195)), 0f) * _e944)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1120 * 0.5f) / (_e1120 + 0.57f))) + (tan(min(_e3396, _e3399)) * ((((_e1120 * 0.45f) / (_e1120 + 0.09f)) * select(0f, _e3391, (_e3391 > 0f))) * sin(max(_e3396, _e3399))))) * 0.31830987f));
                    let _e3436 = (_e1039 * ((_e929 * ((((max(((_e3224 + (_e3236 * _e3267)) - ((_e3238 - (_e3238 * _e1093)) * _e3260)), 0f) * _e944) * _e3315) * _e3353) * _e943)) + (_e929 * (((_e1114 * _e953) * _e3423) * _e943))));
                    let _e3437 = (_e1041 * ((_e934 * ((((max(((_e3225 + (_e3240 * _e3267)) - ((_e3242 - (_e3242 * _e1094)) * _e3260)), 0f) * _e944) * _e3315) * _e3353) * _e943)) + (_e934 * (((_e1114 * _e954) * _e3423) * _e943))));
                    let _e3438 = (_e1043 * ((_e939 * ((((max(((_e3226 + (_e3244 * _e3267)) - ((_e3246 - (_e3246 * _e1095)) * _e3260)), 0f) * _e944) * _e3315) * _e3353) * _e943)) + (_e939 * (((_e1114 * _e955) * _e3423) * _e943))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1252;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1250;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1248;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1246;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1244;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1242;
                    } else {
                        let _e3445 = mix(_e1092, _e956, _e942);
                        let _e3446 = mix(_e1092, _e957, _e942);
                        let _e3447 = mix(_e1092, _e958, _e942);
                        let _e3451 = pow(abs(0.85714287f), 5f);
                        let _e3455 = select(_e3451, -(_e3451), (0.85714287f < 0f));
                        let _e3457 = (1f - _e3445);
                        let _e3459 = (_e3445 + (_e3457 * _e3455));
                        let _e3461 = (1f - _e3446);
                        let _e3463 = (_e3446 + (_e3461 * _e3455));
                        let _e3465 = (1f - _e3447);
                        let _e3467 = (_e3447 + (_e3465 * _e3455));
                        let _e3481 = ((_e3156 * pow(abs(_e3184), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e3484 = pow(abs(_e3184), 5f);
                        let _e3488 = select(_e3484, -(_e3484), (_e3184 < 0f));
                        let _e3511 = (_e1096 * sqrt(_e1103));
                        let _e3514 = (_e1098 * (_e1096 * sqrt(_e1103)));
                        let _e3517 = dot(vec3<f32>(_e3131, _e3132, _e3133), vec3<f32>(_e741, _e742, _e743));
                        let _e3520 = dot(vec3<f32>(_e3131, _e3132, _e3133), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3522 = (_e3511 * _e3511);
                        let _e3525 = (_e3514 * _e3514);
                        let _e3528 = (_e3307 + (((_e3517 * _e3517) / _e3522) + ((_e3520 * _e3520) / _e3525)));
                        let _e3535 = (1f / (_e3528 * (((_e3511 * 3.1415927f) * _e3514) * _e3528)));
                        let _e3538 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3541 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3544 = dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(_e741, _e742, _e743));
                        let _e3547 = dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3572 = (0.5f / max(((_e386 * sqrt(max((_e3333 + ((_e3522 * (_e3544 * _e3544)) + (_e3525 * (_e3547 * _e3547)))), 0.000001f))) + (_e3140 * sqrt(max((_e872 + ((_e3522 * (_e3538 * _e3538)) + (_e3525 * (_e3541 * _e3541)))), 0.000001f)))), 0.000001f));
                        let _e3588 = (_e1039 * (_e929 * ((((max(((_e3445 + (_e3457 * _e3488)) - ((_e3459 - (_e3459 * _e1093)) * _e3481)), 0f) * _e944) * _e3535) * _e3572) * _e943)));
                        let _e3589 = (_e1041 * (_e934 * ((((max(((_e3446 + (_e3461 * _e3488)) - ((_e3463 - (_e3463 * _e1094)) * _e3481)), 0f) * _e944) * _e3535) * _e3572) * _e943)));
                        let _e3590 = (_e1043 * (_e939 * ((((max(((_e3447 + (_e3465 * _e3488)) - ((_e3467 - (_e3467 * _e1095)) * _e3481)), 0f) * _e944) * _e3535) * _e3572) * _e943)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1252 + (_e2255 * (_e3140 * _e3588)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1250 + (_e2257 * (_e3140 * _e3589)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1248 + (_e2259 * (_e3140 * _e3590)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1246 + (_e2255 * (_e3140 * (_e3436 - _e3588))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1244 + (_e2257 * (_e3140 * (_e3437 - _e3589))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1242 + (_e2259 * (_e3140 * (_e3438 - _e3590))));
                    }
                    let _e3619 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3621 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3623 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e3625 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3627 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3629 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e964 {
                        let _e3632 = pow(abs(_e3184), 5f);
                        let _e3640 = (_e1140 * sqrt(_e1147));
                        let _e3643 = (_e1142 * (_e1140 * sqrt(_e1147)));
                        let _e3646 = dot(vec3<f32>(_e3131, _e3132, _e3133), vec3<f32>(_e741, _e742, _e743));
                        let _e3649 = dot(vec3<f32>(_e3131, _e3132, _e3133), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3651 = (_e3640 * _e3640);
                        let _e3654 = (_e3643 * _e3643);
                        let _e3657 = (_e3307 + (((_e3646 * _e3646) / _e3651) + ((_e3649 * _e3649) / _e3654)));
                        let _e3667 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(_e741, _e742, _e743));
                        let _e3670 = dot(vec3<f32>(_e377, _e378, _e379), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3673 = dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(_e741, _e742, _e743));
                        let _e3676 = dot(vec3<f32>(_e3115, _e3116, _e3117), vec3<f32>(cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).x, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).y, cross(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e741, _e742, _e743)).z));
                        let _e3703 = ((_e1137 + ((1f - _e1137) * select(_e3632, -(_e3632), (_e3184 < 0f)))) * ((1f / (_e3657 * (((_e3640 * 3.1415927f) * _e3643) * _e3657))) * (0.5f / max(((_e386 * sqrt(max((_e3333 + ((_e3651 * (_e3673 * _e3673)) + (_e3654 * (_e3676 * _e3676)))), 0.000001f))) + (_e3140 * sqrt(max((_e872 + ((_e3651 * (_e3667 * _e3667)) + (_e3654 * (_e3670 * _e3670)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3703 * bitcast<f32>(_e643)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3703 * bitcast<f32>(_e648)) * _e940);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3703 * bitcast<f32>(_e653)) * _e940);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3720 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3722 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3724 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1151 <= 0f)) {
                        let _e3727 = (((_e1156 + -1f) * _e3307) + 1f);
                        let _e3748 = ((_e3156 * ((1f / ((_e1156 * (((1f / _e386) + (1f / _e3140)) + -2f)) + 1f)) * (_e1156 / ((_e3727 * _e3727) * 3.1415927f)))) / max(((_e386 * 4f) * _e3140), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3748 * bitcast<f32>(_e608)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3748 * bitcast<f32>(_e613)) * _e1151);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3748 * bitcast<f32>(_e618)) * _e1151);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3765 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3767 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3769 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1166 <= 0f)) {
                        let _e3771 = (_e1096 * sqrt(_e1103));
                        if !((_e1167 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e518), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e523), 0.000001f))) / _e1167);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e528), 0.000001f))) / _e1167);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e3791 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e3793 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e3795 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e3798 = pow(abs(_e1188), 5f);
                        let _e3807 = (_e3771 * _e3771);
                        let _e3812 = ((_e3307 * (_e3807 + -1f)) + 1f);
                        let _e3818 = (1f - _e3807);
                        let _e3837 = ((1f - (_e1092 + ((1f - _e1092) * select(_e3798, -(_e3798), (_e1188 < 0f))))) * ((_e3807 / (_e3812 * (_e3812 * 3.1415927f))) * (0.5f / max(((_e386 * sqrt(max((_e3807 + (_e3333 * _e3818)), 0.000001f))) + (_e3140 * sqrt(max((_e3807 + (_e872 * _e3818)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1167 * -(_e3791))) * _e3837) * bitcast<f32>(_e518)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1167 * -(_e3793))) * _e3837) * bitcast<f32>(_e523)) * _e1166);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1167 * -(_e3795))) * _e3837) * bitcast<f32>(_e528)) * _e1166);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3866 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3868 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3870 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e945 <= 0f)) {
                        let _e3875 = length(vec3<f32>((_e1109 - _e3379), (_e1110 - _e3380), (_e1111 - _e3381)));
                        let _e3877 = sqrt(3f);
                        let _e3900 = -(_e3875);
                        let _e3908 = (max(((clamp(((_e386 * _e3140) + (((_e876 + max((1f - _e3333), 0f)) - (_e3875 * _e3875)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e568)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e563)), 0.000001f)) * _e3877) * _e3900)) * _e3908) * _e959) * _e945);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e588)), 0.000001f)) * _e3877) * _e3900)) * _e3908) * _e960) * _e945);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1199 * bitcast<f32>(_e593)), 0.000001f)) * _e3877) * _e3900)) * _e3908) * _e961) * _e945);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3928 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3930 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3932 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1258 + (_e2255 * (_e3140 * (((_e3436 + _e3720) + (_e3765 + _e3866)) + _e3928))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1256 + (_e2257 * (_e3140 * (((_e3437 + _e3722) + (_e3767 + _e3868)) + _e3930))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1254 + (_e2259 * (_e3140 * (((_e3438 + _e3724) + (_e3769 + _e3870)) + _e3932))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3619;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3621;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3623;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3625;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3627;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3629;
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
                let _e3973 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3973;
                let _e3976 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3976;
                let _e3979 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3979;
                let _e3982 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3982;
                let _e3985 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3985;
                let _e3988 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3988;
                let _e3991 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3991;
                let _e3994 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3994;
                let _e3997 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3997;
                let _e4000 = (_e1240 + 1u);
                if (_e4000 == _e1053) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3973;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3976;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3979;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3982;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3985;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3988;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3991;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3994;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3997;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3056;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3056;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4000;
                    diff_acc_u002e_sroa_u002e_9_ = _e3997;
                    diff_acc_u002e_sroa_u002e_6_ = _e3994;
                    diff_acc_u002e_sroa_u002e_0_ = _e3991;
                    spec_acc_u002e_sroa_u002e_9_ = _e3988;
                    spec_acc_u002e_sroa_u002e_6_ = _e3985;
                    spec_acc_u002e_sroa_u002e_0_ = _e3982;
                    lo_u002e_sroa_u002e_9_ = _e3979;
                    lo_u002e_sroa_u002e_6_ = _e3976;
                    lo_u002e_sroa_u002e_0_ = _e3973;
                    continue;
                }
            }
        }
        let _e4062 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4064 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4066 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4068 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4070 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4072 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4074 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4076 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4078 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4080 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4090 = uniform_struct_0_1_.f0_.x;
        let _e4094 = uniform_struct_0_1_.f0_.y;
        let _e4098 = uniform_struct_0_1_.f0_.z;
        let _e4102 = (_e24.x * (mix(_e953, (_e953 * _e944), _e942) * _e4090));
        let _e4103 = (_e24.x * (mix(_e954, (_e954 * _e944), _e942) * _e4094));
        let _e4104 = (_e24.x * (mix(_e955, (_e955 * _e944), _e942) * _e4098));
        let _e4105 = bitcast<f32>(_e678);
        if !((_e4105 <= 0f)) {
            let _e4112 = (_e4105 * bitcast<f32>(_e683));
            let _e4113 = (_e4105 * bitcast<f32>(_e688));
            let _e4114 = (_e4105 * bitcast<f32>(_e693));
            let _e4116 = (1f - _e386);
            let _e4119 = pow(abs(_e4116), 5f);
            let _e4129 = ((1f - _e940) + ((1f - select(_e4119, -(_e4119), (_e4116 < 0f))) * _e940));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4112 + ((((_e4112 * bitcast<f32>(_e643)) * _e4129) - _e4112) * _e940));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4113 + ((((_e4113 * bitcast<f32>(_e648)) * _e4129) - _e4113) * _e940));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4114 + ((((_e4114 * bitcast<f32>(_e653)) * _e4129) - _e4114) * _e940));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4158 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4160 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4162 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4163 = bitcast<f32>(_e473);
        let _e4168 = ((_e4163 + -1f) / (_e4163 + 1f));
        let _e4169 = (_e4168 * _e4168);
        let _e4177 = (dot(vec3<f32>(_e228, _e229, _e230), vec3<f32>(_e377, _e378, _e379)) * 2f);
        let _e4186 = uniform_struct_0_1_.f4_;
        let _e4191 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e228 * _e4177) - _e377), ((_e229 * _e4177) - _e378), ((_e230 * _e4177) - _e379)), (_e465 * _e4186));
        let _e4197 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e228, _e229, _e230));
        let _e4203 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e386, _e465));
        let _e4208 = uniform_struct_0_1_.f3_;
        let _e4210 = (1f - _e942);
        let _e4220 = (_e4191.x * ((mix(_e4169, _e956, _e942) * _e4203.x) + _e4203.y));
        let _e4221 = (_e4191.y * ((mix(_e4169, _e957, _e942) * _e4203.x) + _e4203.y));
        let _e4222 = (_e4191.z * ((mix(_e4169, _e958, _e942) * _e4203.x) + _e4203.y));
        let _e4226 = max((1f - _e4203.y), 0f);
        let _e4239 = (_e24.x * (_e4208 * (_e4220 + (((_e4210 * _e953) * _e4197.x) * _e4226))));
        let _e4240 = (_e24.x * (_e4208 * (_e4221 + (((_e4210 * _e954) * _e4197.y) * _e4226))));
        let _e4241 = (_e24.x * (_e4208 * (_e4222 + (((_e4210 * _e955) * _e4197.z) * _e4226))));
        let _e4242 = (_e4208 * _e4220);
        let _e4243 = (_e4208 * _e4221);
        let _e4244 = (_e4208 * _e4222);
        let _e4257 = !((bitcast<f32>(_e708) >= 0.5f));
        let _e4258 = select(_e4158, (((_e4062 + _e4102) + _e4158) + _e4239), _e4257);
        let _e4259 = select(_e4160, (((_e4064 + _e4103) + _e4160) + _e4240), _e4257);
        let _e4260 = select(_e4162, (((_e4066 + _e4104) + _e4162) + _e4241), _e4257);
        let _e4264 = ((_e4258 <= _e4258) && (0f <= 0f));
        if _e4264 {
            if (abs(_e4258) < 100000000000000000000f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e4258;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4274 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4278 = ((_e4259 <= _e4259) && (0f <= 0f));
        if _e4278 {
            if (abs(_e4259) < 100000000000000000000f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e4259;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4288 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4292 = ((_e4260 <= _e4260) && (0f <= 0f));
        if _e4292 {
            if (abs(_e4260) < 100000000000000000000f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e4260;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4302 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4264 {
            if !((abs(_e4258) < 100000000000000000000f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4323 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4278 {
            if !((abs(_e4259) < 100000000000000000000f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4335 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4292 {
            if !((abs(_e4260) < 100000000000000000000f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4347 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4349 = select(_e4347, _e4335, (_e4335 > _e4347));
        let _e4351 = select(_e4349, _e4323, (_e4323 > _e4349));
        let _e4362 = select(0f, 1f, (dot(vec3<f32>(_e4274, _e4288, _e4302), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4396 = (select(0f, 1f, (_e51 == 4u)) * _e465);
        let _e4400 = (select(0f, 1f, (_e51 == 5u)) * _e942);
        let _e4404 = (select(0f, 1f, (_e51 == 6u)) * _e4080);
        let _e4411 = ((_e4404 + (_e4400 + (_e4396 + ((_e88 * ((_e4074 + _e4102) + (_e4239 - _e4242))) + ((_e83 * _e4242) + ((_e78 * _e4068) + (_e73 * _e4274))))))) + (_e108 * mix(mix(_e4274, 1f, _e4362), 1f, _e4351)));
        let _e4412 = ((_e4404 + (_e4400 + (_e4396 + ((_e88 * ((_e4076 + _e4103) + (_e4240 - _e4243))) + ((_e83 * _e4243) + ((_e78 * _e4070) + (_e73 * _e4288))))))) + (_e108 * mix(mix(_e4288, 0f, _e4362), 0f, _e4351)));
        let _e4413 = ((_e4404 + (_e4400 + (_e4396 + ((_e88 * ((_e4078 + _e4104) + (_e4241 - _e4244))) + ((_e83 * _e4244) + ((_e78 * _e4072) + (_e73 * _e4302))))))) + (_e108 * mix(mix(_e4302, 0f, _e4362), 1f, _e4351)));
        let _e4421 = (((_e4411 * 0.2126f) + (_e4412 * 0.7152f)) + (_e4413 * 0.0722f));
        let _e4428 = (_e235 / (select(_e4421, 0f, (_e4421 < 0f)) + 1f));
        let _e4432 = (_e164 + (_e4411 * _e4428));
        out_u002e_3_ = _e4432;
        let _e4434 = (_e166 + (_e4412 * _e4428));
        out_u002e_6_ = _e4434;
        let _e4436 = (_e168 + (_e4413 * _e4428));
        out_u002e_9_ = _e4436;
        let _e4439 = (_e146 + (_e235 * _e709));
        out_u002e_191_ = _e4439;
        let _e4441 = (_e148 + _e4428);
        out_u002e_192_ = _e4441;
        let _e4447 = select(0f, 1f, (_e162 == 0u));
        let _e4448 = mix(_e170, _e4411, _e4447);
        out_u002e_0_ = _e4448;
        let _e4450 = mix(_e172, _e4412, _e4447);
        out_u002e_0_1 = _e4450;
        let _e4452 = mix(_e174, _e4413, _e4447);
        out_u002e_0_2 = _e4452;
        let _e4456 = (_e150 + (_e4447 * (_e709 - _e150)));
        out_u002e_0_3 = _e4456;
        let _e4459 = (_e162 + 1u);
        if (_e4459 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e4439;
            weight_u002e_sroa_u002e_0_ = _e4441;
            single_alpha_u002e_sroa_u002e_0_ = _e4456;
            covered_count_u002e_sroa_u002e_0_ = _e277;
            have_ref_u002e_sroa_u002e_0_ = select(_e154, _e235, (_e235 > _e154));
            disagree_acc_u002e_sroa_u002e_0_ = _e267;
            ref_depth_u002e_sroa_u002e_0_ = (_e158 + (_e242 * _e241));
            ref_id_u002e_sroa_u002e_0_ = select(_e160, _e190.x, _e238);
            s_u002e_sroa_u002e_0_ = _e4459;
            acc_u002e_sroa_u002e_0_ = _e4432;
            acc_u002e_sroa_u002e_4_ = _e4434;
            acc_u002e_sroa_u002e_7_ = _e4436;
            single_u002e_sroa_u002e_0_ = _e4448;
            single_u002e_sroa_u002e_4_ = _e4450;
            single_u002e_sroa_u002e_7_ = _e4452;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e176, _e228, _e241);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e178, _e229, _e241);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e180, _e230, _e241);
            continue;
        }
    }
    let _e4481 = out_u002e_16_;
    let _e4483 = out_u002e_15_;
    let _e4485 = out_u002e_192_;
    let _e4487 = out_u002e_3_;
    let _e4489 = out_u002e_6_;
    let _e4491 = out_u002e_9_;
    let _e4493 = out_u002e_0_;
    let _e4495 = out_u002e_0_1;
    let _e4497 = out_u002e_0_2;
    let _e4499 = out_u002e_191_;
    let _e4501 = out_u002e_0_3;
    let _e4506 = select(0f, 1f, (_e4481 == 0f));
    let _e4519 = select(0f, 1f, select(false, (select(1f, _e4483, (_e4483 < 1f)) == 0f), (_e4481 == 4f)));
    let _e4523 = (1f - select(_e4506, _e4519, (_e4519 > _e4506)));
    let _e4527 = select(_e4485, 0.000001f, (_e4485 < 0.000001f));
    let _e4529 = (1f / _e4527);
    fragment_out = vec4<f32>(mix(_e4493, (_e4487 * _e4529), _e4523), mix(_e4495, (_e4489 * _e4529), _e4523), mix(_e4497, (_e4491 * _e4529), _e4523), (_e4501 + (((_e4499 / _e4527) - _e4501) * _e4523)));
    let _e4543 = fragment_out;
    return _e4543;
}
