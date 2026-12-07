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
@group(0) @binding(7)
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(23)
var tex_0_23_: texture_2d<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_2d<f32>;
@group(0) @binding(17)
var tex_0_17_: texture_2d<f32>;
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
fn fs_main_lighting_textured_msaa(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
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
    var out_u002e_189_: f32;
    var out_u002e_3_: f32;
    var out_u002e_6_: f32;
    var out_u002e_9_: f32;
    var out_u002e_0_: f32;
    var out_u002e_0_1: f32;
    var out_u002e_0_2: f32;
    var out_u002e_188_: f32;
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
    let _e30 = textureSampleLevel(tex_0_7_, sampler_0_9_, _e16, 0f);
    let _e36 = textureSampleLevel(tex_0_23_, sampler_0_9_, _e16, 0f);
    let _e44 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e16, 0f);
    let _e48 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e16, 0f);
    let _e50 = (_e44.x * _e48.x);
    let _e54 = uniform_struct_0_0_.f8_.x;
    let _e58 = uniform_struct_0_0_.f8_.y;
    let _e62 = uniform_struct_0_0_.f8_.z;
    let _e65 = uniform_struct_0_19_.f2_;
    let _e68 = uniform_struct_0_1_.f5_;
    let _e71 = uniform_struct_0_1_.f2_;
    if (_e20.w < 0.001f) {
        discard;
    }
    let _e77 = ((uv.x * 2f) + -1f);
    let _e81 = (1f - (uv.y * 2f));
    let _e82 = (_e30.x * _e30.x);
    let _e87 = (1f - _e30.y);
    let _e94 = (1f - _e30.y);
    let _e102 = select(0f, 1f, (_e68 == 0u));
    let _e107 = select(0f, 1f, (_e68 == 1u));
    let _e112 = select(0f, 1f, (_e68 == 2u));
    let _e117 = select(0f, 1f, (_e68 == 3u));
    let _e137 = select(0f, 1f, (_e68 == 7u));
    let _e138 = (_e30.y * select(0f, 1f, (_e68 == 5u)));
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
        let _e176 = alpha_acc_u002e_sroa_u002e_0_;
        let _e178 = weight_u002e_sroa_u002e_0_;
        let _e180 = single_alpha_u002e_sroa_u002e_0_;
        let _e182 = covered_count_u002e_sroa_u002e_0_;
        let _e184 = have_ref_u002e_sroa_u002e_0_;
        let _e186 = disagree_acc_u002e_sroa_u002e_0_;
        let _e188 = ref_depth_u002e_sroa_u002e_0_;
        let _e190 = ref_id_u002e_sroa_u002e_0_;
        let _e192 = s_u002e_sroa_u002e_0_;
        let _e194 = acc_u002e_sroa_u002e_0_;
        let _e196 = acc_u002e_sroa_u002e_4_;
        let _e198 = acc_u002e_sroa_u002e_7_;
        let _e200 = single_u002e_sroa_u002e_0_;
        let _e202 = single_u002e_sroa_u002e_4_;
        let _e204 = single_u002e_sroa_u002e_7_;
        let _e206 = ref_normal_u002e_sroa_u002e_0_;
        let _e208 = ref_normal_u002e_sroa_u002e_4_;
        let _e210 = ref_normal_u002e_sroa_u002e_6_;
        let _e215 = textureLoad(tex_0_8_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e192);
        let _e220 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e192);
        let _e226 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e192);
        let _e231 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e192);
        let _e237 = ((1f - abs(_e226.x)) - abs(_e231.y));
        let _e242 = select(0f, -(_e237), (_e237 < 0f));
        let _e246 = -(_e242);
        let _e252 = (_e226.x + select(_e246, _e242, !((_e226.x >= 0f))));
        let _e253 = (_e231.y + select(_e246, _e242, !((_e231.y >= 0f))));
        let _e257 = (1f / length(vec3<f32>(_e252, _e253, _e237)));
        let _e258 = (_e257 * _e252);
        let _e259 = (_e257 * _e253);
        let _e260 = (_e237 * _e257);
        let _e262 = (_e215 < 1f);
        let _e265 = select(0f, 1f, _e262);
        let _e268 = ((_e184 == 0f) & _e262);
        let _e271 = select(0f, 1f, _e268);
        let _e272 = (_e215 - _e188);
        let _e278 = select(0f, 1f, (abs(_e272) > 0.002f));
        let _e286 = select(0f, 1f, (dot(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e206, _e208, _e210)) < 0.999f));
        let _e290 = select(1f, 0f, (_e220.x == _e190));
        let _e292 = select(_e286, _e290, (_e290 > _e286));
        let _e297 = (_e186 + (_e184 * (_e265 * select(_e278, _e292, (_e292 > _e278)))));
        out_u002e_15_ = _e297;
        let _e307 = (_e182 + _e265);
        out_u002e_16_ = _e307;
        let _e312 = uniform_struct_0_0_.f4_.w;
        let _e316 = uniform_struct_0_0_.f5_.w;
        let _e320 = uniform_struct_0_0_.f6_.w;
        let _e324 = uniform_struct_0_0_.f7_.w;
        let _e330 = (_e324 + (((_e77 * _e312) + (_e81 * _e316)) + (_e215 * _e320)));
        let _e334 = uniform_struct_0_0_.f4_.x;
        let _e338 = uniform_struct_0_0_.f5_.x;
        let _e342 = uniform_struct_0_0_.f6_.x;
        let _e346 = uniform_struct_0_0_.f7_.x;
        let _e356 = uniform_struct_0_0_.f4_.y;
        let _e360 = uniform_struct_0_0_.f5_.y;
        let _e364 = uniform_struct_0_0_.f6_.y;
        let _e368 = uniform_struct_0_0_.f7_.y;
        let _e378 = uniform_struct_0_0_.f4_.z;
        let _e382 = uniform_struct_0_0_.f5_.z;
        let _e386 = uniform_struct_0_0_.f6_.z;
        let _e390 = uniform_struct_0_0_.f7_.z;
        let _e397 = ((_e346 + (((_e77 * _e334) + (_e81 * _e338)) + (_e215 * _e342))) / _e330);
        let _e398 = ((_e368 + (((_e77 * _e356) + (_e81 * _e360)) + (_e215 * _e364))) / _e330);
        let _e399 = ((_e390 + (((_e77 * _e378) + (_e81 * _e382)) + (_e215 * _e386))) / _e330);
        let _e400 = (_e54 - _e397);
        let _e401 = (_e58 - _e398);
        let _e402 = (_e62 - _e399);
        let _e406 = (1f / length(vec3<f32>(_e400, _e401, _e402)));
        let _e407 = (_e400 * _e406);
        let _e408 = (_e401 * _e406);
        let _e409 = (_e406 * _e402);
        let _e412 = dot(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e407, _e408, _e409));
        let _e414 = (_e412 > 0.000001f);
        let _e416 = select(0.000001f, _e412, _e414);
        let _e418 = (_e220.x * 80u);
        let _e421 = storage_0_2_[_e418];
        let _e426 = storage_0_2_[(_e418 | 1u)];
        let _e451 = storage_0_2_[(_e418 | 8u)];
        let _e453 = (_e418 | 9u);
        let _e456 = storage_0_2_[_e453];
        let _e457 = bitcast<f32>(_e456);
        let _e458 = dpdx(_e258);
        let _e459 = dpdx(_e259);
        let _e460 = dpdx(_e260);
        let _e461 = dpdy(_e258);
        let _e462 = dpdy(_e259);
        let _e463 = dpdy(_e260);
        let _e474 = (((dot(vec3<f32>(_e458, _e459, _e460), vec3<f32>(_e458, _e459, _e460)) + dot(vec3<f32>(_e461, _e462, _e463), vec3<f32>(_e461, _e462, _e463))) * 0.15f) * 2f);
        let _e479 = (_e457 * _e457);
        let _e481 = ((_e479 * _e479) + select(0.2f, _e474, (_e474 < 0.2f)));
        let _e485 = select(_e481, 0f, (_e481 < 0f));
        let _e489 = select(_e485, 1f, (_e485 > 1f));
        let _e503 = storage_0_2_[(_e418 | 10u)];
        let _e508 = storage_0_2_[(_e418 | 11u)];
        let _e513 = storage_0_2_[(_e418 | 12u)];
        let _e518 = storage_0_2_[(_e418 | 13u)];
        let _e523 = storage_0_2_[(_e418 | 14u)];
        let _e528 = storage_0_2_[(_e418 + 16u)];
        let _e533 = storage_0_2_[(_e418 + 17u)];
        let _e548 = storage_0_2_[(_e418 + 20u)];
        let _e553 = storage_0_2_[(_e418 + 21u)];
        let _e558 = storage_0_2_[(_e418 + 22u)];
        let _e583 = storage_0_2_[(_e418 + 28u)];
        let _e588 = storage_0_2_[(_e418 + 29u)];
        let _e593 = storage_0_2_[(_e418 + 30u)];
        let _e598 = storage_0_2_[(_e418 + 31u)];
        let _e603 = storage_0_2_[(_e418 + 32u)];
        let _e608 = storage_0_2_[(_e418 + 33u)];
        let _e613 = storage_0_2_[(_e418 + 34u)];
        let _e618 = storage_0_2_[(_e418 + 36u)];
        let _e623 = storage_0_2_[(_e418 + 37u)];
        let _e628 = storage_0_2_[(_e418 + 40u)];
        let _e633 = storage_0_2_[(_e418 + 41u)];
        let _e638 = storage_0_2_[(_e418 + 44u)];
        let _e643 = storage_0_2_[(_e418 + 45u)];
        let _e648 = storage_0_2_[(_e418 + 46u)];
        let _e653 = storage_0_2_[(_e418 + 48u)];
        let _e658 = storage_0_2_[(_e418 + 49u)];
        let _e663 = storage_0_2_[(_e418 + 50u)];
        let _e668 = storage_0_2_[(_e418 + 51u)];
        let _e673 = storage_0_2_[(_e418 + 52u)];
        let _e678 = storage_0_2_[(_e418 + 53u)];
        let _e683 = storage_0_2_[(_e418 + 54u)];
        let _e688 = storage_0_2_[(_e418 + 56u)];
        let _e693 = storage_0_2_[(_e418 + 60u)];
        let _e698 = storage_0_2_[(_e418 + 61u)];
        let _e703 = storage_0_2_[(_e418 + 62u)];
        let _e708 = storage_0_2_[(_e418 + 64u)];
        let _e713 = storage_0_2_[(_e418 + 68u)];
        let _e718 = storage_0_2_[(_e418 + 69u)];
        let _e723 = storage_0_2_[(_e418 + 70u)];
        let _e728 = storage_0_2_[(_e418 + 72u)];
        let _e738 = storage_0_2_[(_e418 + 74u)];
        let _e745 = dpdx(_e258);
        let _e746 = dpdx(_e259);
        let _e747 = dpdx(_e260);
        let _e748 = dpdy(_e258);
        let _e749 = dpdy(_e259);
        let _e750 = dpdy(_e260);
        let _e761 = (((dot(vec3<f32>(_e745, _e746, _e747), vec3<f32>(_e745, _e746, _e747)) + dot(vec3<f32>(_e748, _e749, _e750), vec3<f32>(_e748, _e749, _e750))) * 0.15f) * 2f);
        let _e766 = ((_e82 * _e82) + select(0.2f, _e761, (_e761 < 0.2f)));
        let _e770 = select(_e766, 0f, (_e766 < 0f));
        let _e774 = select(_e770, 1f, (_e770 > 1f));
        let _e780 = sqrt(sqrt(select(0f, _e774, (_e774 > 0f))));
        let _e781 = bitcast<f32>(_e728);
        let _e804 = (cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e806 = (cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e808 = (cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e812 = (1f / length(vec3<f32>(_e804, _e806, _e808)));
        let _e813 = (_e804 * _e812);
        let _e814 = (_e806 * _e812);
        let _e815 = (_e808 * _e812);
        let _e831 = uniform_struct_0_0_.f0_.x;
        let _e835 = uniform_struct_0_0_.f1_.x;
        let _e839 = uniform_struct_0_0_.f2_.x;
        let _e843 = uniform_struct_0_0_.f3_.x;
        let _e853 = uniform_struct_0_0_.f0_.y;
        let _e857 = uniform_struct_0_0_.f1_.y;
        let _e861 = uniform_struct_0_0_.f2_.y;
        let _e865 = uniform_struct_0_0_.f3_.y;
        let _e875 = uniform_struct_0_0_.f0_.w;
        let _e879 = uniform_struct_0_0_.f1_.w;
        let _e883 = uniform_struct_0_0_.f2_.w;
        let _e887 = uniform_struct_0_0_.f3_.w;
        let _e893 = (_e887 + (((_e397 * _e875) + (_e398 * _e879)) + (_e399 * _e883)));
        let _e897 = select(0.5f, _e893, (_e893 > 0.5f));
        let _e938 = ((((min(u32(floor((((((_e865 + (((_e397 * _e853) + (_e398 * _e857)) + (_e399 * _e861))) / _e897) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e843 + (((_e397 * _e831) + (_e398 * _e835)) + (_e399 * _e839))) / _e897) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e897 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e940 = bitcast<f32>(_e703);
        let _e944 = (_e416 * _e416);
        let _e948 = max((1f - _e944), 0f);
        let _e950 = (sqrt(_e948) / _e940);
        let _e961 = ((_e940 + -1f) / (_e940 + 1f));
        let _e963 = (_e961 * _e961);
        let _e967 = (((bitcast<f32>(_e698) * 1000f) * (_e940 * 12.566371f)) * sqrt(max((1f - (_e950 * _e950)), 0f)));
        let _e978 = (_e963 * 2f);
        let _e984 = (1f - (_e963 * _e963));
        let _e996 = clamp(bitcast<f32>(_e693), 0f, 1f);
        let _e1001 = ((_e996 * ((((_e978 * cos((_e967 / 650f))) / _e984) + 1f) + -1f)) + 1f);
        let _e1006 = ((_e996 * ((((_e978 * cos((_e967 / 550f))) / _e984) + 1f) + -1f)) + 1f);
        let _e1011 = ((_e996 * ((((_e978 * cos((_e967 / 450f))) / _e984) + 1f) + -1f)) + 1f);
        let _e1012 = bitcast<f32>(_e653);
        let _e1013 = bitcast<f32>(_e688);
        let _e1014 = bitcast<f32>(_e421);
        let _e1015 = bitcast<f32>(_e451);
        let _e1016 = bitcast<f32>(_e583);
        let _e1021 = ((_e1013 + -1f) / (_e1013 + 1f));
        let _e1024 = (_e20.x * _e1014);
        let _e1025 = (_e20.y * _e1014);
        let _e1026 = (_e20.z * _e1014);
        let _e1027 = bitcast<f32>(_e603);
        let _e1028 = bitcast<f32>(_e608);
        let _e1029 = bitcast<f32>(_e613);
        let _e1032 = !((_e1012 <= 0f));
        if _e1032 {
            let _e1038 = (1f - ((1f - (_e1021 * _e1021)) / (_e1013 * _e1013)));
            let _e1040 = (1f - _e1038);
            let _e1041 = (_e1026 * _e1015);
            let _e1054 = (_e1025 * _e1015);
            let _e1067 = (_e1024 * _e1015);
            let _e1081 = (_e1012 * bitcast<f32>(_e668));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1081 * ((_e1040 / max((1f - ((_e1067 + (_e30.y * ((((_e20.x - _e1027) * _e1016) + _e1027) - _e1067))) * _e1038)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1081 * ((_e1040 / max((1f - ((_e1054 + (_e30.y * ((((_e20.y - _e1028) * _e1016) + _e1028) - _e1054))) * _e1038)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1081 * ((_e1040 / max((1f - ((_e1041 + (_e30.y * ((((_e20.z - _e1029) * _e1016) + _e1029) - _e1041))) * _e1038)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1107 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1109 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1111 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1114 = storage_0_22_[_e938];
        let _e1119 = storage_0_22_[(_e938 | 1u)];
        let _e1121 = ((_e1119 * _e65) + _e71);
        if (_e1121 == 0u) {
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
            let _e1152 = bitcast<f32>(_e426);
            let _e1153 = bitcast<f32>(_e503);
            let _e1159 = ((_e1153 + -1f) / (_e1153 + 1f));
            let _e1160 = (_e1159 * _e1159);
            let _e1161 = bitcast<f32>(_e513);
            let _e1162 = bitcast<f32>(_e518);
            let _e1163 = bitcast<f32>(_e523);
            let _e1164 = (_e780 * _e780);
            let _e1166 = (1f - bitcast<f32>(_e508));
            let _e1171 = (2f / ((_e1166 * _e1166) + 1f));
            let _e1173 = select(_e780, _e1152, (_e780 < _e1152));
            let _e1177 = (_e407 - (_e258 * _e416));
            let _e1178 = (_e408 - (_e259 * _e416));
            let _e1179 = (_e409 - (_e260 * _e416));
            let _e1182 = max((_e1173 * _e1173), 0.000001f);
            let _e1183 = (_e1182 * _e1182);
            let _e1199 = bitcast<f32>(_e658);
            let _e1200 = (_e1021 * _e1021);
            let _e1203 = (_e1199 * _e1199);
            let _e1205 = (1f - bitcast<f32>(_e663));
            let _e1210 = (2f / ((_e1205 * _e1205) + 1f));
            let _e1214 = bitcast<f32>(_e628);
            let _e1218 = bitcast<f32>(_e633);
            let _e1219 = (_e1218 * _e1218);
            let _e1229 = bitcast<f32>(_e528);
            let _e1230 = bitcast<f32>(_e533);
            let _e1251 = select(0.999999f, (1f - _e412), _e414);
            let _e1262 = bitcast<f32>(_e588);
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
                let _e1301 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1303 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1305 = diff_acc_u002e_sroa_u002e_9_;
                let _e1307 = diff_acc_u002e_sroa_u002e_6_;
                let _e1309 = diff_acc_u002e_sroa_u002e_0_;
                let _e1311 = spec_acc_u002e_sroa_u002e_9_;
                let _e1313 = spec_acc_u002e_sroa_u002e_6_;
                let _e1315 = spec_acc_u002e_sroa_u002e_0_;
                let _e1317 = lo_u002e_sroa_u002e_9_;
                let _e1319 = lo_u002e_sroa_u002e_6_;
                let _e1321 = lo_u002e_sroa_u002e_0_;
                if (_e1303 < _e71) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1303;
                } else {
                    let _e1327 = storage_0_21_[(((_e1114 * _e65) - _e71) + _e1303)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1327;
                }
                let _e1330 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1332 = (_e1330 * 36u);
                let _e1335 = storage_0_20_[_e1332];
                let _e1336 = bitcast<f32>(_e1335);
                let _e1338 = (_e1332 + 8u);
                let _e1341 = storage_0_20_[_e1338];
                let _e1343 = (_e1332 + 9u);
                let _e1346 = storage_0_20_[_e1343];
                let _e1348 = (_e1332 + 10u);
                let _e1351 = storage_0_20_[_e1348];
                let _e1359 = length(vec3<f32>((bitcast<f32>(_e1341) - _e397), (bitcast<f32>(_e1346) - _e398), (bitcast<f32>(_e1351) - _e399)));
                let _e1361 = (_e1336 < 0.5f);
                let _e1364 = select(1f, 0f, _e1361);
                let _e1366 = (_e1332 + 16u);
                let _e1369 = storage_0_20_[_e1366];
                let _e1370 = bitcast<f32>(_e1369);
                let _e1382 = storage_0_20_[(_e1332 + 12u)];
                let _e1387 = storage_0_20_[(_e1332 + 13u)];
                let _e1392 = storage_0_20_[(_e1332 + 14u)];
                let _e1397 = storage_0_20_[(_e1332 + 15u)];
                let _e1398 = bitcast<f32>(_e1397);
                let _e1401 = storage_0_20_[_e1338];
                let _e1404 = storage_0_20_[_e1343];
                let _e1407 = storage_0_20_[_e1348];
                let _e1409 = (_e397 - bitcast<f32>(_e1401));
                let _e1411 = (_e398 - bitcast<f32>(_e1404));
                let _e1413 = (_e399 - bitcast<f32>(_e1407));
                let _e1417 = (1f / length(vec3<f32>(_e1409, _e1411, _e1413)));
                let _e1422 = (_e1332 + 4u);
                let _e1425 = storage_0_20_[_e1422];
                let _e1427 = (_e1332 + 5u);
                let _e1430 = storage_0_20_[_e1427];
                let _e1432 = (_e1332 + 6u);
                let _e1435 = storage_0_20_[_e1432];
                let _e1436 = bitcast<f32>(_e1425);
                let _e1437 = bitcast<f32>(_e1430);
                let _e1438 = bitcast<f32>(_e1435);
                let _e1442 = (1f / length(vec3<f32>(_e1436, _e1437, _e1438)));
                let _e1453 = storage_0_20_[(_e1332 + 18u)];
                let _e1459 = storage_0_20_[(_e1332 + 17u)];
                let _e1466 = select(1f, 0f, (_e1336 < 1.5f));
                let _e1468 = mix(1f, smoothstep(bitcast<f32>(_e1453), bitcast<f32>(_e1459), dot(vec3<f32>((_e1442 * _e1436), (_e1442 * _e1437), (_e1442 * _e1438)), vec3<f32>((_e1409 * _e1417), (_e1411 * _e1417), (_e1413 * _e1417)))), _e1466);
                let _e1469 = (_e1359 * _e1359);
                let _e1484 = (mix(1f, (1f - smoothstep((_e1370 * 0.99f), _e1370, _e1359)), _e1364) * mix(1f, (1f / select(_e1469, 0.000001f, (_e1469 < 0.000001f))), _e1364));
                let _e1488 = (_e1468 * ((bitcast<f32>(_e1382) * _e1398) * _e1484));
                let _e1489 = (_e1468 * ((bitcast<f32>(_e1387) * _e1398) * _e1484));
                let _e1490 = (_e1468 * ((bitcast<f32>(_e1392) * _e1398) * _e1484));
                let _e1494 = select((1f - _e1466), 0f, _e1361);
                if (((1f - _e1364) * select(1f, 0f, (_e1370 < 0.5f))) > 0.5f) {
                    let _e1509 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1514 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1519 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1522 = dot(vec3<f32>((_e397 - _e54), (_e398 - _e58), (_e399 - _e62)), vec3<f32>(_e1509, _e1514, _e1519));
                    let _e1527 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1532 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1537 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1542 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1546 = uniform_struct_0_1_.f6_.f3_;
                    let _e1550 = select(1f, 0f, (_e1522 < _e1532));
                    let _e1554 = select(1f, 0f, (_e1522 < _e1537));
                    let _e1558 = select(1f, 0f, (_e1522 < _e1542));
                    let _e1561 = u32(((_e1550 + _e1554) + _e1558));
                    let _e1564 = mix(mix(mix(_e1532, _e1537, _e1550), _e1542, _e1554), _e1546, _e1558);
                    let _e1574 = uniform_struct_0_1_.f6_.f0_[_e1561].f0_.x;
                    let _e1581 = uniform_struct_0_1_.f6_.f0_[_e1561].f1_.x;
                    let _e1588 = uniform_struct_0_1_.f6_.f0_[_e1561].f2_.x;
                    let _e1595 = uniform_struct_0_1_.f6_.f0_[_e1561].f3_.x;
                    let _e1608 = uniform_struct_0_1_.f6_.f0_[_e1561].f0_.y;
                    let _e1615 = uniform_struct_0_1_.f6_.f0_[_e1561].f1_.y;
                    let _e1622 = uniform_struct_0_1_.f6_.f0_[_e1561].f2_.y;
                    let _e1629 = uniform_struct_0_1_.f6_.f0_[_e1561].f3_.y;
                    let _e1642 = uniform_struct_0_1_.f6_.f0_[_e1561].f0_.z;
                    let _e1649 = uniform_struct_0_1_.f6_.f0_[_e1561].f1_.z;
                    let _e1656 = uniform_struct_0_1_.f6_.f0_[_e1561].f2_.z;
                    let _e1663 = uniform_struct_0_1_.f6_.f0_[_e1561].f3_.z;
                    let _e1676 = uniform_struct_0_1_.f6_.f0_[_e1561].f0_.w;
                    let _e1683 = uniform_struct_0_1_.f6_.f0_[_e1561].f1_.w;
                    let _e1690 = uniform_struct_0_1_.f6_.f0_[_e1561].f2_.w;
                    let _e1697 = uniform_struct_0_1_.f6_.f0_[_e1561].f3_.w;
                    let _e1703 = (_e1697 + (((_e397 * _e1676) + (_e398 * _e1683)) + (_e399 * _e1690)));
                    let _e1720 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1595 + (((_e397 * _e1574) + (_e398 * _e1581)) + (_e399 * _e1588))) / _e1703) * 0.5f) + 0.5f), (0.5f - (((_e1629 + (((_e397 * _e1608) + (_e398 * _e1615)) + (_e399 * _e1622))) / _e1703) * 0.5f))), _e1561, (((_e1663 + (((_e397 * _e1642) + (_e398 * _e1649)) + (_e399 * _e1656))) / _e1703) + -0.001f));
                    if (_e1561 < 3u) {
                        let _e1725 = ((_e1564 - mix(mix(mix(_e1527, _e1532, _e1550), _e1537, _e1554), _e1542, _e1558)) * 0.08f);
                        let _e1731 = ((_e1564 - _e1522) / select(_e1725, 0.000001f, (_e1725 < 0.000001f)));
                        let _e1735 = select(_e1731, 0f, (_e1731 < 0f));
                        let _e1741 = (_e1561 + 1u);
                        let _e1748 = uniform_struct_0_1_.f6_.f0_[_e1741].f0_.x;
                        let _e1755 = uniform_struct_0_1_.f6_.f0_[_e1741].f1_.x;
                        let _e1762 = uniform_struct_0_1_.f6_.f0_[_e1741].f2_.x;
                        let _e1769 = uniform_struct_0_1_.f6_.f0_[_e1741].f3_.x;
                        let _e1782 = uniform_struct_0_1_.f6_.f0_[_e1741].f0_.y;
                        let _e1789 = uniform_struct_0_1_.f6_.f0_[_e1741].f1_.y;
                        let _e1796 = uniform_struct_0_1_.f6_.f0_[_e1741].f2_.y;
                        let _e1803 = uniform_struct_0_1_.f6_.f0_[_e1741].f3_.y;
                        let _e1816 = uniform_struct_0_1_.f6_.f0_[_e1741].f0_.z;
                        let _e1823 = uniform_struct_0_1_.f6_.f0_[_e1741].f1_.z;
                        let _e1830 = uniform_struct_0_1_.f6_.f0_[_e1741].f2_.z;
                        let _e1837 = uniform_struct_0_1_.f6_.f0_[_e1741].f3_.z;
                        let _e1850 = uniform_struct_0_1_.f6_.f0_[_e1741].f0_.w;
                        let _e1857 = uniform_struct_0_1_.f6_.f0_[_e1741].f1_.w;
                        let _e1864 = uniform_struct_0_1_.f6_.f0_[_e1741].f2_.w;
                        let _e1871 = uniform_struct_0_1_.f6_.f0_[_e1741].f3_.w;
                        let _e1877 = (_e1871 + (((_e397 * _e1850) + (_e398 * _e1857)) + (_e399 * _e1864)));
                        let _e1894 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1769 + (((_e397 * _e1748) + (_e398 * _e1755)) + (_e399 * _e1762))) / _e1877) * 0.5f) + 0.5f), (0.5f - (((_e1803 + (((_e397 * _e1782) + (_e398 * _e1789)) + (_e399 * _e1796))) / _e1877) * 0.5f))), _e1741, (((_e1837 + (((_e397 * _e1816) + (_e398 * _e1823)) + (_e399 * _e1830))) / _e1877) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1894, _e1720, select(_e1735, 1f, (_e1735 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1720;
                    }
                    let _e1899 = vis_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1488 * _e1899);
                    radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1489 * _e1899);
                    radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1490 * _e1899);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_0_ = _e1488;
                    radiance_u002e_sroa_u002e_12_u002e_0_ = _e1489;
                    radiance_u002e_sroa_u002e_20_u002e_0_ = _e1490;
                }
                let _e1910 = radiance_u002e_sroa_u002e_0_u002e_0_;
                let _e1912 = radiance_u002e_sroa_u002e_12_u002e_0_;
                let _e1914 = radiance_u002e_sroa_u002e_20_u002e_0_;
                let _e1916 = (_e1332 + 19u);
                let _e1919 = storage_0_20_[_e1916];
                if !((bitcast<f32>(_e1919) >= 0f)) {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1910;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1912;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1914;
                } else {
                    if !((_e1494 <= 0.5f)) {
                        radiance_u002e_sroa_u002e_0_u002e_1_ = _e1910;
                        radiance_u002e_sroa_u002e_12_u002e_1_ = _e1912;
                        radiance_u002e_sroa_u002e_20_u002e_1_ = _e1914;
                    } else {
                        let _e1937 = storage_0_20_[(_e1332 + 20u)];
                        let _e1943 = storage_0_20_[(_e1332 + 24u)];
                        let _e1949 = storage_0_20_[(_e1332 + 28u)];
                        let _e1955 = storage_0_20_[(_e1332 + 32u)];
                        let _e1967 = storage_0_20_[(_e1332 + 21u)];
                        let _e1973 = storage_0_20_[(_e1332 + 25u)];
                        let _e1979 = storage_0_20_[(_e1332 + 29u)];
                        let _e1985 = storage_0_20_[(_e1332 + 33u)];
                        let _e1997 = storage_0_20_[(_e1332 + 22u)];
                        let _e2003 = storage_0_20_[(_e1332 + 26u)];
                        let _e2009 = storage_0_20_[(_e1332 + 30u)];
                        let _e2015 = storage_0_20_[(_e1332 + 34u)];
                        let _e2027 = storage_0_20_[(_e1332 + 23u)];
                        let _e2033 = storage_0_20_[(_e1332 + 27u)];
                        let _e2039 = storage_0_20_[(_e1332 + 31u)];
                        let _e2045 = storage_0_20_[(_e1332 + 35u)];
                        let _e2052 = ((((_e397 * bitcast<f32>(_e2027)) + (_e398 * bitcast<f32>(_e2033))) + (_e399 * bitcast<f32>(_e2039))) + bitcast<f32>(_e2045));
                        let _e2057 = (((((((_e397 * bitcast<f32>(_e1937)) + (_e398 * bitcast<f32>(_e1943))) + (_e399 * bitcast<f32>(_e1949))) + bitcast<f32>(_e1955)) / _e2052) * 0.5f) + 0.5f);
                        let _e2062 = (0.5f - ((((((_e397 * bitcast<f32>(_e1967)) + (_e398 * bitcast<f32>(_e1973))) + (_e399 * bitcast<f32>(_e1979))) + bitcast<f32>(_e1985)) / _e2052) * 0.5f));
                        let _e2067 = storage_0_20_[(_e1332 | 3u)];
                        let _e2068 = bitcast<f32>(_e2067);
                        let _e2071 = storage_0_20_[_e1916];
                        if (_e2068 > 0f) {
                            let _e2080 = storage_0_20_[(_e1332 | 1u)];
                            let _e2086 = storage_0_20_[(_e1332 | 2u)];
                            let _e2090 = storage_0_20_[_e1916];
                            let _e2095 = (((bitcast<f32>(_e2090) - _e2068) * 0.25f) / _e2068);
                            let _e2097 = (1f - _e2095);
                            let _e2099 = select(_e2057, _e2095, (_e2057 < _e2095));
                            let _e2103 = select(_e2062, _e2095, (_e2062 < _e2095));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2103, _e2097, (_e2103 > _e2097)) * _e2068) + bitcast<f32>(_e2086));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2099, _e2097, (_e2099 > _e2097)) * _e2068) + bitcast<f32>(_e2080));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2071));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2062;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2057;
                        }
                        let _e2118 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2120 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2122 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2129 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2122, _e2120), _e2118, ((((((_e397 * bitcast<f32>(_e1997)) + (_e398 * bitcast<f32>(_e2003))) + (_e399 * bitcast<f32>(_e2009))) + bitcast<f32>(_e2015)) / _e2052) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1910 * _e2129);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1912 * _e2129);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1914 * _e2129);
                    }
                    let _e2137 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2139 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2141 = radiance_u002e_sroa_u002e_20_u002e_1_;
                    if (_e1494 > 0.5f) {
                        let _e2146 = storage_0_20_[_e1338];
                        let _e2149 = storage_0_20_[_e1343];
                        let _e2152 = storage_0_20_[_e1348];
                        let _e2154 = (_e397 - bitcast<f32>(_e2146));
                        let _e2156 = (_e398 - bitcast<f32>(_e2149));
                        let _e2158 = (_e399 - bitcast<f32>(_e2152));
                        let _e2159 = abs(_e2154);
                        let _e2160 = abs(_e2156);
                        let _e2162 = select(_e2159, _e2160, (_e2160 > _e2159));
                        let _e2163 = abs(_e2158);
                        let _e2168 = storage_0_20_[_e1366];
                        let _e2174 = select(bitcast<f32>(_e2168), 1f, (bitcast<f32>(_e2168) < 1f));
                        let _e2176 = (_e2174 + -0.1f);
                        let _e2184 = (((_e2174 / _e2176) - ((_e2174 * 0.1f) / (select(_e2162, _e2163, (_e2163 > _e2162)) * _e2176))) + -0.001f);
                        let _e2189 = storage_0_20_[(_e1332 | 3u)];
                        let _e2190 = bitcast<f32>(_e2189);
                        if (_e2190 > 0f) {
                            let _e2193 = abs(_e2154);
                            let _e2194 = abs(_e2156);
                            let _e2195 = abs(_e2158);
                            let _e2197 = select(_e2194, _e2195, (_e2195 > _e2194));
                            let _e2199 = select(_e2193, _e2197, (_e2197 > _e2193));
                            let _e2200 = -(_e2158);
                            let _e2201 = -(_e2156);
                            if ((_e2193 >= _e2194) & (_e2193 >= _e2195)) {
                                if (_e2154 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2201;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2158;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2201;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2200;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2194 >= _e2195)) {
                                    if (_e2158 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2201;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2154);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2201;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2154;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2156 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2200;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2154;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2158;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2154;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2239 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2241 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2243 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2248 = (((_e2241 / _e2199) * 0.5f) + 0.5f);
                            let _e2253 = (((_e2239 / _e2199) * 0.5f) + 0.5f);
                            let _e2258 = storage_0_20_[(_e1332 | 1u)];
                            let _e2264 = storage_0_20_[(_e1332 | 2u)];
                            let _e2268 = storage_0_20_[_e1916];
                            let _e2269 = bitcast<f32>(_e2268);
                            let _e2273 = (((_e2269 - _e2190) * 0.25f) / _e2190);
                            let _e2275 = (1f - _e2273);
                            let _e2277 = select(_e2248, _e2273, (_e2248 < _e2273));
                            let _e2281 = select(_e2253, _e2273, (_e2253 < _e2273));
                            let _e2294 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2243 * _e2269) + bitcast<f32>(_e2258)) + (select(_e2277, _e2275, (_e2277 > _e2275)) * _e2190)), ((select(_e2281, _e2275, (_e2281 > _e2275)) * _e2190) + bitcast<f32>(_e2264))), 0u, _e2184);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2294;
                        } else {
                            let _e2298 = storage_0_20_[_e1916];
                            let _e2304 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2154, _e2156, _e2158), u32(bitcast<f32>(_e2298)), _e2184);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2304;
                        }
                        let _e2307 = _0_u002e_sroa_u002e_0_u002e_0_;
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2137 * _e2307);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2139 * _e2307);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2141 * _e2307);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2137;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2139;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2141;
                    }
                }
                let _e2318 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2320 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2322 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e68 == 6u) {
                    let _e2325 = storage_0_20_[_e1332];
                    let _e2326 = bitcast<f32>(_e2325);
                    let _e2329 = storage_0_20_[_e1366];
                    let _e2333 = storage_0_20_[_e1916];
                    let _e2338 = select(1f, 0f, (_e2326 < 0.5f));
                    if (((1f - _e2338) * select(1f, 0f, (bitcast<f32>(_e2329) < 0.5f))) > 0.5f) {
                        let _e2355 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2360 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2365 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2368 = dot(vec3<f32>((_e397 - _e54), (_e398 - _e58), (_e399 - _e62)), vec3<f32>(_e2355, _e2360, _e2365));
                        let _e2373 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2378 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2383 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2388 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2392 = uniform_struct_0_1_.f6_.f3_;
                        let _e2396 = select(1f, 0f, (_e2368 < _e2378));
                        let _e2400 = select(1f, 0f, (_e2368 < _e2383));
                        let _e2404 = select(1f, 0f, (_e2368 < _e2388));
                        let _e2407 = u32(((_e2396 + _e2400) + _e2404));
                        let _e2410 = mix(mix(mix(_e2378, _e2383, _e2396), _e2388, _e2400), _e2392, _e2404);
                        let _e2420 = uniform_struct_0_1_.f6_.f0_[_e2407].f0_.x;
                        let _e2427 = uniform_struct_0_1_.f6_.f0_[_e2407].f1_.x;
                        let _e2434 = uniform_struct_0_1_.f6_.f0_[_e2407].f2_.x;
                        let _e2441 = uniform_struct_0_1_.f6_.f0_[_e2407].f3_.x;
                        let _e2454 = uniform_struct_0_1_.f6_.f0_[_e2407].f0_.y;
                        let _e2461 = uniform_struct_0_1_.f6_.f0_[_e2407].f1_.y;
                        let _e2468 = uniform_struct_0_1_.f6_.f0_[_e2407].f2_.y;
                        let _e2475 = uniform_struct_0_1_.f6_.f0_[_e2407].f3_.y;
                        let _e2488 = uniform_struct_0_1_.f6_.f0_[_e2407].f0_.z;
                        let _e2495 = uniform_struct_0_1_.f6_.f0_[_e2407].f1_.z;
                        let _e2502 = uniform_struct_0_1_.f6_.f0_[_e2407].f2_.z;
                        let _e2509 = uniform_struct_0_1_.f6_.f0_[_e2407].f3_.z;
                        let _e2522 = uniform_struct_0_1_.f6_.f0_[_e2407].f0_.w;
                        let _e2529 = uniform_struct_0_1_.f6_.f0_[_e2407].f1_.w;
                        let _e2536 = uniform_struct_0_1_.f6_.f0_[_e2407].f2_.w;
                        let _e2543 = uniform_struct_0_1_.f6_.f0_[_e2407].f3_.w;
                        let _e2549 = (_e2543 + (((_e397 * _e2522) + (_e398 * _e2529)) + (_e399 * _e2536)));
                        let _e2566 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2441 + (((_e397 * _e2420) + (_e398 * _e2427)) + (_e399 * _e2434))) / _e2549) * 0.5f) + 0.5f), (0.5f - (((_e2475 + (((_e397 * _e2454) + (_e398 * _e2461)) + (_e399 * _e2468))) / _e2549) * 0.5f))), _e2407, (((_e2509 + (((_e397 * _e2488) + (_e398 * _e2495)) + (_e399 * _e2502))) / _e2549) + -0.001f));
                        if (_e2407 < 3u) {
                            let _e2571 = ((_e2410 - mix(mix(mix(_e2373, _e2378, _e2396), _e2383, _e2400), _e2388, _e2404)) * 0.08f);
                            let _e2577 = ((_e2410 - _e2368) / select(_e2571, 0.000001f, (_e2571 < 0.000001f)));
                            let _e2581 = select(_e2577, 0f, (_e2577 < 0f));
                            let _e2587 = (_e2407 + 1u);
                            let _e2594 = uniform_struct_0_1_.f6_.f0_[_e2587].f0_.x;
                            let _e2601 = uniform_struct_0_1_.f6_.f0_[_e2587].f1_.x;
                            let _e2608 = uniform_struct_0_1_.f6_.f0_[_e2587].f2_.x;
                            let _e2615 = uniform_struct_0_1_.f6_.f0_[_e2587].f3_.x;
                            let _e2628 = uniform_struct_0_1_.f6_.f0_[_e2587].f0_.y;
                            let _e2635 = uniform_struct_0_1_.f6_.f0_[_e2587].f1_.y;
                            let _e2642 = uniform_struct_0_1_.f6_.f0_[_e2587].f2_.y;
                            let _e2649 = uniform_struct_0_1_.f6_.f0_[_e2587].f3_.y;
                            let _e2662 = uniform_struct_0_1_.f6_.f0_[_e2587].f0_.z;
                            let _e2669 = uniform_struct_0_1_.f6_.f0_[_e2587].f1_.z;
                            let _e2676 = uniform_struct_0_1_.f6_.f0_[_e2587].f2_.z;
                            let _e2683 = uniform_struct_0_1_.f6_.f0_[_e2587].f3_.z;
                            let _e2696 = uniform_struct_0_1_.f6_.f0_[_e2587].f0_.w;
                            let _e2703 = uniform_struct_0_1_.f6_.f0_[_e2587].f1_.w;
                            let _e2710 = uniform_struct_0_1_.f6_.f0_[_e2587].f2_.w;
                            let _e2717 = uniform_struct_0_1_.f6_.f0_[_e2587].f3_.w;
                            let _e2723 = (_e2717 + (((_e397 * _e2696) + (_e398 * _e2703)) + (_e399 * _e2710)));
                            let _e2740 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2615 + (((_e397 * _e2594) + (_e398 * _e2601)) + (_e399 * _e2608))) / _e2723) * 0.5f) + 0.5f), (0.5f - (((_e2649 + (((_e397 * _e2628) + (_e398 * _e2635)) + (_e399 * _e2642))) / _e2723) * 0.5f))), _e2587, (((_e2683 + (((_e397 * _e2662) + (_e398 * _e2669)) + (_e399 * _e2676))) / _e2723) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2740, _e2566, select(_e2581, 1f, (_e2581 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2566;
                        }
                    } else {
                        if (bitcast<f32>(_e2333) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                        } else {
                            if ((_e2326 < 1.5f) & (_e2338 > 0.5f)) {
                                let _e2754 = storage_0_20_[_e1338];
                                let _e2757 = storage_0_20_[_e1343];
                                let _e2760 = storage_0_20_[_e1348];
                                let _e2762 = (_e397 - bitcast<f32>(_e2754));
                                let _e2764 = (_e398 - bitcast<f32>(_e2757));
                                let _e2766 = (_e399 - bitcast<f32>(_e2760));
                                let _e2767 = abs(_e2762);
                                let _e2768 = abs(_e2764);
                                let _e2770 = select(_e2767, _e2768, (_e2768 > _e2767));
                                let _e2771 = abs(_e2766);
                                let _e2776 = storage_0_20_[_e1366];
                                let _e2782 = select(bitcast<f32>(_e2776), 1f, (bitcast<f32>(_e2776) < 1f));
                                let _e2784 = (_e2782 + -0.1f);
                                let _e2792 = (((_e2782 / _e2784) - ((_e2782 * 0.1f) / (select(_e2770, _e2771, (_e2771 > _e2770)) * _e2784))) + -0.001f);
                                let _e2797 = storage_0_20_[(_e1332 | 3u)];
                                let _e2798 = bitcast<f32>(_e2797);
                                if (_e2798 > 0f) {
                                    let _e2801 = abs(_e2762);
                                    let _e2802 = abs(_e2764);
                                    let _e2803 = abs(_e2766);
                                    let _e2805 = select(_e2802, _e2803, (_e2803 > _e2802));
                                    let _e2807 = select(_e2801, _e2805, (_e2805 > _e2801));
                                    let _e2808 = -(_e2766);
                                    let _e2809 = -(_e2764);
                                    if ((_e2801 >= _e2802) & (_e2801 >= _e2803)) {
                                        if (_e2762 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2809;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2766;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2809;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2808;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e2802 >= _e2803)) {
                                            if (_e2766 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2809;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2762);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2809;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2762;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e2764 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2808;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2762;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2766;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2762;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e2847 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2849 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2851 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2856 = (((_e2849 / _e2807) * 0.5f) + 0.5f);
                                    let _e2861 = (((_e2847 / _e2807) * 0.5f) + 0.5f);
                                    let _e2866 = storage_0_20_[(_e1332 | 1u)];
                                    let _e2872 = storage_0_20_[(_e1332 | 2u)];
                                    let _e2876 = storage_0_20_[_e1916];
                                    let _e2877 = bitcast<f32>(_e2876);
                                    let _e2881 = (((_e2877 - _e2798) * 0.25f) / _e2798);
                                    let _e2883 = (1f - _e2881);
                                    let _e2885 = select(_e2856, _e2881, (_e2856 < _e2881));
                                    let _e2889 = select(_e2861, _e2881, (_e2861 < _e2881));
                                    let _e2902 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2851 * _e2877) + bitcast<f32>(_e2866)) + (select(_e2885, _e2883, (_e2885 > _e2883)) * _e2798)), ((select(_e2889, _e2883, (_e2889 > _e2883)) * _e2798) + bitcast<f32>(_e2872))), 0u, _e2792);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2902;
                                } else {
                                    let _e2906 = storage_0_20_[_e1916];
                                    let _e2912 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2762, _e2764, _e2766), u32(bitcast<f32>(_e2906)), _e2792);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2912;
                                }
                            } else {
                                let _e2918 = storage_0_20_[(_e1332 + 20u)];
                                let _e2924 = storage_0_20_[(_e1332 + 24u)];
                                let _e2930 = storage_0_20_[(_e1332 + 28u)];
                                let _e2936 = storage_0_20_[(_e1332 + 32u)];
                                let _e2948 = storage_0_20_[(_e1332 + 21u)];
                                let _e2954 = storage_0_20_[(_e1332 + 25u)];
                                let _e2960 = storage_0_20_[(_e1332 + 29u)];
                                let _e2966 = storage_0_20_[(_e1332 + 33u)];
                                let _e2978 = storage_0_20_[(_e1332 + 22u)];
                                let _e2984 = storage_0_20_[(_e1332 + 26u)];
                                let _e2990 = storage_0_20_[(_e1332 + 30u)];
                                let _e2996 = storage_0_20_[(_e1332 + 34u)];
                                let _e3008 = storage_0_20_[(_e1332 + 23u)];
                                let _e3014 = storage_0_20_[(_e1332 + 27u)];
                                let _e3020 = storage_0_20_[(_e1332 + 31u)];
                                let _e3026 = storage_0_20_[(_e1332 + 35u)];
                                let _e3033 = ((((_e397 * bitcast<f32>(_e3008)) + (_e398 * bitcast<f32>(_e3014))) + (_e399 * bitcast<f32>(_e3020))) + bitcast<f32>(_e3026));
                                let _e3038 = (((((((_e397 * bitcast<f32>(_e2918)) + (_e398 * bitcast<f32>(_e2924))) + (_e399 * bitcast<f32>(_e2930))) + bitcast<f32>(_e2936)) / _e3033) * 0.5f) + 0.5f);
                                let _e3043 = (0.5f - ((((((_e397 * bitcast<f32>(_e2948)) + (_e398 * bitcast<f32>(_e2954))) + (_e399 * bitcast<f32>(_e2960))) + bitcast<f32>(_e2966)) / _e3033) * 0.5f));
                                let _e3048 = storage_0_20_[(_e1332 | 3u)];
                                let _e3049 = bitcast<f32>(_e3048);
                                let _e3052 = storage_0_20_[_e1916];
                                if (_e3049 > 0f) {
                                    let _e3061 = storage_0_20_[(_e1332 | 1u)];
                                    let _e3067 = storage_0_20_[(_e1332 | 2u)];
                                    let _e3071 = storage_0_20_[_e1916];
                                    let _e3076 = (((bitcast<f32>(_e3071) - _e3049) * 0.25f) / _e3049);
                                    let _e3078 = (1f - _e3076);
                                    let _e3080 = select(_e3038, _e3076, (_e3038 < _e3076));
                                    let _e3084 = select(_e3043, _e3076, (_e3043 < _e3076));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3084, _e3078, (_e3084 > _e3078)) * _e3049) + bitcast<f32>(_e3067));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3080, _e3078, (_e3080 > _e3078)) * _e3049) + bitcast<f32>(_e3061));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3052));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3043;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3038;
                                }
                                let _e3099 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3101 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3103 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3110 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3103, _e3101), _e3099, ((((((_e397 * bitcast<f32>(_e2978)) + (_e398 * bitcast<f32>(_e2984))) + (_e399 * bitcast<f32>(_e2990))) + bitcast<f32>(_e2996)) / _e3033) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e3110;
                            }
                        }
                    }
                    let _e3113 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3113, _e1301, (_e1301 < _e3113));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1301;
                }
                let _e3119 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3119;
                let _e3123 = storage_0_20_[_e1338];
                let _e3126 = storage_0_20_[_e1343];
                let _e3129 = storage_0_20_[_e1348];
                let _e3131 = (bitcast<f32>(_e3123) - _e397);
                let _e3133 = (bitcast<f32>(_e3126) - _e398);
                let _e3135 = (bitcast<f32>(_e3129) - _e399);
                let _e3138 = storage_0_20_[_e1332];
                let _e3144 = select(1f, 0f, (bitcast<f32>(_e3138) < 0.5f));
                let _e3147 = storage_0_20_[_e1422];
                let _e3150 = storage_0_20_[_e1427];
                let _e3153 = storage_0_20_[_e1432];
                let _e3154 = bitcast<f32>(_e3147);
                let _e3155 = bitcast<f32>(_e3150);
                let _e3156 = bitcast<f32>(_e3153);
                let _e3160 = (1f / length(vec3<f32>(_e3154, _e3155, _e3156)));
                let _e3167 = (1f / length(vec3<f32>(_e3131, _e3133, _e3135)));
                let _e3171 = mix((_e3160 * _e3154), (_e3131 * _e3167), _e3144);
                let _e3172 = mix((_e3160 * _e3155), (_e3133 * _e3167), _e3144);
                let _e3173 = mix((_e3160 * _e3156), (_e3135 * _e3167), _e3144);
                let _e3177 = (1f / length(vec3<f32>(_e3171, _e3172, _e3173)));
                let _e3178 = (_e3171 * _e3177);
                let _e3179 = (_e3172 * _e3177);
                let _e3180 = (_e3173 * _e3177);
                let _e3185 = ((_e407 + _e3178) + 0f);
                let _e3187 = ((_e408 + _e3179) + 0f);
                let _e3189 = ((_e409 + _e3180) + 0.000001f);
                let _e3193 = (1f / length(vec3<f32>(_e3185, _e3187, _e3189)));
                let _e3194 = (_e3193 * _e3185);
                let _e3195 = (_e3193 * _e3187);
                let _e3196 = (_e3193 * _e3189);
                let _e3199 = dot(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e3178, _e3179, _e3180));
                let _e3203 = select(_e3199, 0.000001f, (_e3199 < 0.000001f));
                if (_e3203 > 0.000001f) {
                    let _e3208 = dot(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e3194, _e3195, _e3196));
                    let _e3212 = select(_e3208, 0.000001f, (_e3208 < 0.000001f));
                    let _e3215 = dot(vec3<f32>(_e407, _e408, _e409), vec3<f32>(_e3194, _e3195, _e3196));
                    let _e3219 = select(_e3215, 0.000001f, (_e3215 < 0.000001f));
                    let _e3220 = mix(_e1160, _e1024, _e30.y);
                    let _e3221 = mix(_e1160, _e1025, _e30.y);
                    let _e3222 = mix(_e1160, _e1026, _e30.y);
                    let _e3226 = pow(abs(0.85714287f), 5f);
                    let _e3230 = select(_e3226, -(_e3226), (0.85714287f < 0f));
                    let _e3232 = (1f - _e3220);
                    let _e3234 = (_e3220 + (_e3232 * _e3230));
                    let _e3236 = (1f - _e3221);
                    let _e3238 = (_e3221 + (_e3236 * _e3230));
                    let _e3240 = (1f - _e3222);
                    let _e3242 = (_e3222 + (_e3240 * _e3230));
                    let _e3247 = (1f - _e3219);
                    let _e3258 = ((_e3219 * pow(abs(_e3247), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3261 = pow(abs(_e3247), 5f);
                    let _e3265 = select(_e3261, -(_e3261), (_e3247 < 0f));
                    let _e3287 = mix(_e1160, _e1024, _e30.y);
                    let _e3288 = mix(_e1160, _e1025, _e30.y);
                    let _e3289 = mix(_e1160, _e1026, _e30.y);
                    let _e3293 = pow(abs(0.85714287f), 5f);
                    let _e3297 = select(_e3293, -(_e3293), (0.85714287f < 0f));
                    let _e3299 = (1f - _e3287);
                    let _e3301 = (_e3287 + (_e3299 * _e3297));
                    let _e3303 = (1f - _e3288);
                    let _e3305 = (_e3288 + (_e3303 * _e3297));
                    let _e3307 = (1f - _e3289);
                    let _e3309 = (_e3289 + (_e3307 * _e3297));
                    let _e3323 = ((_e3219 * pow(abs(_e3247), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3326 = pow(abs(_e3247), 5f);
                    let _e3330 = select(_e3326, -(_e3326), (_e3247 < 0f));
                    let _e3353 = (_e1164 * sqrt(_e1171));
                    let _e3356 = (_e1166 * (_e1164 * sqrt(_e1171)));
                    let _e3359 = dot(vec3<f32>(_e3194, _e3195, _e3196), vec3<f32>(_e813, _e814, _e815));
                    let _e3362 = dot(vec3<f32>(_e3194, _e3195, _e3196), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                    let _e3364 = (_e3353 * _e3353);
                    let _e3367 = (_e3356 * _e3356);
                    let _e3370 = (_e3212 * _e3212);
                    let _e3371 = (_e3370 + (((_e3359 * _e3359) / _e3364) + ((_e3362 * _e3362) / _e3367)));
                    let _e3378 = (1f / (_e3371 * (((_e3353 * 3.1415927f) * _e3356) * _e3371)));
                    let _e3381 = dot(vec3<f32>(_e407, _e408, _e409), vec3<f32>(_e813, _e814, _e815));
                    let _e3384 = dot(vec3<f32>(_e407, _e408, _e409), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                    let _e3387 = dot(vec3<f32>(_e3178, _e3179, _e3180), vec3<f32>(_e813, _e814, _e815));
                    let _e3390 = dot(vec3<f32>(_e3178, _e3179, _e3180), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                    let _e3396 = (_e3203 * _e3203);
                    let _e3416 = (0.5f / max(((_e416 * sqrt(max((_e3396 + ((_e3364 * (_e3387 * _e3387)) + (_e3367 * (_e3390 * _e3390)))), 0.000001f))) + (_e3203 * sqrt(max((_e944 + ((_e3364 * (_e3381 * _e3381)) + (_e3367 * (_e3384 * _e3384)))), 0.000001f)))), 0.000001f));
                    let _e3435 = (1f / length(vec3<f32>(_e1177, _e1178, _e1179)));
                    let _e3442 = (_e3178 - (_e258 * _e3203));
                    let _e3443 = (_e3179 - (_e259 * _e3203));
                    let _e3444 = (_e3180 - (_e260 * _e3203));
                    let _e3448 = (1f / length(vec3<f32>(_e3442, _e3443, _e3444)));
                    let _e3454 = dot(vec3<f32>((_e1177 * _e3435), (_e1178 * _e3435), (_e1179 * _e3435)), vec3<f32>((_e3442 * _e3448), (_e3443 * _e3448), (_e3444 * _e3448)));
                    let _e3459 = acos(max(_e416, 0f));
                    let _e3462 = acos(max(_e3203, 0f));
                    let _e3486 = (max((1f - dot(vec3<f32>((max(((_e3220 + (_e3232 * _e3265)) - ((_e3234 - (_e3234 * _e1161)) * _e3258)), 0f) * _e1015), (max(((_e3221 + (_e3236 * _e3265)) - ((_e3238 - (_e3238 * _e1162)) * _e3258)), 0f) * _e1015), (max(((_e3222 + (_e3240 * _e3265)) - ((_e3242 - (_e3242 * _e1163)) * _e3258)), 0f) * _e1015)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1183 * 0.5f) / (_e1183 + 0.57f))) + (tan(min(_e3459, _e3462)) * ((((_e1183 * 0.45f) / (_e1183 + 0.09f)) * select(0f, _e3454, (_e3454 > 0f))) * sin(max(_e3459, _e3462))))) * 0.31830987f));
                    let _e3499 = (_e1107 * ((_e1001 * ((((max(((_e3287 + (_e3299 * _e3330)) - ((_e3301 - (_e3301 * _e1161)) * _e3323)), 0f) * _e1015) * _e3378) * _e3416) * _e1014)) + (_e1001 * (((_e20.x * _e87) * _e3486) * _e1014))));
                    let _e3500 = (_e1109 * ((_e1006 * ((((max(((_e3288 + (_e3303 * _e3330)) - ((_e3305 - (_e3305 * _e1162)) * _e3323)), 0f) * _e1015) * _e3378) * _e3416) * _e1014)) + (_e1006 * (((_e20.y * _e87) * _e3486) * _e1014))));
                    let _e3501 = (_e1111 * ((_e1011 * ((((max(((_e3289 + (_e3307 * _e3330)) - ((_e3309 - (_e3309 * _e1163)) * _e3323)), 0f) * _e1015) * _e3378) * _e3416) * _e1014)) + (_e1011 * (((_e20.z * _e87) * _e3486) * _e1014))));
                    if (_e68 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1315;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1313;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1311;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1309;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1307;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1305;
                    } else {
                        let _e3508 = mix(_e1160, _e1024, _e30.y);
                        let _e3509 = mix(_e1160, _e1025, _e30.y);
                        let _e3510 = mix(_e1160, _e1026, _e30.y);
                        let _e3514 = pow(abs(0.85714287f), 5f);
                        let _e3518 = select(_e3514, -(_e3514), (0.85714287f < 0f));
                        let _e3520 = (1f - _e3508);
                        let _e3522 = (_e3508 + (_e3520 * _e3518));
                        let _e3524 = (1f - _e3509);
                        let _e3526 = (_e3509 + (_e3524 * _e3518));
                        let _e3528 = (1f - _e3510);
                        let _e3530 = (_e3510 + (_e3528 * _e3518));
                        let _e3544 = ((_e3219 * pow(abs(_e3247), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e3547 = pow(abs(_e3247), 5f);
                        let _e3551 = select(_e3547, -(_e3547), (_e3247 < 0f));
                        let _e3574 = (_e1164 * sqrt(_e1171));
                        let _e3577 = (_e1166 * (_e1164 * sqrt(_e1171)));
                        let _e3580 = dot(vec3<f32>(_e3194, _e3195, _e3196), vec3<f32>(_e813, _e814, _e815));
                        let _e3583 = dot(vec3<f32>(_e3194, _e3195, _e3196), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                        let _e3585 = (_e3574 * _e3574);
                        let _e3588 = (_e3577 * _e3577);
                        let _e3591 = (_e3370 + (((_e3580 * _e3580) / _e3585) + ((_e3583 * _e3583) / _e3588)));
                        let _e3598 = (1f / (_e3591 * (((_e3574 * 3.1415927f) * _e3577) * _e3591)));
                        let _e3601 = dot(vec3<f32>(_e407, _e408, _e409), vec3<f32>(_e813, _e814, _e815));
                        let _e3604 = dot(vec3<f32>(_e407, _e408, _e409), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                        let _e3607 = dot(vec3<f32>(_e3178, _e3179, _e3180), vec3<f32>(_e813, _e814, _e815));
                        let _e3610 = dot(vec3<f32>(_e3178, _e3179, _e3180), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                        let _e3635 = (0.5f / max(((_e416 * sqrt(max((_e3396 + ((_e3585 * (_e3607 * _e3607)) + (_e3588 * (_e3610 * _e3610)))), 0.000001f))) + (_e3203 * sqrt(max((_e944 + ((_e3585 * (_e3601 * _e3601)) + (_e3588 * (_e3604 * _e3604)))), 0.000001f)))), 0.000001f));
                        let _e3651 = (_e1107 * (_e1001 * ((((max(((_e3508 + (_e3520 * _e3551)) - ((_e3522 - (_e3522 * _e1161)) * _e3544)), 0f) * _e1015) * _e3598) * _e3635) * _e1014)));
                        let _e3652 = (_e1109 * (_e1006 * ((((max(((_e3509 + (_e3524 * _e3551)) - ((_e3526 - (_e3526 * _e1162)) * _e3544)), 0f) * _e1015) * _e3598) * _e3635) * _e1014)));
                        let _e3653 = (_e1111 * (_e1011 * ((((max(((_e3510 + (_e3528 * _e3551)) - ((_e3530 - (_e3530 * _e1163)) * _e3544)), 0f) * _e1015) * _e3598) * _e3635) * _e1014)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1315 + (_e2318 * (_e3203 * _e3651)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1313 + (_e2320 * (_e3203 * _e3652)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1311 + (_e2322 * (_e3203 * _e3653)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1309 + (_e2318 * (_e3203 * (_e3499 - _e3651))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1307 + (_e2320 * (_e3203 * (_e3500 - _e3652))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1305 + (_e2322 * (_e3203 * (_e3501 - _e3653))));
                    }
                    let _e3682 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3684 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3686 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e3688 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3690 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3692 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e1032 {
                        let _e3695 = pow(abs(_e3247), 5f);
                        let _e3703 = (_e1203 * sqrt(_e1210));
                        let _e3706 = (_e1205 * (_e1203 * sqrt(_e1210)));
                        let _e3709 = dot(vec3<f32>(_e3194, _e3195, _e3196), vec3<f32>(_e813, _e814, _e815));
                        let _e3712 = dot(vec3<f32>(_e3194, _e3195, _e3196), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                        let _e3714 = (_e3703 * _e3703);
                        let _e3717 = (_e3706 * _e3706);
                        let _e3720 = (_e3370 + (((_e3709 * _e3709) / _e3714) + ((_e3712 * _e3712) / _e3717)));
                        let _e3730 = dot(vec3<f32>(_e407, _e408, _e409), vec3<f32>(_e813, _e814, _e815));
                        let _e3733 = dot(vec3<f32>(_e407, _e408, _e409), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                        let _e3736 = dot(vec3<f32>(_e3178, _e3179, _e3180), vec3<f32>(_e813, _e814, _e815));
                        let _e3739 = dot(vec3<f32>(_e3178, _e3179, _e3180), vec3<f32>(cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).x, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).y, cross(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e813, _e814, _e815)).z));
                        let _e3766 = ((_e1200 + ((1f - _e1200) * select(_e3695, -(_e3695), (_e3247 < 0f)))) * ((1f / (_e3720 * (((_e3703 * 3.1415927f) * _e3706) * _e3720))) * (0.5f / max(((_e416 * sqrt(max((_e3396 + ((_e3714 * (_e3736 * _e3736)) + (_e3717 * (_e3739 * _e3739)))), 0.000001f))) + (_e3203 * sqrt(max((_e944 + ((_e3714 * (_e3730 * _e3730)) + (_e3717 * (_e3733 * _e3733)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3766 * bitcast<f32>(_e673)) * _e1012);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3766 * bitcast<f32>(_e678)) * _e1012);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3766 * bitcast<f32>(_e683)) * _e1012);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3783 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3785 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3787 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1214 <= 0f)) {
                        let _e3790 = (((_e1219 + -1f) * _e3370) + 1f);
                        let _e3811 = ((_e3219 * ((1f / ((_e1219 * (((1f / _e416) + (1f / _e3203)) + -2f)) + 1f)) * (_e1219 / ((_e3790 * _e3790) * 3.1415927f)))) / max(((_e416 * 4f) * _e3203), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3811 * bitcast<f32>(_e638)) * _e1214);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3811 * bitcast<f32>(_e643)) * _e1214);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3811 * bitcast<f32>(_e648)) * _e1214);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3828 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3830 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3832 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1229 <= 0f)) {
                        let _e3834 = (_e1164 * sqrt(_e1171));
                        if !((_e1230 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e548), 0.000001f))) / _e1230);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e553), 0.000001f))) / _e1230);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e558), 0.000001f))) / _e1230);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e3854 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e3856 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e3858 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e3861 = pow(abs(_e1251), 5f);
                        let _e3870 = (_e3834 * _e3834);
                        let _e3875 = ((_e3370 * (_e3870 + -1f)) + 1f);
                        let _e3881 = (1f - _e3870);
                        let _e3900 = ((1f - (_e1160 + ((1f - _e1160) * select(_e3861, -(_e3861), (_e1251 < 0f))))) * ((_e3870 / (_e3875 * (_e3875 * 3.1415927f))) * (0.5f / max(((_e416 * sqrt(max((_e3870 + (_e3396 * _e3881)), 0.000001f))) + (_e3203 * sqrt(max((_e3870 + (_e944 * _e3881)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1230 * -(_e3854))) * _e3900) * bitcast<f32>(_e548)) * _e1229);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1230 * -(_e3856))) * _e3900) * bitcast<f32>(_e553)) * _e1229);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1230 * -(_e3858))) * _e3900) * bitcast<f32>(_e558)) * _e1229);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3929 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3931 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3933 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1016 <= 0f)) {
                        let _e3938 = length(vec3<f32>((_e1177 - _e3442), (_e1178 - _e3443), (_e1179 - _e3444)));
                        let _e3940 = sqrt(3f);
                        let _e3963 = -(_e3938);
                        let _e3971 = (max(((clamp(((_e416 * _e3203) + (((_e948 + max((1f - _e3396), 0f)) - (_e3938 * _e3938)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e598)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1262 * bitcast<f32>(_e593)), 0.000001f)) * _e3940) * _e3963)) * _e3971) * _e1027) * _e1016);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1262 * bitcast<f32>(_e618)), 0.000001f)) * _e3940) * _e3963)) * _e3971) * _e1028) * _e1016);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1262 * bitcast<f32>(_e623)), 0.000001f)) * _e3940) * _e3963)) * _e3971) * _e1029) * _e1016);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3991 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3993 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3995 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1321 + (_e2318 * (_e3203 * (((_e3499 + _e3783) + (_e3828 + _e3929)) + _e3991))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1319 + (_e2320 * (_e3203 * (((_e3500 + _e3785) + (_e3830 + _e3931)) + _e3993))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1317 + (_e2322 * (_e3203 * (((_e3501 + _e3787) + (_e3832 + _e3933)) + _e3995))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3682;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3684;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3686;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3688;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3690;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3692;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1321;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1319;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1317;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1315;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1313;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1311;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1309;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1307;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1305;
                }
                let _e4036 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4036;
                let _e4039 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4039;
                let _e4042 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4042;
                let _e4045 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4045;
                let _e4048 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4048;
                let _e4051 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4051;
                let _e4054 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4054;
                let _e4057 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4057;
                let _e4060 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4060;
                let _e4063 = (_e1303 + 1u);
                if (_e4063 == _e1121) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4036;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4039;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4042;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4045;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4048;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4051;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4054;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4057;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4060;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3119;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3119;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4063;
                    diff_acc_u002e_sroa_u002e_9_ = _e4060;
                    diff_acc_u002e_sroa_u002e_6_ = _e4057;
                    diff_acc_u002e_sroa_u002e_0_ = _e4054;
                    spec_acc_u002e_sroa_u002e_9_ = _e4051;
                    spec_acc_u002e_sroa_u002e_6_ = _e4048;
                    spec_acc_u002e_sroa_u002e_0_ = _e4045;
                    lo_u002e_sroa_u002e_9_ = _e4042;
                    lo_u002e_sroa_u002e_6_ = _e4039;
                    lo_u002e_sroa_u002e_0_ = _e4036;
                    continue;
                }
            }
        }
        let _e4125 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4127 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4129 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4131 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4133 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4135 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4137 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4139 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4141 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4143 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4153 = uniform_struct_0_1_.f0_.x;
        let _e4157 = uniform_struct_0_1_.f0_.y;
        let _e4161 = uniform_struct_0_1_.f0_.z;
        let _e4165 = (_e50 * (mix(_e20.x, (_e20.x * _e1015), _e30.y) * _e4153));
        let _e4166 = (_e50 * (mix(_e20.y, (_e20.y * _e1015), _e30.y) * _e4157));
        let _e4167 = (_e50 * (mix(_e20.z, (_e20.z * _e1015), _e30.y) * _e4161));
        let _e4168 = bitcast<f32>(_e708);
        if !((_e4168 <= 0f)) {
            let _e4172 = ((_e36.x * bitcast<f32>(_e713)) * _e4168);
            let _e4173 = ((_e36.y * bitcast<f32>(_e718)) * _e4168);
            let _e4174 = ((_e30.z * bitcast<f32>(_e723)) * _e4168);
            let _e4176 = (1f - _e416);
            let _e4179 = pow(abs(_e4176), 5f);
            let _e4189 = ((1f - _e1012) + ((1f - select(_e4179, -(_e4179), (_e4176 < 0f))) * _e1012));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4172 + ((((_e4172 * bitcast<f32>(_e673)) * _e4189) - _e4172) * _e1012));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4173 + ((((_e4173 * bitcast<f32>(_e678)) * _e4189) - _e4173) * _e1012));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4174 + ((((_e4174 * bitcast<f32>(_e683)) * _e4189) - _e4174) * _e1012));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4218 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4220 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4222 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4223 = bitcast<f32>(_e503);
        let _e4228 = ((_e4223 + -1f) / (_e4223 + 1f));
        let _e4229 = (_e4228 * _e4228);
        let _e4237 = (dot(vec3<f32>(_e258, _e259, _e260), vec3<f32>(_e407, _e408, _e409)) * 2f);
        let _e4246 = uniform_struct_0_1_.f4_;
        let _e4251 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e258 * _e4237) - _e407), ((_e259 * _e4237) - _e408), ((_e260 * _e4237) - _e409)), (_e780 * _e4246));
        let _e4257 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e258, _e259, _e260));
        let _e4263 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e416, _e780));
        let _e4268 = uniform_struct_0_1_.f3_;
        let _e4275 = (_e4251.x * ((mix(_e4229, _e1024, _e30.y) * _e4263.x) + _e4263.y));
        let _e4276 = (_e4251.y * ((mix(_e4229, _e1025, _e30.y) * _e4263.x) + _e4263.y));
        let _e4277 = (_e4251.z * ((mix(_e4229, _e1026, _e30.y) * _e4263.x) + _e4263.y));
        let _e4281 = max((1f - _e4263.y), 0f);
        let _e4294 = (_e50 * (_e4268 * (_e4275 + (((_e20.x * _e94) * _e4257.x) * _e4281))));
        let _e4295 = (_e50 * (_e4268 * (_e4276 + (((_e20.y * _e94) * _e4257.y) * _e4281))));
        let _e4296 = (_e50 * (_e4268 * (_e4277 + (((_e20.z * _e94) * _e4257.z) * _e4281))));
        let _e4297 = (_e4268 * _e4275);
        let _e4298 = (_e4268 * _e4276);
        let _e4299 = (_e4268 * _e4277);
        let _e4312 = !((bitcast<f32>(_e738) >= 0.5f));
        let _e4313 = select(_e4218, (((_e4125 + _e4165) + _e4218) + _e4294), _e4312);
        let _e4314 = select(_e4220, (((_e4127 + _e4166) + _e4220) + _e4295), _e4312);
        let _e4315 = select(_e4222, (((_e4129 + _e4167) + _e4222) + _e4296), _e4312);
        let _e4319 = ((_e4313 <= _e4313) && (0f <= 0f));
        if _e4319 {
            if (abs(_e4313) < 100000000000000000000f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e4313;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4329 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4333 = ((_e4314 <= _e4314) && (0f <= 0f));
        if _e4333 {
            if (abs(_e4314) < 100000000000000000000f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e4314;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4343 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4347 = ((_e4315 <= _e4315) && (0f <= 0f));
        if _e4347 {
            if (abs(_e4315) < 100000000000000000000f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e4315;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4357 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4319 {
            if !((abs(_e4313) < 100000000000000000000f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4378 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4333 {
            if !((abs(_e4314) < 100000000000000000000f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4390 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4347 {
            if !((abs(_e4315) < 100000000000000000000f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4402 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4404 = select(_e4402, _e4390, (_e4390 > _e4402));
        let _e4406 = select(_e4404, _e4378, (_e4378 > _e4404));
        let _e4417 = select(0f, 1f, (dot(vec3<f32>(_e4329, _e4343, _e4357), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4451 = (select(0f, 1f, (_e68 == 4u)) * _e780);
        let _e4458 = (select(0f, 1f, (_e68 == 6u)) * _e4143);
        let _e4465 = ((_e4458 + (_e138 + (_e4451 + ((_e117 * ((_e4137 + _e4165) + (_e4294 - _e4297))) + ((_e112 * _e4297) + ((_e107 * _e4131) + (_e102 * _e4329))))))) + (_e137 * mix(mix(_e4329, 1f, _e4417), 1f, _e4406)));
        let _e4466 = ((_e4458 + (_e138 + (_e4451 + ((_e117 * ((_e4139 + _e4166) + (_e4295 - _e4298))) + ((_e112 * _e4298) + ((_e107 * _e4133) + (_e102 * _e4343))))))) + (_e137 * mix(mix(_e4343, 0f, _e4417), 0f, _e4406)));
        let _e4467 = ((_e4458 + (_e138 + (_e4451 + ((_e117 * ((_e4141 + _e4167) + (_e4296 - _e4299))) + ((_e112 * _e4299) + ((_e107 * _e4135) + (_e102 * _e4357))))))) + (_e137 * mix(mix(_e4357, 0f, _e4417), 1f, _e4406)));
        let _e4475 = (((_e4465 * 0.2126f) + (_e4466 * 0.7152f)) + (_e4467 * 0.0722f));
        let _e4482 = (_e265 / (select(_e4475, 0f, (_e4475 < 0f)) + 1f));
        let _e4486 = (_e194 + (_e4465 * _e4482));
        out_u002e_3_ = _e4486;
        let _e4488 = (_e196 + (_e4466 * _e4482));
        out_u002e_6_ = _e4488;
        let _e4490 = (_e198 + (_e4467 * _e4482));
        out_u002e_9_ = _e4490;
        let _e4493 = (_e176 + (_e265 * _e781));
        out_u002e_188_ = _e4493;
        let _e4495 = (_e178 + _e4482);
        out_u002e_189_ = _e4495;
        let _e4501 = select(0f, 1f, (_e192 == 0u));
        let _e4502 = mix(_e200, _e4465, _e4501);
        out_u002e_0_ = _e4502;
        let _e4504 = mix(_e202, _e4466, _e4501);
        out_u002e_0_1 = _e4504;
        let _e4506 = mix(_e204, _e4467, _e4501);
        out_u002e_0_2 = _e4506;
        let _e4510 = (_e180 + (_e4501 * (_e781 - _e180)));
        out_u002e_0_3 = _e4510;
        let _e4513 = (_e192 + 1u);
        if (_e4513 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e4493;
            weight_u002e_sroa_u002e_0_ = _e4495;
            single_alpha_u002e_sroa_u002e_0_ = _e4510;
            covered_count_u002e_sroa_u002e_0_ = _e307;
            have_ref_u002e_sroa_u002e_0_ = select(_e184, _e265, (_e265 > _e184));
            disagree_acc_u002e_sroa_u002e_0_ = _e297;
            ref_depth_u002e_sroa_u002e_0_ = (_e188 + (_e272 * _e271));
            ref_id_u002e_sroa_u002e_0_ = select(_e190, _e220.x, _e268);
            s_u002e_sroa_u002e_0_ = _e4513;
            acc_u002e_sroa_u002e_0_ = _e4486;
            acc_u002e_sroa_u002e_4_ = _e4488;
            acc_u002e_sroa_u002e_7_ = _e4490;
            single_u002e_sroa_u002e_0_ = _e4502;
            single_u002e_sroa_u002e_4_ = _e4504;
            single_u002e_sroa_u002e_7_ = _e4506;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e206, _e258, _e271);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e208, _e259, _e271);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e210, _e260, _e271);
            continue;
        }
    }
    let _e4535 = out_u002e_16_;
    let _e4537 = out_u002e_15_;
    let _e4539 = out_u002e_189_;
    let _e4541 = out_u002e_3_;
    let _e4543 = out_u002e_6_;
    let _e4545 = out_u002e_9_;
    let _e4547 = out_u002e_0_;
    let _e4549 = out_u002e_0_1;
    let _e4551 = out_u002e_0_2;
    let _e4553 = out_u002e_188_;
    let _e4555 = out_u002e_0_3;
    let _e4560 = select(0f, 1f, (_e4535 == 0f));
    let _e4573 = select(0f, 1f, select(false, (select(1f, _e4537, (_e4537 < 1f)) == 0f), (_e4535 == 4f)));
    let _e4577 = (1f - select(_e4560, _e4573, (_e4573 > _e4560)));
    let _e4581 = select(_e4539, 0.000001f, (_e4539 < 0.000001f));
    let _e4583 = (1f / _e4581);
    fragment_out = vec4<f32>(mix(_e4547, (_e4541 * _e4583), _e4577), mix(_e4549, (_e4543 * _e4583), _e4577), mix(_e4551, (_e4545 * _e4583), _e4577), (_e4555 + (((_e4553 / _e4581) - _e4555) * _e4577)));
    let _e4597 = fragment_out;
    return _e4597;
}
