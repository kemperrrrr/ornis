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
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _15_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_5_u002e_0_: f32;
    var _15_u002e_sroa_u002e_8_u002e_0_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var _4_u002e_sroa_u002e_0_u002e_0_: f32;
    var acc_u002e_sroa_u002e_0_: f32;
    var acc_u002e_sroa_u002e_4_: f32;
    var acc_u002e_sroa_u002e_7_: f32;
    var alpha_acc_u002e_sroa_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
    var covered_count_u002e_sroa_u002e_0_: f32;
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
    var disagree_acc_u002e_sroa_u002e_0_: f32;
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
    var have_ref_u002e_sroa_u002e_0_: f32;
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
    var out_u002e_0_: f32;
    var out_u002e_0_1: f32;
    var out_u002e_0_2: f32;
    var out_u002e_0_3: f32;
    var out_u002e_15_: f32;
    var out_u002e_16_: f32;
    var out_u002e_191_: f32;
    var out_u002e_192_: f32;
    var out_u002e_3_: f32;
    var out_u002e_6_: f32;
    var out_u002e_9_: f32;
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
    var radiance_u002e_sroa_u002e_0_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_12_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_20_u002e_2_: f32;
    var ref_depth_u002e_sroa_u002e_0_: f32;
    var ref_id_u002e_sroa_u002e_0_: u32;
    var ref_normal_u002e_sroa_u002e_0_: f32;
    var ref_normal_u002e_sroa_u002e_4_: f32;
    var ref_normal_u002e_sroa_u002e_6_: f32;
    var s_u002e_sroa_u002e_0_: u32;
    var sc_u002e_sroa_u002e_0_u002e_0_: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_1_: f32;
    var single_alpha_u002e_sroa_u002e_0_: f32;
    var single_u002e_sroa_u002e_0_: f32;
    var single_u002e_sroa_u002e_4_: f32;
    var single_u002e_sroa_u002e_7_: f32;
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
    var weight_u002e_sroa_u002e_0_: f32;
    var x_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var y_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var z_bad_u002e_sroa_u002e_0_u002e_0_: f32;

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
        let _e193 = (_e190.x & 4095u);
        let _e198 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e162);
        let _e203 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e162);
        let _e209 = ((1f - abs(_e198.x)) - abs(_e203.y));
        let _e214 = select(0f, -(_e209), (_e209 < 0f));
        let _e218 = -(_e214);
        let _e224 = (_e198.x + select(_e218, _e214, !((_e198.x >= 0f))));
        let _e225 = (_e203.y + select(_e218, _e214, !((_e203.y >= 0f))));
        let _e229 = (1f / length(vec3<f32>(_e224, _e225, _e209)));
        let _e230 = (_e229 * _e224);
        let _e231 = (_e229 * _e225);
        let _e232 = (_e209 * _e229);
        let _e234 = (_e185 < 1f);
        let _e237 = select(0f, 1f, _e234);
        let _e240 = ((_e154 == 0f) & _e234);
        let _e243 = select(0f, 1f, _e240);
        let _e244 = (_e185 - _e158);
        let _e250 = select(0f, 1f, (abs(_e244) > 0.002f));
        let _e258 = select(0f, 1f, (dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e176, _e178, _e180)) < 0.999f));
        let _e262 = select(1f, 0f, (_e193 == _e160));
        let _e264 = select(_e258, _e262, (_e262 > _e258));
        let _e269 = (_e156 + (_e154 * (_e237 * select(_e250, _e264, (_e264 > _e250)))));
        out_u002e_15_ = _e269;
        let _e279 = (_e152 + _e237);
        out_u002e_16_ = _e279;
        let _e284 = uniform_struct_0_0_.f4_.w;
        let _e288 = uniform_struct_0_0_.f5_.w;
        let _e292 = uniform_struct_0_0_.f6_.w;
        let _e296 = uniform_struct_0_0_.f7_.w;
        let _e302 = (_e296 + (((_e60 * _e284) + (_e64 * _e288)) + (_e185 * _e292)));
        let _e306 = uniform_struct_0_0_.f4_.x;
        let _e310 = uniform_struct_0_0_.f5_.x;
        let _e314 = uniform_struct_0_0_.f6_.x;
        let _e318 = uniform_struct_0_0_.f7_.x;
        let _e328 = uniform_struct_0_0_.f4_.y;
        let _e332 = uniform_struct_0_0_.f5_.y;
        let _e336 = uniform_struct_0_0_.f6_.y;
        let _e340 = uniform_struct_0_0_.f7_.y;
        let _e350 = uniform_struct_0_0_.f4_.z;
        let _e354 = uniform_struct_0_0_.f5_.z;
        let _e358 = uniform_struct_0_0_.f6_.z;
        let _e362 = uniform_struct_0_0_.f7_.z;
        let _e369 = ((_e318 + (((_e60 * _e306) + (_e64 * _e310)) + (_e185 * _e314))) / _e302);
        let _e370 = ((_e340 + (((_e60 * _e328) + (_e64 * _e332)) + (_e185 * _e336))) / _e302);
        let _e371 = ((_e362 + (((_e60 * _e350) + (_e64 * _e354)) + (_e185 * _e358))) / _e302);
        let _e372 = (_e37 - _e369);
        let _e373 = (_e41 - _e370);
        let _e374 = (_e45 - _e371);
        let _e378 = (1f / length(vec3<f32>(_e372, _e373, _e374)));
        let _e379 = (_e372 * _e378);
        let _e380 = (_e373 * _e378);
        let _e381 = (_e378 * _e374);
        let _e384 = dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e379, _e380, _e381));
        let _e386 = (_e384 > 0.000001f);
        let _e388 = select(0.000001f, _e384, _e386);
        let _e390 = (_e193 * 80u);
        let _e393 = storage_0_2_[_e390];
        let _e398 = storage_0_2_[(_e390 | 1u)];
        let _e403 = storage_0_2_[(_e390 | 2u)];
        let _e408 = storage_0_2_[(_e390 | 4u)];
        let _e413 = storage_0_2_[(_e390 | 5u)];
        let _e418 = storage_0_2_[(_e390 | 6u)];
        let _e423 = storage_0_2_[(_e390 | 8u)];
        let _e425 = (_e390 | 9u);
        let _e428 = storage_0_2_[_e425];
        let _e429 = bitcast<f32>(_e428);
        let _e430 = dpdx(_e230);
        let _e431 = dpdx(_e231);
        let _e432 = dpdx(_e232);
        let _e433 = dpdy(_e230);
        let _e434 = dpdy(_e231);
        let _e435 = dpdy(_e232);
        let _e446 = (((dot(vec3<f32>(_e430, _e431, _e432), vec3<f32>(_e430, _e431, _e432)) + dot(vec3<f32>(_e433, _e434, _e435), vec3<f32>(_e433, _e434, _e435))) * 0.15f) * 2f);
        let _e451 = (_e429 * _e429);
        let _e453 = ((_e451 * _e451) + select(0.2f, _e446, (_e446 < 0.2f)));
        let _e457 = select(_e453, 0f, (_e453 < 0f));
        let _e461 = select(_e457, 1f, (_e457 > 1f));
        let _e467 = sqrt(sqrt(select(0f, _e461, (_e461 > 0f))));
        let _e475 = storage_0_2_[(_e390 | 10u)];
        let _e480 = storage_0_2_[(_e390 | 11u)];
        let _e485 = storage_0_2_[(_e390 | 12u)];
        let _e490 = storage_0_2_[(_e390 | 13u)];
        let _e495 = storage_0_2_[(_e390 | 14u)];
        let _e500 = storage_0_2_[(_e390 + 16u)];
        let _e505 = storage_0_2_[(_e390 + 17u)];
        let _e520 = storage_0_2_[(_e390 + 20u)];
        let _e525 = storage_0_2_[(_e390 + 21u)];
        let _e530 = storage_0_2_[(_e390 + 22u)];
        let _e555 = storage_0_2_[(_e390 + 28u)];
        let _e560 = storage_0_2_[(_e390 + 29u)];
        let _e565 = storage_0_2_[(_e390 + 30u)];
        let _e570 = storage_0_2_[(_e390 + 31u)];
        let _e575 = storage_0_2_[(_e390 + 32u)];
        let _e580 = storage_0_2_[(_e390 + 33u)];
        let _e585 = storage_0_2_[(_e390 + 34u)];
        let _e590 = storage_0_2_[(_e390 + 36u)];
        let _e595 = storage_0_2_[(_e390 + 37u)];
        let _e600 = storage_0_2_[(_e390 + 40u)];
        let _e605 = storage_0_2_[(_e390 + 41u)];
        let _e610 = storage_0_2_[(_e390 + 44u)];
        let _e615 = storage_0_2_[(_e390 + 45u)];
        let _e620 = storage_0_2_[(_e390 + 46u)];
        let _e625 = storage_0_2_[(_e390 + 48u)];
        let _e630 = storage_0_2_[(_e390 + 49u)];
        let _e635 = storage_0_2_[(_e390 + 50u)];
        let _e640 = storage_0_2_[(_e390 + 51u)];
        let _e645 = storage_0_2_[(_e390 + 52u)];
        let _e650 = storage_0_2_[(_e390 + 53u)];
        let _e655 = storage_0_2_[(_e390 + 54u)];
        let _e660 = storage_0_2_[(_e390 + 56u)];
        let _e665 = storage_0_2_[(_e390 + 60u)];
        let _e670 = storage_0_2_[(_e390 + 61u)];
        let _e675 = storage_0_2_[(_e390 + 62u)];
        let _e680 = storage_0_2_[(_e390 + 64u)];
        let _e685 = storage_0_2_[(_e390 + 68u)];
        let _e690 = storage_0_2_[(_e390 + 69u)];
        let _e695 = storage_0_2_[(_e390 + 70u)];
        let _e700 = storage_0_2_[(_e390 + 72u)];
        let _e710 = storage_0_2_[(_e390 + 74u)];
        let _e711 = bitcast<f32>(_e700);
        let _e734 = (cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e736 = (cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e738 = (cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e742 = (1f / length(vec3<f32>(_e734, _e736, _e738)));
        let _e743 = (_e734 * _e742);
        let _e744 = (_e736 * _e742);
        let _e745 = (_e738 * _e742);
        let _e761 = uniform_struct_0_0_.f0_.x;
        let _e765 = uniform_struct_0_0_.f1_.x;
        let _e769 = uniform_struct_0_0_.f2_.x;
        let _e773 = uniform_struct_0_0_.f3_.x;
        let _e783 = uniform_struct_0_0_.f0_.y;
        let _e787 = uniform_struct_0_0_.f1_.y;
        let _e791 = uniform_struct_0_0_.f2_.y;
        let _e795 = uniform_struct_0_0_.f3_.y;
        let _e805 = uniform_struct_0_0_.f0_.w;
        let _e809 = uniform_struct_0_0_.f1_.w;
        let _e813 = uniform_struct_0_0_.f2_.w;
        let _e817 = uniform_struct_0_0_.f3_.w;
        let _e823 = (_e817 + (((_e369 * _e805) + (_e370 * _e809)) + (_e371 * _e813)));
        let _e827 = select(0.5f, _e823, (_e823 > 0.5f));
        let _e868 = ((((min(u32(floor((((((_e795 + (((_e369 * _e783) + (_e370 * _e787)) + (_e371 * _e791))) / _e827) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e773 + (((_e369 * _e761) + (_e370 * _e765)) + (_e371 * _e769))) / _e827) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e827 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e870 = bitcast<f32>(_e675);
        let _e874 = (_e388 * _e388);
        let _e878 = max((1f - _e874), 0f);
        let _e880 = (sqrt(_e878) / _e870);
        let _e891 = ((_e870 + -1f) / (_e870 + 1f));
        let _e893 = (_e891 * _e891);
        let _e897 = (((bitcast<f32>(_e670) * 1000f) * (_e870 * 12.566371f)) * sqrt(max((1f - (_e880 * _e880)), 0f)));
        let _e908 = (_e893 * 2f);
        let _e914 = (1f - (_e893 * _e893));
        let _e926 = clamp(bitcast<f32>(_e665), 0f, 1f);
        let _e931 = ((_e926 * ((((_e908 * cos((_e897 / 650f))) / _e914) + 1f) + -1f)) + 1f);
        let _e936 = ((_e926 * ((((_e908 * cos((_e897 / 550f))) / _e914) + 1f) + -1f)) + 1f);
        let _e941 = ((_e926 * ((((_e908 * cos((_e897 / 450f))) / _e914) + 1f) + -1f)) + 1f);
        let _e942 = bitcast<f32>(_e625);
        let _e943 = bitcast<f32>(_e660);
        let _e944 = bitcast<f32>(_e403);
        let _e945 = bitcast<f32>(_e393);
        let _e946 = bitcast<f32>(_e423);
        let _e947 = bitcast<f32>(_e555);
        let _e952 = ((_e943 + -1f) / (_e943 + 1f));
        let _e955 = bitcast<f32>(_e408);
        let _e956 = bitcast<f32>(_e413);
        let _e957 = bitcast<f32>(_e418);
        let _e958 = (_e945 * _e955);
        let _e959 = (_e945 * _e956);
        let _e960 = (_e945 * _e957);
        let _e961 = bitcast<f32>(_e575);
        let _e962 = bitcast<f32>(_e580);
        let _e963 = bitcast<f32>(_e585);
        let _e966 = !((_e942 <= 0f));
        if _e966 {
            let _e972 = (1f - ((1f - (_e952 * _e952)) / (_e943 * _e943)));
            let _e974 = (1f - _e972);
            let _e975 = (_e960 * _e946);
            let _e988 = (_e959 * _e946);
            let _e1001 = (_e958 * _e946);
            let _e1015 = (_e942 * bitcast<f32>(_e640));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1015 * ((_e974 / max((1f - ((_e1001 + (((((_e955 - _e961) * _e947) + _e961) - _e1001) * _e944)) * _e972)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1015 * ((_e974 / max((1f - ((_e988 + (((((_e956 - _e962) * _e947) + _e962) - _e988) * _e944)) * _e972)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1015 * ((_e974 / max((1f - ((_e975 + (((((_e957 - _e963) * _e947) + _e963) - _e975) * _e944)) * _e972)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1041 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1043 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1045 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1048 = storage_0_22_[_e868];
        let _e1053 = storage_0_22_[(_e868 | 1u)];
        let _e1055 = ((_e1053 * _e48) + _e54);
        if (_e1055 == 0u) {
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
            let _e1086 = bitcast<f32>(_e398);
            let _e1087 = bitcast<f32>(_e475);
            let _e1093 = ((_e1087 + -1f) / (_e1087 + 1f));
            let _e1094 = (_e1093 * _e1093);
            let _e1095 = bitcast<f32>(_e485);
            let _e1096 = bitcast<f32>(_e490);
            let _e1097 = bitcast<f32>(_e495);
            let _e1098 = (_e467 * _e467);
            let _e1100 = (1f - bitcast<f32>(_e480));
            let _e1105 = (2f / ((_e1100 * _e1100) + 1f));
            let _e1107 = select(_e467, _e1086, (_e467 < _e1086));
            let _e1111 = (_e379 - (_e230 * _e388));
            let _e1112 = (_e380 - (_e231 * _e388));
            let _e1113 = (_e381 - (_e232 * _e388));
            let _e1116 = (1f - _e944);
            let _e1121 = max((_e1107 * _e1107), 0.000001f);
            let _e1122 = (_e1121 * _e1121);
            let _e1138 = bitcast<f32>(_e630);
            let _e1139 = (_e952 * _e952);
            let _e1142 = (_e1138 * _e1138);
            let _e1144 = (1f - bitcast<f32>(_e635));
            let _e1149 = (2f / ((_e1144 * _e1144) + 1f));
            let _e1153 = bitcast<f32>(_e600);
            let _e1157 = bitcast<f32>(_e605);
            let _e1158 = (_e1157 * _e1157);
            let _e1168 = bitcast<f32>(_e500);
            let _e1169 = bitcast<f32>(_e505);
            let _e1190 = select(0.999999f, (1f - _e384), _e386);
            let _e1201 = bitcast<f32>(_e560);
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
                let _e1240 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1242 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1244 = diff_acc_u002e_sroa_u002e_9_;
                let _e1246 = diff_acc_u002e_sroa_u002e_6_;
                let _e1248 = diff_acc_u002e_sroa_u002e_0_;
                let _e1250 = spec_acc_u002e_sroa_u002e_9_;
                let _e1252 = spec_acc_u002e_sroa_u002e_6_;
                let _e1254 = spec_acc_u002e_sroa_u002e_0_;
                let _e1256 = lo_u002e_sroa_u002e_9_;
                let _e1258 = lo_u002e_sroa_u002e_6_;
                let _e1260 = lo_u002e_sroa_u002e_0_;
                if (_e1242 < _e54) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1242;
                } else {
                    let _e1266 = storage_0_21_[(((_e1048 * _e48) - _e54) + _e1242)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1266;
                }
                let _e1269 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1271 = (_e1269 * 36u);
                let _e1274 = storage_0_20_[_e1271];
                let _e1275 = bitcast<f32>(_e1274);
                let _e1277 = (_e1271 + 8u);
                let _e1280 = storage_0_20_[_e1277];
                let _e1282 = (_e1271 + 9u);
                let _e1285 = storage_0_20_[_e1282];
                let _e1287 = (_e1271 + 10u);
                let _e1290 = storage_0_20_[_e1287];
                let _e1298 = length(vec3<f32>((bitcast<f32>(_e1280) - _e369), (bitcast<f32>(_e1285) - _e370), (bitcast<f32>(_e1290) - _e371)));
                let _e1300 = (_e1275 < 0.5f);
                let _e1303 = select(1f, 0f, _e1300);
                let _e1305 = (_e1271 + 16u);
                let _e1308 = storage_0_20_[_e1305];
                let _e1309 = bitcast<f32>(_e1308);
                let _e1321 = storage_0_20_[(_e1271 + 12u)];
                let _e1326 = storage_0_20_[(_e1271 + 13u)];
                let _e1331 = storage_0_20_[(_e1271 + 14u)];
                let _e1336 = storage_0_20_[(_e1271 + 15u)];
                let _e1337 = bitcast<f32>(_e1336);
                let _e1340 = storage_0_20_[_e1277];
                let _e1343 = storage_0_20_[_e1282];
                let _e1346 = storage_0_20_[_e1287];
                let _e1348 = (_e369 - bitcast<f32>(_e1340));
                let _e1350 = (_e370 - bitcast<f32>(_e1343));
                let _e1352 = (_e371 - bitcast<f32>(_e1346));
                let _e1356 = (1f / length(vec3<f32>(_e1348, _e1350, _e1352)));
                let _e1361 = (_e1271 + 4u);
                let _e1364 = storage_0_20_[_e1361];
                let _e1366 = (_e1271 + 5u);
                let _e1369 = storage_0_20_[_e1366];
                let _e1371 = (_e1271 + 6u);
                let _e1374 = storage_0_20_[_e1371];
                let _e1375 = bitcast<f32>(_e1364);
                let _e1376 = bitcast<f32>(_e1369);
                let _e1377 = bitcast<f32>(_e1374);
                let _e1381 = (1f / length(vec3<f32>(_e1375, _e1376, _e1377)));
                let _e1392 = storage_0_20_[(_e1271 + 18u)];
                let _e1398 = storage_0_20_[(_e1271 + 17u)];
                let _e1405 = select(1f, 0f, (_e1275 < 1.5f));
                let _e1407 = mix(1f, smoothstep(bitcast<f32>(_e1392), bitcast<f32>(_e1398), dot(vec3<f32>((_e1381 * _e1375), (_e1381 * _e1376), (_e1381 * _e1377)), vec3<f32>((_e1348 * _e1356), (_e1350 * _e1356), (_e1352 * _e1356)))), _e1405);
                let _e1408 = (_e1298 * _e1298);
                let _e1423 = (mix(1f, (1f - smoothstep((_e1309 * 0.99f), _e1309, _e1298)), _e1303) * mix(1f, (1f / select(_e1408, 0.000001f, (_e1408 < 0.000001f))), _e1303));
                let _e1427 = (_e1407 * ((bitcast<f32>(_e1321) * _e1337) * _e1423));
                let _e1428 = (_e1407 * ((bitcast<f32>(_e1326) * _e1337) * _e1423));
                let _e1429 = (_e1407 * ((bitcast<f32>(_e1331) * _e1337) * _e1423));
                let _e1433 = select((1f - _e1405), 0f, _e1300);
                if (((1f - _e1303) * select(1f, 0f, (_e1309 < 0.5f))) > 0.5f) {
                    let _e1448 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1453 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1458 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1461 = dot(vec3<f32>((_e369 - _e37), (_e370 - _e41), (_e371 - _e45)), vec3<f32>(_e1448, _e1453, _e1458));
                    let _e1466 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1471 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1476 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1481 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1485 = uniform_struct_0_1_.f6_.f3_;
                    let _e1489 = select(1f, 0f, (_e1461 < _e1471));
                    let _e1493 = select(1f, 0f, (_e1461 < _e1476));
                    let _e1497 = select(1f, 0f, (_e1461 < _e1481));
                    let _e1500 = u32(((_e1489 + _e1493) + _e1497));
                    let _e1503 = mix(mix(mix(_e1471, _e1476, _e1489), _e1481, _e1493), _e1485, _e1497);
                    let _e1513 = uniform_struct_0_1_.f6_.f0_[_e1500].f0_.x;
                    let _e1520 = uniform_struct_0_1_.f6_.f0_[_e1500].f1_.x;
                    let _e1527 = uniform_struct_0_1_.f6_.f0_[_e1500].f2_.x;
                    let _e1534 = uniform_struct_0_1_.f6_.f0_[_e1500].f3_.x;
                    let _e1547 = uniform_struct_0_1_.f6_.f0_[_e1500].f0_.y;
                    let _e1554 = uniform_struct_0_1_.f6_.f0_[_e1500].f1_.y;
                    let _e1561 = uniform_struct_0_1_.f6_.f0_[_e1500].f2_.y;
                    let _e1568 = uniform_struct_0_1_.f6_.f0_[_e1500].f3_.y;
                    let _e1581 = uniform_struct_0_1_.f6_.f0_[_e1500].f0_.z;
                    let _e1588 = uniform_struct_0_1_.f6_.f0_[_e1500].f1_.z;
                    let _e1595 = uniform_struct_0_1_.f6_.f0_[_e1500].f2_.z;
                    let _e1602 = uniform_struct_0_1_.f6_.f0_[_e1500].f3_.z;
                    let _e1615 = uniform_struct_0_1_.f6_.f0_[_e1500].f0_.w;
                    let _e1622 = uniform_struct_0_1_.f6_.f0_[_e1500].f1_.w;
                    let _e1629 = uniform_struct_0_1_.f6_.f0_[_e1500].f2_.w;
                    let _e1636 = uniform_struct_0_1_.f6_.f0_[_e1500].f3_.w;
                    let _e1642 = (_e1636 + (((_e369 * _e1615) + (_e370 * _e1622)) + (_e371 * _e1629)));
                    let _e1659 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1534 + (((_e369 * _e1513) + (_e370 * _e1520)) + (_e371 * _e1527))) / _e1642) * 0.5f) + 0.5f), (0.5f - (((_e1568 + (((_e369 * _e1547) + (_e370 * _e1554)) + (_e371 * _e1561))) / _e1642) * 0.5f))), _e1500, (((_e1602 + (((_e369 * _e1581) + (_e370 * _e1588)) + (_e371 * _e1595))) / _e1642) + -0.001f));
                    if (_e1500 < 3u) {
                        let _e1664 = ((_e1503 - mix(mix(mix(_e1466, _e1471, _e1489), _e1476, _e1493), _e1481, _e1497)) * 0.08f);
                        let _e1670 = ((_e1503 - _e1461) / select(_e1664, 0.000001f, (_e1664 < 0.000001f)));
                        let _e1674 = select(_e1670, 0f, (_e1670 < 0f));
                        let _e1680 = (_e1500 + 1u);
                        let _e1687 = uniform_struct_0_1_.f6_.f0_[_e1680].f0_.x;
                        let _e1694 = uniform_struct_0_1_.f6_.f0_[_e1680].f1_.x;
                        let _e1701 = uniform_struct_0_1_.f6_.f0_[_e1680].f2_.x;
                        let _e1708 = uniform_struct_0_1_.f6_.f0_[_e1680].f3_.x;
                        let _e1721 = uniform_struct_0_1_.f6_.f0_[_e1680].f0_.y;
                        let _e1728 = uniform_struct_0_1_.f6_.f0_[_e1680].f1_.y;
                        let _e1735 = uniform_struct_0_1_.f6_.f0_[_e1680].f2_.y;
                        let _e1742 = uniform_struct_0_1_.f6_.f0_[_e1680].f3_.y;
                        let _e1755 = uniform_struct_0_1_.f6_.f0_[_e1680].f0_.z;
                        let _e1762 = uniform_struct_0_1_.f6_.f0_[_e1680].f1_.z;
                        let _e1769 = uniform_struct_0_1_.f6_.f0_[_e1680].f2_.z;
                        let _e1776 = uniform_struct_0_1_.f6_.f0_[_e1680].f3_.z;
                        let _e1789 = uniform_struct_0_1_.f6_.f0_[_e1680].f0_.w;
                        let _e1796 = uniform_struct_0_1_.f6_.f0_[_e1680].f1_.w;
                        let _e1803 = uniform_struct_0_1_.f6_.f0_[_e1680].f2_.w;
                        let _e1810 = uniform_struct_0_1_.f6_.f0_[_e1680].f3_.w;
                        let _e1816 = (_e1810 + (((_e369 * _e1789) + (_e370 * _e1796)) + (_e371 * _e1803)));
                        let _e1833 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1708 + (((_e369 * _e1687) + (_e370 * _e1694)) + (_e371 * _e1701))) / _e1816) * 0.5f) + 0.5f), (0.5f - (((_e1742 + (((_e369 * _e1721) + (_e370 * _e1728)) + (_e371 * _e1735))) / _e1816) * 0.5f))), _e1680, (((_e1776 + (((_e369 * _e1755) + (_e370 * _e1762)) + (_e371 * _e1769))) / _e1816) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1833, _e1659, select(_e1674, 1f, (_e1674 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1659;
                    }
                    let _e1838 = vis_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1427 * _e1838);
                    radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1428 * _e1838);
                    radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1429 * _e1838);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_0_ = _e1427;
                    radiance_u002e_sroa_u002e_12_u002e_0_ = _e1428;
                    radiance_u002e_sroa_u002e_20_u002e_0_ = _e1429;
                }
                let _e1849 = radiance_u002e_sroa_u002e_0_u002e_0_;
                let _e1851 = radiance_u002e_sroa_u002e_12_u002e_0_;
                let _e1853 = radiance_u002e_sroa_u002e_20_u002e_0_;
                let _e1855 = (_e1271 + 19u);
                let _e1858 = storage_0_20_[_e1855];
                if !((bitcast<f32>(_e1858) >= 0f)) {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1849;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1851;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1853;
                } else {
                    if !((_e1433 <= 0.5f)) {
                        radiance_u002e_sroa_u002e_0_u002e_1_ = _e1849;
                        radiance_u002e_sroa_u002e_12_u002e_1_ = _e1851;
                        radiance_u002e_sroa_u002e_20_u002e_1_ = _e1853;
                    } else {
                        let _e1876 = storage_0_20_[(_e1271 + 20u)];
                        let _e1882 = storage_0_20_[(_e1271 + 24u)];
                        let _e1888 = storage_0_20_[(_e1271 + 28u)];
                        let _e1894 = storage_0_20_[(_e1271 + 32u)];
                        let _e1906 = storage_0_20_[(_e1271 + 21u)];
                        let _e1912 = storage_0_20_[(_e1271 + 25u)];
                        let _e1918 = storage_0_20_[(_e1271 + 29u)];
                        let _e1924 = storage_0_20_[(_e1271 + 33u)];
                        let _e1936 = storage_0_20_[(_e1271 + 22u)];
                        let _e1942 = storage_0_20_[(_e1271 + 26u)];
                        let _e1948 = storage_0_20_[(_e1271 + 30u)];
                        let _e1954 = storage_0_20_[(_e1271 + 34u)];
                        let _e1966 = storage_0_20_[(_e1271 + 23u)];
                        let _e1972 = storage_0_20_[(_e1271 + 27u)];
                        let _e1978 = storage_0_20_[(_e1271 + 31u)];
                        let _e1984 = storage_0_20_[(_e1271 + 35u)];
                        let _e1991 = ((((_e369 * bitcast<f32>(_e1966)) + (_e370 * bitcast<f32>(_e1972))) + (_e371 * bitcast<f32>(_e1978))) + bitcast<f32>(_e1984));
                        let _e1996 = (((((((_e369 * bitcast<f32>(_e1876)) + (_e370 * bitcast<f32>(_e1882))) + (_e371 * bitcast<f32>(_e1888))) + bitcast<f32>(_e1894)) / _e1991) * 0.5f) + 0.5f);
                        let _e2001 = (0.5f - ((((((_e369 * bitcast<f32>(_e1906)) + (_e370 * bitcast<f32>(_e1912))) + (_e371 * bitcast<f32>(_e1918))) + bitcast<f32>(_e1924)) / _e1991) * 0.5f));
                        let _e2006 = storage_0_20_[(_e1271 | 3u)];
                        let _e2007 = bitcast<f32>(_e2006);
                        let _e2010 = storage_0_20_[_e1855];
                        if (_e2007 > 0f) {
                            let _e2019 = storage_0_20_[(_e1271 | 1u)];
                            let _e2025 = storage_0_20_[(_e1271 | 2u)];
                            let _e2029 = storage_0_20_[_e1855];
                            let _e2034 = (((bitcast<f32>(_e2029) - _e2007) * 0.25f) / _e2007);
                            let _e2036 = (1f - _e2034);
                            let _e2038 = select(_e1996, _e2034, (_e1996 < _e2034));
                            let _e2042 = select(_e2001, _e2034, (_e2001 < _e2034));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2042, _e2036, (_e2042 > _e2036)) * _e2007) + bitcast<f32>(_e2025));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2038, _e2036, (_e2038 > _e2036)) * _e2007) + bitcast<f32>(_e2019));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2010));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2001;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e1996;
                        }
                        let _e2057 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2059 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2061 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2068 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2061, _e2059), _e2057, ((((((_e369 * bitcast<f32>(_e1936)) + (_e370 * bitcast<f32>(_e1942))) + (_e371 * bitcast<f32>(_e1948))) + bitcast<f32>(_e1954)) / _e1991) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1849 * _e2068);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1851 * _e2068);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1853 * _e2068);
                    }
                    let _e2076 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2078 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2080 = radiance_u002e_sroa_u002e_20_u002e_1_;
                    if (_e1433 > 0.5f) {
                        let _e2085 = storage_0_20_[_e1277];
                        let _e2088 = storage_0_20_[_e1282];
                        let _e2091 = storage_0_20_[_e1287];
                        let _e2093 = (_e369 - bitcast<f32>(_e2085));
                        let _e2095 = (_e370 - bitcast<f32>(_e2088));
                        let _e2097 = (_e371 - bitcast<f32>(_e2091));
                        let _e2098 = abs(_e2093);
                        let _e2099 = abs(_e2095);
                        let _e2101 = select(_e2098, _e2099, (_e2099 > _e2098));
                        let _e2102 = abs(_e2097);
                        let _e2107 = storage_0_20_[_e1305];
                        let _e2113 = select(bitcast<f32>(_e2107), 1f, (bitcast<f32>(_e2107) < 1f));
                        let _e2115 = (_e2113 + -0.1f);
                        let _e2123 = (((_e2113 / _e2115) - ((_e2113 * 0.1f) / (select(_e2101, _e2102, (_e2102 > _e2101)) * _e2115))) + -0.001f);
                        let _e2128 = storage_0_20_[(_e1271 | 3u)];
                        let _e2129 = bitcast<f32>(_e2128);
                        if (_e2129 > 0f) {
                            let _e2132 = abs(_e2093);
                            let _e2133 = abs(_e2095);
                            let _e2134 = abs(_e2097);
                            let _e2136 = select(_e2133, _e2134, (_e2134 > _e2133));
                            let _e2138 = select(_e2132, _e2136, (_e2136 > _e2132));
                            let _e2139 = -(_e2097);
                            let _e2140 = -(_e2095);
                            if ((_e2132 >= _e2133) & (_e2132 >= _e2134)) {
                                if (_e2093 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2140;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2097;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2140;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2139;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2133 >= _e2134)) {
                                    if (_e2097 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2140;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2093);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2140;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2093;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2095 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2139;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2093;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2097;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2093;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2178 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2180 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2182 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2187 = (((_e2180 / _e2138) * 0.5f) + 0.5f);
                            let _e2192 = (((_e2178 / _e2138) * 0.5f) + 0.5f);
                            let _e2197 = storage_0_20_[(_e1271 | 1u)];
                            let _e2203 = storage_0_20_[(_e1271 | 2u)];
                            let _e2207 = storage_0_20_[_e1855];
                            let _e2208 = bitcast<f32>(_e2207);
                            let _e2212 = (((_e2208 - _e2129) * 0.25f) / _e2129);
                            let _e2214 = (1f - _e2212);
                            let _e2216 = select(_e2187, _e2212, (_e2187 < _e2212));
                            let _e2220 = select(_e2192, _e2212, (_e2192 < _e2212));
                            let _e2233 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2182 * _e2208) + bitcast<f32>(_e2197)) + (select(_e2216, _e2214, (_e2216 > _e2214)) * _e2129)), ((select(_e2220, _e2214, (_e2220 > _e2214)) * _e2129) + bitcast<f32>(_e2203))), 0u, _e2123);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2233;
                        } else {
                            let _e2237 = storage_0_20_[_e1855];
                            let _e2243 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2093, _e2095, _e2097), u32(bitcast<f32>(_e2237)), _e2123);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2243;
                        }
                        let _e2246 = _0_u002e_sroa_u002e_0_u002e_0_;
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2076 * _e2246);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2078 * _e2246);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2080 * _e2246);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2076;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2078;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2080;
                    }
                }
                let _e2257 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2259 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2261 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e51 == 6u) {
                    let _e2264 = storage_0_20_[_e1271];
                    let _e2265 = bitcast<f32>(_e2264);
                    let _e2268 = storage_0_20_[_e1305];
                    let _e2272 = storage_0_20_[_e1855];
                    let _e2277 = select(1f, 0f, (_e2265 < 0.5f));
                    if (((1f - _e2277) * select(1f, 0f, (bitcast<f32>(_e2268) < 0.5f))) > 0.5f) {
                        let _e2294 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2299 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2304 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2307 = dot(vec3<f32>((_e369 - _e37), (_e370 - _e41), (_e371 - _e45)), vec3<f32>(_e2294, _e2299, _e2304));
                        let _e2312 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2317 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2322 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2327 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2331 = uniform_struct_0_1_.f6_.f3_;
                        let _e2335 = select(1f, 0f, (_e2307 < _e2317));
                        let _e2339 = select(1f, 0f, (_e2307 < _e2322));
                        let _e2343 = select(1f, 0f, (_e2307 < _e2327));
                        let _e2346 = u32(((_e2335 + _e2339) + _e2343));
                        let _e2349 = mix(mix(mix(_e2317, _e2322, _e2335), _e2327, _e2339), _e2331, _e2343);
                        let _e2359 = uniform_struct_0_1_.f6_.f0_[_e2346].f0_.x;
                        let _e2366 = uniform_struct_0_1_.f6_.f0_[_e2346].f1_.x;
                        let _e2373 = uniform_struct_0_1_.f6_.f0_[_e2346].f2_.x;
                        let _e2380 = uniform_struct_0_1_.f6_.f0_[_e2346].f3_.x;
                        let _e2393 = uniform_struct_0_1_.f6_.f0_[_e2346].f0_.y;
                        let _e2400 = uniform_struct_0_1_.f6_.f0_[_e2346].f1_.y;
                        let _e2407 = uniform_struct_0_1_.f6_.f0_[_e2346].f2_.y;
                        let _e2414 = uniform_struct_0_1_.f6_.f0_[_e2346].f3_.y;
                        let _e2427 = uniform_struct_0_1_.f6_.f0_[_e2346].f0_.z;
                        let _e2434 = uniform_struct_0_1_.f6_.f0_[_e2346].f1_.z;
                        let _e2441 = uniform_struct_0_1_.f6_.f0_[_e2346].f2_.z;
                        let _e2448 = uniform_struct_0_1_.f6_.f0_[_e2346].f3_.z;
                        let _e2461 = uniform_struct_0_1_.f6_.f0_[_e2346].f0_.w;
                        let _e2468 = uniform_struct_0_1_.f6_.f0_[_e2346].f1_.w;
                        let _e2475 = uniform_struct_0_1_.f6_.f0_[_e2346].f2_.w;
                        let _e2482 = uniform_struct_0_1_.f6_.f0_[_e2346].f3_.w;
                        let _e2488 = (_e2482 + (((_e369 * _e2461) + (_e370 * _e2468)) + (_e371 * _e2475)));
                        let _e2505 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2380 + (((_e369 * _e2359) + (_e370 * _e2366)) + (_e371 * _e2373))) / _e2488) * 0.5f) + 0.5f), (0.5f - (((_e2414 + (((_e369 * _e2393) + (_e370 * _e2400)) + (_e371 * _e2407))) / _e2488) * 0.5f))), _e2346, (((_e2448 + (((_e369 * _e2427) + (_e370 * _e2434)) + (_e371 * _e2441))) / _e2488) + -0.001f));
                        if (_e2346 < 3u) {
                            let _e2510 = ((_e2349 - mix(mix(mix(_e2312, _e2317, _e2335), _e2322, _e2339), _e2327, _e2343)) * 0.08f);
                            let _e2516 = ((_e2349 - _e2307) / select(_e2510, 0.000001f, (_e2510 < 0.000001f)));
                            let _e2520 = select(_e2516, 0f, (_e2516 < 0f));
                            let _e2526 = (_e2346 + 1u);
                            let _e2533 = uniform_struct_0_1_.f6_.f0_[_e2526].f0_.x;
                            let _e2540 = uniform_struct_0_1_.f6_.f0_[_e2526].f1_.x;
                            let _e2547 = uniform_struct_0_1_.f6_.f0_[_e2526].f2_.x;
                            let _e2554 = uniform_struct_0_1_.f6_.f0_[_e2526].f3_.x;
                            let _e2567 = uniform_struct_0_1_.f6_.f0_[_e2526].f0_.y;
                            let _e2574 = uniform_struct_0_1_.f6_.f0_[_e2526].f1_.y;
                            let _e2581 = uniform_struct_0_1_.f6_.f0_[_e2526].f2_.y;
                            let _e2588 = uniform_struct_0_1_.f6_.f0_[_e2526].f3_.y;
                            let _e2601 = uniform_struct_0_1_.f6_.f0_[_e2526].f0_.z;
                            let _e2608 = uniform_struct_0_1_.f6_.f0_[_e2526].f1_.z;
                            let _e2615 = uniform_struct_0_1_.f6_.f0_[_e2526].f2_.z;
                            let _e2622 = uniform_struct_0_1_.f6_.f0_[_e2526].f3_.z;
                            let _e2635 = uniform_struct_0_1_.f6_.f0_[_e2526].f0_.w;
                            let _e2642 = uniform_struct_0_1_.f6_.f0_[_e2526].f1_.w;
                            let _e2649 = uniform_struct_0_1_.f6_.f0_[_e2526].f2_.w;
                            let _e2656 = uniform_struct_0_1_.f6_.f0_[_e2526].f3_.w;
                            let _e2662 = (_e2656 + (((_e369 * _e2635) + (_e370 * _e2642)) + (_e371 * _e2649)));
                            let _e2679 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2554 + (((_e369 * _e2533) + (_e370 * _e2540)) + (_e371 * _e2547))) / _e2662) * 0.5f) + 0.5f), (0.5f - (((_e2588 + (((_e369 * _e2567) + (_e370 * _e2574)) + (_e371 * _e2581))) / _e2662) * 0.5f))), _e2526, (((_e2622 + (((_e369 * _e2601) + (_e370 * _e2608)) + (_e371 * _e2615))) / _e2662) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2679, _e2505, select(_e2520, 1f, (_e2520 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2505;
                        }
                    } else {
                        if (bitcast<f32>(_e2272) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                        } else {
                            if ((_e2265 < 1.5f) & (_e2277 > 0.5f)) {
                                let _e2693 = storage_0_20_[_e1277];
                                let _e2696 = storage_0_20_[_e1282];
                                let _e2699 = storage_0_20_[_e1287];
                                let _e2701 = (_e369 - bitcast<f32>(_e2693));
                                let _e2703 = (_e370 - bitcast<f32>(_e2696));
                                let _e2705 = (_e371 - bitcast<f32>(_e2699));
                                let _e2706 = abs(_e2701);
                                let _e2707 = abs(_e2703);
                                let _e2709 = select(_e2706, _e2707, (_e2707 > _e2706));
                                let _e2710 = abs(_e2705);
                                let _e2715 = storage_0_20_[_e1305];
                                let _e2721 = select(bitcast<f32>(_e2715), 1f, (bitcast<f32>(_e2715) < 1f));
                                let _e2723 = (_e2721 + -0.1f);
                                let _e2731 = (((_e2721 / _e2723) - ((_e2721 * 0.1f) / (select(_e2709, _e2710, (_e2710 > _e2709)) * _e2723))) + -0.001f);
                                let _e2736 = storage_0_20_[(_e1271 | 3u)];
                                let _e2737 = bitcast<f32>(_e2736);
                                if (_e2737 > 0f) {
                                    let _e2740 = abs(_e2701);
                                    let _e2741 = abs(_e2703);
                                    let _e2742 = abs(_e2705);
                                    let _e2744 = select(_e2741, _e2742, (_e2742 > _e2741));
                                    let _e2746 = select(_e2740, _e2744, (_e2744 > _e2740));
                                    let _e2747 = -(_e2705);
                                    let _e2748 = -(_e2703);
                                    if ((_e2740 >= _e2741) & (_e2740 >= _e2742)) {
                                        if (_e2701 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2748;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2705;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2748;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2747;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e2741 >= _e2742)) {
                                            if (_e2705 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2748;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2701);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2748;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2701;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e2703 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2747;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2701;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2705;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2701;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e2786 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2788 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2790 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2795 = (((_e2788 / _e2746) * 0.5f) + 0.5f);
                                    let _e2800 = (((_e2786 / _e2746) * 0.5f) + 0.5f);
                                    let _e2805 = storage_0_20_[(_e1271 | 1u)];
                                    let _e2811 = storage_0_20_[(_e1271 | 2u)];
                                    let _e2815 = storage_0_20_[_e1855];
                                    let _e2816 = bitcast<f32>(_e2815);
                                    let _e2820 = (((_e2816 - _e2737) * 0.25f) / _e2737);
                                    let _e2822 = (1f - _e2820);
                                    let _e2824 = select(_e2795, _e2820, (_e2795 < _e2820));
                                    let _e2828 = select(_e2800, _e2820, (_e2800 < _e2820));
                                    let _e2841 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2790 * _e2816) + bitcast<f32>(_e2805)) + (select(_e2824, _e2822, (_e2824 > _e2822)) * _e2737)), ((select(_e2828, _e2822, (_e2828 > _e2822)) * _e2737) + bitcast<f32>(_e2811))), 0u, _e2731);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2841;
                                } else {
                                    let _e2845 = storage_0_20_[_e1855];
                                    let _e2851 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2701, _e2703, _e2705), u32(bitcast<f32>(_e2845)), _e2731);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2851;
                                }
                            } else {
                                let _e2857 = storage_0_20_[(_e1271 + 20u)];
                                let _e2863 = storage_0_20_[(_e1271 + 24u)];
                                let _e2869 = storage_0_20_[(_e1271 + 28u)];
                                let _e2875 = storage_0_20_[(_e1271 + 32u)];
                                let _e2887 = storage_0_20_[(_e1271 + 21u)];
                                let _e2893 = storage_0_20_[(_e1271 + 25u)];
                                let _e2899 = storage_0_20_[(_e1271 + 29u)];
                                let _e2905 = storage_0_20_[(_e1271 + 33u)];
                                let _e2917 = storage_0_20_[(_e1271 + 22u)];
                                let _e2923 = storage_0_20_[(_e1271 + 26u)];
                                let _e2929 = storage_0_20_[(_e1271 + 30u)];
                                let _e2935 = storage_0_20_[(_e1271 + 34u)];
                                let _e2947 = storage_0_20_[(_e1271 + 23u)];
                                let _e2953 = storage_0_20_[(_e1271 + 27u)];
                                let _e2959 = storage_0_20_[(_e1271 + 31u)];
                                let _e2965 = storage_0_20_[(_e1271 + 35u)];
                                let _e2972 = ((((_e369 * bitcast<f32>(_e2947)) + (_e370 * bitcast<f32>(_e2953))) + (_e371 * bitcast<f32>(_e2959))) + bitcast<f32>(_e2965));
                                let _e2977 = (((((((_e369 * bitcast<f32>(_e2857)) + (_e370 * bitcast<f32>(_e2863))) + (_e371 * bitcast<f32>(_e2869))) + bitcast<f32>(_e2875)) / _e2972) * 0.5f) + 0.5f);
                                let _e2982 = (0.5f - ((((((_e369 * bitcast<f32>(_e2887)) + (_e370 * bitcast<f32>(_e2893))) + (_e371 * bitcast<f32>(_e2899))) + bitcast<f32>(_e2905)) / _e2972) * 0.5f));
                                let _e2987 = storage_0_20_[(_e1271 | 3u)];
                                let _e2988 = bitcast<f32>(_e2987);
                                let _e2991 = storage_0_20_[_e1855];
                                if (_e2988 > 0f) {
                                    let _e3000 = storage_0_20_[(_e1271 | 1u)];
                                    let _e3006 = storage_0_20_[(_e1271 | 2u)];
                                    let _e3010 = storage_0_20_[_e1855];
                                    let _e3015 = (((bitcast<f32>(_e3010) - _e2988) * 0.25f) / _e2988);
                                    let _e3017 = (1f - _e3015);
                                    let _e3019 = select(_e2977, _e3015, (_e2977 < _e3015));
                                    let _e3023 = select(_e2982, _e3015, (_e2982 < _e3015));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3023, _e3017, (_e3023 > _e3017)) * _e2988) + bitcast<f32>(_e3006));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3019, _e3017, (_e3019 > _e3017)) * _e2988) + bitcast<f32>(_e3000));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e2991));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e2982;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e2977;
                                }
                                let _e3038 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3040 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3042 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3049 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3042, _e3040), _e3038, ((((((_e369 * bitcast<f32>(_e2917)) + (_e370 * bitcast<f32>(_e2923))) + (_e371 * bitcast<f32>(_e2929))) + bitcast<f32>(_e2935)) / _e2972) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e3049;
                            }
                        }
                    }
                    let _e3052 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3052, _e1240, (_e1240 < _e3052));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1240;
                }
                let _e3058 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3058;
                let _e3062 = storage_0_20_[_e1277];
                let _e3065 = storage_0_20_[_e1282];
                let _e3068 = storage_0_20_[_e1287];
                let _e3070 = (bitcast<f32>(_e3062) - _e369);
                let _e3072 = (bitcast<f32>(_e3065) - _e370);
                let _e3074 = (bitcast<f32>(_e3068) - _e371);
                let _e3077 = storage_0_20_[_e1271];
                let _e3083 = select(1f, 0f, (bitcast<f32>(_e3077) < 0.5f));
                let _e3086 = storage_0_20_[_e1361];
                let _e3089 = storage_0_20_[_e1366];
                let _e3092 = storage_0_20_[_e1371];
                let _e3093 = bitcast<f32>(_e3086);
                let _e3094 = bitcast<f32>(_e3089);
                let _e3095 = bitcast<f32>(_e3092);
                let _e3099 = (1f / length(vec3<f32>(_e3093, _e3094, _e3095)));
                let _e3106 = (1f / length(vec3<f32>(_e3070, _e3072, _e3074)));
                let _e3110 = mix((_e3099 * _e3093), (_e3070 * _e3106), _e3083);
                let _e3111 = mix((_e3099 * _e3094), (_e3072 * _e3106), _e3083);
                let _e3112 = mix((_e3099 * _e3095), (_e3074 * _e3106), _e3083);
                let _e3116 = (1f / length(vec3<f32>(_e3110, _e3111, _e3112)));
                let _e3117 = (_e3110 * _e3116);
                let _e3118 = (_e3111 * _e3116);
                let _e3119 = (_e3112 * _e3116);
                let _e3124 = ((_e379 + _e3117) + 0f);
                let _e3126 = ((_e380 + _e3118) + 0f);
                let _e3128 = ((_e381 + _e3119) + 0.000001f);
                let _e3132 = (1f / length(vec3<f32>(_e3124, _e3126, _e3128)));
                let _e3133 = (_e3132 * _e3124);
                let _e3134 = (_e3132 * _e3126);
                let _e3135 = (_e3132 * _e3128);
                let _e3138 = dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e3117, _e3118, _e3119));
                let _e3142 = select(_e3138, 0.000001f, (_e3138 < 0.000001f));
                if (_e3142 > 0.000001f) {
                    let _e3147 = dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e3133, _e3134, _e3135));
                    let _e3151 = select(_e3147, 0.000001f, (_e3147 < 0.000001f));
                    let _e3154 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e3133, _e3134, _e3135));
                    let _e3158 = select(_e3154, 0.000001f, (_e3154 < 0.000001f));
                    let _e3159 = mix(_e1094, _e958, _e944);
                    let _e3160 = mix(_e1094, _e959, _e944);
                    let _e3161 = mix(_e1094, _e960, _e944);
                    let _e3165 = pow(abs(0.85714287f), 5f);
                    let _e3169 = select(_e3165, -(_e3165), (0.85714287f < 0f));
                    let _e3171 = (1f - _e3159);
                    let _e3173 = (_e3159 + (_e3171 * _e3169));
                    let _e3175 = (1f - _e3160);
                    let _e3177 = (_e3160 + (_e3175 * _e3169));
                    let _e3179 = (1f - _e3161);
                    let _e3181 = (_e3161 + (_e3179 * _e3169));
                    let _e3186 = (1f - _e3158);
                    let _e3197 = ((_e3158 * pow(abs(_e3186), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3200 = pow(abs(_e3186), 5f);
                    let _e3204 = select(_e3200, -(_e3200), (_e3186 < 0f));
                    let _e3226 = mix(_e1094, _e958, _e944);
                    let _e3227 = mix(_e1094, _e959, _e944);
                    let _e3228 = mix(_e1094, _e960, _e944);
                    let _e3232 = pow(abs(0.85714287f), 5f);
                    let _e3236 = select(_e3232, -(_e3232), (0.85714287f < 0f));
                    let _e3238 = (1f - _e3226);
                    let _e3240 = (_e3226 + (_e3238 * _e3236));
                    let _e3242 = (1f - _e3227);
                    let _e3244 = (_e3227 + (_e3242 * _e3236));
                    let _e3246 = (1f - _e3228);
                    let _e3248 = (_e3228 + (_e3246 * _e3236));
                    let _e3262 = ((_e3158 * pow(abs(_e3186), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3265 = pow(abs(_e3186), 5f);
                    let _e3269 = select(_e3265, -(_e3265), (_e3186 < 0f));
                    let _e3292 = (_e1098 * sqrt(_e1105));
                    let _e3295 = (_e1100 * (_e1098 * sqrt(_e1105)));
                    let _e3298 = dot(vec3<f32>(_e3133, _e3134, _e3135), vec3<f32>(_e743, _e744, _e745));
                    let _e3301 = dot(vec3<f32>(_e3133, _e3134, _e3135), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e3303 = (_e3292 * _e3292);
                    let _e3306 = (_e3295 * _e3295);
                    let _e3309 = (_e3151 * _e3151);
                    let _e3310 = (_e3309 + (((_e3298 * _e3298) / _e3303) + ((_e3301 * _e3301) / _e3306)));
                    let _e3317 = (1f / (_e3310 * (((_e3292 * 3.1415927f) * _e3295) * _e3310)));
                    let _e3320 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                    let _e3323 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e3326 = dot(vec3<f32>(_e3117, _e3118, _e3119), vec3<f32>(_e743, _e744, _e745));
                    let _e3329 = dot(vec3<f32>(_e3117, _e3118, _e3119), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e3335 = (_e3142 * _e3142);
                    let _e3355 = (0.5f / max(((_e388 * sqrt(max((_e3335 + ((_e3303 * (_e3326 * _e3326)) + (_e3306 * (_e3329 * _e3329)))), 0.000001f))) + (_e3142 * sqrt(max((_e874 + ((_e3303 * (_e3320 * _e3320)) + (_e3306 * (_e3323 * _e3323)))), 0.000001f)))), 0.000001f));
                    let _e3374 = (1f / length(vec3<f32>(_e1111, _e1112, _e1113)));
                    let _e3381 = (_e3117 - (_e230 * _e3142));
                    let _e3382 = (_e3118 - (_e231 * _e3142));
                    let _e3383 = (_e3119 - (_e232 * _e3142));
                    let _e3387 = (1f / length(vec3<f32>(_e3381, _e3382, _e3383)));
                    let _e3393 = dot(vec3<f32>((_e1111 * _e3374), (_e1112 * _e3374), (_e1113 * _e3374)), vec3<f32>((_e3381 * _e3387), (_e3382 * _e3387), (_e3383 * _e3387)));
                    let _e3398 = acos(max(_e388, 0f));
                    let _e3401 = acos(max(_e3142, 0f));
                    let _e3425 = (max((1f - dot(vec3<f32>((max(((_e3159 + (_e3171 * _e3204)) - ((_e3173 - (_e3173 * _e1095)) * _e3197)), 0f) * _e946), (max(((_e3160 + (_e3175 * _e3204)) - ((_e3177 - (_e3177 * _e1096)) * _e3197)), 0f) * _e946), (max(((_e3161 + (_e3179 * _e3204)) - ((_e3181 - (_e3181 * _e1097)) * _e3197)), 0f) * _e946)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1122 * 0.5f) / (_e1122 + 0.57f))) + (tan(min(_e3398, _e3401)) * ((((_e1122 * 0.45f) / (_e1122 + 0.09f)) * select(0f, _e3393, (_e3393 > 0f))) * sin(max(_e3398, _e3401))))) * 0.31830987f));
                    let _e3438 = (_e1041 * ((_e931 * ((((max(((_e3226 + (_e3238 * _e3269)) - ((_e3240 - (_e3240 * _e1095)) * _e3262)), 0f) * _e946) * _e3317) * _e3355) * _e945)) + (_e931 * (((_e1116 * _e955) * _e3425) * _e945))));
                    let _e3439 = (_e1043 * ((_e936 * ((((max(((_e3227 + (_e3242 * _e3269)) - ((_e3244 - (_e3244 * _e1096)) * _e3262)), 0f) * _e946) * _e3317) * _e3355) * _e945)) + (_e936 * (((_e1116 * _e956) * _e3425) * _e945))));
                    let _e3440 = (_e1045 * ((_e941 * ((((max(((_e3228 + (_e3246 * _e3269)) - ((_e3248 - (_e3248 * _e1097)) * _e3262)), 0f) * _e946) * _e3317) * _e3355) * _e945)) + (_e941 * (((_e1116 * _e957) * _e3425) * _e945))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1254;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1252;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1250;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1248;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1246;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1244;
                    } else {
                        let _e3447 = mix(_e1094, _e958, _e944);
                        let _e3448 = mix(_e1094, _e959, _e944);
                        let _e3449 = mix(_e1094, _e960, _e944);
                        let _e3453 = pow(abs(0.85714287f), 5f);
                        let _e3457 = select(_e3453, -(_e3453), (0.85714287f < 0f));
                        let _e3459 = (1f - _e3447);
                        let _e3461 = (_e3447 + (_e3459 * _e3457));
                        let _e3463 = (1f - _e3448);
                        let _e3465 = (_e3448 + (_e3463 * _e3457));
                        let _e3467 = (1f - _e3449);
                        let _e3469 = (_e3449 + (_e3467 * _e3457));
                        let _e3483 = ((_e3158 * pow(abs(_e3186), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e3486 = pow(abs(_e3186), 5f);
                        let _e3490 = select(_e3486, -(_e3486), (_e3186 < 0f));
                        let _e3513 = (_e1098 * sqrt(_e1105));
                        let _e3516 = (_e1100 * (_e1098 * sqrt(_e1105)));
                        let _e3519 = dot(vec3<f32>(_e3133, _e3134, _e3135), vec3<f32>(_e743, _e744, _e745));
                        let _e3522 = dot(vec3<f32>(_e3133, _e3134, _e3135), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e3524 = (_e3513 * _e3513);
                        let _e3527 = (_e3516 * _e3516);
                        let _e3530 = (_e3309 + (((_e3519 * _e3519) / _e3524) + ((_e3522 * _e3522) / _e3527)));
                        let _e3537 = (1f / (_e3530 * (((_e3513 * 3.1415927f) * _e3516) * _e3530)));
                        let _e3540 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                        let _e3543 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e3546 = dot(vec3<f32>(_e3117, _e3118, _e3119), vec3<f32>(_e743, _e744, _e745));
                        let _e3549 = dot(vec3<f32>(_e3117, _e3118, _e3119), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e3574 = (0.5f / max(((_e388 * sqrt(max((_e3335 + ((_e3524 * (_e3546 * _e3546)) + (_e3527 * (_e3549 * _e3549)))), 0.000001f))) + (_e3142 * sqrt(max((_e874 + ((_e3524 * (_e3540 * _e3540)) + (_e3527 * (_e3543 * _e3543)))), 0.000001f)))), 0.000001f));
                        let _e3590 = (_e1041 * (_e931 * ((((max(((_e3447 + (_e3459 * _e3490)) - ((_e3461 - (_e3461 * _e1095)) * _e3483)), 0f) * _e946) * _e3537) * _e3574) * _e945)));
                        let _e3591 = (_e1043 * (_e936 * ((((max(((_e3448 + (_e3463 * _e3490)) - ((_e3465 - (_e3465 * _e1096)) * _e3483)), 0f) * _e946) * _e3537) * _e3574) * _e945)));
                        let _e3592 = (_e1045 * (_e941 * ((((max(((_e3449 + (_e3467 * _e3490)) - ((_e3469 - (_e3469 * _e1097)) * _e3483)), 0f) * _e946) * _e3537) * _e3574) * _e945)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1254 + (_e2257 * (_e3142 * _e3590)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1252 + (_e2259 * (_e3142 * _e3591)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1250 + (_e2261 * (_e3142 * _e3592)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1248 + (_e2257 * (_e3142 * (_e3438 - _e3590))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1246 + (_e2259 * (_e3142 * (_e3439 - _e3591))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1244 + (_e2261 * (_e3142 * (_e3440 - _e3592))));
                    }
                    let _e3621 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3623 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3625 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e3627 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3629 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3631 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e966 {
                        let _e3634 = pow(abs(_e3186), 5f);
                        let _e3642 = (_e1142 * sqrt(_e1149));
                        let _e3645 = (_e1144 * (_e1142 * sqrt(_e1149)));
                        let _e3648 = dot(vec3<f32>(_e3133, _e3134, _e3135), vec3<f32>(_e743, _e744, _e745));
                        let _e3651 = dot(vec3<f32>(_e3133, _e3134, _e3135), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e3653 = (_e3642 * _e3642);
                        let _e3656 = (_e3645 * _e3645);
                        let _e3659 = (_e3309 + (((_e3648 * _e3648) / _e3653) + ((_e3651 * _e3651) / _e3656)));
                        let _e3669 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                        let _e3672 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e3675 = dot(vec3<f32>(_e3117, _e3118, _e3119), vec3<f32>(_e743, _e744, _e745));
                        let _e3678 = dot(vec3<f32>(_e3117, _e3118, _e3119), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e3705 = ((_e1139 + ((1f - _e1139) * select(_e3634, -(_e3634), (_e3186 < 0f)))) * ((1f / (_e3659 * (((_e3642 * 3.1415927f) * _e3645) * _e3659))) * (0.5f / max(((_e388 * sqrt(max((_e3335 + ((_e3653 * (_e3675 * _e3675)) + (_e3656 * (_e3678 * _e3678)))), 0.000001f))) + (_e3142 * sqrt(max((_e874 + ((_e3653 * (_e3669 * _e3669)) + (_e3656 * (_e3672 * _e3672)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3705 * bitcast<f32>(_e645)) * _e942);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3705 * bitcast<f32>(_e650)) * _e942);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3705 * bitcast<f32>(_e655)) * _e942);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3722 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3724 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3726 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1153 <= 0f)) {
                        let _e3729 = (((_e1158 + -1f) * _e3309) + 1f);
                        let _e3750 = ((_e3158 * ((1f / ((_e1158 * (((1f / _e388) + (1f / _e3142)) + -2f)) + 1f)) * (_e1158 / ((_e3729 * _e3729) * 3.1415927f)))) / max(((_e388 * 4f) * _e3142), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3750 * bitcast<f32>(_e610)) * _e1153);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3750 * bitcast<f32>(_e615)) * _e1153);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3750 * bitcast<f32>(_e620)) * _e1153);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3767 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3769 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3771 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1168 <= 0f)) {
                        let _e3773 = (_e1098 * sqrt(_e1105));
                        if !((_e1169 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e520), 0.000001f))) / _e1169);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e525), 0.000001f))) / _e1169);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e530), 0.000001f))) / _e1169);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e3793 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e3795 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e3797 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e3800 = pow(abs(_e1190), 5f);
                        let _e3809 = (_e3773 * _e3773);
                        let _e3814 = ((_e3309 * (_e3809 + -1f)) + 1f);
                        let _e3820 = (1f - _e3809);
                        let _e3839 = ((1f - (_e1094 + ((1f - _e1094) * select(_e3800, -(_e3800), (_e1190 < 0f))))) * ((_e3809 / (_e3814 * (_e3814 * 3.1415927f))) * (0.5f / max(((_e388 * sqrt(max((_e3809 + (_e3335 * _e3820)), 0.000001f))) + (_e3142 * sqrt(max((_e3809 + (_e874 * _e3820)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1169 * -(_e3793))) * _e3839) * bitcast<f32>(_e520)) * _e1168);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1169 * -(_e3795))) * _e3839) * bitcast<f32>(_e525)) * _e1168);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1169 * -(_e3797))) * _e3839) * bitcast<f32>(_e530)) * _e1168);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3868 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3870 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3872 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e947 <= 0f)) {
                        let _e3877 = length(vec3<f32>((_e1111 - _e3381), (_e1112 - _e3382), (_e1113 - _e3383)));
                        let _e3879 = sqrt(3f);
                        let _e3902 = -(_e3877);
                        let _e3910 = (max(((clamp(((_e388 * _e3142) + (((_e878 + max((1f - _e3335), 0f)) - (_e3877 * _e3877)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e570)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1201 * bitcast<f32>(_e565)), 0.000001f)) * _e3879) * _e3902)) * _e3910) * _e961) * _e947);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1201 * bitcast<f32>(_e590)), 0.000001f)) * _e3879) * _e3902)) * _e3910) * _e962) * _e947);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1201 * bitcast<f32>(_e595)), 0.000001f)) * _e3879) * _e3902)) * _e3910) * _e963) * _e947);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3930 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3932 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3934 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1260 + (_e2257 * (_e3142 * (((_e3438 + _e3722) + (_e3767 + _e3868)) + _e3930))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1258 + (_e2259 * (_e3142 * (((_e3439 + _e3724) + (_e3769 + _e3870)) + _e3932))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1256 + (_e2261 * (_e3142 * (((_e3440 + _e3726) + (_e3771 + _e3872)) + _e3934))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3621;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3623;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3625;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3627;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3629;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3631;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1260;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1258;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1256;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1254;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1252;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1250;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1248;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1246;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1244;
                }
                let _e3975 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3975;
                let _e3978 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3978;
                let _e3981 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3981;
                let _e3984 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3984;
                let _e3987 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3987;
                let _e3990 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3990;
                let _e3993 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3993;
                let _e3996 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3996;
                let _e3999 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3999;
                let _e4002 = (_e1242 + 1u);
                if (_e4002 == _e1055) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3975;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3978;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3981;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3984;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3987;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3990;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3993;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3996;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3999;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3058;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3058;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4002;
                    diff_acc_u002e_sroa_u002e_9_ = _e3999;
                    diff_acc_u002e_sroa_u002e_6_ = _e3996;
                    diff_acc_u002e_sroa_u002e_0_ = _e3993;
                    spec_acc_u002e_sroa_u002e_9_ = _e3990;
                    spec_acc_u002e_sroa_u002e_6_ = _e3987;
                    spec_acc_u002e_sroa_u002e_0_ = _e3984;
                    lo_u002e_sroa_u002e_9_ = _e3981;
                    lo_u002e_sroa_u002e_6_ = _e3978;
                    lo_u002e_sroa_u002e_0_ = _e3975;
                    continue;
                }
            }
        }
        let _e4064 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4066 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4068 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4070 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4072 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4074 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4076 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4078 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4080 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4082 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4092 = uniform_struct_0_1_.f0_.x;
        let _e4096 = uniform_struct_0_1_.f0_.y;
        let _e4100 = uniform_struct_0_1_.f0_.z;
        let _e4104 = (_e24.x * (mix(_e955, (_e955 * _e946), _e944) * _e4092));
        let _e4105 = (_e24.x * (mix(_e956, (_e956 * _e946), _e944) * _e4096));
        let _e4106 = (_e24.x * (mix(_e957, (_e957 * _e946), _e944) * _e4100));
        let _e4107 = bitcast<f32>(_e680);
        if !((_e4107 <= 0f)) {
            let _e4114 = (_e4107 * bitcast<f32>(_e685));
            let _e4115 = (_e4107 * bitcast<f32>(_e690));
            let _e4116 = (_e4107 * bitcast<f32>(_e695));
            let _e4118 = (1f - _e388);
            let _e4121 = pow(abs(_e4118), 5f);
            let _e4131 = ((1f - _e942) + ((1f - select(_e4121, -(_e4121), (_e4118 < 0f))) * _e942));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4114 + ((((_e4114 * bitcast<f32>(_e645)) * _e4131) - _e4114) * _e942));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4115 + ((((_e4115 * bitcast<f32>(_e650)) * _e4131) - _e4115) * _e942));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4116 + ((((_e4116 * bitcast<f32>(_e655)) * _e4131) - _e4116) * _e942));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4160 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4162 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4164 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4165 = bitcast<f32>(_e475);
        let _e4170 = ((_e4165 + -1f) / (_e4165 + 1f));
        let _e4171 = (_e4170 * _e4170);
        let _e4179 = (dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e379, _e380, _e381)) * 2f);
        let _e4188 = uniform_struct_0_1_.f4_;
        let _e4193 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e230 * _e4179) - _e379), ((_e231 * _e4179) - _e380), ((_e232 * _e4179) - _e381)), (_e467 * _e4188));
        let _e4199 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e230, _e231, _e232));
        let _e4205 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e388, _e467));
        let _e4210 = uniform_struct_0_1_.f3_;
        let _e4212 = (1f - _e944);
        let _e4222 = (_e4193.x * ((mix(_e4171, _e958, _e944) * _e4205.x) + _e4205.y));
        let _e4223 = (_e4193.y * ((mix(_e4171, _e959, _e944) * _e4205.x) + _e4205.y));
        let _e4224 = (_e4193.z * ((mix(_e4171, _e960, _e944) * _e4205.x) + _e4205.y));
        let _e4228 = max((1f - _e4205.y), 0f);
        let _e4241 = (_e24.x * (_e4210 * (_e4222 + (((_e4212 * _e955) * _e4199.x) * _e4228))));
        let _e4242 = (_e24.x * (_e4210 * (_e4223 + (((_e4212 * _e956) * _e4199.y) * _e4228))));
        let _e4243 = (_e24.x * (_e4210 * (_e4224 + (((_e4212 * _e957) * _e4199.z) * _e4228))));
        let _e4244 = (_e4210 * _e4222);
        let _e4245 = (_e4210 * _e4223);
        let _e4246 = (_e4210 * _e4224);
        let _e4259 = !((bitcast<f32>(_e710) >= 0.5f));
        let _e4260 = select(_e4160, (((_e4064 + _e4104) + _e4160) + _e4241), _e4259);
        let _e4261 = select(_e4162, (((_e4066 + _e4105) + _e4162) + _e4242), _e4259);
        let _e4262 = select(_e4164, (((_e4068 + _e4106) + _e4164) + _e4243), _e4259);
        let _e4266 = ((_e4260 <= _e4260) && (0f <= 0f));
        if _e4266 {
            if (abs(_e4260) < 100000000000000000000f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e4260;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4276 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4280 = ((_e4261 <= _e4261) && (0f <= 0f));
        if _e4280 {
            if (abs(_e4261) < 100000000000000000000f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e4261;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4290 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4294 = ((_e4262 <= _e4262) && (0f <= 0f));
        if _e4294 {
            if (abs(_e4262) < 100000000000000000000f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e4262;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4304 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4266 {
            if !((abs(_e4260) < 100000000000000000000f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4325 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4280 {
            if !((abs(_e4261) < 100000000000000000000f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4337 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4294 {
            if !((abs(_e4262) < 100000000000000000000f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4349 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4351 = select(_e4349, _e4337, (_e4337 > _e4349));
        let _e4353 = select(_e4351, _e4325, (_e4325 > _e4351));
        let _e4364 = select(0f, 1f, (dot(vec3<f32>(_e4276, _e4290, _e4304), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4398 = (select(0f, 1f, (_e51 == 4u)) * _e467);
        let _e4402 = (select(0f, 1f, (_e51 == 5u)) * _e944);
        let _e4406 = (select(0f, 1f, (_e51 == 6u)) * _e4082);
        let _e4413 = ((_e4406 + (_e4402 + (_e4398 + ((_e88 * ((_e4076 + _e4104) + (_e4241 - _e4244))) + ((_e83 * _e4244) + ((_e78 * _e4070) + (_e73 * _e4276))))))) + (_e108 * mix(mix(_e4276, 1f, _e4364), 1f, _e4353)));
        let _e4414 = ((_e4406 + (_e4402 + (_e4398 + ((_e88 * ((_e4078 + _e4105) + (_e4242 - _e4245))) + ((_e83 * _e4245) + ((_e78 * _e4072) + (_e73 * _e4290))))))) + (_e108 * mix(mix(_e4290, 0f, _e4364), 0f, _e4353)));
        let _e4415 = ((_e4406 + (_e4402 + (_e4398 + ((_e88 * ((_e4080 + _e4106) + (_e4243 - _e4246))) + ((_e83 * _e4246) + ((_e78 * _e4074) + (_e73 * _e4304))))))) + (_e108 * mix(mix(_e4304, 0f, _e4364), 1f, _e4353)));
        let _e4423 = (((_e4413 * 0.2126f) + (_e4414 * 0.7152f)) + (_e4415 * 0.0722f));
        let _e4430 = (_e237 / (select(_e4423, 0f, (_e4423 < 0f)) + 1f));
        let _e4434 = (_e164 + (_e4413 * _e4430));
        out_u002e_3_ = _e4434;
        let _e4436 = (_e166 + (_e4414 * _e4430));
        out_u002e_6_ = _e4436;
        let _e4438 = (_e168 + (_e4415 * _e4430));
        out_u002e_9_ = _e4438;
        let _e4441 = (_e146 + (_e237 * _e711));
        out_u002e_191_ = _e4441;
        let _e4443 = (_e148 + _e4430);
        out_u002e_192_ = _e4443;
        let _e4449 = select(0f, 1f, (_e162 == 0u));
        let _e4450 = mix(_e170, _e4413, _e4449);
        out_u002e_0_ = _e4450;
        let _e4452 = mix(_e172, _e4414, _e4449);
        out_u002e_0_1 = _e4452;
        let _e4454 = mix(_e174, _e4415, _e4449);
        out_u002e_0_2 = _e4454;
        let _e4458 = (_e150 + (_e4449 * (_e711 - _e150)));
        out_u002e_0_3 = _e4458;
        let _e4461 = (_e162 + 1u);
        if (_e4461 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e4441;
            weight_u002e_sroa_u002e_0_ = _e4443;
            single_alpha_u002e_sroa_u002e_0_ = _e4458;
            covered_count_u002e_sroa_u002e_0_ = _e279;
            have_ref_u002e_sroa_u002e_0_ = select(_e154, _e237, (_e237 > _e154));
            disagree_acc_u002e_sroa_u002e_0_ = _e269;
            ref_depth_u002e_sroa_u002e_0_ = (_e158 + (_e244 * _e243));
            ref_id_u002e_sroa_u002e_0_ = select(_e160, _e193, _e240);
            s_u002e_sroa_u002e_0_ = _e4461;
            acc_u002e_sroa_u002e_0_ = _e4434;
            acc_u002e_sroa_u002e_4_ = _e4436;
            acc_u002e_sroa_u002e_7_ = _e4438;
            single_u002e_sroa_u002e_0_ = _e4450;
            single_u002e_sroa_u002e_4_ = _e4452;
            single_u002e_sroa_u002e_7_ = _e4454;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e176, _e230, _e243);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e178, _e231, _e243);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e180, _e232, _e243);
            continue;
        }
    }
    let _e4483 = out_u002e_16_;
    let _e4485 = out_u002e_15_;
    let _e4487 = out_u002e_192_;
    let _e4489 = out_u002e_3_;
    let _e4491 = out_u002e_6_;
    let _e4493 = out_u002e_9_;
    let _e4495 = out_u002e_0_;
    let _e4497 = out_u002e_0_1;
    let _e4499 = out_u002e_0_2;
    let _e4501 = out_u002e_191_;
    let _e4503 = out_u002e_0_3;
    let _e4508 = select(0f, 1f, (_e4483 == 0f));
    let _e4521 = select(0f, 1f, select(false, (select(1f, _e4485, (_e4485 < 1f)) == 0f), (_e4483 == 4f)));
    let _e4525 = (1f - select(_e4508, _e4521, (_e4521 > _e4508)));
    let _e4529 = select(_e4487, 0.000001f, (_e4487 < 0.000001f));
    let _e4531 = (1f / _e4529);
    fragment_out = vec4<f32>(mix(_e4495, (_e4489 * _e4531), _e4525), mix(_e4497, (_e4491 * _e4531), _e4525), mix(_e4499, (_e4493 * _e4531), _e4525), (_e4503 + (((_e4501 / _e4529) - _e4503) * _e4525)));
    let _e4545 = fragment_out;
    return _e4545;
}
