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
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _15_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_5_u002e_0_: f32;
    var _15_u002e_sroa_u002e_8_u002e_0_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var _4_u002e_sroa_u002e_0_u002e_0_: f32;
    var _5_u002e_sroa_u002e_0_u002e_0_: f32;
    var _5_u002e_sroa_u002e_6_u002e_0_: f32;
    var _5_u002e_sroa_u002e_9_u002e_0_: f32;
    var _6_u002e_sroa_u002e_0_u002e_0_: f32;
    var _6_u002e_sroa_u002e_6_u002e_0_: f32;
    var _6_u002e_sroa_u002e_9_u002e_0_: f32;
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
    var out_u002e_229_: f32;
    var out_u002e_230_: f32;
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
    var pull_u002e_sroa_u002e_0_u002e_0_: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_2: f32;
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
    var surface_u002e_sroa_u002e_0_u002e_0_: f32;
    var surface_u002e_sroa_u002e_6_u002e_0_: f32;
    var surface_u002e_sroa_u002e_9_u002e_0_: f32;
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
            let _e1099 = (1f - bitcast<f32>(_e480));
            let _e1104 = (2f / ((_e1099 * _e1099) + 1f));
            let _e1108 = (_e379 - (_e230 * _e388));
            let _e1109 = (_e380 - (_e231 * _e388));
            let _e1110 = (_e381 - (_e232 * _e388));
            let _e1112 = (1f - _e944);
            let _e1119 = bitcast<f32>(_e630);
            let _e1120 = (_e952 * _e952);
            let _e1123 = (_e1119 * _e1119);
            let _e1125 = (1f - bitcast<f32>(_e635));
            let _e1130 = (2f / ((_e1125 * _e1125) + 1f));
            let _e1134 = bitcast<f32>(_e600);
            let _e1138 = bitcast<f32>(_e605);
            let _e1139 = (_e1138 * _e1138);
            let _e1149 = bitcast<f32>(_e500);
            let _e1150 = bitcast<f32>(_e505);
            let _e1172 = select(0.999999f, (1f - _e384), _e386);
            let _e1183 = bitcast<f32>(_e560);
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
                let _e1222 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1224 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1226 = diff_acc_u002e_sroa_u002e_9_;
                let _e1228 = diff_acc_u002e_sroa_u002e_6_;
                let _e1230 = diff_acc_u002e_sroa_u002e_0_;
                let _e1232 = spec_acc_u002e_sroa_u002e_9_;
                let _e1234 = spec_acc_u002e_sroa_u002e_6_;
                let _e1236 = spec_acc_u002e_sroa_u002e_0_;
                let _e1238 = lo_u002e_sroa_u002e_9_;
                let _e1240 = lo_u002e_sroa_u002e_6_;
                let _e1242 = lo_u002e_sroa_u002e_0_;
                if (_e1224 < _e54) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1224;
                } else {
                    let _e1248 = storage_0_21_[(((_e1048 * _e48) - _e54) + _e1224)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1248;
                }
                let _e1251 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1253 = (_e1251 * 36u);
                let _e1256 = storage_0_20_[_e1253];
                let _e1257 = bitcast<f32>(_e1256);
                let _e1260 = storage_0_20_[_e1253];
                let _e1261 = bitcast<f32>(_e1260);
                let _e1263 = (_e1253 + 8u);
                let _e1266 = storage_0_20_[_e1263];
                let _e1268 = (_e1253 + 9u);
                let _e1271 = storage_0_20_[_e1268];
                let _e1273 = (_e1253 + 10u);
                let _e1276 = storage_0_20_[_e1273];
                if (_e1261 < 2.5f) {
                    surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1266);
                    surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1271);
                    surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1276);
                } else {
                    let _e1289 = storage_0_20_[(_e1253 | 1u)];
                    let _e1290 = bitcast<f32>(_e1289);
                    let _e1295 = storage_0_20_[(_e1253 | 2u)];
                    let _e1296 = bitcast<f32>(_e1295);
                    let _e1301 = storage_0_20_[(_e1253 | 3u)];
                    let _e1302 = bitcast<f32>(_e1301);
                    if (_e1261 < 4f) {
                        let _e1309 = storage_0_20_[(_e1253 + 4u)];
                        let _e1314 = storage_0_20_[(_e1253 + 5u)];
                        let _e1319 = storage_0_20_[(_e1253 + 6u)];
                        let _e1320 = bitcast<f32>(_e1309);
                        let _e1321 = bitcast<f32>(_e1314);
                        let _e1322 = bitcast<f32>(_e1319);
                        let _e1326 = (1f / length(vec3<f32>(_e1320, _e1321, _e1322)));
                        let _e1327 = (_e1326 * _e1320);
                        let _e1328 = (_e1326 * _e1321);
                        let _e1329 = (_e1326 * _e1322);
                        let _e1334 = storage_0_20_[(_e1253 + 17u)];
                        let _e1335 = bitcast<f32>(_e1334);
                        let _e1340 = storage_0_20_[(_e1253 + 18u)];
                        let _e1341 = bitcast<f32>(_e1340);
                        let _e1342 = bitcast<f32>(_e1266);
                        let _e1343 = bitcast<f32>(_e1271);
                        let _e1344 = bitcast<f32>(_e1276);
                        let _e1345 = (_e369 - _e1342);
                        let _e1346 = (_e370 - _e1343);
                        let _e1347 = (_e371 - _e1344);
                        let _e1351 = (1f / length(vec3<f32>(_e1290, _e1296, _e1302)));
                        let _e1352 = (_e1351 * _e1290);
                        let _e1353 = (_e1351 * _e1296);
                        let _e1354 = (_e1351 * _e1302);
                        let _e1359 = clamp(dot(vec3<f32>(_e1345, _e1346, _e1347), vec3<f32>(_e1327, _e1328, _e1329)), -(_e1335), _e1335);
                        let _e1364 = clamp(dot(vec3<f32>(_e1345, _e1346, _e1347), vec3<f32>(_e1352, _e1353, _e1354)), -(_e1341), _e1341);
                        surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1327 * _e1359) + (_e1352 * _e1364)) + _e1342);
                        surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1328 * _e1359) + (_e1353 * _e1364)) + _e1343);
                        surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1329 * _e1359) + (_e1354 * _e1364)) + _e1344);
                    } else {
                        let _e1384 = storage_0_20_[(_e1253 + 17u)];
                        let _e1388 = (1f / length(vec3<f32>(_e1290, _e1296, _e1302)));
                        let _e1389 = (_e1388 * _e1290);
                        let _e1390 = (_e1388 * _e1296);
                        let _e1391 = (_e1388 * _e1302);
                        let _e1392 = bitcast<f32>(_e1266);
                        let _e1393 = bitcast<f32>(_e1271);
                        let _e1394 = bitcast<f32>(_e1276);
                        let _e1395 = (_e369 - _e1392);
                        let _e1396 = (_e370 - _e1393);
                        let _e1397 = (_e371 - _e1394);
                        let _e1400 = dot(vec3<f32>(_e1395, _e1396, _e1397), vec3<f32>(_e1389, _e1390, _e1391));
                        let _e1404 = (_e1395 - (_e1400 * _e1389));
                        let _e1405 = (_e1396 - (_e1400 * _e1390));
                        let _e1406 = (_e1397 - (_e1400 * _e1391));
                        let _e1408 = length(vec3<f32>(_e1404, _e1405, _e1406));
                        if (_e1408 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1384) / _e1408), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e1419 = pull_u002e_sroa_u002e_0_u002e_0_2;
                        surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1404 * _e1419) + _e1392);
                        surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1405 * _e1419) + _e1393);
                        surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1406 * _e1419) + _e1394);
                    }
                }
                let _e1430 = surface_u002e_sroa_u002e_0_u002e_0_;
                let _e1432 = surface_u002e_sroa_u002e_6_u002e_0_;
                let _e1434 = surface_u002e_sroa_u002e_9_u002e_0_;
                let _e1439 = length(vec3<f32>((_e1430 - _e369), (_e1432 - _e370), (_e1434 - _e371)));
                let _e1441 = (_e1257 < 0.5f);
                let _e1444 = select(1f, 0f, _e1441);
                let _e1446 = (_e1253 + 16u);
                let _e1449 = storage_0_20_[_e1446];
                let _e1450 = bitcast<f32>(_e1449);
                let _e1462 = storage_0_20_[(_e1253 + 12u)];
                let _e1467 = storage_0_20_[(_e1253 + 13u)];
                let _e1472 = storage_0_20_[(_e1253 + 14u)];
                let _e1477 = storage_0_20_[(_e1253 + 15u)];
                let _e1478 = bitcast<f32>(_e1477);
                let _e1481 = storage_0_20_[_e1263];
                let _e1484 = storage_0_20_[_e1268];
                let _e1487 = storage_0_20_[_e1273];
                let _e1489 = (_e369 - bitcast<f32>(_e1481));
                let _e1491 = (_e370 - bitcast<f32>(_e1484));
                let _e1493 = (_e371 - bitcast<f32>(_e1487));
                let _e1497 = (1f / length(vec3<f32>(_e1489, _e1491, _e1493)));
                let _e1502 = (_e1253 + 4u);
                let _e1505 = storage_0_20_[_e1502];
                let _e1507 = (_e1253 + 5u);
                let _e1510 = storage_0_20_[_e1507];
                let _e1512 = (_e1253 + 6u);
                let _e1515 = storage_0_20_[_e1512];
                let _e1516 = bitcast<f32>(_e1505);
                let _e1517 = bitcast<f32>(_e1510);
                let _e1518 = bitcast<f32>(_e1515);
                let _e1522 = (1f / length(vec3<f32>(_e1516, _e1517, _e1518)));
                let _e1533 = select(1f, 0f, (_e1257 < 1.5f));
                let _e1539 = (_e1253 + 18u);
                let _e1542 = storage_0_20_[_e1539];
                let _e1545 = (_e1253 + 17u);
                let _e1548 = storage_0_20_[_e1545];
                let _e1552 = mix(1f, smoothstep(bitcast<f32>(_e1542), bitcast<f32>(_e1548), dot(vec3<f32>((_e1522 * _e1516), (_e1522 * _e1517), (_e1522 * _e1518)), vec3<f32>((_e1489 * _e1497), (_e1491 * _e1497), (_e1493 * _e1497)))), select(0f, _e1533, (_e1257 < 2.5f)));
                let _e1553 = (_e1439 * _e1439);
                let _e1568 = (mix(1f, (1f - smoothstep((_e1450 * 0.99f), _e1450, _e1439)), _e1444) * mix(1f, (1f / select(_e1553, 0.000001f, (_e1553 < 0.000001f))), _e1444));
                let _e1572 = (_e1552 * ((bitcast<f32>(_e1462) * _e1478) * _e1568));
                let _e1573 = (_e1552 * ((bitcast<f32>(_e1467) * _e1478) * _e1568));
                let _e1574 = (_e1552 * ((bitcast<f32>(_e1472) * _e1478) * _e1568));
                let _e1578 = select((1f - _e1533), 0f, _e1441);
                if (((1f - _e1444) * select(1f, 0f, (_e1450 < 0.5f))) > 0.5f) {
                    let _e1593 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1598 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1603 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1606 = dot(vec3<f32>((_e369 - _e37), (_e370 - _e41), (_e371 - _e45)), vec3<f32>(_e1593, _e1598, _e1603));
                    let _e1611 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1616 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1621 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1626 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1630 = uniform_struct_0_1_.f6_.f3_;
                    let _e1634 = select(1f, 0f, (_e1606 < _e1616));
                    let _e1638 = select(1f, 0f, (_e1606 < _e1621));
                    let _e1642 = select(1f, 0f, (_e1606 < _e1626));
                    let _e1645 = u32(((_e1634 + _e1638) + _e1642));
                    let _e1648 = mix(mix(mix(_e1616, _e1621, _e1634), _e1626, _e1638), _e1630, _e1642);
                    let _e1658 = uniform_struct_0_1_.f6_.f0_[_e1645].f0_.x;
                    let _e1665 = uniform_struct_0_1_.f6_.f0_[_e1645].f1_.x;
                    let _e1672 = uniform_struct_0_1_.f6_.f0_[_e1645].f2_.x;
                    let _e1679 = uniform_struct_0_1_.f6_.f0_[_e1645].f3_.x;
                    let _e1692 = uniform_struct_0_1_.f6_.f0_[_e1645].f0_.y;
                    let _e1699 = uniform_struct_0_1_.f6_.f0_[_e1645].f1_.y;
                    let _e1706 = uniform_struct_0_1_.f6_.f0_[_e1645].f2_.y;
                    let _e1713 = uniform_struct_0_1_.f6_.f0_[_e1645].f3_.y;
                    let _e1726 = uniform_struct_0_1_.f6_.f0_[_e1645].f0_.z;
                    let _e1733 = uniform_struct_0_1_.f6_.f0_[_e1645].f1_.z;
                    let _e1740 = uniform_struct_0_1_.f6_.f0_[_e1645].f2_.z;
                    let _e1747 = uniform_struct_0_1_.f6_.f0_[_e1645].f3_.z;
                    let _e1760 = uniform_struct_0_1_.f6_.f0_[_e1645].f0_.w;
                    let _e1767 = uniform_struct_0_1_.f6_.f0_[_e1645].f1_.w;
                    let _e1774 = uniform_struct_0_1_.f6_.f0_[_e1645].f2_.w;
                    let _e1781 = uniform_struct_0_1_.f6_.f0_[_e1645].f3_.w;
                    let _e1787 = (_e1781 + (((_e369 * _e1760) + (_e370 * _e1767)) + (_e371 * _e1774)));
                    let _e1804 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1679 + (((_e369 * _e1658) + (_e370 * _e1665)) + (_e371 * _e1672))) / _e1787) * 0.5f) + 0.5f), (0.5f - (((_e1713 + (((_e369 * _e1692) + (_e370 * _e1699)) + (_e371 * _e1706))) / _e1787) * 0.5f))), _e1645, (((_e1747 + (((_e369 * _e1726) + (_e370 * _e1733)) + (_e371 * _e1740))) / _e1787) + -0.001f));
                    if (_e1645 < 3u) {
                        let _e1809 = ((_e1648 - mix(mix(mix(_e1611, _e1616, _e1634), _e1621, _e1638), _e1626, _e1642)) * 0.08f);
                        let _e1815 = ((_e1648 - _e1606) / select(_e1809, 0.000001f, (_e1809 < 0.000001f)));
                        let _e1819 = select(_e1815, 0f, (_e1815 < 0f));
                        let _e1825 = (_e1645 + 1u);
                        let _e1832 = uniform_struct_0_1_.f6_.f0_[_e1825].f0_.x;
                        let _e1839 = uniform_struct_0_1_.f6_.f0_[_e1825].f1_.x;
                        let _e1846 = uniform_struct_0_1_.f6_.f0_[_e1825].f2_.x;
                        let _e1853 = uniform_struct_0_1_.f6_.f0_[_e1825].f3_.x;
                        let _e1866 = uniform_struct_0_1_.f6_.f0_[_e1825].f0_.y;
                        let _e1873 = uniform_struct_0_1_.f6_.f0_[_e1825].f1_.y;
                        let _e1880 = uniform_struct_0_1_.f6_.f0_[_e1825].f2_.y;
                        let _e1887 = uniform_struct_0_1_.f6_.f0_[_e1825].f3_.y;
                        let _e1900 = uniform_struct_0_1_.f6_.f0_[_e1825].f0_.z;
                        let _e1907 = uniform_struct_0_1_.f6_.f0_[_e1825].f1_.z;
                        let _e1914 = uniform_struct_0_1_.f6_.f0_[_e1825].f2_.z;
                        let _e1921 = uniform_struct_0_1_.f6_.f0_[_e1825].f3_.z;
                        let _e1934 = uniform_struct_0_1_.f6_.f0_[_e1825].f0_.w;
                        let _e1941 = uniform_struct_0_1_.f6_.f0_[_e1825].f1_.w;
                        let _e1948 = uniform_struct_0_1_.f6_.f0_[_e1825].f2_.w;
                        let _e1955 = uniform_struct_0_1_.f6_.f0_[_e1825].f3_.w;
                        let _e1961 = (_e1955 + (((_e369 * _e1934) + (_e370 * _e1941)) + (_e371 * _e1948)));
                        let _e1978 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1853 + (((_e369 * _e1832) + (_e370 * _e1839)) + (_e371 * _e1846))) / _e1961) * 0.5f) + 0.5f), (0.5f - (((_e1887 + (((_e369 * _e1866) + (_e370 * _e1873)) + (_e371 * _e1880))) / _e1961) * 0.5f))), _e1825, (((_e1921 + (((_e369 * _e1900) + (_e370 * _e1907)) + (_e371 * _e1914))) / _e1961) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1978, _e1804, select(_e1819, 1f, (_e1819 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1804;
                    }
                    let _e1983 = vis_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1572 * _e1983);
                    radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1573 * _e1983);
                    radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1574 * _e1983);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_0_ = _e1572;
                    radiance_u002e_sroa_u002e_12_u002e_0_ = _e1573;
                    radiance_u002e_sroa_u002e_20_u002e_0_ = _e1574;
                }
                let _e1994 = radiance_u002e_sroa_u002e_0_u002e_0_;
                let _e1996 = radiance_u002e_sroa_u002e_12_u002e_0_;
                let _e1998 = radiance_u002e_sroa_u002e_20_u002e_0_;
                let _e2000 = (_e1253 + 19u);
                let _e2003 = storage_0_20_[_e2000];
                if !((bitcast<f32>(_e2003) >= 0f)) {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1994;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1996;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1998;
                } else {
                    if !((_e1578 <= 0.5f)) {
                        radiance_u002e_sroa_u002e_0_u002e_1_ = _e1994;
                        radiance_u002e_sroa_u002e_12_u002e_1_ = _e1996;
                        radiance_u002e_sroa_u002e_20_u002e_1_ = _e1998;
                    } else {
                        let _e2021 = storage_0_20_[(_e1253 + 20u)];
                        let _e2027 = storage_0_20_[(_e1253 + 24u)];
                        let _e2033 = storage_0_20_[(_e1253 + 28u)];
                        let _e2039 = storage_0_20_[(_e1253 + 32u)];
                        let _e2051 = storage_0_20_[(_e1253 + 21u)];
                        let _e2057 = storage_0_20_[(_e1253 + 25u)];
                        let _e2063 = storage_0_20_[(_e1253 + 29u)];
                        let _e2069 = storage_0_20_[(_e1253 + 33u)];
                        let _e2081 = storage_0_20_[(_e1253 + 22u)];
                        let _e2087 = storage_0_20_[(_e1253 + 26u)];
                        let _e2093 = storage_0_20_[(_e1253 + 30u)];
                        let _e2099 = storage_0_20_[(_e1253 + 34u)];
                        let _e2111 = storage_0_20_[(_e1253 + 23u)];
                        let _e2117 = storage_0_20_[(_e1253 + 27u)];
                        let _e2123 = storage_0_20_[(_e1253 + 31u)];
                        let _e2129 = storage_0_20_[(_e1253 + 35u)];
                        let _e2136 = ((((_e369 * bitcast<f32>(_e2111)) + (_e370 * bitcast<f32>(_e2117))) + (_e371 * bitcast<f32>(_e2123))) + bitcast<f32>(_e2129));
                        let _e2141 = (((((((_e369 * bitcast<f32>(_e2021)) + (_e370 * bitcast<f32>(_e2027))) + (_e371 * bitcast<f32>(_e2033))) + bitcast<f32>(_e2039)) / _e2136) * 0.5f) + 0.5f);
                        let _e2146 = (0.5f - ((((((_e369 * bitcast<f32>(_e2051)) + (_e370 * bitcast<f32>(_e2057))) + (_e371 * bitcast<f32>(_e2063))) + bitcast<f32>(_e2069)) / _e2136) * 0.5f));
                        let _e2151 = storage_0_20_[(_e1253 | 3u)];
                        let _e2152 = bitcast<f32>(_e2151);
                        let _e2155 = storage_0_20_[_e2000];
                        if (_e2152 > 0f) {
                            let _e2164 = storage_0_20_[(_e1253 | 1u)];
                            let _e2170 = storage_0_20_[(_e1253 | 2u)];
                            let _e2174 = storage_0_20_[_e2000];
                            let _e2179 = (((bitcast<f32>(_e2174) - _e2152) * 0.25f) / _e2152);
                            let _e2181 = (1f - _e2179);
                            let _e2183 = select(_e2141, _e2179, (_e2141 < _e2179));
                            let _e2187 = select(_e2146, _e2179, (_e2146 < _e2179));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2187, _e2181, (_e2187 > _e2181)) * _e2152) + bitcast<f32>(_e2170));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2183, _e2181, (_e2183 > _e2181)) * _e2152) + bitcast<f32>(_e2164));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2155));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2146;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2141;
                        }
                        let _e2202 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2204 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2206 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2213 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2206, _e2204), _e2202, ((((((_e369 * bitcast<f32>(_e2081)) + (_e370 * bitcast<f32>(_e2087))) + (_e371 * bitcast<f32>(_e2093))) + bitcast<f32>(_e2099)) / _e2136) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1994 * _e2213);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1996 * _e2213);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1998 * _e2213);
                    }
                    let _e2221 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2223 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2225 = radiance_u002e_sroa_u002e_20_u002e_1_;
                    if (_e1578 > 0.5f) {
                        let _e2230 = storage_0_20_[_e1263];
                        let _e2233 = storage_0_20_[_e1268];
                        let _e2236 = storage_0_20_[_e1273];
                        let _e2238 = (_e369 - bitcast<f32>(_e2230));
                        let _e2240 = (_e370 - bitcast<f32>(_e2233));
                        let _e2242 = (_e371 - bitcast<f32>(_e2236));
                        let _e2243 = abs(_e2238);
                        let _e2244 = abs(_e2240);
                        let _e2246 = select(_e2243, _e2244, (_e2244 > _e2243));
                        let _e2247 = abs(_e2242);
                        let _e2252 = storage_0_20_[_e1446];
                        let _e2258 = select(bitcast<f32>(_e2252), 1f, (bitcast<f32>(_e2252) < 1f));
                        let _e2260 = (_e2258 + -0.1f);
                        let _e2268 = (((_e2258 / _e2260) - ((_e2258 * 0.1f) / (select(_e2246, _e2247, (_e2247 > _e2246)) * _e2260))) + -0.001f);
                        let _e2273 = storage_0_20_[(_e1253 | 3u)];
                        let _e2274 = bitcast<f32>(_e2273);
                        if (_e2274 > 0f) {
                            let _e2277 = abs(_e2238);
                            let _e2278 = abs(_e2240);
                            let _e2279 = abs(_e2242);
                            let _e2281 = select(_e2278, _e2279, (_e2279 > _e2278));
                            let _e2283 = select(_e2277, _e2281, (_e2281 > _e2277));
                            let _e2284 = -(_e2242);
                            let _e2285 = -(_e2240);
                            if ((_e2277 >= _e2278) & (_e2277 >= _e2279)) {
                                if (_e2238 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2285;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2242;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2285;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2284;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2278 >= _e2279)) {
                                    if (_e2242 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2285;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2238);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2285;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2238;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2240 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2284;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2238;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2242;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2238;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2323 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2325 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2327 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2332 = (((_e2325 / _e2283) * 0.5f) + 0.5f);
                            let _e2337 = (((_e2323 / _e2283) * 0.5f) + 0.5f);
                            let _e2342 = storage_0_20_[(_e1253 | 1u)];
                            let _e2348 = storage_0_20_[(_e1253 | 2u)];
                            let _e2352 = storage_0_20_[_e2000];
                            let _e2353 = bitcast<f32>(_e2352);
                            let _e2357 = (((_e2353 - _e2274) * 0.25f) / _e2274);
                            let _e2359 = (1f - _e2357);
                            let _e2361 = select(_e2332, _e2357, (_e2332 < _e2357));
                            let _e2365 = select(_e2337, _e2357, (_e2337 < _e2357));
                            let _e2378 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2327 * _e2353) + bitcast<f32>(_e2342)) + (select(_e2361, _e2359, (_e2361 > _e2359)) * _e2274)), ((select(_e2365, _e2359, (_e2365 > _e2359)) * _e2274) + bitcast<f32>(_e2348))), 0u, _e2268);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2378;
                        } else {
                            let _e2382 = storage_0_20_[_e2000];
                            let _e2388 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2238, _e2240, _e2242), u32(bitcast<f32>(_e2382)), _e2268);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2388;
                        }
                        let _e2391 = _0_u002e_sroa_u002e_0_u002e_0_3;
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2221 * _e2391);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2223 * _e2391);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2225 * _e2391);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2221;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2223;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2225;
                    }
                }
                let _e2402 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2404 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2406 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e51 == 6u) {
                    let _e2409 = storage_0_20_[_e1253];
                    let _e2410 = bitcast<f32>(_e2409);
                    let _e2413 = storage_0_20_[_e1446];
                    let _e2417 = storage_0_20_[_e2000];
                    let _e2422 = select(1f, 0f, (_e2410 < 0.5f));
                    if (((1f - _e2422) * select(1f, 0f, (bitcast<f32>(_e2413) < 0.5f))) > 0.5f) {
                        let _e2439 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2444 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2449 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2452 = dot(vec3<f32>((_e369 - _e37), (_e370 - _e41), (_e371 - _e45)), vec3<f32>(_e2439, _e2444, _e2449));
                        let _e2457 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2462 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2467 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2472 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2476 = uniform_struct_0_1_.f6_.f3_;
                        let _e2480 = select(1f, 0f, (_e2452 < _e2462));
                        let _e2484 = select(1f, 0f, (_e2452 < _e2467));
                        let _e2488 = select(1f, 0f, (_e2452 < _e2472));
                        let _e2491 = u32(((_e2480 + _e2484) + _e2488));
                        let _e2494 = mix(mix(mix(_e2462, _e2467, _e2480), _e2472, _e2484), _e2476, _e2488);
                        let _e2504 = uniform_struct_0_1_.f6_.f0_[_e2491].f0_.x;
                        let _e2511 = uniform_struct_0_1_.f6_.f0_[_e2491].f1_.x;
                        let _e2518 = uniform_struct_0_1_.f6_.f0_[_e2491].f2_.x;
                        let _e2525 = uniform_struct_0_1_.f6_.f0_[_e2491].f3_.x;
                        let _e2538 = uniform_struct_0_1_.f6_.f0_[_e2491].f0_.y;
                        let _e2545 = uniform_struct_0_1_.f6_.f0_[_e2491].f1_.y;
                        let _e2552 = uniform_struct_0_1_.f6_.f0_[_e2491].f2_.y;
                        let _e2559 = uniform_struct_0_1_.f6_.f0_[_e2491].f3_.y;
                        let _e2572 = uniform_struct_0_1_.f6_.f0_[_e2491].f0_.z;
                        let _e2579 = uniform_struct_0_1_.f6_.f0_[_e2491].f1_.z;
                        let _e2586 = uniform_struct_0_1_.f6_.f0_[_e2491].f2_.z;
                        let _e2593 = uniform_struct_0_1_.f6_.f0_[_e2491].f3_.z;
                        let _e2606 = uniform_struct_0_1_.f6_.f0_[_e2491].f0_.w;
                        let _e2613 = uniform_struct_0_1_.f6_.f0_[_e2491].f1_.w;
                        let _e2620 = uniform_struct_0_1_.f6_.f0_[_e2491].f2_.w;
                        let _e2627 = uniform_struct_0_1_.f6_.f0_[_e2491].f3_.w;
                        let _e2633 = (_e2627 + (((_e369 * _e2606) + (_e370 * _e2613)) + (_e371 * _e2620)));
                        let _e2650 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2525 + (((_e369 * _e2504) + (_e370 * _e2511)) + (_e371 * _e2518))) / _e2633) * 0.5f) + 0.5f), (0.5f - (((_e2559 + (((_e369 * _e2538) + (_e370 * _e2545)) + (_e371 * _e2552))) / _e2633) * 0.5f))), _e2491, (((_e2593 + (((_e369 * _e2572) + (_e370 * _e2579)) + (_e371 * _e2586))) / _e2633) + -0.001f));
                        if (_e2491 < 3u) {
                            let _e2655 = ((_e2494 - mix(mix(mix(_e2457, _e2462, _e2480), _e2467, _e2484), _e2472, _e2488)) * 0.08f);
                            let _e2661 = ((_e2494 - _e2452) / select(_e2655, 0.000001f, (_e2655 < 0.000001f)));
                            let _e2665 = select(_e2661, 0f, (_e2661 < 0f));
                            let _e2671 = (_e2491 + 1u);
                            let _e2678 = uniform_struct_0_1_.f6_.f0_[_e2671].f0_.x;
                            let _e2685 = uniform_struct_0_1_.f6_.f0_[_e2671].f1_.x;
                            let _e2692 = uniform_struct_0_1_.f6_.f0_[_e2671].f2_.x;
                            let _e2699 = uniform_struct_0_1_.f6_.f0_[_e2671].f3_.x;
                            let _e2712 = uniform_struct_0_1_.f6_.f0_[_e2671].f0_.y;
                            let _e2719 = uniform_struct_0_1_.f6_.f0_[_e2671].f1_.y;
                            let _e2726 = uniform_struct_0_1_.f6_.f0_[_e2671].f2_.y;
                            let _e2733 = uniform_struct_0_1_.f6_.f0_[_e2671].f3_.y;
                            let _e2746 = uniform_struct_0_1_.f6_.f0_[_e2671].f0_.z;
                            let _e2753 = uniform_struct_0_1_.f6_.f0_[_e2671].f1_.z;
                            let _e2760 = uniform_struct_0_1_.f6_.f0_[_e2671].f2_.z;
                            let _e2767 = uniform_struct_0_1_.f6_.f0_[_e2671].f3_.z;
                            let _e2780 = uniform_struct_0_1_.f6_.f0_[_e2671].f0_.w;
                            let _e2787 = uniform_struct_0_1_.f6_.f0_[_e2671].f1_.w;
                            let _e2794 = uniform_struct_0_1_.f6_.f0_[_e2671].f2_.w;
                            let _e2801 = uniform_struct_0_1_.f6_.f0_[_e2671].f3_.w;
                            let _e2807 = (_e2801 + (((_e369 * _e2780) + (_e370 * _e2787)) + (_e371 * _e2794)));
                            let _e2824 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2699 + (((_e369 * _e2678) + (_e370 * _e2685)) + (_e371 * _e2692))) / _e2807) * 0.5f) + 0.5f), (0.5f - (((_e2733 + (((_e369 * _e2712) + (_e370 * _e2719)) + (_e371 * _e2726))) / _e2807) * 0.5f))), _e2671, (((_e2767 + (((_e369 * _e2746) + (_e370 * _e2753)) + (_e371 * _e2760))) / _e2807) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_4 = mix(_e2824, _e2650, select(_e2665, 1f, (_e2665 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = _e2650;
                        }
                    } else {
                        if (bitcast<f32>(_e2417) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                        } else {
                            if ((_e2410 < 1.5f) & (_e2422 > 0.5f)) {
                                let _e2838 = storage_0_20_[_e1263];
                                let _e2841 = storage_0_20_[_e1268];
                                let _e2844 = storage_0_20_[_e1273];
                                let _e2846 = (_e369 - bitcast<f32>(_e2838));
                                let _e2848 = (_e370 - bitcast<f32>(_e2841));
                                let _e2850 = (_e371 - bitcast<f32>(_e2844));
                                let _e2851 = abs(_e2846);
                                let _e2852 = abs(_e2848);
                                let _e2854 = select(_e2851, _e2852, (_e2852 > _e2851));
                                let _e2855 = abs(_e2850);
                                let _e2860 = storage_0_20_[_e1446];
                                let _e2866 = select(bitcast<f32>(_e2860), 1f, (bitcast<f32>(_e2860) < 1f));
                                let _e2868 = (_e2866 + -0.1f);
                                let _e2876 = (((_e2866 / _e2868) - ((_e2866 * 0.1f) / (select(_e2854, _e2855, (_e2855 > _e2854)) * _e2868))) + -0.001f);
                                let _e2881 = storage_0_20_[(_e1253 | 3u)];
                                let _e2882 = bitcast<f32>(_e2881);
                                if (_e2882 > 0f) {
                                    let _e2885 = abs(_e2846);
                                    let _e2886 = abs(_e2848);
                                    let _e2887 = abs(_e2850);
                                    let _e2889 = select(_e2886, _e2887, (_e2887 > _e2886));
                                    let _e2891 = select(_e2885, _e2889, (_e2889 > _e2885));
                                    let _e2892 = -(_e2850);
                                    let _e2893 = -(_e2848);
                                    if ((_e2885 >= _e2886) & (_e2885 >= _e2887)) {
                                        if (_e2846 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2893;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2850;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2893;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2892;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e2886 >= _e2887)) {
                                            if (_e2850 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2893;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2846);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2893;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2846;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e2848 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2892;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2846;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2850;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2846;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e2931 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2933 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2935 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2940 = (((_e2933 / _e2891) * 0.5f) + 0.5f);
                                    let _e2945 = (((_e2931 / _e2891) * 0.5f) + 0.5f);
                                    let _e2950 = storage_0_20_[(_e1253 | 1u)];
                                    let _e2956 = storage_0_20_[(_e1253 | 2u)];
                                    let _e2960 = storage_0_20_[_e2000];
                                    let _e2961 = bitcast<f32>(_e2960);
                                    let _e2965 = (((_e2961 - _e2882) * 0.25f) / _e2882);
                                    let _e2967 = (1f - _e2965);
                                    let _e2969 = select(_e2940, _e2965, (_e2940 < _e2965));
                                    let _e2973 = select(_e2945, _e2965, (_e2945 < _e2965));
                                    let _e2986 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2935 * _e2961) + bitcast<f32>(_e2950)) + (select(_e2969, _e2967, (_e2969 > _e2967)) * _e2882)), ((select(_e2973, _e2967, (_e2973 > _e2967)) * _e2882) + bitcast<f32>(_e2956))), 0u, _e2876);
                                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e2986;
                                } else {
                                    let _e2990 = storage_0_20_[_e2000];
                                    let _e2996 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2846, _e2848, _e2850), u32(bitcast<f32>(_e2990)), _e2876);
                                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e2996;
                                }
                            } else {
                                let _e3002 = storage_0_20_[(_e1253 + 20u)];
                                let _e3008 = storage_0_20_[(_e1253 + 24u)];
                                let _e3014 = storage_0_20_[(_e1253 + 28u)];
                                let _e3020 = storage_0_20_[(_e1253 + 32u)];
                                let _e3032 = storage_0_20_[(_e1253 + 21u)];
                                let _e3038 = storage_0_20_[(_e1253 + 25u)];
                                let _e3044 = storage_0_20_[(_e1253 + 29u)];
                                let _e3050 = storage_0_20_[(_e1253 + 33u)];
                                let _e3062 = storage_0_20_[(_e1253 + 22u)];
                                let _e3068 = storage_0_20_[(_e1253 + 26u)];
                                let _e3074 = storage_0_20_[(_e1253 + 30u)];
                                let _e3080 = storage_0_20_[(_e1253 + 34u)];
                                let _e3092 = storage_0_20_[(_e1253 + 23u)];
                                let _e3098 = storage_0_20_[(_e1253 + 27u)];
                                let _e3104 = storage_0_20_[(_e1253 + 31u)];
                                let _e3110 = storage_0_20_[(_e1253 + 35u)];
                                let _e3117 = ((((_e369 * bitcast<f32>(_e3092)) + (_e370 * bitcast<f32>(_e3098))) + (_e371 * bitcast<f32>(_e3104))) + bitcast<f32>(_e3110));
                                let _e3122 = (((((((_e369 * bitcast<f32>(_e3002)) + (_e370 * bitcast<f32>(_e3008))) + (_e371 * bitcast<f32>(_e3014))) + bitcast<f32>(_e3020)) / _e3117) * 0.5f) + 0.5f);
                                let _e3127 = (0.5f - ((((((_e369 * bitcast<f32>(_e3032)) + (_e370 * bitcast<f32>(_e3038))) + (_e371 * bitcast<f32>(_e3044))) + bitcast<f32>(_e3050)) / _e3117) * 0.5f));
                                let _e3132 = storage_0_20_[(_e1253 | 3u)];
                                let _e3133 = bitcast<f32>(_e3132);
                                let _e3136 = storage_0_20_[_e2000];
                                if (_e3133 > 0f) {
                                    let _e3145 = storage_0_20_[(_e1253 | 1u)];
                                    let _e3151 = storage_0_20_[(_e1253 | 2u)];
                                    let _e3155 = storage_0_20_[_e2000];
                                    let _e3160 = (((bitcast<f32>(_e3155) - _e3133) * 0.25f) / _e3133);
                                    let _e3162 = (1f - _e3160);
                                    let _e3164 = select(_e3122, _e3160, (_e3122 < _e3160));
                                    let _e3168 = select(_e3127, _e3160, (_e3127 < _e3160));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3168, _e3162, (_e3168 > _e3162)) * _e3133) + bitcast<f32>(_e3151));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3164, _e3162, (_e3164 > _e3162)) * _e3133) + bitcast<f32>(_e3145));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3136));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3127;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3122;
                                }
                                let _e3183 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3185 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3187 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3194 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3187, _e3185), _e3183, ((((((_e369 * bitcast<f32>(_e3062)) + (_e370 * bitcast<f32>(_e3068))) + (_e371 * bitcast<f32>(_e3074))) + bitcast<f32>(_e3080)) / _e3117) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_4 = _e3194;
                            }
                        }
                    }
                    let _e3197 = _0_u002e_sroa_u002e_0_u002e_0_4;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3197, _e1222, (_e1222 < _e3197));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1222;
                }
                let _e3203 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3203;
                let _e3207 = storage_0_20_[_e1253];
                let _e3208 = bitcast<f32>(_e3207);
                let _e3211 = storage_0_20_[_e1253];
                let _e3212 = bitcast<f32>(_e3211);
                let _e3215 = storage_0_20_[_e1263];
                let _e3218 = storage_0_20_[_e1268];
                let _e3221 = storage_0_20_[_e1273];
                if (_e3212 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3215);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3218);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3221);
                } else {
                    let _e3234 = storage_0_20_[(_e1253 | 1u)];
                    let _e3235 = bitcast<f32>(_e3234);
                    let _e3240 = storage_0_20_[(_e1253 | 2u)];
                    let _e3241 = bitcast<f32>(_e3240);
                    let _e3246 = storage_0_20_[(_e1253 | 3u)];
                    let _e3247 = bitcast<f32>(_e3246);
                    if (_e3212 < 4f) {
                        let _e3252 = storage_0_20_[_e1502];
                        let _e3255 = storage_0_20_[_e1507];
                        let _e3258 = storage_0_20_[_e1512];
                        let _e3259 = bitcast<f32>(_e3252);
                        let _e3260 = bitcast<f32>(_e3255);
                        let _e3261 = bitcast<f32>(_e3258);
                        let _e3265 = (1f / length(vec3<f32>(_e3259, _e3260, _e3261)));
                        let _e3266 = (_e3265 * _e3259);
                        let _e3267 = (_e3265 * _e3260);
                        let _e3268 = (_e3265 * _e3261);
                        let _e3271 = storage_0_20_[_e1545];
                        let _e3272 = bitcast<f32>(_e3271);
                        let _e3275 = storage_0_20_[_e1539];
                        let _e3276 = bitcast<f32>(_e3275);
                        let _e3277 = bitcast<f32>(_e3215);
                        let _e3278 = bitcast<f32>(_e3218);
                        let _e3279 = bitcast<f32>(_e3221);
                        let _e3280 = (_e369 - _e3277);
                        let _e3281 = (_e370 - _e3278);
                        let _e3282 = (_e371 - _e3279);
                        let _e3286 = (1f / length(vec3<f32>(_e3235, _e3241, _e3247)));
                        let _e3287 = (_e3286 * _e3235);
                        let _e3288 = (_e3286 * _e3241);
                        let _e3289 = (_e3286 * _e3247);
                        let _e3294 = clamp(dot(vec3<f32>(_e3280, _e3281, _e3282), vec3<f32>(_e3266, _e3267, _e3268)), -(_e3272), _e3272);
                        let _e3299 = clamp(dot(vec3<f32>(_e3280, _e3281, _e3282), vec3<f32>(_e3287, _e3288, _e3289)), -(_e3276), _e3276);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3266 * _e3294) + (_e3287 * _e3299)) + _e3277);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3267 * _e3294) + (_e3288 * _e3299)) + _e3278);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3268 * _e3294) + (_e3289 * _e3299)) + _e3279);
                    } else {
                        let _e3317 = storage_0_20_[_e1545];
                        let _e3321 = (1f / length(vec3<f32>(_e3235, _e3241, _e3247)));
                        let _e3322 = (_e3321 * _e3235);
                        let _e3323 = (_e3321 * _e3241);
                        let _e3324 = (_e3321 * _e3247);
                        let _e3325 = bitcast<f32>(_e3215);
                        let _e3326 = bitcast<f32>(_e3218);
                        let _e3327 = bitcast<f32>(_e3221);
                        let _e3328 = (_e369 - _e3325);
                        let _e3329 = (_e370 - _e3326);
                        let _e3330 = (_e371 - _e3327);
                        let _e3333 = dot(vec3<f32>(_e3328, _e3329, _e3330), vec3<f32>(_e3322, _e3323, _e3324));
                        let _e3337 = (_e3328 - (_e3333 * _e3322));
                        let _e3338 = (_e3329 - (_e3333 * _e3323));
                        let _e3339 = (_e3330 - (_e3333 * _e3324));
                        let _e3341 = length(vec3<f32>(_e3337, _e3338, _e3339));
                        if (_e3341 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3317) / _e3341), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3352 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3337 * _e3352) + _e3325);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3338 * _e3352) + _e3326);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3339 * _e3352) + _e3327);
                    }
                }
                let _e3363 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3365 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3367 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3368 = (_e3363 - _e369);
                let _e3369 = (_e3365 - _e370);
                let _e3370 = (_e3367 - _e371);
                let _e3372 = length(vec3<f32>(_e3368, _e3369, _e3370));
                let _e3378 = (1f / select(_e3372, 0.000001f, (_e3372 < 0.000001f)));
                let _e3386 = select(1f, 0f, (_e3208 < 0.5f));
                let _e3389 = storage_0_20_[_e1502];
                let _e3392 = storage_0_20_[_e1507];
                let _e3395 = storage_0_20_[_e1512];
                let _e3396 = bitcast<f32>(_e3389);
                let _e3397 = bitcast<f32>(_e3392);
                let _e3398 = bitcast<f32>(_e3395);
                let _e3402 = (1f / length(vec3<f32>(_e3396, _e3397, _e3398)));
                let _e3411 = storage_0_20_[_e1253];
                let _e3412 = bitcast<f32>(_e3411);
                if (_e3412 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3421 = storage_0_20_[_e1545];
                    let _e3422 = bitcast<f32>(_e3421);
                    if (_e3412 < 4f) {
                        let _e3425 = storage_0_20_[_e1539];
                        let _e3426 = bitcast<f32>(_e3425);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3422 * _e3422) + (_e3426 * _e3426)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3422;
                    }
                }
                let _e3434 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3437 = (!((_e3208 < 2.5f)) & (_e3434 < 0.000001f));
                let _e3444 = mix(select((_e3402 * _e3396), 0f, _e3437), (_e3368 * _e3378), _e3386);
                let _e3445 = mix(select((_e3402 * _e3397), 0f, _e3437), (_e3369 * _e3378), _e3386);
                let _e3446 = mix(select((_e3402 * _e3398), 1f, _e3437), (_e3370 * _e3378), _e3386);
                let _e3450 = (1f / length(vec3<f32>(_e3444, _e3445, _e3446)));
                let _e3451 = (_e3444 * _e3450);
                let _e3452 = (_e3445 * _e3450);
                let _e3453 = (_e3446 * _e3450);
                let _e3456 = storage_0_20_[_e1253];
                let _e3457 = bitcast<f32>(_e3456);
                if (_e3457 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3466 = storage_0_20_[_e1545];
                    let _e3467 = bitcast<f32>(_e3466);
                    if (_e3457 < 4f) {
                        let _e3470 = storage_0_20_[_e1539];
                        let _e3471 = bitcast<f32>(_e3470);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3467 * _e3467) + (_e3471 * _e3471)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3467;
                    }
                }
                let _e3479 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3479 <= 0f)) {
                    let _e3485 = storage_0_20_[_e1253];
                    let _e3486 = bitcast<f32>(_e3485);
                    let _e3489 = storage_0_20_[_e1263];
                    let _e3492 = storage_0_20_[_e1268];
                    let _e3495 = storage_0_20_[_e1273];
                    if (_e3486 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3489);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3492);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3495);
                    } else {
                        let _e3508 = storage_0_20_[(_e1253 | 1u)];
                        let _e3509 = bitcast<f32>(_e3508);
                        let _e3514 = storage_0_20_[(_e1253 | 2u)];
                        let _e3515 = bitcast<f32>(_e3514);
                        let _e3520 = storage_0_20_[(_e1253 | 3u)];
                        let _e3521 = bitcast<f32>(_e3520);
                        if (_e3486 < 4f) {
                            let _e3526 = storage_0_20_[_e1502];
                            let _e3529 = storage_0_20_[_e1507];
                            let _e3532 = storage_0_20_[_e1512];
                            let _e3533 = bitcast<f32>(_e3526);
                            let _e3534 = bitcast<f32>(_e3529);
                            let _e3535 = bitcast<f32>(_e3532);
                            let _e3539 = (1f / length(vec3<f32>(_e3533, _e3534, _e3535)));
                            let _e3540 = (_e3539 * _e3533);
                            let _e3541 = (_e3539 * _e3534);
                            let _e3542 = (_e3539 * _e3535);
                            let _e3545 = storage_0_20_[_e1545];
                            let _e3546 = bitcast<f32>(_e3545);
                            let _e3549 = storage_0_20_[_e1539];
                            let _e3550 = bitcast<f32>(_e3549);
                            let _e3551 = bitcast<f32>(_e3489);
                            let _e3552 = bitcast<f32>(_e3492);
                            let _e3553 = bitcast<f32>(_e3495);
                            let _e3554 = (_e369 - _e3551);
                            let _e3555 = (_e370 - _e3552);
                            let _e3556 = (_e371 - _e3553);
                            let _e3560 = (1f / length(vec3<f32>(_e3509, _e3515, _e3521)));
                            let _e3561 = (_e3560 * _e3509);
                            let _e3562 = (_e3560 * _e3515);
                            let _e3563 = (_e3560 * _e3521);
                            let _e3568 = clamp(dot(vec3<f32>(_e3554, _e3555, _e3556), vec3<f32>(_e3540, _e3541, _e3542)), -(_e3546), _e3546);
                            let _e3573 = clamp(dot(vec3<f32>(_e3554, _e3555, _e3556), vec3<f32>(_e3561, _e3562, _e3563)), -(_e3550), _e3550);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3540 * _e3568) + (_e3561 * _e3573)) + _e3551);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3541 * _e3568) + (_e3562 * _e3573)) + _e3552);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3542 * _e3568) + (_e3563 * _e3573)) + _e3553);
                        } else {
                            let _e3591 = storage_0_20_[_e1545];
                            let _e3595 = (1f / length(vec3<f32>(_e3509, _e3515, _e3521)));
                            let _e3596 = (_e3595 * _e3509);
                            let _e3597 = (_e3595 * _e3515);
                            let _e3598 = (_e3595 * _e3521);
                            let _e3599 = bitcast<f32>(_e3489);
                            let _e3600 = bitcast<f32>(_e3492);
                            let _e3601 = bitcast<f32>(_e3495);
                            let _e3602 = (_e369 - _e3599);
                            let _e3603 = (_e370 - _e3600);
                            let _e3604 = (_e371 - _e3601);
                            let _e3607 = dot(vec3<f32>(_e3602, _e3603, _e3604), vec3<f32>(_e3596, _e3597, _e3598));
                            let _e3611 = (_e3602 - (_e3607 * _e3596));
                            let _e3612 = (_e3603 - (_e3607 * _e3597));
                            let _e3613 = (_e3604 - (_e3607 * _e3598));
                            let _e3615 = length(vec3<f32>(_e3611, _e3612, _e3613));
                            if (_e3615 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3591) / _e3615), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3626 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3611 * _e3626) + _e3599);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3612 * _e3626) + _e3600);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3613 * _e3626) + _e3601);
                        }
                    }
                    let _e3637 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3639 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3641 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3646 = length(vec3<f32>((_e3637 - _e369), (_e3639 - _e370), (_e3641 - _e371)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3479 / select(_e3646, 0.000001f, (_e3646 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3659 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3664 = ((_e379 + _e3451) + 0f);
                let _e3666 = ((_e380 + _e3452) + 0f);
                let _e3668 = ((_e381 + _e3453) + 0.000001f);
                let _e3672 = (1f / length(vec3<f32>(_e3664, _e3666, _e3668)));
                let _e3673 = (_e3664 * _e3672);
                let _e3674 = (_e3666 * _e3672);
                let _e3675 = (_e3668 * _e3672);
                let _e3678 = dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e3451, _e3452, _e3453));
                let _e3682 = select(_e3678, 0.000001f, (_e3678 < 0.000001f));
                if (_e3682 > 0.000001f) {
                    let _e3685 = (_e467 + _e3659);
                    let _e3689 = select(1f, _e3685, (_e3685 < 1f));
                    let _e3692 = dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e3673, _e3674, _e3675));
                    let _e3696 = select(_e3692, 0.000001f, (_e3692 < 0.000001f));
                    let _e3699 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e3673, _e3674, _e3675));
                    let _e3703 = select(_e3699, 0.000001f, (_e3699 < 0.000001f));
                    let _e3704 = mix(_e1094, _e958, _e944);
                    let _e3705 = mix(_e1094, _e959, _e944);
                    let _e3706 = mix(_e1094, _e960, _e944);
                    let _e3710 = pow(abs(0.85714287f), 5f);
                    let _e3714 = select(_e3710, -(_e3710), (0.85714287f < 0f));
                    let _e3716 = (1f - _e3704);
                    let _e3718 = (_e3704 + (_e3716 * _e3714));
                    let _e3720 = (1f - _e3705);
                    let _e3722 = (_e3705 + (_e3720 * _e3714));
                    let _e3724 = (1f - _e3706);
                    let _e3726 = (_e3706 + (_e3724 * _e3714));
                    let _e3731 = (1f - _e3703);
                    let _e3742 = ((_e3703 * pow(abs(_e3731), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3745 = pow(abs(_e3731), 5f);
                    let _e3749 = select(_e3745, -(_e3745), (_e3731 < 0f));
                    let _e3771 = mix(_e1094, _e958, _e944);
                    let _e3772 = mix(_e1094, _e959, _e944);
                    let _e3773 = mix(_e1094, _e960, _e944);
                    let _e3777 = pow(abs(0.85714287f), 5f);
                    let _e3781 = select(_e3777, -(_e3777), (0.85714287f < 0f));
                    let _e3783 = (1f - _e3771);
                    let _e3785 = (_e3771 + (_e3783 * _e3781));
                    let _e3787 = (1f - _e3772);
                    let _e3789 = (_e3772 + (_e3787 * _e3781));
                    let _e3791 = (1f - _e3773);
                    let _e3793 = (_e3773 + (_e3791 * _e3781));
                    let _e3807 = ((_e3703 * pow(abs(_e3731), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3810 = pow(abs(_e3731), 5f);
                    let _e3814 = select(_e3810, -(_e3810), (_e3731 < 0f));
                    let _e3836 = (_e3689 * _e3689);
                    let _e3838 = (_e3836 * sqrt(_e1104));
                    let _e3841 = (_e1099 * (_e3836 * sqrt(_e1104)));
                    let _e3844 = dot(vec3<f32>(_e3673, _e3674, _e3675), vec3<f32>(_e743, _e744, _e745));
                    let _e3847 = dot(vec3<f32>(_e3673, _e3674, _e3675), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e3849 = (_e3838 * _e3838);
                    let _e3852 = (_e3841 * _e3841);
                    let _e3855 = (_e3696 * _e3696);
                    let _e3856 = (_e3855 + (((_e3844 * _e3844) / _e3849) + ((_e3847 * _e3847) / _e3852)));
                    let _e3863 = (1f / (_e3856 * (((_e3838 * 3.1415927f) * _e3841) * _e3856)));
                    let _e3866 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                    let _e3869 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e3872 = dot(vec3<f32>(_e3451, _e3452, _e3453), vec3<f32>(_e743, _e744, _e745));
                    let _e3875 = dot(vec3<f32>(_e3451, _e3452, _e3453), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e3881 = (_e3682 * _e3682);
                    let _e3901 = (0.5f / max(((_e388 * sqrt(max((_e3881 + ((_e3849 * (_e3872 * _e3872)) + (_e3852 * (_e3875 * _e3875)))), 0.000001f))) + (_e3682 * sqrt(max((_e874 + ((_e3849 * (_e3866 * _e3866)) + (_e3852 * (_e3869 * _e3869)))), 0.000001f)))), 0.000001f));
                    let _e3918 = select(_e3689, _e1086, (_e3689 < _e1086));
                    let _e3922 = (1f / length(vec3<f32>(_e1108, _e1109, _e1110)));
                    let _e3929 = (_e3451 - (_e230 * _e3682));
                    let _e3930 = (_e3452 - (_e231 * _e3682));
                    let _e3931 = (_e3453 - (_e232 * _e3682));
                    let _e3935 = (1f / length(vec3<f32>(_e3929, _e3930, _e3931)));
                    let _e3941 = dot(vec3<f32>((_e1108 * _e3922), (_e1109 * _e3922), (_e1110 * _e3922)), vec3<f32>((_e3929 * _e3935), (_e3930 * _e3935), (_e3931 * _e3935)));
                    let _e3948 = max((_e3918 * _e3918), 0.000001f);
                    let _e3949 = (_e3948 * _e3948);
                    let _e3962 = acos(max(_e388, 0f));
                    let _e3965 = acos(max(_e3682, 0f));
                    let _e3989 = (max((1f - dot(vec3<f32>((max(((_e3704 + (_e3716 * _e3749)) - ((_e3718 - (_e3718 * _e1095)) * _e3742)), 0f) * _e946), (max(((_e3705 + (_e3720 * _e3749)) - ((_e3722 - (_e3722 * _e1096)) * _e3742)), 0f) * _e946), (max(((_e3706 + (_e3724 * _e3749)) - ((_e3726 - (_e3726 * _e1097)) * _e3742)), 0f) * _e946)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e3949 * 0.5f) / (_e3949 + 0.57f))) + (tan(min(_e3962, _e3965)) * ((((_e3949 * 0.45f) / (_e3949 + 0.09f)) * select(0f, _e3941, (_e3941 > 0f))) * sin(max(_e3962, _e3965))))) * 0.31830987f));
                    let _e4002 = (_e1041 * ((_e931 * ((((max(((_e3771 + (_e3783 * _e3814)) - ((_e3785 - (_e3785 * _e1095)) * _e3807)), 0f) * _e946) * _e3863) * _e3901) * _e945)) + (_e931 * (((_e1112 * _e955) * _e3989) * _e945))));
                    let _e4003 = (_e1043 * ((_e936 * ((((max(((_e3772 + (_e3787 * _e3814)) - ((_e3789 - (_e3789 * _e1096)) * _e3807)), 0f) * _e946) * _e3863) * _e3901) * _e945)) + (_e936 * (((_e1112 * _e956) * _e3989) * _e945))));
                    let _e4004 = (_e1045 * ((_e941 * ((((max(((_e3773 + (_e3791 * _e3814)) - ((_e3793 - (_e3793 * _e1097)) * _e3807)), 0f) * _e946) * _e3863) * _e3901) * _e945)) + (_e941 * (((_e1112 * _e957) * _e3989) * _e945))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1236;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1234;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1232;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1230;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1228;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1226;
                    } else {
                        let _e4011 = mix(_e1094, _e958, _e944);
                        let _e4012 = mix(_e1094, _e959, _e944);
                        let _e4013 = mix(_e1094, _e960, _e944);
                        let _e4017 = pow(abs(0.85714287f), 5f);
                        let _e4021 = select(_e4017, -(_e4017), (0.85714287f < 0f));
                        let _e4023 = (1f - _e4011);
                        let _e4025 = (_e4011 + (_e4023 * _e4021));
                        let _e4027 = (1f - _e4012);
                        let _e4029 = (_e4012 + (_e4027 * _e4021));
                        let _e4031 = (1f - _e4013);
                        let _e4033 = (_e4013 + (_e4031 * _e4021));
                        let _e4047 = ((_e3703 * pow(abs(_e3731), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4050 = pow(abs(_e3731), 5f);
                        let _e4054 = select(_e4050, -(_e4050), (_e3731 < 0f));
                        let _e4077 = (_e3836 * sqrt(_e1104));
                        let _e4080 = (_e1099 * (_e3836 * sqrt(_e1104)));
                        let _e4083 = dot(vec3<f32>(_e3673, _e3674, _e3675), vec3<f32>(_e743, _e744, _e745));
                        let _e4086 = dot(vec3<f32>(_e3673, _e3674, _e3675), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4088 = (_e4077 * _e4077);
                        let _e4091 = (_e4080 * _e4080);
                        let _e4094 = (_e3855 + (((_e4083 * _e4083) / _e4088) + ((_e4086 * _e4086) / _e4091)));
                        let _e4101 = (1f / (_e4094 * (((_e4077 * 3.1415927f) * _e4080) * _e4094)));
                        let _e4104 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                        let _e4107 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4110 = dot(vec3<f32>(_e3451, _e3452, _e3453), vec3<f32>(_e743, _e744, _e745));
                        let _e4113 = dot(vec3<f32>(_e3451, _e3452, _e3453), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4138 = (0.5f / max(((_e388 * sqrt(max((_e3881 + ((_e4088 * (_e4110 * _e4110)) + (_e4091 * (_e4113 * _e4113)))), 0.000001f))) + (_e3682 * sqrt(max((_e874 + ((_e4088 * (_e4104 * _e4104)) + (_e4091 * (_e4107 * _e4107)))), 0.000001f)))), 0.000001f));
                        let _e4154 = (_e1041 * (_e931 * ((((max(((_e4011 + (_e4023 * _e4054)) - ((_e4025 - (_e4025 * _e1095)) * _e4047)), 0f) * _e946) * _e4101) * _e4138) * _e945)));
                        let _e4155 = (_e1043 * (_e936 * ((((max(((_e4012 + (_e4027 * _e4054)) - ((_e4029 - (_e4029 * _e1096)) * _e4047)), 0f) * _e946) * _e4101) * _e4138) * _e945)));
                        let _e4156 = (_e1045 * (_e941 * ((((max(((_e4013 + (_e4031 * _e4054)) - ((_e4033 - (_e4033 * _e1097)) * _e4047)), 0f) * _e946) * _e4101) * _e4138) * _e945)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1236 + (_e2402 * (_e3682 * _e4154)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1234 + (_e2404 * (_e3682 * _e4155)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1232 + (_e2406 * (_e3682 * _e4156)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1230 + (_e2402 * (_e3682 * (_e4002 - _e4154))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1228 + (_e2404 * (_e3682 * (_e4003 - _e4155))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1226 + (_e2406 * (_e3682 * (_e4004 - _e4156))));
                    }
                    let _e4185 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4187 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4189 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4191 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4193 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4195 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e966 {
                        let _e4198 = pow(abs(_e3731), 5f);
                        let _e4206 = (_e1123 * sqrt(_e1130));
                        let _e4209 = (_e1125 * (_e1123 * sqrt(_e1130)));
                        let _e4212 = dot(vec3<f32>(_e3673, _e3674, _e3675), vec3<f32>(_e743, _e744, _e745));
                        let _e4215 = dot(vec3<f32>(_e3673, _e3674, _e3675), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4217 = (_e4206 * _e4206);
                        let _e4220 = (_e4209 * _e4209);
                        let _e4223 = (_e3855 + (((_e4212 * _e4212) / _e4217) + ((_e4215 * _e4215) / _e4220)));
                        let _e4233 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                        let _e4236 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4239 = dot(vec3<f32>(_e3451, _e3452, _e3453), vec3<f32>(_e743, _e744, _e745));
                        let _e4242 = dot(vec3<f32>(_e3451, _e3452, _e3453), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4269 = ((_e1120 + ((1f - _e1120) * select(_e4198, -(_e4198), (_e3731 < 0f)))) * ((1f / (_e4223 * (((_e4206 * 3.1415927f) * _e4209) * _e4223))) * (0.5f / max(((_e388 * sqrt(max((_e3881 + ((_e4217 * (_e4239 * _e4239)) + (_e4220 * (_e4242 * _e4242)))), 0.000001f))) + (_e3682 * sqrt(max((_e874 + ((_e4217 * (_e4233 * _e4233)) + (_e4220 * (_e4236 * _e4236)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4269 * bitcast<f32>(_e645)) * _e942);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4269 * bitcast<f32>(_e650)) * _e942);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4269 * bitcast<f32>(_e655)) * _e942);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4286 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4288 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4290 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1134 <= 0f)) {
                        let _e4293 = (((_e1139 + -1f) * _e3855) + 1f);
                        let _e4314 = ((_e3703 * ((1f / ((_e1139 * (((1f / _e388) + (1f / _e3682)) + -2f)) + 1f)) * (_e1139 / ((_e4293 * _e4293) * 3.1415927f)))) / max(((_e388 * 4f) * _e3682), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4314 * bitcast<f32>(_e610)) * _e1134);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4314 * bitcast<f32>(_e615)) * _e1134);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4314 * bitcast<f32>(_e620)) * _e1134);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4331 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4333 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4335 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1149 <= 0f)) {
                        let _e4337 = ((_e467 * _e467) * sqrt(_e1104));
                        if !((_e1150 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e520), 0.000001f))) / _e1150);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e525), 0.000001f))) / _e1150);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e530), 0.000001f))) / _e1150);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4357 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4359 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4361 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4364 = pow(abs(_e1172), 5f);
                        let _e4373 = (_e4337 * _e4337);
                        let _e4378 = ((_e3855 * (_e4373 + -1f)) + 1f);
                        let _e4384 = (1f - _e4373);
                        let _e4403 = ((1f - (_e1094 + ((1f - _e1094) * select(_e4364, -(_e4364), (_e1172 < 0f))))) * ((_e4373 / (_e4378 * (_e4378 * 3.1415927f))) * (0.5f / max(((_e388 * sqrt(max((_e4373 + (_e3881 * _e4384)), 0.000001f))) + (_e3682 * sqrt(max((_e4373 + (_e874 * _e4384)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1150 * -(_e4357))) * _e4403) * bitcast<f32>(_e520)) * _e1149);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1150 * -(_e4359))) * _e4403) * bitcast<f32>(_e525)) * _e1149);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1150 * -(_e4361))) * _e4403) * bitcast<f32>(_e530)) * _e1149);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4432 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4434 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4436 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e947 <= 0f)) {
                        let _e4441 = length(vec3<f32>((_e1108 - _e3929), (_e1109 - _e3930), (_e1110 - _e3931)));
                        let _e4443 = sqrt(3f);
                        let _e4466 = -(_e4441);
                        let _e4474 = (max(((clamp(((_e388 * _e3682) + (((_e878 + max((1f - _e3881), 0f)) - (_e4441 * _e4441)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e570)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1183 * bitcast<f32>(_e565)), 0.000001f)) * _e4443) * _e4466)) * _e4474) * _e961) * _e947);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1183 * bitcast<f32>(_e590)), 0.000001f)) * _e4443) * _e4466)) * _e4474) * _e962) * _e947);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1183 * bitcast<f32>(_e595)), 0.000001f)) * _e4443) * _e4466)) * _e4474) * _e963) * _e947);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4494 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4496 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4498 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1242 + (_e2402 * (_e3682 * (((_e4002 + _e4286) + (_e4331 + _e4432)) + _e4494))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1240 + (_e2404 * (_e3682 * (((_e4003 + _e4288) + (_e4333 + _e4434)) + _e4496))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1238 + (_e2406 * (_e3682 * (((_e4004 + _e4290) + (_e4335 + _e4436)) + _e4498))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4185;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4187;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4189;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4191;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4193;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4195;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1242;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1240;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1238;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1236;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1234;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1232;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1230;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1228;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1226;
                }
                let _e4539 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4539;
                let _e4542 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4542;
                let _e4545 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4545;
                let _e4548 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4548;
                let _e4551 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4551;
                let _e4554 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4554;
                let _e4557 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4557;
                let _e4560 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4560;
                let _e4563 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4563;
                let _e4566 = (_e1224 + 1u);
                if (_e4566 == _e1055) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4539;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4542;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4545;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4548;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4551;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4554;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4557;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4560;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4563;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3203;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3203;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4566;
                    diff_acc_u002e_sroa_u002e_9_ = _e4563;
                    diff_acc_u002e_sroa_u002e_6_ = _e4560;
                    diff_acc_u002e_sroa_u002e_0_ = _e4557;
                    spec_acc_u002e_sroa_u002e_9_ = _e4554;
                    spec_acc_u002e_sroa_u002e_6_ = _e4551;
                    spec_acc_u002e_sroa_u002e_0_ = _e4548;
                    lo_u002e_sroa_u002e_9_ = _e4545;
                    lo_u002e_sroa_u002e_6_ = _e4542;
                    lo_u002e_sroa_u002e_0_ = _e4539;
                    continue;
                }
            }
        }
        let _e4628 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4630 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4632 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4634 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4636 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4638 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4640 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4642 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4644 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4646 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4656 = uniform_struct_0_1_.f0_.x;
        let _e4660 = uniform_struct_0_1_.f0_.y;
        let _e4664 = uniform_struct_0_1_.f0_.z;
        let _e4668 = (_e24.x * (mix(_e955, (_e955 * _e946), _e944) * _e4656));
        let _e4669 = (_e24.x * (mix(_e956, (_e956 * _e946), _e944) * _e4660));
        let _e4670 = (_e24.x * (mix(_e957, (_e957 * _e946), _e944) * _e4664));
        let _e4671 = bitcast<f32>(_e680);
        if !((_e4671 <= 0f)) {
            let _e4678 = (_e4671 * bitcast<f32>(_e685));
            let _e4679 = (_e4671 * bitcast<f32>(_e690));
            let _e4680 = (_e4671 * bitcast<f32>(_e695));
            let _e4682 = (1f - _e388);
            let _e4685 = pow(abs(_e4682), 5f);
            let _e4695 = ((1f - _e942) + ((1f - select(_e4685, -(_e4685), (_e4682 < 0f))) * _e942));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4678 + ((((_e4678 * bitcast<f32>(_e645)) * _e4695) - _e4678) * _e942));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4679 + ((((_e4679 * bitcast<f32>(_e650)) * _e4695) - _e4679) * _e942));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4680 + ((((_e4680 * bitcast<f32>(_e655)) * _e4695) - _e4680) * _e942));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4724 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4726 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4728 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4729 = bitcast<f32>(_e475);
        let _e4734 = ((_e4729 + -1f) / (_e4729 + 1f));
        let _e4735 = (_e4734 * _e4734);
        let _e4743 = (dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e379, _e380, _e381)) * 2f);
        let _e4752 = uniform_struct_0_1_.f4_;
        let _e4757 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e230 * _e4743) - _e379), ((_e231 * _e4743) - _e380), ((_e232 * _e4743) - _e381)), (_e467 * _e4752));
        let _e4763 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e230, _e231, _e232));
        let _e4769 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e388, _e467));
        let _e4774 = uniform_struct_0_1_.f3_;
        let _e4776 = (1f - _e944);
        let _e4786 = (_e4757.x * ((mix(_e4735, _e958, _e944) * _e4769.x) + _e4769.y));
        let _e4787 = (_e4757.y * ((mix(_e4735, _e959, _e944) * _e4769.x) + _e4769.y));
        let _e4788 = (_e4757.z * ((mix(_e4735, _e960, _e944) * _e4769.x) + _e4769.y));
        let _e4792 = max((1f - _e4769.y), 0f);
        let _e4805 = (_e24.x * (_e4774 * (_e4786 + (((_e4776 * _e955) * _e4763.x) * _e4792))));
        let _e4806 = (_e24.x * (_e4774 * (_e4787 + (((_e4776 * _e956) * _e4763.y) * _e4792))));
        let _e4807 = (_e24.x * (_e4774 * (_e4788 + (((_e4776 * _e957) * _e4763.z) * _e4792))));
        let _e4808 = (_e4774 * _e4786);
        let _e4809 = (_e4774 * _e4787);
        let _e4810 = (_e4774 * _e4788);
        let _e4823 = !((bitcast<f32>(_e710) >= 0.5f));
        let _e4824 = select(_e4724, (((_e4628 + _e4668) + _e4724) + _e4805), _e4823);
        let _e4825 = select(_e4726, (((_e4630 + _e4669) + _e4726) + _e4806), _e4823);
        let _e4826 = select(_e4728, (((_e4632 + _e4670) + _e4728) + _e4807), _e4823);
        let _e4830 = ((_e4824 <= _e4824) && (0f <= 0f));
        if _e4830 {
            if (abs(_e4824) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e4824;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4840 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4844 = ((_e4825 <= _e4825) && (0f <= 0f));
        if _e4844 {
            if (abs(_e4825) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e4825;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4854 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4858 = ((_e4826 <= _e4826) && (0f <= 0f));
        if _e4858 {
            if (abs(_e4826) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e4826;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4868 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4830 {
            if !((abs(_e4824) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4889 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4844 {
            if !((abs(_e4825) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4901 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4858 {
            if !((abs(_e4826) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4913 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4915 = select(_e4913, _e4901, (_e4901 > _e4913));
        let _e4917 = select(_e4915, _e4889, (_e4889 > _e4915));
        let _e4928 = select(0f, 1f, (dot(vec3<f32>(_e4840, _e4854, _e4868), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4962 = (select(0f, 1f, (_e51 == 4u)) * _e467);
        let _e4966 = (select(0f, 1f, (_e51 == 5u)) * _e944);
        let _e4970 = (select(0f, 1f, (_e51 == 6u)) * _e4646);
        let _e4977 = ((_e4970 + (_e4966 + (_e4962 + ((_e88 * ((_e4640 + _e4668) + (_e4805 - _e4808))) + ((_e83 * _e4808) + ((_e78 * _e4634) + (_e73 * _e4840))))))) + (_e108 * mix(mix(_e4840, 1f, _e4928), 1f, _e4917)));
        let _e4978 = ((_e4970 + (_e4966 + (_e4962 + ((_e88 * ((_e4642 + _e4669) + (_e4806 - _e4809))) + ((_e83 * _e4809) + ((_e78 * _e4636) + (_e73 * _e4854))))))) + (_e108 * mix(mix(_e4854, 0f, _e4928), 0f, _e4917)));
        let _e4979 = ((_e4970 + (_e4966 + (_e4962 + ((_e88 * ((_e4644 + _e4670) + (_e4807 - _e4810))) + ((_e83 * _e4810) + ((_e78 * _e4638) + (_e73 * _e4868))))))) + (_e108 * mix(mix(_e4868, 0f, _e4928), 1f, _e4917)));
        let _e4987 = (((_e4977 * 0.2126f) + (_e4978 * 0.7152f)) + (_e4979 * 0.0722f));
        let _e4994 = (_e237 / (select(_e4987, 0f, (_e4987 < 0f)) + 1f));
        let _e4998 = (_e164 + (_e4977 * _e4994));
        out_u002e_3_ = _e4998;
        let _e5000 = (_e166 + (_e4978 * _e4994));
        out_u002e_6_ = _e5000;
        let _e5002 = (_e168 + (_e4979 * _e4994));
        out_u002e_9_ = _e5002;
        let _e5005 = (_e146 + (_e237 * _e711));
        out_u002e_229_ = _e5005;
        let _e5007 = (_e148 + _e4994);
        out_u002e_230_ = _e5007;
        let _e5013 = select(0f, 1f, (_e162 == 0u));
        let _e5014 = mix(_e170, _e4977, _e5013);
        out_u002e_0_ = _e5014;
        let _e5016 = mix(_e172, _e4978, _e5013);
        out_u002e_0_1 = _e5016;
        let _e5018 = mix(_e174, _e4979, _e5013);
        out_u002e_0_2 = _e5018;
        let _e5022 = (_e150 + (_e5013 * (_e711 - _e150)));
        out_u002e_0_3 = _e5022;
        let _e5025 = (_e162 + 1u);
        if (_e5025 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5005;
            weight_u002e_sroa_u002e_0_ = _e5007;
            single_alpha_u002e_sroa_u002e_0_ = _e5022;
            covered_count_u002e_sroa_u002e_0_ = _e279;
            have_ref_u002e_sroa_u002e_0_ = select(_e154, _e237, (_e237 > _e154));
            disagree_acc_u002e_sroa_u002e_0_ = _e269;
            ref_depth_u002e_sroa_u002e_0_ = (_e158 + (_e244 * _e243));
            ref_id_u002e_sroa_u002e_0_ = select(_e160, _e193, _e240);
            s_u002e_sroa_u002e_0_ = _e5025;
            acc_u002e_sroa_u002e_0_ = _e4998;
            acc_u002e_sroa_u002e_4_ = _e5000;
            acc_u002e_sroa_u002e_7_ = _e5002;
            single_u002e_sroa_u002e_0_ = _e5014;
            single_u002e_sroa_u002e_4_ = _e5016;
            single_u002e_sroa_u002e_7_ = _e5018;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e176, _e230, _e243);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e178, _e231, _e243);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e180, _e232, _e243);
            continue;
        }
    }
    let _e5047 = out_u002e_16_;
    let _e5049 = out_u002e_15_;
    let _e5051 = out_u002e_230_;
    let _e5053 = out_u002e_3_;
    let _e5055 = out_u002e_6_;
    let _e5057 = out_u002e_9_;
    let _e5059 = out_u002e_0_;
    let _e5061 = out_u002e_0_1;
    let _e5063 = out_u002e_0_2;
    let _e5065 = out_u002e_229_;
    let _e5067 = out_u002e_0_3;
    let _e5072 = select(0f, 1f, (_e5047 == 0f));
    let _e5085 = select(0f, 1f, select(false, (select(1f, _e5049, (_e5049 < 1f)) == 0f), (_e5047 == 4f)));
    let _e5089 = (1f - select(_e5072, _e5085, (_e5085 > _e5072)));
    let _e5093 = select(_e5051, 0.000001f, (_e5051 < 0.000001f));
    let _e5095 = (1f / _e5093);
    fragment_out = vec4<f32>(mix(_e5059, (_e5053 * _e5095), _e5089), mix(_e5061, (_e5055 * _e5095), _e5089), mix(_e5063, (_e5057 * _e5095), _e5089), (_e5067 + (((_e5065 / _e5093) - _e5067) * _e5089)));
    let _e5109 = fragment_out;
    return _e5109;
}
