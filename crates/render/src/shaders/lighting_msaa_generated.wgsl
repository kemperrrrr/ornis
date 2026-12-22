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
@group(0) @binding(24)
var tex_0_24_: texture_2d<f32>;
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
    var _0_u002e_sroa_u002e_0_u002e_0_5: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _15_u002e_sroa_u002e_0_u002e_0_: f32;
    var _15_u002e_sroa_u002e_5_u002e_0_: f32;
    var _15_u002e_sroa_u002e_8_u002e_0_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var _33_u002e_sroa_u002e_0_u002e_0_: f32;
    var _33_u002e_sroa_u002e_0_u002e_1_: f32;
    var _33_u002e_sroa_u002e_0_u002e_2_: f32;
    var _33_u002e_sroa_u002e_10_u002e_0_: f32;
    var _33_u002e_sroa_u002e_10_u002e_1_: f32;
    var _33_u002e_sroa_u002e_10_u002e_2_: f32;
    var _33_u002e_sroa_u002e_18_u002e_0_: f32;
    var _33_u002e_sroa_u002e_18_u002e_1_: f32;
    var _33_u002e_sroa_u002e_18_u002e_2_: f32;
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
    var out_u002e_237_: f32;
    var out_u002e_238_: f32;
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
                    _33_u002e_sroa_u002e_0_u002e_0_ = (_e1572 * _e1983);
                    _33_u002e_sroa_u002e_10_u002e_0_ = (_e1573 * _e1983);
                    _33_u002e_sroa_u002e_18_u002e_0_ = (_e1574 * _e1983);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_0_ = _e1572;
                    _33_u002e_sroa_u002e_10_u002e_0_ = _e1573;
                    _33_u002e_sroa_u002e_18_u002e_0_ = _e1574;
                }
                let _e1994 = _33_u002e_sroa_u002e_0_u002e_0_;
                let _e1996 = _33_u002e_sroa_u002e_10_u002e_0_;
                let _e1998 = _33_u002e_sroa_u002e_18_u002e_0_;
                let _e2000 = (_e1253 + 19u);
                let _e2003 = storage_0_20_[_e2000];
                if !((bitcast<f32>(_e2003) >= 0f)) {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e1994;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e1996;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e1998;
                } else {
                    if !((_e1578 <= 0.5f)) {
                        _33_u002e_sroa_u002e_0_u002e_1_ = _e1994;
                        _33_u002e_sroa_u002e_10_u002e_1_ = _e1996;
                        _33_u002e_sroa_u002e_18_u002e_1_ = _e1998;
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
                        _33_u002e_sroa_u002e_0_u002e_1_ = (_e1994 * _e2213);
                        _33_u002e_sroa_u002e_10_u002e_1_ = (_e1996 * _e2213);
                        _33_u002e_sroa_u002e_18_u002e_1_ = (_e1998 * _e2213);
                    }
                    let _e2221 = _33_u002e_sroa_u002e_0_u002e_1_;
                    let _e2223 = _33_u002e_sroa_u002e_10_u002e_1_;
                    let _e2225 = _33_u002e_sroa_u002e_18_u002e_1_;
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
                        _33_u002e_sroa_u002e_0_u002e_2_ = (_e2221 * _e2391);
                        _33_u002e_sroa_u002e_10_u002e_2_ = (_e2223 * _e2391);
                        _33_u002e_sroa_u002e_18_u002e_2_ = (_e2225 * _e2391);
                    } else {
                        _33_u002e_sroa_u002e_0_u002e_2_ = _e2221;
                        _33_u002e_sroa_u002e_10_u002e_2_ = _e2223;
                        _33_u002e_sroa_u002e_18_u002e_2_ = _e2225;
                    }
                }
                let _e2402 = _33_u002e_sroa_u002e_0_u002e_2_;
                let _e2404 = _33_u002e_sroa_u002e_10_u002e_2_;
                let _e2406 = _33_u002e_sroa_u002e_18_u002e_2_;
                let _e2411 = storage_0_20_[(_e1253 + 7u)];
                let _e2412 = bitcast<f32>(_e2411);
                if (_e2412 < 0.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2419 = storage_0_20_[_e1253];
                    let _e2420 = bitcast<f32>(_e2419);
                    if ((_e2420 < 0.5f) | !((_e2420 < 2.5f))) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        let _e2431 = storage_0_20_[_e1502];
                        let _e2434 = storage_0_20_[_e1507];
                        let _e2437 = storage_0_20_[_e1512];
                        let _e2438 = bitcast<f32>(_e2431);
                        let _e2439 = bitcast<f32>(_e2434);
                        let _e2440 = bitcast<f32>(_e2437);
                        let _e2444 = (1f / length(vec3<f32>(_e2438, _e2439, _e2440)));
                        let _e2445 = (_e2444 * _e2438);
                        let _e2446 = (_e2444 * _e2439);
                        let _e2447 = (_e2444 * _e2440);
                        let _e2450 = storage_0_20_[_e1263];
                        let _e2453 = storage_0_20_[_e1268];
                        let _e2456 = storage_0_20_[_e1273];
                        let _e2458 = (_e369 - bitcast<f32>(_e2450));
                        let _e2460 = (_e370 - bitcast<f32>(_e2453));
                        let _e2462 = (_e371 - bitcast<f32>(_e2456));
                        let _e2464 = length(vec3<f32>(_e2458, _e2460, _e2462));
                        let _e2470 = (1f / select(_e2464, 0.000001f, (_e2464 < 0.000001f)));
                        let _e2471 = (_e2458 * _e2470);
                        let _e2472 = (_e2460 * _e2470);
                        let _e2473 = (_e2462 * _e2470);
                        let _e2479 = select(1f, 0f, (abs(_e2446) < 0.99f));
                        let _e2482 = mix(0f, 1f, _e2479);
                        let _e2485 = mix(1f, 0f, _e2479);
                        let _e2488 = mix(0f, 0f, _e2479);
                        let _e2504 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2482, _e2485, _e2488), vec3<f32>(_e2445, _e2446, _e2447)).x, cross(vec3<f32>(_e2482, _e2485, _e2488), vec3<f32>(_e2445, _e2446, _e2447)).y, cross(vec3<f32>(_e2482, _e2485, _e2488), vec3<f32>(_e2445, _e2446, _e2447)).z)));
                        let _e2505 = (cross(vec3<f32>(_e2482, _e2485, _e2488), vec3<f32>(_e2445, _e2446, _e2447)).x * _e2504);
                        let _e2506 = (cross(vec3<f32>(_e2482, _e2485, _e2488), vec3<f32>(_e2445, _e2446, _e2447)).y * _e2504);
                        let _e2507 = (cross(vec3<f32>(_e2482, _e2485, _e2488), vec3<f32>(_e2445, _e2446, _e2447)).z * _e2504);
                        let _e2537 = (atan2(dot(vec3<f32>(_e2471, _e2472, _e2473), vec3<f32>(cross(vec3<f32>(_e2445, _e2446, _e2447), vec3<f32>(_e2505, _e2506, _e2507)).x, cross(vec3<f32>(_e2445, _e2446, _e2447), vec3<f32>(_e2505, _e2506, _e2507)).y, cross(vec3<f32>(_e2445, _e2446, _e2447), vec3<f32>(_e2505, _e2506, _e2507)).z)), dot(vec3<f32>(_e2471, _e2472, _e2473), vec3<f32>(_e2505, _e2506, _e2507))) * 57.295776f);
                        let _e2543 = u32(_e2412);
                        let _e2577 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2537, (_e2537 + 360f), (_e2537 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2543 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2445, _e2446, _e2447), vec3<f32>(_e2471, _e2472, _e2473)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2543 << 4u) & 4294967168u)))), 0i);
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2577.x;
                    }
                }
                let _e2581 = _0_u002e_sroa_u002e_0_u002e_0_4;
                let _e2582 = (_e2402 * _e2581);
                let _e2583 = (_e2404 * _e2581);
                let _e2584 = (_e2406 * _e2581);
                if (_e51 == 6u) {
                    let _e2587 = storage_0_20_[_e1253];
                    let _e2588 = bitcast<f32>(_e2587);
                    let _e2591 = storage_0_20_[_e1446];
                    let _e2595 = storage_0_20_[_e2000];
                    let _e2600 = select(1f, 0f, (_e2588 < 0.5f));
                    if (((1f - _e2600) * select(1f, 0f, (bitcast<f32>(_e2591) < 0.5f))) > 0.5f) {
                        let _e2617 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2622 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2627 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2630 = dot(vec3<f32>((_e369 - _e37), (_e370 - _e41), (_e371 - _e45)), vec3<f32>(_e2617, _e2622, _e2627));
                        let _e2635 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2640 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2645 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2650 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2654 = uniform_struct_0_1_.f6_.f3_;
                        let _e2658 = select(1f, 0f, (_e2630 < _e2640));
                        let _e2662 = select(1f, 0f, (_e2630 < _e2645));
                        let _e2666 = select(1f, 0f, (_e2630 < _e2650));
                        let _e2669 = u32(((_e2658 + _e2662) + _e2666));
                        let _e2672 = mix(mix(mix(_e2640, _e2645, _e2658), _e2650, _e2662), _e2654, _e2666);
                        let _e2682 = uniform_struct_0_1_.f6_.f0_[_e2669].f0_.x;
                        let _e2689 = uniform_struct_0_1_.f6_.f0_[_e2669].f1_.x;
                        let _e2696 = uniform_struct_0_1_.f6_.f0_[_e2669].f2_.x;
                        let _e2703 = uniform_struct_0_1_.f6_.f0_[_e2669].f3_.x;
                        let _e2716 = uniform_struct_0_1_.f6_.f0_[_e2669].f0_.y;
                        let _e2723 = uniform_struct_0_1_.f6_.f0_[_e2669].f1_.y;
                        let _e2730 = uniform_struct_0_1_.f6_.f0_[_e2669].f2_.y;
                        let _e2737 = uniform_struct_0_1_.f6_.f0_[_e2669].f3_.y;
                        let _e2750 = uniform_struct_0_1_.f6_.f0_[_e2669].f0_.z;
                        let _e2757 = uniform_struct_0_1_.f6_.f0_[_e2669].f1_.z;
                        let _e2764 = uniform_struct_0_1_.f6_.f0_[_e2669].f2_.z;
                        let _e2771 = uniform_struct_0_1_.f6_.f0_[_e2669].f3_.z;
                        let _e2784 = uniform_struct_0_1_.f6_.f0_[_e2669].f0_.w;
                        let _e2791 = uniform_struct_0_1_.f6_.f0_[_e2669].f1_.w;
                        let _e2798 = uniform_struct_0_1_.f6_.f0_[_e2669].f2_.w;
                        let _e2805 = uniform_struct_0_1_.f6_.f0_[_e2669].f3_.w;
                        let _e2811 = (_e2805 + (((_e369 * _e2784) + (_e370 * _e2791)) + (_e371 * _e2798)));
                        let _e2828 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2703 + (((_e369 * _e2682) + (_e370 * _e2689)) + (_e371 * _e2696))) / _e2811) * 0.5f) + 0.5f), (0.5f - (((_e2737 + (((_e369 * _e2716) + (_e370 * _e2723)) + (_e371 * _e2730))) / _e2811) * 0.5f))), _e2669, (((_e2771 + (((_e369 * _e2750) + (_e370 * _e2757)) + (_e371 * _e2764))) / _e2811) + -0.001f));
                        if (_e2669 < 3u) {
                            let _e2833 = ((_e2672 - mix(mix(mix(_e2635, _e2640, _e2658), _e2645, _e2662), _e2650, _e2666)) * 0.08f);
                            let _e2839 = ((_e2672 - _e2630) / select(_e2833, 0.000001f, (_e2833 < 0.000001f)));
                            let _e2843 = select(_e2839, 0f, (_e2839 < 0f));
                            let _e2849 = (_e2669 + 1u);
                            let _e2856 = uniform_struct_0_1_.f6_.f0_[_e2849].f0_.x;
                            let _e2863 = uniform_struct_0_1_.f6_.f0_[_e2849].f1_.x;
                            let _e2870 = uniform_struct_0_1_.f6_.f0_[_e2849].f2_.x;
                            let _e2877 = uniform_struct_0_1_.f6_.f0_[_e2849].f3_.x;
                            let _e2890 = uniform_struct_0_1_.f6_.f0_[_e2849].f0_.y;
                            let _e2897 = uniform_struct_0_1_.f6_.f0_[_e2849].f1_.y;
                            let _e2904 = uniform_struct_0_1_.f6_.f0_[_e2849].f2_.y;
                            let _e2911 = uniform_struct_0_1_.f6_.f0_[_e2849].f3_.y;
                            let _e2924 = uniform_struct_0_1_.f6_.f0_[_e2849].f0_.z;
                            let _e2931 = uniform_struct_0_1_.f6_.f0_[_e2849].f1_.z;
                            let _e2938 = uniform_struct_0_1_.f6_.f0_[_e2849].f2_.z;
                            let _e2945 = uniform_struct_0_1_.f6_.f0_[_e2849].f3_.z;
                            let _e2958 = uniform_struct_0_1_.f6_.f0_[_e2849].f0_.w;
                            let _e2965 = uniform_struct_0_1_.f6_.f0_[_e2849].f1_.w;
                            let _e2972 = uniform_struct_0_1_.f6_.f0_[_e2849].f2_.w;
                            let _e2979 = uniform_struct_0_1_.f6_.f0_[_e2849].f3_.w;
                            let _e2985 = (_e2979 + (((_e369 * _e2958) + (_e370 * _e2965)) + (_e371 * _e2972)));
                            let _e3002 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2877 + (((_e369 * _e2856) + (_e370 * _e2863)) + (_e371 * _e2870))) / _e2985) * 0.5f) + 0.5f), (0.5f - (((_e2911 + (((_e369 * _e2890) + (_e370 * _e2897)) + (_e371 * _e2904))) / _e2985) * 0.5f))), _e2849, (((_e2945 + (((_e369 * _e2924) + (_e370 * _e2931)) + (_e371 * _e2938))) / _e2985) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e3002, _e2828, select(_e2843, 1f, (_e2843 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e2828;
                        }
                    } else {
                        if (bitcast<f32>(_e2595) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                        } else {
                            if ((_e2588 < 1.5f) & (_e2600 > 0.5f)) {
                                let _e3016 = storage_0_20_[_e1263];
                                let _e3019 = storage_0_20_[_e1268];
                                let _e3022 = storage_0_20_[_e1273];
                                let _e3024 = (_e369 - bitcast<f32>(_e3016));
                                let _e3026 = (_e370 - bitcast<f32>(_e3019));
                                let _e3028 = (_e371 - bitcast<f32>(_e3022));
                                let _e3029 = abs(_e3024);
                                let _e3030 = abs(_e3026);
                                let _e3032 = select(_e3029, _e3030, (_e3030 > _e3029));
                                let _e3033 = abs(_e3028);
                                let _e3038 = storage_0_20_[_e1446];
                                let _e3044 = select(bitcast<f32>(_e3038), 1f, (bitcast<f32>(_e3038) < 1f));
                                let _e3046 = (_e3044 + -0.1f);
                                let _e3054 = (((_e3044 / _e3046) - ((_e3044 * 0.1f) / (select(_e3032, _e3033, (_e3033 > _e3032)) * _e3046))) + -0.001f);
                                let _e3059 = storage_0_20_[(_e1253 | 3u)];
                                let _e3060 = bitcast<f32>(_e3059);
                                if (_e3060 > 0f) {
                                    let _e3063 = abs(_e3024);
                                    let _e3064 = abs(_e3026);
                                    let _e3065 = abs(_e3028);
                                    let _e3067 = select(_e3064, _e3065, (_e3065 > _e3064));
                                    let _e3069 = select(_e3063, _e3067, (_e3067 > _e3063));
                                    let _e3070 = -(_e3028);
                                    let _e3071 = -(_e3026);
                                    if ((_e3063 >= _e3064) & (_e3063 >= _e3065)) {
                                        if (_e3024 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3071;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3028;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3071;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3070;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e3064 >= _e3065)) {
                                            if (_e3028 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3071;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e3024);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3071;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3024;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e3026 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3070;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3024;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3028;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3024;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e3109 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3111 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3113 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3118 = (((_e3111 / _e3069) * 0.5f) + 0.5f);
                                    let _e3123 = (((_e3109 / _e3069) * 0.5f) + 0.5f);
                                    let _e3128 = storage_0_20_[(_e1253 | 1u)];
                                    let _e3134 = storage_0_20_[(_e1253 | 2u)];
                                    let _e3138 = storage_0_20_[_e2000];
                                    let _e3139 = bitcast<f32>(_e3138);
                                    let _e3143 = (((_e3139 - _e3060) * 0.25f) / _e3060);
                                    let _e3145 = (1f - _e3143);
                                    let _e3147 = select(_e3118, _e3143, (_e3118 < _e3143));
                                    let _e3151 = select(_e3123, _e3143, (_e3123 < _e3143));
                                    let _e3164 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3113 * _e3139) + bitcast<f32>(_e3128)) + (select(_e3147, _e3145, (_e3147 > _e3145)) * _e3060)), ((select(_e3151, _e3145, (_e3151 > _e3145)) * _e3060) + bitcast<f32>(_e3134))), 0u, _e3054);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3164;
                                } else {
                                    let _e3168 = storage_0_20_[_e2000];
                                    let _e3174 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e3024, _e3026, _e3028), u32(bitcast<f32>(_e3168)), _e3054);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3174;
                                }
                            } else {
                                let _e3180 = storage_0_20_[(_e1253 + 20u)];
                                let _e3186 = storage_0_20_[(_e1253 + 24u)];
                                let _e3192 = storage_0_20_[(_e1253 + 28u)];
                                let _e3198 = storage_0_20_[(_e1253 + 32u)];
                                let _e3210 = storage_0_20_[(_e1253 + 21u)];
                                let _e3216 = storage_0_20_[(_e1253 + 25u)];
                                let _e3222 = storage_0_20_[(_e1253 + 29u)];
                                let _e3228 = storage_0_20_[(_e1253 + 33u)];
                                let _e3240 = storage_0_20_[(_e1253 + 22u)];
                                let _e3246 = storage_0_20_[(_e1253 + 26u)];
                                let _e3252 = storage_0_20_[(_e1253 + 30u)];
                                let _e3258 = storage_0_20_[(_e1253 + 34u)];
                                let _e3270 = storage_0_20_[(_e1253 + 23u)];
                                let _e3276 = storage_0_20_[(_e1253 + 27u)];
                                let _e3282 = storage_0_20_[(_e1253 + 31u)];
                                let _e3288 = storage_0_20_[(_e1253 + 35u)];
                                let _e3295 = ((((_e369 * bitcast<f32>(_e3270)) + (_e370 * bitcast<f32>(_e3276))) + (_e371 * bitcast<f32>(_e3282))) + bitcast<f32>(_e3288));
                                let _e3300 = (((((((_e369 * bitcast<f32>(_e3180)) + (_e370 * bitcast<f32>(_e3186))) + (_e371 * bitcast<f32>(_e3192))) + bitcast<f32>(_e3198)) / _e3295) * 0.5f) + 0.5f);
                                let _e3305 = (0.5f - ((((((_e369 * bitcast<f32>(_e3210)) + (_e370 * bitcast<f32>(_e3216))) + (_e371 * bitcast<f32>(_e3222))) + bitcast<f32>(_e3228)) / _e3295) * 0.5f));
                                let _e3310 = storage_0_20_[(_e1253 | 3u)];
                                let _e3311 = bitcast<f32>(_e3310);
                                let _e3314 = storage_0_20_[_e2000];
                                if (_e3311 > 0f) {
                                    let _e3323 = storage_0_20_[(_e1253 | 1u)];
                                    let _e3329 = storage_0_20_[(_e1253 | 2u)];
                                    let _e3333 = storage_0_20_[_e2000];
                                    let _e3338 = (((bitcast<f32>(_e3333) - _e3311) * 0.25f) / _e3311);
                                    let _e3340 = (1f - _e3338);
                                    let _e3342 = select(_e3300, _e3338, (_e3300 < _e3338));
                                    let _e3346 = select(_e3305, _e3338, (_e3305 < _e3338));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3346, _e3340, (_e3346 > _e3340)) * _e3311) + bitcast<f32>(_e3329));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3342, _e3340, (_e3342 > _e3340)) * _e3311) + bitcast<f32>(_e3323));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3314));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3305;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3300;
                                }
                                let _e3361 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3363 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3365 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3372 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3365, _e3363), _e3361, ((((((_e369 * bitcast<f32>(_e3240)) + (_e370 * bitcast<f32>(_e3246))) + (_e371 * bitcast<f32>(_e3252))) + bitcast<f32>(_e3258)) / _e3295) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3372;
                            }
                        }
                    }
                    let _e3375 = _0_u002e_sroa_u002e_0_u002e_0_5;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3375, _e1222, (_e1222 < _e3375));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1222;
                }
                let _e3381 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3381;
                let _e3385 = storage_0_20_[_e1253];
                let _e3386 = bitcast<f32>(_e3385);
                let _e3389 = storage_0_20_[_e1253];
                let _e3390 = bitcast<f32>(_e3389);
                let _e3393 = storage_0_20_[_e1263];
                let _e3396 = storage_0_20_[_e1268];
                let _e3399 = storage_0_20_[_e1273];
                if (_e3390 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3393);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3396);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3399);
                } else {
                    let _e3412 = storage_0_20_[(_e1253 | 1u)];
                    let _e3413 = bitcast<f32>(_e3412);
                    let _e3418 = storage_0_20_[(_e1253 | 2u)];
                    let _e3419 = bitcast<f32>(_e3418);
                    let _e3424 = storage_0_20_[(_e1253 | 3u)];
                    let _e3425 = bitcast<f32>(_e3424);
                    if (_e3390 < 4f) {
                        let _e3430 = storage_0_20_[_e1502];
                        let _e3433 = storage_0_20_[_e1507];
                        let _e3436 = storage_0_20_[_e1512];
                        let _e3437 = bitcast<f32>(_e3430);
                        let _e3438 = bitcast<f32>(_e3433);
                        let _e3439 = bitcast<f32>(_e3436);
                        let _e3443 = (1f / length(vec3<f32>(_e3437, _e3438, _e3439)));
                        let _e3444 = (_e3443 * _e3437);
                        let _e3445 = (_e3443 * _e3438);
                        let _e3446 = (_e3443 * _e3439);
                        let _e3449 = storage_0_20_[_e1545];
                        let _e3450 = bitcast<f32>(_e3449);
                        let _e3453 = storage_0_20_[_e1539];
                        let _e3454 = bitcast<f32>(_e3453);
                        let _e3455 = bitcast<f32>(_e3393);
                        let _e3456 = bitcast<f32>(_e3396);
                        let _e3457 = bitcast<f32>(_e3399);
                        let _e3458 = (_e369 - _e3455);
                        let _e3459 = (_e370 - _e3456);
                        let _e3460 = (_e371 - _e3457);
                        let _e3464 = (1f / length(vec3<f32>(_e3413, _e3419, _e3425)));
                        let _e3465 = (_e3464 * _e3413);
                        let _e3466 = (_e3464 * _e3419);
                        let _e3467 = (_e3464 * _e3425);
                        let _e3472 = clamp(dot(vec3<f32>(_e3458, _e3459, _e3460), vec3<f32>(_e3444, _e3445, _e3446)), -(_e3450), _e3450);
                        let _e3477 = clamp(dot(vec3<f32>(_e3458, _e3459, _e3460), vec3<f32>(_e3465, _e3466, _e3467)), -(_e3454), _e3454);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3444 * _e3472) + (_e3465 * _e3477)) + _e3455);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3445 * _e3472) + (_e3466 * _e3477)) + _e3456);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3446 * _e3472) + (_e3467 * _e3477)) + _e3457);
                    } else {
                        let _e3495 = storage_0_20_[_e1545];
                        let _e3499 = (1f / length(vec3<f32>(_e3413, _e3419, _e3425)));
                        let _e3500 = (_e3499 * _e3413);
                        let _e3501 = (_e3499 * _e3419);
                        let _e3502 = (_e3499 * _e3425);
                        let _e3503 = bitcast<f32>(_e3393);
                        let _e3504 = bitcast<f32>(_e3396);
                        let _e3505 = bitcast<f32>(_e3399);
                        let _e3506 = (_e369 - _e3503);
                        let _e3507 = (_e370 - _e3504);
                        let _e3508 = (_e371 - _e3505);
                        let _e3511 = dot(vec3<f32>(_e3506, _e3507, _e3508), vec3<f32>(_e3500, _e3501, _e3502));
                        let _e3515 = (_e3506 - (_e3511 * _e3500));
                        let _e3516 = (_e3507 - (_e3511 * _e3501));
                        let _e3517 = (_e3508 - (_e3511 * _e3502));
                        let _e3519 = length(vec3<f32>(_e3515, _e3516, _e3517));
                        if (_e3519 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3495) / _e3519), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3530 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3515 * _e3530) + _e3503);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3516 * _e3530) + _e3504);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3517 * _e3530) + _e3505);
                    }
                }
                let _e3541 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3543 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3545 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3546 = (_e3541 - _e369);
                let _e3547 = (_e3543 - _e370);
                let _e3548 = (_e3545 - _e371);
                let _e3550 = length(vec3<f32>(_e3546, _e3547, _e3548));
                let _e3556 = (1f / select(_e3550, 0.000001f, (_e3550 < 0.000001f)));
                let _e3564 = select(1f, 0f, (_e3386 < 0.5f));
                let _e3567 = storage_0_20_[_e1502];
                let _e3570 = storage_0_20_[_e1507];
                let _e3573 = storage_0_20_[_e1512];
                let _e3574 = bitcast<f32>(_e3567);
                let _e3575 = bitcast<f32>(_e3570);
                let _e3576 = bitcast<f32>(_e3573);
                let _e3580 = (1f / length(vec3<f32>(_e3574, _e3575, _e3576)));
                let _e3589 = storage_0_20_[_e1253];
                let _e3590 = bitcast<f32>(_e3589);
                if (_e3590 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3599 = storage_0_20_[_e1545];
                    let _e3600 = bitcast<f32>(_e3599);
                    if (_e3590 < 4f) {
                        let _e3603 = storage_0_20_[_e1539];
                        let _e3604 = bitcast<f32>(_e3603);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3600 * _e3600) + (_e3604 * _e3604)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3600;
                    }
                }
                let _e3612 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3615 = (!((_e3386 < 2.5f)) & (_e3612 < 0.000001f));
                let _e3622 = mix(select((_e3580 * _e3574), 0f, _e3615), (_e3546 * _e3556), _e3564);
                let _e3623 = mix(select((_e3580 * _e3575), 0f, _e3615), (_e3547 * _e3556), _e3564);
                let _e3624 = mix(select((_e3580 * _e3576), 1f, _e3615), (_e3548 * _e3556), _e3564);
                let _e3628 = (1f / length(vec3<f32>(_e3622, _e3623, _e3624)));
                let _e3629 = (_e3622 * _e3628);
                let _e3630 = (_e3623 * _e3628);
                let _e3631 = (_e3624 * _e3628);
                let _e3634 = storage_0_20_[_e1253];
                let _e3635 = bitcast<f32>(_e3634);
                if (_e3635 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3644 = storage_0_20_[_e1545];
                    let _e3645 = bitcast<f32>(_e3644);
                    if (_e3635 < 4f) {
                        let _e3648 = storage_0_20_[_e1539];
                        let _e3649 = bitcast<f32>(_e3648);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3645 * _e3645) + (_e3649 * _e3649)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3645;
                    }
                }
                let _e3657 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3657 <= 0f)) {
                    let _e3663 = storage_0_20_[_e1253];
                    let _e3664 = bitcast<f32>(_e3663);
                    let _e3667 = storage_0_20_[_e1263];
                    let _e3670 = storage_0_20_[_e1268];
                    let _e3673 = storage_0_20_[_e1273];
                    if (_e3664 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3667);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3670);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3673);
                    } else {
                        let _e3686 = storage_0_20_[(_e1253 | 1u)];
                        let _e3687 = bitcast<f32>(_e3686);
                        let _e3692 = storage_0_20_[(_e1253 | 2u)];
                        let _e3693 = bitcast<f32>(_e3692);
                        let _e3698 = storage_0_20_[(_e1253 | 3u)];
                        let _e3699 = bitcast<f32>(_e3698);
                        if (_e3664 < 4f) {
                            let _e3704 = storage_0_20_[_e1502];
                            let _e3707 = storage_0_20_[_e1507];
                            let _e3710 = storage_0_20_[_e1512];
                            let _e3711 = bitcast<f32>(_e3704);
                            let _e3712 = bitcast<f32>(_e3707);
                            let _e3713 = bitcast<f32>(_e3710);
                            let _e3717 = (1f / length(vec3<f32>(_e3711, _e3712, _e3713)));
                            let _e3718 = (_e3717 * _e3711);
                            let _e3719 = (_e3717 * _e3712);
                            let _e3720 = (_e3717 * _e3713);
                            let _e3723 = storage_0_20_[_e1545];
                            let _e3724 = bitcast<f32>(_e3723);
                            let _e3727 = storage_0_20_[_e1539];
                            let _e3728 = bitcast<f32>(_e3727);
                            let _e3729 = bitcast<f32>(_e3667);
                            let _e3730 = bitcast<f32>(_e3670);
                            let _e3731 = bitcast<f32>(_e3673);
                            let _e3732 = (_e369 - _e3729);
                            let _e3733 = (_e370 - _e3730);
                            let _e3734 = (_e371 - _e3731);
                            let _e3738 = (1f / length(vec3<f32>(_e3687, _e3693, _e3699)));
                            let _e3739 = (_e3738 * _e3687);
                            let _e3740 = (_e3738 * _e3693);
                            let _e3741 = (_e3738 * _e3699);
                            let _e3746 = clamp(dot(vec3<f32>(_e3732, _e3733, _e3734), vec3<f32>(_e3718, _e3719, _e3720)), -(_e3724), _e3724);
                            let _e3751 = clamp(dot(vec3<f32>(_e3732, _e3733, _e3734), vec3<f32>(_e3739, _e3740, _e3741)), -(_e3728), _e3728);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3718 * _e3746) + (_e3739 * _e3751)) + _e3729);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3719 * _e3746) + (_e3740 * _e3751)) + _e3730);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3720 * _e3746) + (_e3741 * _e3751)) + _e3731);
                        } else {
                            let _e3769 = storage_0_20_[_e1545];
                            let _e3773 = (1f / length(vec3<f32>(_e3687, _e3693, _e3699)));
                            let _e3774 = (_e3773 * _e3687);
                            let _e3775 = (_e3773 * _e3693);
                            let _e3776 = (_e3773 * _e3699);
                            let _e3777 = bitcast<f32>(_e3667);
                            let _e3778 = bitcast<f32>(_e3670);
                            let _e3779 = bitcast<f32>(_e3673);
                            let _e3780 = (_e369 - _e3777);
                            let _e3781 = (_e370 - _e3778);
                            let _e3782 = (_e371 - _e3779);
                            let _e3785 = dot(vec3<f32>(_e3780, _e3781, _e3782), vec3<f32>(_e3774, _e3775, _e3776));
                            let _e3789 = (_e3780 - (_e3785 * _e3774));
                            let _e3790 = (_e3781 - (_e3785 * _e3775));
                            let _e3791 = (_e3782 - (_e3785 * _e3776));
                            let _e3793 = length(vec3<f32>(_e3789, _e3790, _e3791));
                            if (_e3793 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3769) / _e3793), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3804 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3789 * _e3804) + _e3777);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3790 * _e3804) + _e3778);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3791 * _e3804) + _e3779);
                        }
                    }
                    let _e3815 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3817 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3819 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3824 = length(vec3<f32>((_e3815 - _e369), (_e3817 - _e370), (_e3819 - _e371)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3657 / select(_e3824, 0.000001f, (_e3824 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3837 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3842 = ((_e379 + _e3629) + 0f);
                let _e3844 = ((_e380 + _e3630) + 0f);
                let _e3846 = ((_e381 + _e3631) + 0.000001f);
                let _e3850 = (1f / length(vec3<f32>(_e3842, _e3844, _e3846)));
                let _e3851 = (_e3842 * _e3850);
                let _e3852 = (_e3844 * _e3850);
                let _e3853 = (_e3846 * _e3850);
                let _e3856 = dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e3629, _e3630, _e3631));
                let _e3860 = select(_e3856, 0.000001f, (_e3856 < 0.000001f));
                if (_e3860 > 0.000001f) {
                    let _e3863 = (_e467 + _e3837);
                    let _e3867 = select(1f, _e3863, (_e3863 < 1f));
                    let _e3870 = dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e3851, _e3852, _e3853));
                    let _e3874 = select(_e3870, 0.000001f, (_e3870 < 0.000001f));
                    let _e3877 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e3851, _e3852, _e3853));
                    let _e3881 = select(_e3877, 0.000001f, (_e3877 < 0.000001f));
                    let _e3882 = mix(_e1094, _e958, _e944);
                    let _e3883 = mix(_e1094, _e959, _e944);
                    let _e3884 = mix(_e1094, _e960, _e944);
                    let _e3888 = pow(abs(0.85714287f), 5f);
                    let _e3892 = select(_e3888, -(_e3888), (0.85714287f < 0f));
                    let _e3894 = (1f - _e3882);
                    let _e3896 = (_e3882 + (_e3894 * _e3892));
                    let _e3898 = (1f - _e3883);
                    let _e3900 = (_e3883 + (_e3898 * _e3892));
                    let _e3902 = (1f - _e3884);
                    let _e3904 = (_e3884 + (_e3902 * _e3892));
                    let _e3909 = (1f - _e3881);
                    let _e3920 = ((_e3881 * pow(abs(_e3909), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3923 = pow(abs(_e3909), 5f);
                    let _e3927 = select(_e3923, -(_e3923), (_e3909 < 0f));
                    let _e3949 = mix(_e1094, _e958, _e944);
                    let _e3950 = mix(_e1094, _e959, _e944);
                    let _e3951 = mix(_e1094, _e960, _e944);
                    let _e3955 = pow(abs(0.85714287f), 5f);
                    let _e3959 = select(_e3955, -(_e3955), (0.85714287f < 0f));
                    let _e3961 = (1f - _e3949);
                    let _e3963 = (_e3949 + (_e3961 * _e3959));
                    let _e3965 = (1f - _e3950);
                    let _e3967 = (_e3950 + (_e3965 * _e3959));
                    let _e3969 = (1f - _e3951);
                    let _e3971 = (_e3951 + (_e3969 * _e3959));
                    let _e3985 = ((_e3881 * pow(abs(_e3909), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3988 = pow(abs(_e3909), 5f);
                    let _e3992 = select(_e3988, -(_e3988), (_e3909 < 0f));
                    let _e4014 = (_e3867 * _e3867);
                    let _e4016 = (_e4014 * sqrt(_e1104));
                    let _e4019 = (_e1099 * (_e4014 * sqrt(_e1104)));
                    let _e4022 = dot(vec3<f32>(_e3851, _e3852, _e3853), vec3<f32>(_e743, _e744, _e745));
                    let _e4025 = dot(vec3<f32>(_e3851, _e3852, _e3853), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e4027 = (_e4016 * _e4016);
                    let _e4030 = (_e4019 * _e4019);
                    let _e4033 = (_e3874 * _e3874);
                    let _e4034 = (_e4033 + (((_e4022 * _e4022) / _e4027) + ((_e4025 * _e4025) / _e4030)));
                    let _e4041 = (1f / (_e4034 * (((_e4016 * 3.1415927f) * _e4019) * _e4034)));
                    let _e4044 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                    let _e4047 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e4050 = dot(vec3<f32>(_e3629, _e3630, _e3631), vec3<f32>(_e743, _e744, _e745));
                    let _e4053 = dot(vec3<f32>(_e3629, _e3630, _e3631), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                    let _e4059 = (_e3860 * _e3860);
                    let _e4079 = (0.5f / max(((_e388 * sqrt(max((_e4059 + ((_e4027 * (_e4050 * _e4050)) + (_e4030 * (_e4053 * _e4053)))), 0.000001f))) + (_e3860 * sqrt(max((_e874 + ((_e4027 * (_e4044 * _e4044)) + (_e4030 * (_e4047 * _e4047)))), 0.000001f)))), 0.000001f));
                    let _e4096 = select(_e3867, _e1086, (_e3867 < _e1086));
                    let _e4100 = (1f / length(vec3<f32>(_e1108, _e1109, _e1110)));
                    let _e4107 = (_e3629 - (_e230 * _e3860));
                    let _e4108 = (_e3630 - (_e231 * _e3860));
                    let _e4109 = (_e3631 - (_e232 * _e3860));
                    let _e4113 = (1f / length(vec3<f32>(_e4107, _e4108, _e4109)));
                    let _e4119 = dot(vec3<f32>((_e1108 * _e4100), (_e1109 * _e4100), (_e1110 * _e4100)), vec3<f32>((_e4107 * _e4113), (_e4108 * _e4113), (_e4109 * _e4113)));
                    let _e4126 = max((_e4096 * _e4096), 0.000001f);
                    let _e4127 = (_e4126 * _e4126);
                    let _e4140 = acos(max(_e388, 0f));
                    let _e4143 = acos(max(_e3860, 0f));
                    let _e4167 = (max((1f - dot(vec3<f32>((max(((_e3882 + (_e3894 * _e3927)) - ((_e3896 - (_e3896 * _e1095)) * _e3920)), 0f) * _e946), (max(((_e3883 + (_e3898 * _e3927)) - ((_e3900 - (_e3900 * _e1096)) * _e3920)), 0f) * _e946), (max(((_e3884 + (_e3902 * _e3927)) - ((_e3904 - (_e3904 * _e1097)) * _e3920)), 0f) * _e946)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4127 * 0.5f) / (_e4127 + 0.57f))) + (tan(min(_e4140, _e4143)) * ((((_e4127 * 0.45f) / (_e4127 + 0.09f)) * select(0f, _e4119, (_e4119 > 0f))) * sin(max(_e4140, _e4143))))) * 0.31830987f));
                    let _e4180 = (_e1041 * ((_e931 * ((((max(((_e3949 + (_e3961 * _e3992)) - ((_e3963 - (_e3963 * _e1095)) * _e3985)), 0f) * _e946) * _e4041) * _e4079) * _e945)) + (_e931 * (((_e1112 * _e955) * _e4167) * _e945))));
                    let _e4181 = (_e1043 * ((_e936 * ((((max(((_e3950 + (_e3965 * _e3992)) - ((_e3967 - (_e3967 * _e1096)) * _e3985)), 0f) * _e946) * _e4041) * _e4079) * _e945)) + (_e936 * (((_e1112 * _e956) * _e4167) * _e945))));
                    let _e4182 = (_e1045 * ((_e941 * ((((max(((_e3951 + (_e3969 * _e3992)) - ((_e3971 - (_e3971 * _e1097)) * _e3985)), 0f) * _e946) * _e4041) * _e4079) * _e945)) + (_e941 * (((_e1112 * _e957) * _e4167) * _e945))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1236;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1234;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1232;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1230;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1228;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1226;
                    } else {
                        let _e4189 = mix(_e1094, _e958, _e944);
                        let _e4190 = mix(_e1094, _e959, _e944);
                        let _e4191 = mix(_e1094, _e960, _e944);
                        let _e4195 = pow(abs(0.85714287f), 5f);
                        let _e4199 = select(_e4195, -(_e4195), (0.85714287f < 0f));
                        let _e4201 = (1f - _e4189);
                        let _e4203 = (_e4189 + (_e4201 * _e4199));
                        let _e4205 = (1f - _e4190);
                        let _e4207 = (_e4190 + (_e4205 * _e4199));
                        let _e4209 = (1f - _e4191);
                        let _e4211 = (_e4191 + (_e4209 * _e4199));
                        let _e4225 = ((_e3881 * pow(abs(_e3909), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4228 = pow(abs(_e3909), 5f);
                        let _e4232 = select(_e4228, -(_e4228), (_e3909 < 0f));
                        let _e4255 = (_e4014 * sqrt(_e1104));
                        let _e4258 = (_e1099 * (_e4014 * sqrt(_e1104)));
                        let _e4261 = dot(vec3<f32>(_e3851, _e3852, _e3853), vec3<f32>(_e743, _e744, _e745));
                        let _e4264 = dot(vec3<f32>(_e3851, _e3852, _e3853), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4266 = (_e4255 * _e4255);
                        let _e4269 = (_e4258 * _e4258);
                        let _e4272 = (_e4033 + (((_e4261 * _e4261) / _e4266) + ((_e4264 * _e4264) / _e4269)));
                        let _e4279 = (1f / (_e4272 * (((_e4255 * 3.1415927f) * _e4258) * _e4272)));
                        let _e4282 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                        let _e4285 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4288 = dot(vec3<f32>(_e3629, _e3630, _e3631), vec3<f32>(_e743, _e744, _e745));
                        let _e4291 = dot(vec3<f32>(_e3629, _e3630, _e3631), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4316 = (0.5f / max(((_e388 * sqrt(max((_e4059 + ((_e4266 * (_e4288 * _e4288)) + (_e4269 * (_e4291 * _e4291)))), 0.000001f))) + (_e3860 * sqrt(max((_e874 + ((_e4266 * (_e4282 * _e4282)) + (_e4269 * (_e4285 * _e4285)))), 0.000001f)))), 0.000001f));
                        let _e4332 = (_e1041 * (_e931 * ((((max(((_e4189 + (_e4201 * _e4232)) - ((_e4203 - (_e4203 * _e1095)) * _e4225)), 0f) * _e946) * _e4279) * _e4316) * _e945)));
                        let _e4333 = (_e1043 * (_e936 * ((((max(((_e4190 + (_e4205 * _e4232)) - ((_e4207 - (_e4207 * _e1096)) * _e4225)), 0f) * _e946) * _e4279) * _e4316) * _e945)));
                        let _e4334 = (_e1045 * (_e941 * ((((max(((_e4191 + (_e4209 * _e4232)) - ((_e4211 - (_e4211 * _e1097)) * _e4225)), 0f) * _e946) * _e4279) * _e4316) * _e945)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1236 + (_e2582 * (_e3860 * _e4332)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1234 + (_e2583 * (_e3860 * _e4333)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1232 + (_e2584 * (_e3860 * _e4334)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1230 + (_e2582 * (_e3860 * (_e4180 - _e4332))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1228 + (_e2583 * (_e3860 * (_e4181 - _e4333))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1226 + (_e2584 * (_e3860 * (_e4182 - _e4334))));
                    }
                    let _e4363 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4365 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4367 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4369 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4371 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4373 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e966 {
                        let _e4376 = pow(abs(_e3909), 5f);
                        let _e4384 = (_e1123 * sqrt(_e1130));
                        let _e4387 = (_e1125 * (_e1123 * sqrt(_e1130)));
                        let _e4390 = dot(vec3<f32>(_e3851, _e3852, _e3853), vec3<f32>(_e743, _e744, _e745));
                        let _e4393 = dot(vec3<f32>(_e3851, _e3852, _e3853), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4395 = (_e4384 * _e4384);
                        let _e4398 = (_e4387 * _e4387);
                        let _e4401 = (_e4033 + (((_e4390 * _e4390) / _e4395) + ((_e4393 * _e4393) / _e4398)));
                        let _e4411 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(_e743, _e744, _e745));
                        let _e4414 = dot(vec3<f32>(_e379, _e380, _e381), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4417 = dot(vec3<f32>(_e3629, _e3630, _e3631), vec3<f32>(_e743, _e744, _e745));
                        let _e4420 = dot(vec3<f32>(_e3629, _e3630, _e3631), vec3<f32>(cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).x, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).y, cross(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e743, _e744, _e745)).z));
                        let _e4447 = ((_e1120 + ((1f - _e1120) * select(_e4376, -(_e4376), (_e3909 < 0f)))) * ((1f / (_e4401 * (((_e4384 * 3.1415927f) * _e4387) * _e4401))) * (0.5f / max(((_e388 * sqrt(max((_e4059 + ((_e4395 * (_e4417 * _e4417)) + (_e4398 * (_e4420 * _e4420)))), 0.000001f))) + (_e3860 * sqrt(max((_e874 + ((_e4395 * (_e4411 * _e4411)) + (_e4398 * (_e4414 * _e4414)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4447 * bitcast<f32>(_e645)) * _e942);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4447 * bitcast<f32>(_e650)) * _e942);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4447 * bitcast<f32>(_e655)) * _e942);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4464 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4466 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4468 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1134 <= 0f)) {
                        let _e4471 = (((_e1139 + -1f) * _e4033) + 1f);
                        let _e4492 = ((_e3881 * ((1f / ((_e1139 * (((1f / _e388) + (1f / _e3860)) + -2f)) + 1f)) * (_e1139 / ((_e4471 * _e4471) * 3.1415927f)))) / max(((_e388 * 4f) * _e3860), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4492 * bitcast<f32>(_e610)) * _e1134);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4492 * bitcast<f32>(_e615)) * _e1134);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4492 * bitcast<f32>(_e620)) * _e1134);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4509 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4511 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4513 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1149 <= 0f)) {
                        let _e4515 = ((_e467 * _e467) * sqrt(_e1104));
                        if !((_e1150 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e520), 0.000001f))) / _e1150);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e525), 0.000001f))) / _e1150);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e530), 0.000001f))) / _e1150);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4535 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4537 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4539 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4542 = pow(abs(_e1172), 5f);
                        let _e4551 = (_e4515 * _e4515);
                        let _e4556 = ((_e4033 * (_e4551 + -1f)) + 1f);
                        let _e4562 = (1f - _e4551);
                        let _e4581 = ((1f - (_e1094 + ((1f - _e1094) * select(_e4542, -(_e4542), (_e1172 < 0f))))) * ((_e4551 / (_e4556 * (_e4556 * 3.1415927f))) * (0.5f / max(((_e388 * sqrt(max((_e4551 + (_e4059 * _e4562)), 0.000001f))) + (_e3860 * sqrt(max((_e4551 + (_e874 * _e4562)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1150 * -(_e4535))) * _e4581) * bitcast<f32>(_e520)) * _e1149);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1150 * -(_e4537))) * _e4581) * bitcast<f32>(_e525)) * _e1149);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1150 * -(_e4539))) * _e4581) * bitcast<f32>(_e530)) * _e1149);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4610 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4612 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4614 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e947 <= 0f)) {
                        let _e4619 = length(vec3<f32>((_e1108 - _e4107), (_e1109 - _e4108), (_e1110 - _e4109)));
                        let _e4621 = sqrt(3f);
                        let _e4644 = -(_e4619);
                        let _e4652 = (max(((clamp(((_e388 * _e3860) + (((_e878 + max((1f - _e4059), 0f)) - (_e4619 * _e4619)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e570)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1183 * bitcast<f32>(_e565)), 0.000001f)) * _e4621) * _e4644)) * _e4652) * _e961) * _e947);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1183 * bitcast<f32>(_e590)), 0.000001f)) * _e4621) * _e4644)) * _e4652) * _e962) * _e947);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1183 * bitcast<f32>(_e595)), 0.000001f)) * _e4621) * _e4644)) * _e4652) * _e963) * _e947);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4672 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4674 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4676 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1242 + (_e2582 * (_e3860 * (((_e4180 + _e4464) + (_e4509 + _e4610)) + _e4672))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1240 + (_e2583 * (_e3860 * (((_e4181 + _e4466) + (_e4511 + _e4612)) + _e4674))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1238 + (_e2584 * (_e3860 * (((_e4182 + _e4468) + (_e4513 + _e4614)) + _e4676))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4363;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4365;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4367;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4369;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4371;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4373;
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
                let _e4717 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4717;
                let _e4720 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4720;
                let _e4723 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4723;
                let _e4726 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4726;
                let _e4729 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4729;
                let _e4732 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4732;
                let _e4735 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4735;
                let _e4738 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4738;
                let _e4741 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4741;
                let _e4744 = (_e1224 + 1u);
                if (_e4744 == _e1055) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4717;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4720;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4723;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4726;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4729;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4732;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4735;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4738;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4741;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3381;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3381;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4744;
                    diff_acc_u002e_sroa_u002e_9_ = _e4741;
                    diff_acc_u002e_sroa_u002e_6_ = _e4738;
                    diff_acc_u002e_sroa_u002e_0_ = _e4735;
                    spec_acc_u002e_sroa_u002e_9_ = _e4732;
                    spec_acc_u002e_sroa_u002e_6_ = _e4729;
                    spec_acc_u002e_sroa_u002e_0_ = _e4726;
                    lo_u002e_sroa_u002e_9_ = _e4723;
                    lo_u002e_sroa_u002e_6_ = _e4720;
                    lo_u002e_sroa_u002e_0_ = _e4717;
                    continue;
                }
            }
        }
        let _e4806 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4808 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4810 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4812 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4814 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4816 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4818 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4820 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4822 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4824 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4834 = uniform_struct_0_1_.f0_.x;
        let _e4838 = uniform_struct_0_1_.f0_.y;
        let _e4842 = uniform_struct_0_1_.f0_.z;
        let _e4846 = (_e24.x * (mix(_e955, (_e955 * _e946), _e944) * _e4834));
        let _e4847 = (_e24.x * (mix(_e956, (_e956 * _e946), _e944) * _e4838));
        let _e4848 = (_e24.x * (mix(_e957, (_e957 * _e946), _e944) * _e4842));
        let _e4849 = bitcast<f32>(_e680);
        if !((_e4849 <= 0f)) {
            let _e4856 = (_e4849 * bitcast<f32>(_e685));
            let _e4857 = (_e4849 * bitcast<f32>(_e690));
            let _e4858 = (_e4849 * bitcast<f32>(_e695));
            let _e4860 = (1f - _e388);
            let _e4863 = pow(abs(_e4860), 5f);
            let _e4873 = ((1f - _e942) + ((1f - select(_e4863, -(_e4863), (_e4860 < 0f))) * _e942));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4856 + ((((_e4856 * bitcast<f32>(_e645)) * _e4873) - _e4856) * _e942));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4857 + ((((_e4857 * bitcast<f32>(_e650)) * _e4873) - _e4857) * _e942));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4858 + ((((_e4858 * bitcast<f32>(_e655)) * _e4873) - _e4858) * _e942));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4902 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4904 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4906 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4907 = bitcast<f32>(_e475);
        let _e4912 = ((_e4907 + -1f) / (_e4907 + 1f));
        let _e4913 = (_e4912 * _e4912);
        let _e4921 = (dot(vec3<f32>(_e230, _e231, _e232), vec3<f32>(_e379, _e380, _e381)) * 2f);
        let _e4930 = uniform_struct_0_1_.f4_;
        let _e4935 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e230 * _e4921) - _e379), ((_e231 * _e4921) - _e380), ((_e232 * _e4921) - _e381)), (_e467 * _e4930));
        let _e4941 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e230, _e231, _e232));
        let _e4947 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e388, _e467));
        let _e4952 = uniform_struct_0_1_.f3_;
        let _e4954 = (1f - _e944);
        let _e4964 = (_e4935.x * ((mix(_e4913, _e958, _e944) * _e4947.x) + _e4947.y));
        let _e4965 = (_e4935.y * ((mix(_e4913, _e959, _e944) * _e4947.x) + _e4947.y));
        let _e4966 = (_e4935.z * ((mix(_e4913, _e960, _e944) * _e4947.x) + _e4947.y));
        let _e4970 = max((1f - _e4947.y), 0f);
        let _e4983 = (_e24.x * (_e4952 * (_e4964 + (((_e4954 * _e955) * _e4941.x) * _e4970))));
        let _e4984 = (_e24.x * (_e4952 * (_e4965 + (((_e4954 * _e956) * _e4941.y) * _e4970))));
        let _e4985 = (_e24.x * (_e4952 * (_e4966 + (((_e4954 * _e957) * _e4941.z) * _e4970))));
        let _e4986 = (_e4952 * _e4964);
        let _e4987 = (_e4952 * _e4965);
        let _e4988 = (_e4952 * _e4966);
        let _e5001 = !((bitcast<f32>(_e710) >= 0.5f));
        let _e5002 = select(_e4902, (((_e4806 + _e4846) + _e4902) + _e4983), _e5001);
        let _e5003 = select(_e4904, (((_e4808 + _e4847) + _e4904) + _e4984), _e5001);
        let _e5004 = select(_e4906, (((_e4810 + _e4848) + _e4906) + _e4985), _e5001);
        let _e5008 = ((_e5002 <= _e5002) && (0f <= 0f));
        if _e5008 {
            if (abs(_e5002) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e5002;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5018 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e5022 = ((_e5003 <= _e5003) && (0f <= 0f));
        if _e5022 {
            if (abs(_e5003) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e5003;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5032 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e5036 = ((_e5004 <= _e5004) && (0f <= 0f));
        if _e5036 {
            if (abs(_e5004) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e5004;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5046 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e5008 {
            if !((abs(_e5002) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5067 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5022 {
            if !((abs(_e5003) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5079 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5036 {
            if !((abs(_e5004) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5091 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5093 = select(_e5091, _e5079, (_e5079 > _e5091));
        let _e5095 = select(_e5093, _e5067, (_e5067 > _e5093));
        let _e5106 = select(0f, 1f, (dot(vec3<f32>(_e5018, _e5032, _e5046), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5140 = (select(0f, 1f, (_e51 == 4u)) * _e467);
        let _e5144 = (select(0f, 1f, (_e51 == 5u)) * _e944);
        let _e5148 = (select(0f, 1f, (_e51 == 6u)) * _e4824);
        let _e5155 = ((_e5148 + (_e5144 + (_e5140 + ((_e88 * ((_e4818 + _e4846) + (_e4983 - _e4986))) + ((_e83 * _e4986) + ((_e78 * _e4812) + (_e73 * _e5018))))))) + (_e108 * mix(mix(_e5018, 1f, _e5106), 1f, _e5095)));
        let _e5156 = ((_e5148 + (_e5144 + (_e5140 + ((_e88 * ((_e4820 + _e4847) + (_e4984 - _e4987))) + ((_e83 * _e4987) + ((_e78 * _e4814) + (_e73 * _e5032))))))) + (_e108 * mix(mix(_e5032, 0f, _e5106), 0f, _e5095)));
        let _e5157 = ((_e5148 + (_e5144 + (_e5140 + ((_e88 * ((_e4822 + _e4848) + (_e4985 - _e4988))) + ((_e83 * _e4988) + ((_e78 * _e4816) + (_e73 * _e5046))))))) + (_e108 * mix(mix(_e5046, 0f, _e5106), 1f, _e5095)));
        let _e5165 = (((_e5155 * 0.2126f) + (_e5156 * 0.7152f)) + (_e5157 * 0.0722f));
        let _e5172 = (_e237 / (select(_e5165, 0f, (_e5165 < 0f)) + 1f));
        let _e5176 = (_e164 + (_e5155 * _e5172));
        out_u002e_3_ = _e5176;
        let _e5178 = (_e166 + (_e5156 * _e5172));
        out_u002e_6_ = _e5178;
        let _e5180 = (_e168 + (_e5157 * _e5172));
        out_u002e_9_ = _e5180;
        let _e5183 = (_e146 + (_e237 * _e711));
        out_u002e_237_ = _e5183;
        let _e5185 = (_e148 + _e5172);
        out_u002e_238_ = _e5185;
        let _e5191 = select(0f, 1f, (_e162 == 0u));
        let _e5192 = mix(_e170, _e5155, _e5191);
        out_u002e_0_ = _e5192;
        let _e5194 = mix(_e172, _e5156, _e5191);
        out_u002e_0_1 = _e5194;
        let _e5196 = mix(_e174, _e5157, _e5191);
        out_u002e_0_2 = _e5196;
        let _e5200 = (_e150 + (_e5191 * (_e711 - _e150)));
        out_u002e_0_3 = _e5200;
        let _e5203 = (_e162 + 1u);
        if (_e5203 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5183;
            weight_u002e_sroa_u002e_0_ = _e5185;
            single_alpha_u002e_sroa_u002e_0_ = _e5200;
            covered_count_u002e_sroa_u002e_0_ = _e279;
            have_ref_u002e_sroa_u002e_0_ = select(_e154, _e237, (_e237 > _e154));
            disagree_acc_u002e_sroa_u002e_0_ = _e269;
            ref_depth_u002e_sroa_u002e_0_ = (_e158 + (_e244 * _e243));
            ref_id_u002e_sroa_u002e_0_ = select(_e160, _e193, _e240);
            s_u002e_sroa_u002e_0_ = _e5203;
            acc_u002e_sroa_u002e_0_ = _e5176;
            acc_u002e_sroa_u002e_4_ = _e5178;
            acc_u002e_sroa_u002e_7_ = _e5180;
            single_u002e_sroa_u002e_0_ = _e5192;
            single_u002e_sroa_u002e_4_ = _e5194;
            single_u002e_sroa_u002e_7_ = _e5196;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e176, _e230, _e243);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e178, _e231, _e243);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e180, _e232, _e243);
            continue;
        }
    }
    let _e5225 = out_u002e_16_;
    let _e5227 = out_u002e_15_;
    let _e5229 = out_u002e_238_;
    let _e5231 = out_u002e_3_;
    let _e5233 = out_u002e_6_;
    let _e5235 = out_u002e_9_;
    let _e5237 = out_u002e_0_;
    let _e5239 = out_u002e_0_1;
    let _e5241 = out_u002e_0_2;
    let _e5243 = out_u002e_237_;
    let _e5245 = out_u002e_0_3;
    let _e5250 = select(0f, 1f, (_e5225 == 0f));
    let _e5263 = select(0f, 1f, select(false, (select(1f, _e5227, (_e5227 < 1f)) == 0f), (_e5225 == 4f)));
    let _e5267 = (1f - select(_e5250, _e5263, (_e5263 > _e5250)));
    let _e5271 = select(_e5229, 0.000001f, (_e5229 < 0.000001f));
    let _e5273 = (1f / _e5271);
    fragment_out = vec4<f32>(mix(_e5237, (_e5231 * _e5273), _e5267), mix(_e5239, (_e5233 * _e5273), _e5267), mix(_e5241, (_e5235 * _e5273), _e5267), (_e5245 + (((_e5243 / _e5271) - _e5245) * _e5267)));
    let _e5287 = fragment_out;
    return _e5287;
}
