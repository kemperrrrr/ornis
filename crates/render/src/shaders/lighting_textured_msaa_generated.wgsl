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
fn fs_main_lighting_textured_msaa(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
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
    var out_u002e_234_: f32;
    var out_u002e_235_: f32;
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
        let _e223 = (_e220.x & 4095u);
        let _e228 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e192);
        let _e233 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e192);
        let _e239 = ((1f - abs(_e228.x)) - abs(_e233.y));
        let _e244 = select(0f, -(_e239), (_e239 < 0f));
        let _e248 = -(_e244);
        let _e254 = (_e228.x + select(_e248, _e244, !((_e228.x >= 0f))));
        let _e255 = (_e233.y + select(_e248, _e244, !((_e233.y >= 0f))));
        let _e259 = (1f / length(vec3<f32>(_e254, _e255, _e239)));
        let _e260 = (_e259 * _e254);
        let _e261 = (_e259 * _e255);
        let _e262 = (_e239 * _e259);
        let _e264 = (_e215 < 1f);
        let _e267 = select(0f, 1f, _e264);
        let _e270 = ((_e184 == 0f) & _e264);
        let _e273 = select(0f, 1f, _e270);
        let _e274 = (_e215 - _e188);
        let _e280 = select(0f, 1f, (abs(_e274) > 0.002f));
        let _e288 = select(0f, 1f, (dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e206, _e208, _e210)) < 0.999f));
        let _e292 = select(1f, 0f, (_e223 == _e190));
        let _e294 = select(_e288, _e292, (_e292 > _e288));
        let _e299 = (_e186 + (_e184 * (_e267 * select(_e280, _e294, (_e294 > _e280)))));
        out_u002e_15_ = _e299;
        let _e309 = (_e182 + _e267);
        out_u002e_16_ = _e309;
        let _e314 = uniform_struct_0_0_.f4_.w;
        let _e318 = uniform_struct_0_0_.f5_.w;
        let _e322 = uniform_struct_0_0_.f6_.w;
        let _e326 = uniform_struct_0_0_.f7_.w;
        let _e332 = (_e326 + (((_e77 * _e314) + (_e81 * _e318)) + (_e215 * _e322)));
        let _e336 = uniform_struct_0_0_.f4_.x;
        let _e340 = uniform_struct_0_0_.f5_.x;
        let _e344 = uniform_struct_0_0_.f6_.x;
        let _e348 = uniform_struct_0_0_.f7_.x;
        let _e358 = uniform_struct_0_0_.f4_.y;
        let _e362 = uniform_struct_0_0_.f5_.y;
        let _e366 = uniform_struct_0_0_.f6_.y;
        let _e370 = uniform_struct_0_0_.f7_.y;
        let _e380 = uniform_struct_0_0_.f4_.z;
        let _e384 = uniform_struct_0_0_.f5_.z;
        let _e388 = uniform_struct_0_0_.f6_.z;
        let _e392 = uniform_struct_0_0_.f7_.z;
        let _e399 = ((_e348 + (((_e77 * _e336) + (_e81 * _e340)) + (_e215 * _e344))) / _e332);
        let _e400 = ((_e370 + (((_e77 * _e358) + (_e81 * _e362)) + (_e215 * _e366))) / _e332);
        let _e401 = ((_e392 + (((_e77 * _e380) + (_e81 * _e384)) + (_e215 * _e388))) / _e332);
        let _e402 = (_e54 - _e399);
        let _e403 = (_e58 - _e400);
        let _e404 = (_e62 - _e401);
        let _e408 = (1f / length(vec3<f32>(_e402, _e403, _e404)));
        let _e409 = (_e402 * _e408);
        let _e410 = (_e403 * _e408);
        let _e411 = (_e408 * _e404);
        let _e414 = dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e409, _e410, _e411));
        let _e416 = (_e414 > 0.000001f);
        let _e418 = select(0.000001f, _e414, _e416);
        let _e420 = (_e223 * 80u);
        let _e423 = storage_0_2_[_e420];
        let _e428 = storage_0_2_[(_e420 | 1u)];
        let _e453 = storage_0_2_[(_e420 | 8u)];
        let _e455 = (_e420 | 9u);
        let _e458 = storage_0_2_[_e455];
        let _e459 = bitcast<f32>(_e458);
        let _e460 = dpdx(_e260);
        let _e461 = dpdx(_e261);
        let _e462 = dpdx(_e262);
        let _e463 = dpdy(_e260);
        let _e464 = dpdy(_e261);
        let _e465 = dpdy(_e262);
        let _e476 = (((dot(vec3<f32>(_e460, _e461, _e462), vec3<f32>(_e460, _e461, _e462)) + dot(vec3<f32>(_e463, _e464, _e465), vec3<f32>(_e463, _e464, _e465))) * 0.15f) * 2f);
        let _e481 = (_e459 * _e459);
        let _e483 = ((_e481 * _e481) + select(0.2f, _e476, (_e476 < 0.2f)));
        let _e487 = select(_e483, 0f, (_e483 < 0f));
        let _e491 = select(_e487, 1f, (_e487 > 1f));
        let _e505 = storage_0_2_[(_e420 | 10u)];
        let _e510 = storage_0_2_[(_e420 | 11u)];
        let _e515 = storage_0_2_[(_e420 | 12u)];
        let _e520 = storage_0_2_[(_e420 | 13u)];
        let _e525 = storage_0_2_[(_e420 | 14u)];
        let _e530 = storage_0_2_[(_e420 + 16u)];
        let _e535 = storage_0_2_[(_e420 + 17u)];
        let _e550 = storage_0_2_[(_e420 + 20u)];
        let _e555 = storage_0_2_[(_e420 + 21u)];
        let _e560 = storage_0_2_[(_e420 + 22u)];
        let _e585 = storage_0_2_[(_e420 + 28u)];
        let _e590 = storage_0_2_[(_e420 + 29u)];
        let _e595 = storage_0_2_[(_e420 + 30u)];
        let _e600 = storage_0_2_[(_e420 + 31u)];
        let _e605 = storage_0_2_[(_e420 + 32u)];
        let _e610 = storage_0_2_[(_e420 + 33u)];
        let _e615 = storage_0_2_[(_e420 + 34u)];
        let _e620 = storage_0_2_[(_e420 + 36u)];
        let _e625 = storage_0_2_[(_e420 + 37u)];
        let _e630 = storage_0_2_[(_e420 + 40u)];
        let _e635 = storage_0_2_[(_e420 + 41u)];
        let _e640 = storage_0_2_[(_e420 + 44u)];
        let _e645 = storage_0_2_[(_e420 + 45u)];
        let _e650 = storage_0_2_[(_e420 + 46u)];
        let _e655 = storage_0_2_[(_e420 + 48u)];
        let _e660 = storage_0_2_[(_e420 + 49u)];
        let _e665 = storage_0_2_[(_e420 + 50u)];
        let _e670 = storage_0_2_[(_e420 + 51u)];
        let _e675 = storage_0_2_[(_e420 + 52u)];
        let _e680 = storage_0_2_[(_e420 + 53u)];
        let _e685 = storage_0_2_[(_e420 + 54u)];
        let _e690 = storage_0_2_[(_e420 + 56u)];
        let _e695 = storage_0_2_[(_e420 + 60u)];
        let _e700 = storage_0_2_[(_e420 + 61u)];
        let _e705 = storage_0_2_[(_e420 + 62u)];
        let _e710 = storage_0_2_[(_e420 + 64u)];
        let _e715 = storage_0_2_[(_e420 + 68u)];
        let _e720 = storage_0_2_[(_e420 + 69u)];
        let _e725 = storage_0_2_[(_e420 + 70u)];
        let _e730 = storage_0_2_[(_e420 + 72u)];
        let _e740 = storage_0_2_[(_e420 + 74u)];
        let _e747 = dpdx(_e260);
        let _e748 = dpdx(_e261);
        let _e749 = dpdx(_e262);
        let _e750 = dpdy(_e260);
        let _e751 = dpdy(_e261);
        let _e752 = dpdy(_e262);
        let _e763 = (((dot(vec3<f32>(_e747, _e748, _e749), vec3<f32>(_e747, _e748, _e749)) + dot(vec3<f32>(_e750, _e751, _e752), vec3<f32>(_e750, _e751, _e752))) * 0.15f) * 2f);
        let _e768 = ((_e82 * _e82) + select(0.2f, _e763, (_e763 < 0.2f)));
        let _e772 = select(_e768, 0f, (_e768 < 0f));
        let _e776 = select(_e772, 1f, (_e772 > 1f));
        let _e782 = sqrt(sqrt(select(0f, _e776, (_e776 > 0f))));
        let _e783 = bitcast<f32>(_e730);
        let _e806 = (cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e808 = (cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e810 = (cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e814 = (1f / length(vec3<f32>(_e806, _e808, _e810)));
        let _e815 = (_e806 * _e814);
        let _e816 = (_e808 * _e814);
        let _e817 = (_e810 * _e814);
        let _e833 = uniform_struct_0_0_.f0_.x;
        let _e837 = uniform_struct_0_0_.f1_.x;
        let _e841 = uniform_struct_0_0_.f2_.x;
        let _e845 = uniform_struct_0_0_.f3_.x;
        let _e855 = uniform_struct_0_0_.f0_.y;
        let _e859 = uniform_struct_0_0_.f1_.y;
        let _e863 = uniform_struct_0_0_.f2_.y;
        let _e867 = uniform_struct_0_0_.f3_.y;
        let _e877 = uniform_struct_0_0_.f0_.w;
        let _e881 = uniform_struct_0_0_.f1_.w;
        let _e885 = uniform_struct_0_0_.f2_.w;
        let _e889 = uniform_struct_0_0_.f3_.w;
        let _e895 = (_e889 + (((_e399 * _e877) + (_e400 * _e881)) + (_e401 * _e885)));
        let _e899 = select(0.5f, _e895, (_e895 > 0.5f));
        let _e940 = ((((min(u32(floor((((((_e867 + (((_e399 * _e855) + (_e400 * _e859)) + (_e401 * _e863))) / _e899) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e845 + (((_e399 * _e833) + (_e400 * _e837)) + (_e401 * _e841))) / _e899) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e899 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e942 = bitcast<f32>(_e705);
        let _e946 = (_e418 * _e418);
        let _e950 = max((1f - _e946), 0f);
        let _e952 = (sqrt(_e950) / _e942);
        let _e963 = ((_e942 + -1f) / (_e942 + 1f));
        let _e965 = (_e963 * _e963);
        let _e969 = (((bitcast<f32>(_e700) * 1000f) * (_e942 * 12.566371f)) * sqrt(max((1f - (_e952 * _e952)), 0f)));
        let _e980 = (_e965 * 2f);
        let _e986 = (1f - (_e965 * _e965));
        let _e998 = clamp(bitcast<f32>(_e695), 0f, 1f);
        let _e1003 = ((_e998 * ((((_e980 * cos((_e969 / 650f))) / _e986) + 1f) + -1f)) + 1f);
        let _e1008 = ((_e998 * ((((_e980 * cos((_e969 / 550f))) / _e986) + 1f) + -1f)) + 1f);
        let _e1013 = ((_e998 * ((((_e980 * cos((_e969 / 450f))) / _e986) + 1f) + -1f)) + 1f);
        let _e1014 = bitcast<f32>(_e655);
        let _e1015 = bitcast<f32>(_e690);
        let _e1016 = bitcast<f32>(_e423);
        let _e1017 = bitcast<f32>(_e453);
        let _e1018 = bitcast<f32>(_e585);
        let _e1023 = ((_e1015 + -1f) / (_e1015 + 1f));
        let _e1026 = (_e20.x * _e1016);
        let _e1027 = (_e20.y * _e1016);
        let _e1028 = (_e20.z * _e1016);
        let _e1029 = bitcast<f32>(_e605);
        let _e1030 = bitcast<f32>(_e610);
        let _e1031 = bitcast<f32>(_e615);
        let _e1034 = !((_e1014 <= 0f));
        if _e1034 {
            let _e1040 = (1f - ((1f - (_e1023 * _e1023)) / (_e1015 * _e1015)));
            let _e1042 = (1f - _e1040);
            let _e1043 = (_e1028 * _e1017);
            let _e1056 = (_e1027 * _e1017);
            let _e1069 = (_e1026 * _e1017);
            let _e1083 = (_e1014 * bitcast<f32>(_e670));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1083 * ((_e1042 / max((1f - ((_e1069 + (_e30.y * ((((_e20.x - _e1029) * _e1018) + _e1029) - _e1069))) * _e1040)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1083 * ((_e1042 / max((1f - ((_e1056 + (_e30.y * ((((_e20.y - _e1030) * _e1018) + _e1030) - _e1056))) * _e1040)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1083 * ((_e1042 / max((1f - ((_e1043 + (_e30.y * ((((_e20.z - _e1031) * _e1018) + _e1031) - _e1043))) * _e1040)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1109 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1111 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1113 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1116 = storage_0_22_[_e940];
        let _e1121 = storage_0_22_[(_e940 | 1u)];
        let _e1123 = ((_e1121 * _e65) + _e71);
        if (_e1123 == 0u) {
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
            let _e1154 = bitcast<f32>(_e428);
            let _e1155 = bitcast<f32>(_e505);
            let _e1161 = ((_e1155 + -1f) / (_e1155 + 1f));
            let _e1162 = (_e1161 * _e1161);
            let _e1163 = bitcast<f32>(_e515);
            let _e1164 = bitcast<f32>(_e520);
            let _e1165 = bitcast<f32>(_e525);
            let _e1167 = (1f - bitcast<f32>(_e510));
            let _e1172 = (2f / ((_e1167 * _e1167) + 1f));
            let _e1176 = (_e409 - (_e260 * _e418));
            let _e1177 = (_e410 - (_e261 * _e418));
            let _e1178 = (_e411 - (_e262 * _e418));
            let _e1182 = bitcast<f32>(_e660);
            let _e1183 = (_e1023 * _e1023);
            let _e1186 = (_e1182 * _e1182);
            let _e1188 = (1f - bitcast<f32>(_e665));
            let _e1193 = (2f / ((_e1188 * _e1188) + 1f));
            let _e1197 = bitcast<f32>(_e630);
            let _e1201 = bitcast<f32>(_e635);
            let _e1202 = (_e1201 * _e1201);
            let _e1212 = bitcast<f32>(_e530);
            let _e1213 = bitcast<f32>(_e535);
            let _e1235 = select(0.999999f, (1f - _e414), _e416);
            let _e1246 = bitcast<f32>(_e590);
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
                let _e1285 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1287 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1289 = diff_acc_u002e_sroa_u002e_9_;
                let _e1291 = diff_acc_u002e_sroa_u002e_6_;
                let _e1293 = diff_acc_u002e_sroa_u002e_0_;
                let _e1295 = spec_acc_u002e_sroa_u002e_9_;
                let _e1297 = spec_acc_u002e_sroa_u002e_6_;
                let _e1299 = spec_acc_u002e_sroa_u002e_0_;
                let _e1301 = lo_u002e_sroa_u002e_9_;
                let _e1303 = lo_u002e_sroa_u002e_6_;
                let _e1305 = lo_u002e_sroa_u002e_0_;
                if (_e1287 < _e71) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1287;
                } else {
                    let _e1311 = storage_0_21_[(((_e1116 * _e65) - _e71) + _e1287)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1311;
                }
                let _e1314 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1316 = (_e1314 * 36u);
                let _e1319 = storage_0_20_[_e1316];
                let _e1320 = bitcast<f32>(_e1319);
                let _e1323 = storage_0_20_[_e1316];
                let _e1324 = bitcast<f32>(_e1323);
                let _e1326 = (_e1316 + 8u);
                let _e1329 = storage_0_20_[_e1326];
                let _e1331 = (_e1316 + 9u);
                let _e1334 = storage_0_20_[_e1331];
                let _e1336 = (_e1316 + 10u);
                let _e1339 = storage_0_20_[_e1336];
                if (_e1324 < 2.5f) {
                    surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1329);
                    surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1334);
                    surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1339);
                } else {
                    let _e1352 = storage_0_20_[(_e1316 | 1u)];
                    let _e1353 = bitcast<f32>(_e1352);
                    let _e1358 = storage_0_20_[(_e1316 | 2u)];
                    let _e1359 = bitcast<f32>(_e1358);
                    let _e1364 = storage_0_20_[(_e1316 | 3u)];
                    let _e1365 = bitcast<f32>(_e1364);
                    if (_e1324 < 4f) {
                        let _e1372 = storage_0_20_[(_e1316 + 4u)];
                        let _e1377 = storage_0_20_[(_e1316 + 5u)];
                        let _e1382 = storage_0_20_[(_e1316 + 6u)];
                        let _e1383 = bitcast<f32>(_e1372);
                        let _e1384 = bitcast<f32>(_e1377);
                        let _e1385 = bitcast<f32>(_e1382);
                        let _e1389 = (1f / length(vec3<f32>(_e1383, _e1384, _e1385)));
                        let _e1390 = (_e1389 * _e1383);
                        let _e1391 = (_e1389 * _e1384);
                        let _e1392 = (_e1389 * _e1385);
                        let _e1397 = storage_0_20_[(_e1316 + 17u)];
                        let _e1398 = bitcast<f32>(_e1397);
                        let _e1403 = storage_0_20_[(_e1316 + 18u)];
                        let _e1404 = bitcast<f32>(_e1403);
                        let _e1405 = bitcast<f32>(_e1329);
                        let _e1406 = bitcast<f32>(_e1334);
                        let _e1407 = bitcast<f32>(_e1339);
                        let _e1408 = (_e399 - _e1405);
                        let _e1409 = (_e400 - _e1406);
                        let _e1410 = (_e401 - _e1407);
                        let _e1414 = (1f / length(vec3<f32>(_e1353, _e1359, _e1365)));
                        let _e1415 = (_e1414 * _e1353);
                        let _e1416 = (_e1414 * _e1359);
                        let _e1417 = (_e1414 * _e1365);
                        let _e1422 = clamp(dot(vec3<f32>(_e1408, _e1409, _e1410), vec3<f32>(_e1390, _e1391, _e1392)), -(_e1398), _e1398);
                        let _e1427 = clamp(dot(vec3<f32>(_e1408, _e1409, _e1410), vec3<f32>(_e1415, _e1416, _e1417)), -(_e1404), _e1404);
                        surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1390 * _e1422) + (_e1415 * _e1427)) + _e1405);
                        surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1391 * _e1422) + (_e1416 * _e1427)) + _e1406);
                        surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1392 * _e1422) + (_e1417 * _e1427)) + _e1407);
                    } else {
                        let _e1447 = storage_0_20_[(_e1316 + 17u)];
                        let _e1451 = (1f / length(vec3<f32>(_e1353, _e1359, _e1365)));
                        let _e1452 = (_e1451 * _e1353);
                        let _e1453 = (_e1451 * _e1359);
                        let _e1454 = (_e1451 * _e1365);
                        let _e1455 = bitcast<f32>(_e1329);
                        let _e1456 = bitcast<f32>(_e1334);
                        let _e1457 = bitcast<f32>(_e1339);
                        let _e1458 = (_e399 - _e1455);
                        let _e1459 = (_e400 - _e1456);
                        let _e1460 = (_e401 - _e1457);
                        let _e1463 = dot(vec3<f32>(_e1458, _e1459, _e1460), vec3<f32>(_e1452, _e1453, _e1454));
                        let _e1467 = (_e1458 - (_e1463 * _e1452));
                        let _e1468 = (_e1459 - (_e1463 * _e1453));
                        let _e1469 = (_e1460 - (_e1463 * _e1454));
                        let _e1471 = length(vec3<f32>(_e1467, _e1468, _e1469));
                        if (_e1471 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1447) / _e1471), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e1482 = pull_u002e_sroa_u002e_0_u002e_0_2;
                        surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1467 * _e1482) + _e1455);
                        surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1468 * _e1482) + _e1456);
                        surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1469 * _e1482) + _e1457);
                    }
                }
                let _e1493 = surface_u002e_sroa_u002e_0_u002e_0_;
                let _e1495 = surface_u002e_sroa_u002e_6_u002e_0_;
                let _e1497 = surface_u002e_sroa_u002e_9_u002e_0_;
                let _e1502 = length(vec3<f32>((_e1493 - _e399), (_e1495 - _e400), (_e1497 - _e401)));
                let _e1504 = (_e1320 < 0.5f);
                let _e1507 = select(1f, 0f, _e1504);
                let _e1509 = (_e1316 + 16u);
                let _e1512 = storage_0_20_[_e1509];
                let _e1513 = bitcast<f32>(_e1512);
                let _e1525 = storage_0_20_[(_e1316 + 12u)];
                let _e1530 = storage_0_20_[(_e1316 + 13u)];
                let _e1535 = storage_0_20_[(_e1316 + 14u)];
                let _e1540 = storage_0_20_[(_e1316 + 15u)];
                let _e1541 = bitcast<f32>(_e1540);
                let _e1544 = storage_0_20_[_e1326];
                let _e1547 = storage_0_20_[_e1331];
                let _e1550 = storage_0_20_[_e1336];
                let _e1552 = (_e399 - bitcast<f32>(_e1544));
                let _e1554 = (_e400 - bitcast<f32>(_e1547));
                let _e1556 = (_e401 - bitcast<f32>(_e1550));
                let _e1560 = (1f / length(vec3<f32>(_e1552, _e1554, _e1556)));
                let _e1565 = (_e1316 + 4u);
                let _e1568 = storage_0_20_[_e1565];
                let _e1570 = (_e1316 + 5u);
                let _e1573 = storage_0_20_[_e1570];
                let _e1575 = (_e1316 + 6u);
                let _e1578 = storage_0_20_[_e1575];
                let _e1579 = bitcast<f32>(_e1568);
                let _e1580 = bitcast<f32>(_e1573);
                let _e1581 = bitcast<f32>(_e1578);
                let _e1585 = (1f / length(vec3<f32>(_e1579, _e1580, _e1581)));
                let _e1596 = select(1f, 0f, (_e1320 < 1.5f));
                let _e1602 = (_e1316 + 18u);
                let _e1605 = storage_0_20_[_e1602];
                let _e1608 = (_e1316 + 17u);
                let _e1611 = storage_0_20_[_e1608];
                let _e1615 = mix(1f, smoothstep(bitcast<f32>(_e1605), bitcast<f32>(_e1611), dot(vec3<f32>((_e1585 * _e1579), (_e1585 * _e1580), (_e1585 * _e1581)), vec3<f32>((_e1552 * _e1560), (_e1554 * _e1560), (_e1556 * _e1560)))), select(0f, _e1596, (_e1320 < 2.5f)));
                let _e1616 = (_e1502 * _e1502);
                let _e1631 = (mix(1f, (1f - smoothstep((_e1513 * 0.99f), _e1513, _e1502)), _e1507) * mix(1f, (1f / select(_e1616, 0.000001f, (_e1616 < 0.000001f))), _e1507));
                let _e1635 = (_e1615 * ((bitcast<f32>(_e1525) * _e1541) * _e1631));
                let _e1636 = (_e1615 * ((bitcast<f32>(_e1530) * _e1541) * _e1631));
                let _e1637 = (_e1615 * ((bitcast<f32>(_e1535) * _e1541) * _e1631));
                let _e1641 = select((1f - _e1596), 0f, _e1504);
                if (((1f - _e1507) * select(1f, 0f, (_e1513 < 0.5f))) > 0.5f) {
                    let _e1656 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1661 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1666 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1669 = dot(vec3<f32>((_e399 - _e54), (_e400 - _e58), (_e401 - _e62)), vec3<f32>(_e1656, _e1661, _e1666));
                    let _e1674 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1679 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1684 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1689 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1693 = uniform_struct_0_1_.f6_.f3_;
                    let _e1697 = select(1f, 0f, (_e1669 < _e1679));
                    let _e1701 = select(1f, 0f, (_e1669 < _e1684));
                    let _e1705 = select(1f, 0f, (_e1669 < _e1689));
                    let _e1708 = u32(((_e1697 + _e1701) + _e1705));
                    let _e1711 = mix(mix(mix(_e1679, _e1684, _e1697), _e1689, _e1701), _e1693, _e1705);
                    let _e1721 = uniform_struct_0_1_.f6_.f0_[_e1708].f0_.x;
                    let _e1728 = uniform_struct_0_1_.f6_.f0_[_e1708].f1_.x;
                    let _e1735 = uniform_struct_0_1_.f6_.f0_[_e1708].f2_.x;
                    let _e1742 = uniform_struct_0_1_.f6_.f0_[_e1708].f3_.x;
                    let _e1755 = uniform_struct_0_1_.f6_.f0_[_e1708].f0_.y;
                    let _e1762 = uniform_struct_0_1_.f6_.f0_[_e1708].f1_.y;
                    let _e1769 = uniform_struct_0_1_.f6_.f0_[_e1708].f2_.y;
                    let _e1776 = uniform_struct_0_1_.f6_.f0_[_e1708].f3_.y;
                    let _e1789 = uniform_struct_0_1_.f6_.f0_[_e1708].f0_.z;
                    let _e1796 = uniform_struct_0_1_.f6_.f0_[_e1708].f1_.z;
                    let _e1803 = uniform_struct_0_1_.f6_.f0_[_e1708].f2_.z;
                    let _e1810 = uniform_struct_0_1_.f6_.f0_[_e1708].f3_.z;
                    let _e1823 = uniform_struct_0_1_.f6_.f0_[_e1708].f0_.w;
                    let _e1830 = uniform_struct_0_1_.f6_.f0_[_e1708].f1_.w;
                    let _e1837 = uniform_struct_0_1_.f6_.f0_[_e1708].f2_.w;
                    let _e1844 = uniform_struct_0_1_.f6_.f0_[_e1708].f3_.w;
                    let _e1850 = (_e1844 + (((_e399 * _e1823) + (_e400 * _e1830)) + (_e401 * _e1837)));
                    let _e1867 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1742 + (((_e399 * _e1721) + (_e400 * _e1728)) + (_e401 * _e1735))) / _e1850) * 0.5f) + 0.5f), (0.5f - (((_e1776 + (((_e399 * _e1755) + (_e400 * _e1762)) + (_e401 * _e1769))) / _e1850) * 0.5f))), _e1708, (((_e1810 + (((_e399 * _e1789) + (_e400 * _e1796)) + (_e401 * _e1803))) / _e1850) + -0.001f));
                    if (_e1708 < 3u) {
                        let _e1872 = ((_e1711 - mix(mix(mix(_e1674, _e1679, _e1697), _e1684, _e1701), _e1689, _e1705)) * 0.08f);
                        let _e1878 = ((_e1711 - _e1669) / select(_e1872, 0.000001f, (_e1872 < 0.000001f)));
                        let _e1882 = select(_e1878, 0f, (_e1878 < 0f));
                        let _e1888 = (_e1708 + 1u);
                        let _e1895 = uniform_struct_0_1_.f6_.f0_[_e1888].f0_.x;
                        let _e1902 = uniform_struct_0_1_.f6_.f0_[_e1888].f1_.x;
                        let _e1909 = uniform_struct_0_1_.f6_.f0_[_e1888].f2_.x;
                        let _e1916 = uniform_struct_0_1_.f6_.f0_[_e1888].f3_.x;
                        let _e1929 = uniform_struct_0_1_.f6_.f0_[_e1888].f0_.y;
                        let _e1936 = uniform_struct_0_1_.f6_.f0_[_e1888].f1_.y;
                        let _e1943 = uniform_struct_0_1_.f6_.f0_[_e1888].f2_.y;
                        let _e1950 = uniform_struct_0_1_.f6_.f0_[_e1888].f3_.y;
                        let _e1963 = uniform_struct_0_1_.f6_.f0_[_e1888].f0_.z;
                        let _e1970 = uniform_struct_0_1_.f6_.f0_[_e1888].f1_.z;
                        let _e1977 = uniform_struct_0_1_.f6_.f0_[_e1888].f2_.z;
                        let _e1984 = uniform_struct_0_1_.f6_.f0_[_e1888].f3_.z;
                        let _e1997 = uniform_struct_0_1_.f6_.f0_[_e1888].f0_.w;
                        let _e2004 = uniform_struct_0_1_.f6_.f0_[_e1888].f1_.w;
                        let _e2011 = uniform_struct_0_1_.f6_.f0_[_e1888].f2_.w;
                        let _e2018 = uniform_struct_0_1_.f6_.f0_[_e1888].f3_.w;
                        let _e2024 = (_e2018 + (((_e399 * _e1997) + (_e400 * _e2004)) + (_e401 * _e2011)));
                        let _e2041 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1916 + (((_e399 * _e1895) + (_e400 * _e1902)) + (_e401 * _e1909))) / _e2024) * 0.5f) + 0.5f), (0.5f - (((_e1950 + (((_e399 * _e1929) + (_e400 * _e1936)) + (_e401 * _e1943))) / _e2024) * 0.5f))), _e1888, (((_e1984 + (((_e399 * _e1963) + (_e400 * _e1970)) + (_e401 * _e1977))) / _e2024) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e2041, _e1867, select(_e1882, 1f, (_e1882 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1867;
                    }
                    let _e2046 = vis_u002e_sroa_u002e_0_u002e_0_;
                    _33_u002e_sroa_u002e_0_u002e_0_ = (_e1635 * _e2046);
                    _33_u002e_sroa_u002e_10_u002e_0_ = (_e1636 * _e2046);
                    _33_u002e_sroa_u002e_18_u002e_0_ = (_e1637 * _e2046);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_0_ = _e1635;
                    _33_u002e_sroa_u002e_10_u002e_0_ = _e1636;
                    _33_u002e_sroa_u002e_18_u002e_0_ = _e1637;
                }
                let _e2057 = _33_u002e_sroa_u002e_0_u002e_0_;
                let _e2059 = _33_u002e_sroa_u002e_10_u002e_0_;
                let _e2061 = _33_u002e_sroa_u002e_18_u002e_0_;
                let _e2063 = (_e1316 + 19u);
                let _e2066 = storage_0_20_[_e2063];
                if !((bitcast<f32>(_e2066) >= 0f)) {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2057;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2059;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2061;
                } else {
                    if !((_e1641 <= 0.5f)) {
                        _33_u002e_sroa_u002e_0_u002e_1_ = _e2057;
                        _33_u002e_sroa_u002e_10_u002e_1_ = _e2059;
                        _33_u002e_sroa_u002e_18_u002e_1_ = _e2061;
                    } else {
                        let _e2084 = storage_0_20_[(_e1316 + 20u)];
                        let _e2090 = storage_0_20_[(_e1316 + 24u)];
                        let _e2096 = storage_0_20_[(_e1316 + 28u)];
                        let _e2102 = storage_0_20_[(_e1316 + 32u)];
                        let _e2114 = storage_0_20_[(_e1316 + 21u)];
                        let _e2120 = storage_0_20_[(_e1316 + 25u)];
                        let _e2126 = storage_0_20_[(_e1316 + 29u)];
                        let _e2132 = storage_0_20_[(_e1316 + 33u)];
                        let _e2144 = storage_0_20_[(_e1316 + 22u)];
                        let _e2150 = storage_0_20_[(_e1316 + 26u)];
                        let _e2156 = storage_0_20_[(_e1316 + 30u)];
                        let _e2162 = storage_0_20_[(_e1316 + 34u)];
                        let _e2174 = storage_0_20_[(_e1316 + 23u)];
                        let _e2180 = storage_0_20_[(_e1316 + 27u)];
                        let _e2186 = storage_0_20_[(_e1316 + 31u)];
                        let _e2192 = storage_0_20_[(_e1316 + 35u)];
                        let _e2199 = ((((_e399 * bitcast<f32>(_e2174)) + (_e400 * bitcast<f32>(_e2180))) + (_e401 * bitcast<f32>(_e2186))) + bitcast<f32>(_e2192));
                        let _e2204 = (((((((_e399 * bitcast<f32>(_e2084)) + (_e400 * bitcast<f32>(_e2090))) + (_e401 * bitcast<f32>(_e2096))) + bitcast<f32>(_e2102)) / _e2199) * 0.5f) + 0.5f);
                        let _e2209 = (0.5f - ((((((_e399 * bitcast<f32>(_e2114)) + (_e400 * bitcast<f32>(_e2120))) + (_e401 * bitcast<f32>(_e2126))) + bitcast<f32>(_e2132)) / _e2199) * 0.5f));
                        let _e2214 = storage_0_20_[(_e1316 | 3u)];
                        let _e2215 = bitcast<f32>(_e2214);
                        let _e2218 = storage_0_20_[_e2063];
                        if (_e2215 > 0f) {
                            let _e2227 = storage_0_20_[(_e1316 | 1u)];
                            let _e2233 = storage_0_20_[(_e1316 | 2u)];
                            let _e2237 = storage_0_20_[_e2063];
                            let _e2242 = (((bitcast<f32>(_e2237) - _e2215) * 0.25f) / _e2215);
                            let _e2244 = (1f - _e2242);
                            let _e2246 = select(_e2204, _e2242, (_e2204 < _e2242));
                            let _e2250 = select(_e2209, _e2242, (_e2209 < _e2242));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2250, _e2244, (_e2250 > _e2244)) * _e2215) + bitcast<f32>(_e2233));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2246, _e2244, (_e2246 > _e2244)) * _e2215) + bitcast<f32>(_e2227));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2218));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2209;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2204;
                        }
                        let _e2265 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2267 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2269 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2276 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2269, _e2267), _e2265, ((((((_e399 * bitcast<f32>(_e2144)) + (_e400 * bitcast<f32>(_e2150))) + (_e401 * bitcast<f32>(_e2156))) + bitcast<f32>(_e2162)) / _e2199) + -0.001f));
                        _33_u002e_sroa_u002e_0_u002e_1_ = (_e2057 * _e2276);
                        _33_u002e_sroa_u002e_10_u002e_1_ = (_e2059 * _e2276);
                        _33_u002e_sroa_u002e_18_u002e_1_ = (_e2061 * _e2276);
                    }
                    let _e2284 = _33_u002e_sroa_u002e_0_u002e_1_;
                    let _e2286 = _33_u002e_sroa_u002e_10_u002e_1_;
                    let _e2288 = _33_u002e_sroa_u002e_18_u002e_1_;
                    if (_e1641 > 0.5f) {
                        let _e2293 = storage_0_20_[_e1326];
                        let _e2296 = storage_0_20_[_e1331];
                        let _e2299 = storage_0_20_[_e1336];
                        let _e2301 = (_e399 - bitcast<f32>(_e2293));
                        let _e2303 = (_e400 - bitcast<f32>(_e2296));
                        let _e2305 = (_e401 - bitcast<f32>(_e2299));
                        let _e2306 = abs(_e2301);
                        let _e2307 = abs(_e2303);
                        let _e2309 = select(_e2306, _e2307, (_e2307 > _e2306));
                        let _e2310 = abs(_e2305);
                        let _e2315 = storage_0_20_[_e1509];
                        let _e2321 = select(bitcast<f32>(_e2315), 1f, (bitcast<f32>(_e2315) < 1f));
                        let _e2323 = (_e2321 + -0.1f);
                        let _e2331 = (((_e2321 / _e2323) - ((_e2321 * 0.1f) / (select(_e2309, _e2310, (_e2310 > _e2309)) * _e2323))) + -0.001f);
                        let _e2336 = storage_0_20_[(_e1316 | 3u)];
                        let _e2337 = bitcast<f32>(_e2336);
                        if (_e2337 > 0f) {
                            let _e2340 = abs(_e2301);
                            let _e2341 = abs(_e2303);
                            let _e2342 = abs(_e2305);
                            let _e2344 = select(_e2341, _e2342, (_e2342 > _e2341));
                            let _e2346 = select(_e2340, _e2344, (_e2344 > _e2340));
                            let _e2347 = -(_e2305);
                            let _e2348 = -(_e2303);
                            if ((_e2340 >= _e2341) & (_e2340 >= _e2342)) {
                                if (_e2301 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2348;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2305;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2348;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2347;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2341 >= _e2342)) {
                                    if (_e2305 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2348;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2301);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2348;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2301;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2303 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2347;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2301;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2305;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2301;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2386 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2388 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2390 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2395 = (((_e2388 / _e2346) * 0.5f) + 0.5f);
                            let _e2400 = (((_e2386 / _e2346) * 0.5f) + 0.5f);
                            let _e2405 = storage_0_20_[(_e1316 | 1u)];
                            let _e2411 = storage_0_20_[(_e1316 | 2u)];
                            let _e2415 = storage_0_20_[_e2063];
                            let _e2416 = bitcast<f32>(_e2415);
                            let _e2420 = (((_e2416 - _e2337) * 0.25f) / _e2337);
                            let _e2422 = (1f - _e2420);
                            let _e2424 = select(_e2395, _e2420, (_e2395 < _e2420));
                            let _e2428 = select(_e2400, _e2420, (_e2400 < _e2420));
                            let _e2441 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2390 * _e2416) + bitcast<f32>(_e2405)) + (select(_e2424, _e2422, (_e2424 > _e2422)) * _e2337)), ((select(_e2428, _e2422, (_e2428 > _e2422)) * _e2337) + bitcast<f32>(_e2411))), 0u, _e2331);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2441;
                        } else {
                            let _e2445 = storage_0_20_[_e2063];
                            let _e2451 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2301, _e2303, _e2305), u32(bitcast<f32>(_e2445)), _e2331);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2451;
                        }
                        let _e2454 = _0_u002e_sroa_u002e_0_u002e_0_3;
                        _33_u002e_sroa_u002e_0_u002e_2_ = (_e2284 * _e2454);
                        _33_u002e_sroa_u002e_10_u002e_2_ = (_e2286 * _e2454);
                        _33_u002e_sroa_u002e_18_u002e_2_ = (_e2288 * _e2454);
                    } else {
                        _33_u002e_sroa_u002e_0_u002e_2_ = _e2284;
                        _33_u002e_sroa_u002e_10_u002e_2_ = _e2286;
                        _33_u002e_sroa_u002e_18_u002e_2_ = _e2288;
                    }
                }
                let _e2465 = _33_u002e_sroa_u002e_0_u002e_2_;
                let _e2467 = _33_u002e_sroa_u002e_10_u002e_2_;
                let _e2469 = _33_u002e_sroa_u002e_18_u002e_2_;
                let _e2474 = storage_0_20_[(_e1316 + 7u)];
                let _e2475 = bitcast<f32>(_e2474);
                if (_e2475 < 0.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2482 = storage_0_20_[_e1316];
                    let _e2483 = bitcast<f32>(_e2482);
                    if ((_e2483 < 0.5f) | !((_e2483 < 2.5f))) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        let _e2494 = storage_0_20_[_e1565];
                        let _e2497 = storage_0_20_[_e1570];
                        let _e2500 = storage_0_20_[_e1575];
                        let _e2501 = bitcast<f32>(_e2494);
                        let _e2502 = bitcast<f32>(_e2497);
                        let _e2503 = bitcast<f32>(_e2500);
                        let _e2507 = (1f / length(vec3<f32>(_e2501, _e2502, _e2503)));
                        let _e2508 = (_e2507 * _e2501);
                        let _e2509 = (_e2507 * _e2502);
                        let _e2510 = (_e2507 * _e2503);
                        let _e2513 = storage_0_20_[_e1326];
                        let _e2516 = storage_0_20_[_e1331];
                        let _e2519 = storage_0_20_[_e1336];
                        let _e2521 = (_e399 - bitcast<f32>(_e2513));
                        let _e2523 = (_e400 - bitcast<f32>(_e2516));
                        let _e2525 = (_e401 - bitcast<f32>(_e2519));
                        let _e2527 = length(vec3<f32>(_e2521, _e2523, _e2525));
                        let _e2533 = (1f / select(_e2527, 0.000001f, (_e2527 < 0.000001f)));
                        let _e2534 = (_e2521 * _e2533);
                        let _e2535 = (_e2523 * _e2533);
                        let _e2536 = (_e2525 * _e2533);
                        let _e2542 = select(1f, 0f, (abs(_e2509) < 0.99f));
                        let _e2545 = mix(0f, 1f, _e2542);
                        let _e2548 = mix(1f, 0f, _e2542);
                        let _e2551 = mix(0f, 0f, _e2542);
                        let _e2567 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2545, _e2548, _e2551), vec3<f32>(_e2508, _e2509, _e2510)).x, cross(vec3<f32>(_e2545, _e2548, _e2551), vec3<f32>(_e2508, _e2509, _e2510)).y, cross(vec3<f32>(_e2545, _e2548, _e2551), vec3<f32>(_e2508, _e2509, _e2510)).z)));
                        let _e2568 = (cross(vec3<f32>(_e2545, _e2548, _e2551), vec3<f32>(_e2508, _e2509, _e2510)).x * _e2567);
                        let _e2569 = (cross(vec3<f32>(_e2545, _e2548, _e2551), vec3<f32>(_e2508, _e2509, _e2510)).y * _e2567);
                        let _e2570 = (cross(vec3<f32>(_e2545, _e2548, _e2551), vec3<f32>(_e2508, _e2509, _e2510)).z * _e2567);
                        let _e2600 = (atan2(dot(vec3<f32>(_e2534, _e2535, _e2536), vec3<f32>(cross(vec3<f32>(_e2508, _e2509, _e2510), vec3<f32>(_e2568, _e2569, _e2570)).x, cross(vec3<f32>(_e2508, _e2509, _e2510), vec3<f32>(_e2568, _e2569, _e2570)).y, cross(vec3<f32>(_e2508, _e2509, _e2510), vec3<f32>(_e2568, _e2569, _e2570)).z)), dot(vec3<f32>(_e2534, _e2535, _e2536), vec3<f32>(_e2568, _e2569, _e2570))) * 57.295776f);
                        let _e2606 = u32(_e2475);
                        let _e2640 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2600, (_e2600 + 360f), (_e2600 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2606 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2508, _e2509, _e2510), vec3<f32>(_e2534, _e2535, _e2536)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2606 << 4u) & 4294967168u)))), 0i);
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2640.x;
                    }
                }
                let _e2644 = _0_u002e_sroa_u002e_0_u002e_0_4;
                let _e2645 = (_e2465 * _e2644);
                let _e2646 = (_e2467 * _e2644);
                let _e2647 = (_e2469 * _e2644);
                if (_e68 == 6u) {
                    let _e2650 = storage_0_20_[_e1316];
                    let _e2651 = bitcast<f32>(_e2650);
                    let _e2654 = storage_0_20_[_e1509];
                    let _e2658 = storage_0_20_[_e2063];
                    let _e2663 = select(1f, 0f, (_e2651 < 0.5f));
                    if (((1f - _e2663) * select(1f, 0f, (bitcast<f32>(_e2654) < 0.5f))) > 0.5f) {
                        let _e2680 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2685 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2690 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2693 = dot(vec3<f32>((_e399 - _e54), (_e400 - _e58), (_e401 - _e62)), vec3<f32>(_e2680, _e2685, _e2690));
                        let _e2698 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2703 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2708 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2713 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2717 = uniform_struct_0_1_.f6_.f3_;
                        let _e2721 = select(1f, 0f, (_e2693 < _e2703));
                        let _e2725 = select(1f, 0f, (_e2693 < _e2708));
                        let _e2729 = select(1f, 0f, (_e2693 < _e2713));
                        let _e2732 = u32(((_e2721 + _e2725) + _e2729));
                        let _e2735 = mix(mix(mix(_e2703, _e2708, _e2721), _e2713, _e2725), _e2717, _e2729);
                        let _e2745 = uniform_struct_0_1_.f6_.f0_[_e2732].f0_.x;
                        let _e2752 = uniform_struct_0_1_.f6_.f0_[_e2732].f1_.x;
                        let _e2759 = uniform_struct_0_1_.f6_.f0_[_e2732].f2_.x;
                        let _e2766 = uniform_struct_0_1_.f6_.f0_[_e2732].f3_.x;
                        let _e2779 = uniform_struct_0_1_.f6_.f0_[_e2732].f0_.y;
                        let _e2786 = uniform_struct_0_1_.f6_.f0_[_e2732].f1_.y;
                        let _e2793 = uniform_struct_0_1_.f6_.f0_[_e2732].f2_.y;
                        let _e2800 = uniform_struct_0_1_.f6_.f0_[_e2732].f3_.y;
                        let _e2813 = uniform_struct_0_1_.f6_.f0_[_e2732].f0_.z;
                        let _e2820 = uniform_struct_0_1_.f6_.f0_[_e2732].f1_.z;
                        let _e2827 = uniform_struct_0_1_.f6_.f0_[_e2732].f2_.z;
                        let _e2834 = uniform_struct_0_1_.f6_.f0_[_e2732].f3_.z;
                        let _e2847 = uniform_struct_0_1_.f6_.f0_[_e2732].f0_.w;
                        let _e2854 = uniform_struct_0_1_.f6_.f0_[_e2732].f1_.w;
                        let _e2861 = uniform_struct_0_1_.f6_.f0_[_e2732].f2_.w;
                        let _e2868 = uniform_struct_0_1_.f6_.f0_[_e2732].f3_.w;
                        let _e2874 = (_e2868 + (((_e399 * _e2847) + (_e400 * _e2854)) + (_e401 * _e2861)));
                        let _e2891 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2766 + (((_e399 * _e2745) + (_e400 * _e2752)) + (_e401 * _e2759))) / _e2874) * 0.5f) + 0.5f), (0.5f - (((_e2800 + (((_e399 * _e2779) + (_e400 * _e2786)) + (_e401 * _e2793))) / _e2874) * 0.5f))), _e2732, (((_e2834 + (((_e399 * _e2813) + (_e400 * _e2820)) + (_e401 * _e2827))) / _e2874) + -0.001f));
                        if (_e2732 < 3u) {
                            let _e2896 = ((_e2735 - mix(mix(mix(_e2698, _e2703, _e2721), _e2708, _e2725), _e2713, _e2729)) * 0.08f);
                            let _e2902 = ((_e2735 - _e2693) / select(_e2896, 0.000001f, (_e2896 < 0.000001f)));
                            let _e2906 = select(_e2902, 0f, (_e2902 < 0f));
                            let _e2912 = (_e2732 + 1u);
                            let _e2919 = uniform_struct_0_1_.f6_.f0_[_e2912].f0_.x;
                            let _e2926 = uniform_struct_0_1_.f6_.f0_[_e2912].f1_.x;
                            let _e2933 = uniform_struct_0_1_.f6_.f0_[_e2912].f2_.x;
                            let _e2940 = uniform_struct_0_1_.f6_.f0_[_e2912].f3_.x;
                            let _e2953 = uniform_struct_0_1_.f6_.f0_[_e2912].f0_.y;
                            let _e2960 = uniform_struct_0_1_.f6_.f0_[_e2912].f1_.y;
                            let _e2967 = uniform_struct_0_1_.f6_.f0_[_e2912].f2_.y;
                            let _e2974 = uniform_struct_0_1_.f6_.f0_[_e2912].f3_.y;
                            let _e2987 = uniform_struct_0_1_.f6_.f0_[_e2912].f0_.z;
                            let _e2994 = uniform_struct_0_1_.f6_.f0_[_e2912].f1_.z;
                            let _e3001 = uniform_struct_0_1_.f6_.f0_[_e2912].f2_.z;
                            let _e3008 = uniform_struct_0_1_.f6_.f0_[_e2912].f3_.z;
                            let _e3021 = uniform_struct_0_1_.f6_.f0_[_e2912].f0_.w;
                            let _e3028 = uniform_struct_0_1_.f6_.f0_[_e2912].f1_.w;
                            let _e3035 = uniform_struct_0_1_.f6_.f0_[_e2912].f2_.w;
                            let _e3042 = uniform_struct_0_1_.f6_.f0_[_e2912].f3_.w;
                            let _e3048 = (_e3042 + (((_e399 * _e3021) + (_e400 * _e3028)) + (_e401 * _e3035)));
                            let _e3065 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2940 + (((_e399 * _e2919) + (_e400 * _e2926)) + (_e401 * _e2933))) / _e3048) * 0.5f) + 0.5f), (0.5f - (((_e2974 + (((_e399 * _e2953) + (_e400 * _e2960)) + (_e401 * _e2967))) / _e3048) * 0.5f))), _e2912, (((_e3008 + (((_e399 * _e2987) + (_e400 * _e2994)) + (_e401 * _e3001))) / _e3048) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e3065, _e2891, select(_e2906, 1f, (_e2906 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e2891;
                        }
                    } else {
                        if (bitcast<f32>(_e2658) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                        } else {
                            if ((_e2651 < 1.5f) & (_e2663 > 0.5f)) {
                                let _e3079 = storage_0_20_[_e1326];
                                let _e3082 = storage_0_20_[_e1331];
                                let _e3085 = storage_0_20_[_e1336];
                                let _e3087 = (_e399 - bitcast<f32>(_e3079));
                                let _e3089 = (_e400 - bitcast<f32>(_e3082));
                                let _e3091 = (_e401 - bitcast<f32>(_e3085));
                                let _e3092 = abs(_e3087);
                                let _e3093 = abs(_e3089);
                                let _e3095 = select(_e3092, _e3093, (_e3093 > _e3092));
                                let _e3096 = abs(_e3091);
                                let _e3101 = storage_0_20_[_e1509];
                                let _e3107 = select(bitcast<f32>(_e3101), 1f, (bitcast<f32>(_e3101) < 1f));
                                let _e3109 = (_e3107 + -0.1f);
                                let _e3117 = (((_e3107 / _e3109) - ((_e3107 * 0.1f) / (select(_e3095, _e3096, (_e3096 > _e3095)) * _e3109))) + -0.001f);
                                let _e3122 = storage_0_20_[(_e1316 | 3u)];
                                let _e3123 = bitcast<f32>(_e3122);
                                if (_e3123 > 0f) {
                                    let _e3126 = abs(_e3087);
                                    let _e3127 = abs(_e3089);
                                    let _e3128 = abs(_e3091);
                                    let _e3130 = select(_e3127, _e3128, (_e3128 > _e3127));
                                    let _e3132 = select(_e3126, _e3130, (_e3130 > _e3126));
                                    let _e3133 = -(_e3091);
                                    let _e3134 = -(_e3089);
                                    if ((_e3126 >= _e3127) & (_e3126 >= _e3128)) {
                                        if (_e3087 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3134;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3091;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3134;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3133;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e3127 >= _e3128)) {
                                            if (_e3091 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3134;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e3087);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3134;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3087;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e3089 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3133;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3087;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3091;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3087;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e3172 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3174 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3176 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3181 = (((_e3174 / _e3132) * 0.5f) + 0.5f);
                                    let _e3186 = (((_e3172 / _e3132) * 0.5f) + 0.5f);
                                    let _e3191 = storage_0_20_[(_e1316 | 1u)];
                                    let _e3197 = storage_0_20_[(_e1316 | 2u)];
                                    let _e3201 = storage_0_20_[_e2063];
                                    let _e3202 = bitcast<f32>(_e3201);
                                    let _e3206 = (((_e3202 - _e3123) * 0.25f) / _e3123);
                                    let _e3208 = (1f - _e3206);
                                    let _e3210 = select(_e3181, _e3206, (_e3181 < _e3206));
                                    let _e3214 = select(_e3186, _e3206, (_e3186 < _e3206));
                                    let _e3227 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3176 * _e3202) + bitcast<f32>(_e3191)) + (select(_e3210, _e3208, (_e3210 > _e3208)) * _e3123)), ((select(_e3214, _e3208, (_e3214 > _e3208)) * _e3123) + bitcast<f32>(_e3197))), 0u, _e3117);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3227;
                                } else {
                                    let _e3231 = storage_0_20_[_e2063];
                                    let _e3237 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e3087, _e3089, _e3091), u32(bitcast<f32>(_e3231)), _e3117);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3237;
                                }
                            } else {
                                let _e3243 = storage_0_20_[(_e1316 + 20u)];
                                let _e3249 = storage_0_20_[(_e1316 + 24u)];
                                let _e3255 = storage_0_20_[(_e1316 + 28u)];
                                let _e3261 = storage_0_20_[(_e1316 + 32u)];
                                let _e3273 = storage_0_20_[(_e1316 + 21u)];
                                let _e3279 = storage_0_20_[(_e1316 + 25u)];
                                let _e3285 = storage_0_20_[(_e1316 + 29u)];
                                let _e3291 = storage_0_20_[(_e1316 + 33u)];
                                let _e3303 = storage_0_20_[(_e1316 + 22u)];
                                let _e3309 = storage_0_20_[(_e1316 + 26u)];
                                let _e3315 = storage_0_20_[(_e1316 + 30u)];
                                let _e3321 = storage_0_20_[(_e1316 + 34u)];
                                let _e3333 = storage_0_20_[(_e1316 + 23u)];
                                let _e3339 = storage_0_20_[(_e1316 + 27u)];
                                let _e3345 = storage_0_20_[(_e1316 + 31u)];
                                let _e3351 = storage_0_20_[(_e1316 + 35u)];
                                let _e3358 = ((((_e399 * bitcast<f32>(_e3333)) + (_e400 * bitcast<f32>(_e3339))) + (_e401 * bitcast<f32>(_e3345))) + bitcast<f32>(_e3351));
                                let _e3363 = (((((((_e399 * bitcast<f32>(_e3243)) + (_e400 * bitcast<f32>(_e3249))) + (_e401 * bitcast<f32>(_e3255))) + bitcast<f32>(_e3261)) / _e3358) * 0.5f) + 0.5f);
                                let _e3368 = (0.5f - ((((((_e399 * bitcast<f32>(_e3273)) + (_e400 * bitcast<f32>(_e3279))) + (_e401 * bitcast<f32>(_e3285))) + bitcast<f32>(_e3291)) / _e3358) * 0.5f));
                                let _e3373 = storage_0_20_[(_e1316 | 3u)];
                                let _e3374 = bitcast<f32>(_e3373);
                                let _e3377 = storage_0_20_[_e2063];
                                if (_e3374 > 0f) {
                                    let _e3386 = storage_0_20_[(_e1316 | 1u)];
                                    let _e3392 = storage_0_20_[(_e1316 | 2u)];
                                    let _e3396 = storage_0_20_[_e2063];
                                    let _e3401 = (((bitcast<f32>(_e3396) - _e3374) * 0.25f) / _e3374);
                                    let _e3403 = (1f - _e3401);
                                    let _e3405 = select(_e3363, _e3401, (_e3363 < _e3401));
                                    let _e3409 = select(_e3368, _e3401, (_e3368 < _e3401));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3409, _e3403, (_e3409 > _e3403)) * _e3374) + bitcast<f32>(_e3392));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3405, _e3403, (_e3405 > _e3403)) * _e3374) + bitcast<f32>(_e3386));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3377));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3368;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3363;
                                }
                                let _e3424 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3426 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3428 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3435 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3428, _e3426), _e3424, ((((((_e399 * bitcast<f32>(_e3303)) + (_e400 * bitcast<f32>(_e3309))) + (_e401 * bitcast<f32>(_e3315))) + bitcast<f32>(_e3321)) / _e3358) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3435;
                            }
                        }
                    }
                    let _e3438 = _0_u002e_sroa_u002e_0_u002e_0_5;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3438, _e1285, (_e1285 < _e3438));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1285;
                }
                let _e3444 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                let _e3448 = storage_0_20_[_e1316];
                let _e3449 = bitcast<f32>(_e3448);
                let _e3452 = storage_0_20_[_e1316];
                let _e3453 = bitcast<f32>(_e3452);
                let _e3456 = storage_0_20_[_e1326];
                let _e3459 = storage_0_20_[_e1331];
                let _e3462 = storage_0_20_[_e1336];
                if (_e3453 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3456);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3459);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3462);
                } else {
                    let _e3475 = storage_0_20_[(_e1316 | 1u)];
                    let _e3476 = bitcast<f32>(_e3475);
                    let _e3481 = storage_0_20_[(_e1316 | 2u)];
                    let _e3482 = bitcast<f32>(_e3481);
                    let _e3487 = storage_0_20_[(_e1316 | 3u)];
                    let _e3488 = bitcast<f32>(_e3487);
                    if (_e3453 < 4f) {
                        let _e3493 = storage_0_20_[_e1565];
                        let _e3496 = storage_0_20_[_e1570];
                        let _e3499 = storage_0_20_[_e1575];
                        let _e3500 = bitcast<f32>(_e3493);
                        let _e3501 = bitcast<f32>(_e3496);
                        let _e3502 = bitcast<f32>(_e3499);
                        let _e3506 = (1f / length(vec3<f32>(_e3500, _e3501, _e3502)));
                        let _e3507 = (_e3506 * _e3500);
                        let _e3508 = (_e3506 * _e3501);
                        let _e3509 = (_e3506 * _e3502);
                        let _e3512 = storage_0_20_[_e1608];
                        let _e3513 = bitcast<f32>(_e3512);
                        let _e3516 = storage_0_20_[_e1602];
                        let _e3517 = bitcast<f32>(_e3516);
                        let _e3518 = bitcast<f32>(_e3456);
                        let _e3519 = bitcast<f32>(_e3459);
                        let _e3520 = bitcast<f32>(_e3462);
                        let _e3521 = (_e399 - _e3518);
                        let _e3522 = (_e400 - _e3519);
                        let _e3523 = (_e401 - _e3520);
                        let _e3527 = (1f / length(vec3<f32>(_e3476, _e3482, _e3488)));
                        let _e3528 = (_e3527 * _e3476);
                        let _e3529 = (_e3527 * _e3482);
                        let _e3530 = (_e3527 * _e3488);
                        let _e3535 = clamp(dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(_e3507, _e3508, _e3509)), -(_e3513), _e3513);
                        let _e3540 = clamp(dot(vec3<f32>(_e3521, _e3522, _e3523), vec3<f32>(_e3528, _e3529, _e3530)), -(_e3517), _e3517);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3507 * _e3535) + (_e3528 * _e3540)) + _e3518);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3508 * _e3535) + (_e3529 * _e3540)) + _e3519);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3509 * _e3535) + (_e3530 * _e3540)) + _e3520);
                    } else {
                        let _e3558 = storage_0_20_[_e1608];
                        let _e3562 = (1f / length(vec3<f32>(_e3476, _e3482, _e3488)));
                        let _e3563 = (_e3562 * _e3476);
                        let _e3564 = (_e3562 * _e3482);
                        let _e3565 = (_e3562 * _e3488);
                        let _e3566 = bitcast<f32>(_e3456);
                        let _e3567 = bitcast<f32>(_e3459);
                        let _e3568 = bitcast<f32>(_e3462);
                        let _e3569 = (_e399 - _e3566);
                        let _e3570 = (_e400 - _e3567);
                        let _e3571 = (_e401 - _e3568);
                        let _e3574 = dot(vec3<f32>(_e3569, _e3570, _e3571), vec3<f32>(_e3563, _e3564, _e3565));
                        let _e3578 = (_e3569 - (_e3574 * _e3563));
                        let _e3579 = (_e3570 - (_e3574 * _e3564));
                        let _e3580 = (_e3571 - (_e3574 * _e3565));
                        let _e3582 = length(vec3<f32>(_e3578, _e3579, _e3580));
                        if (_e3582 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3558) / _e3582), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3593 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3578 * _e3593) + _e3566);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3579 * _e3593) + _e3567);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3580 * _e3593) + _e3568);
                    }
                }
                let _e3604 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3606 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3608 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3609 = (_e3604 - _e399);
                let _e3610 = (_e3606 - _e400);
                let _e3611 = (_e3608 - _e401);
                let _e3613 = length(vec3<f32>(_e3609, _e3610, _e3611));
                let _e3619 = (1f / select(_e3613, 0.000001f, (_e3613 < 0.000001f)));
                let _e3627 = select(1f, 0f, (_e3449 < 0.5f));
                let _e3630 = storage_0_20_[_e1565];
                let _e3633 = storage_0_20_[_e1570];
                let _e3636 = storage_0_20_[_e1575];
                let _e3637 = bitcast<f32>(_e3630);
                let _e3638 = bitcast<f32>(_e3633);
                let _e3639 = bitcast<f32>(_e3636);
                let _e3643 = (1f / length(vec3<f32>(_e3637, _e3638, _e3639)));
                let _e3652 = storage_0_20_[_e1316];
                let _e3653 = bitcast<f32>(_e3652);
                if (_e3653 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3662 = storage_0_20_[_e1608];
                    let _e3663 = bitcast<f32>(_e3662);
                    if (_e3653 < 4f) {
                        let _e3666 = storage_0_20_[_e1602];
                        let _e3667 = bitcast<f32>(_e3666);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3663 * _e3663) + (_e3667 * _e3667)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3663;
                    }
                }
                let _e3675 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3678 = (!((_e3449 < 2.5f)) & (_e3675 < 0.000001f));
                let _e3685 = mix(select((_e3643 * _e3637), 0f, _e3678), (_e3609 * _e3619), _e3627);
                let _e3686 = mix(select((_e3643 * _e3638), 0f, _e3678), (_e3610 * _e3619), _e3627);
                let _e3687 = mix(select((_e3643 * _e3639), 1f, _e3678), (_e3611 * _e3619), _e3627);
                let _e3691 = (1f / length(vec3<f32>(_e3685, _e3686, _e3687)));
                let _e3692 = (_e3685 * _e3691);
                let _e3693 = (_e3686 * _e3691);
                let _e3694 = (_e3687 * _e3691);
                let _e3697 = storage_0_20_[_e1316];
                let _e3698 = bitcast<f32>(_e3697);
                if (_e3698 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3707 = storage_0_20_[_e1608];
                    let _e3708 = bitcast<f32>(_e3707);
                    if (_e3698 < 4f) {
                        let _e3711 = storage_0_20_[_e1602];
                        let _e3712 = bitcast<f32>(_e3711);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3708 * _e3708) + (_e3712 * _e3712)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3708;
                    }
                }
                let _e3720 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3720 <= 0f)) {
                    let _e3726 = storage_0_20_[_e1316];
                    let _e3727 = bitcast<f32>(_e3726);
                    let _e3730 = storage_0_20_[_e1326];
                    let _e3733 = storage_0_20_[_e1331];
                    let _e3736 = storage_0_20_[_e1336];
                    if (_e3727 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3730);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3733);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3736);
                    } else {
                        let _e3749 = storage_0_20_[(_e1316 | 1u)];
                        let _e3750 = bitcast<f32>(_e3749);
                        let _e3755 = storage_0_20_[(_e1316 | 2u)];
                        let _e3756 = bitcast<f32>(_e3755);
                        let _e3761 = storage_0_20_[(_e1316 | 3u)];
                        let _e3762 = bitcast<f32>(_e3761);
                        if (_e3727 < 4f) {
                            let _e3767 = storage_0_20_[_e1565];
                            let _e3770 = storage_0_20_[_e1570];
                            let _e3773 = storage_0_20_[_e1575];
                            let _e3774 = bitcast<f32>(_e3767);
                            let _e3775 = bitcast<f32>(_e3770);
                            let _e3776 = bitcast<f32>(_e3773);
                            let _e3780 = (1f / length(vec3<f32>(_e3774, _e3775, _e3776)));
                            let _e3781 = (_e3780 * _e3774);
                            let _e3782 = (_e3780 * _e3775);
                            let _e3783 = (_e3780 * _e3776);
                            let _e3786 = storage_0_20_[_e1608];
                            let _e3787 = bitcast<f32>(_e3786);
                            let _e3790 = storage_0_20_[_e1602];
                            let _e3791 = bitcast<f32>(_e3790);
                            let _e3792 = bitcast<f32>(_e3730);
                            let _e3793 = bitcast<f32>(_e3733);
                            let _e3794 = bitcast<f32>(_e3736);
                            let _e3795 = (_e399 - _e3792);
                            let _e3796 = (_e400 - _e3793);
                            let _e3797 = (_e401 - _e3794);
                            let _e3801 = (1f / length(vec3<f32>(_e3750, _e3756, _e3762)));
                            let _e3802 = (_e3801 * _e3750);
                            let _e3803 = (_e3801 * _e3756);
                            let _e3804 = (_e3801 * _e3762);
                            let _e3809 = clamp(dot(vec3<f32>(_e3795, _e3796, _e3797), vec3<f32>(_e3781, _e3782, _e3783)), -(_e3787), _e3787);
                            let _e3814 = clamp(dot(vec3<f32>(_e3795, _e3796, _e3797), vec3<f32>(_e3802, _e3803, _e3804)), -(_e3791), _e3791);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3781 * _e3809) + (_e3802 * _e3814)) + _e3792);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3782 * _e3809) + (_e3803 * _e3814)) + _e3793);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3783 * _e3809) + (_e3804 * _e3814)) + _e3794);
                        } else {
                            let _e3832 = storage_0_20_[_e1608];
                            let _e3836 = (1f / length(vec3<f32>(_e3750, _e3756, _e3762)));
                            let _e3837 = (_e3836 * _e3750);
                            let _e3838 = (_e3836 * _e3756);
                            let _e3839 = (_e3836 * _e3762);
                            let _e3840 = bitcast<f32>(_e3730);
                            let _e3841 = bitcast<f32>(_e3733);
                            let _e3842 = bitcast<f32>(_e3736);
                            let _e3843 = (_e399 - _e3840);
                            let _e3844 = (_e400 - _e3841);
                            let _e3845 = (_e401 - _e3842);
                            let _e3848 = dot(vec3<f32>(_e3843, _e3844, _e3845), vec3<f32>(_e3837, _e3838, _e3839));
                            let _e3852 = (_e3843 - (_e3848 * _e3837));
                            let _e3853 = (_e3844 - (_e3848 * _e3838));
                            let _e3854 = (_e3845 - (_e3848 * _e3839));
                            let _e3856 = length(vec3<f32>(_e3852, _e3853, _e3854));
                            if (_e3856 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3832) / _e3856), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3867 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3852 * _e3867) + _e3840);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3853 * _e3867) + _e3841);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3854 * _e3867) + _e3842);
                        }
                    }
                    let _e3878 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3880 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3882 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3887 = length(vec3<f32>((_e3878 - _e399), (_e3880 - _e400), (_e3882 - _e401)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3720 / select(_e3887, 0.000001f, (_e3887 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3900 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3905 = ((_e409 + _e3692) + 0f);
                let _e3907 = ((_e410 + _e3693) + 0f);
                let _e3909 = ((_e411 + _e3694) + 0.000001f);
                let _e3913 = (1f / length(vec3<f32>(_e3905, _e3907, _e3909)));
                let _e3914 = (_e3905 * _e3913);
                let _e3915 = (_e3907 * _e3913);
                let _e3916 = (_e3909 * _e3913);
                let _e3919 = dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e3692, _e3693, _e3694));
                let _e3923 = select(_e3919, 0.000001f, (_e3919 < 0.000001f));
                if (_e3923 > 0.000001f) {
                    let _e3926 = (_e782 + _e3900);
                    let _e3930 = select(1f, _e3926, (_e3926 < 1f));
                    let _e3933 = dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e3914, _e3915, _e3916));
                    let _e3937 = select(_e3933, 0.000001f, (_e3933 < 0.000001f));
                    let _e3940 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e3914, _e3915, _e3916));
                    let _e3944 = select(_e3940, 0.000001f, (_e3940 < 0.000001f));
                    let _e3945 = mix(_e1162, _e1026, _e30.y);
                    let _e3946 = mix(_e1162, _e1027, _e30.y);
                    let _e3947 = mix(_e1162, _e1028, _e30.y);
                    let _e3951 = pow(abs(0.85714287f), 5f);
                    let _e3955 = select(_e3951, -(_e3951), (0.85714287f < 0f));
                    let _e3957 = (1f - _e3945);
                    let _e3959 = (_e3945 + (_e3957 * _e3955));
                    let _e3961 = (1f - _e3946);
                    let _e3963 = (_e3946 + (_e3961 * _e3955));
                    let _e3965 = (1f - _e3947);
                    let _e3967 = (_e3947 + (_e3965 * _e3955));
                    let _e3972 = (1f - _e3944);
                    let _e3983 = ((_e3944 * pow(abs(_e3972), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3986 = pow(abs(_e3972), 5f);
                    let _e3990 = select(_e3986, -(_e3986), (_e3972 < 0f));
                    let _e4012 = mix(_e1162, _e1026, _e30.y);
                    let _e4013 = mix(_e1162, _e1027, _e30.y);
                    let _e4014 = mix(_e1162, _e1028, _e30.y);
                    let _e4018 = pow(abs(0.85714287f), 5f);
                    let _e4022 = select(_e4018, -(_e4018), (0.85714287f < 0f));
                    let _e4024 = (1f - _e4012);
                    let _e4026 = (_e4012 + (_e4024 * _e4022));
                    let _e4028 = (1f - _e4013);
                    let _e4030 = (_e4013 + (_e4028 * _e4022));
                    let _e4032 = (1f - _e4014);
                    let _e4034 = (_e4014 + (_e4032 * _e4022));
                    let _e4048 = ((_e3944 * pow(abs(_e3972), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4051 = pow(abs(_e3972), 5f);
                    let _e4055 = select(_e4051, -(_e4051), (_e3972 < 0f));
                    let _e4077 = (_e3930 * _e3930);
                    let _e4079 = (_e4077 * sqrt(_e1172));
                    let _e4082 = (_e1167 * (_e4077 * sqrt(_e1172)));
                    let _e4085 = dot(vec3<f32>(_e3914, _e3915, _e3916), vec3<f32>(_e815, _e816, _e817));
                    let _e4088 = dot(vec3<f32>(_e3914, _e3915, _e3916), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e4090 = (_e4079 * _e4079);
                    let _e4093 = (_e4082 * _e4082);
                    let _e4096 = (_e3937 * _e3937);
                    let _e4097 = (_e4096 + (((_e4085 * _e4085) / _e4090) + ((_e4088 * _e4088) / _e4093)));
                    let _e4104 = (1f / (_e4097 * (((_e4079 * 3.1415927f) * _e4082) * _e4097)));
                    let _e4107 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                    let _e4110 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e4113 = dot(vec3<f32>(_e3692, _e3693, _e3694), vec3<f32>(_e815, _e816, _e817));
                    let _e4116 = dot(vec3<f32>(_e3692, _e3693, _e3694), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e4122 = (_e3923 * _e3923);
                    let _e4142 = (0.5f / max(((_e418 * sqrt(max((_e4122 + ((_e4090 * (_e4113 * _e4113)) + (_e4093 * (_e4116 * _e4116)))), 0.000001f))) + (_e3923 * sqrt(max((_e946 + ((_e4090 * (_e4107 * _e4107)) + (_e4093 * (_e4110 * _e4110)))), 0.000001f)))), 0.000001f));
                    let _e4159 = select(_e3930, _e1154, (_e3930 < _e1154));
                    let _e4163 = (1f / length(vec3<f32>(_e1176, _e1177, _e1178)));
                    let _e4170 = (_e3692 - (_e260 * _e3923));
                    let _e4171 = (_e3693 - (_e261 * _e3923));
                    let _e4172 = (_e3694 - (_e262 * _e3923));
                    let _e4176 = (1f / length(vec3<f32>(_e4170, _e4171, _e4172)));
                    let _e4182 = dot(vec3<f32>((_e1176 * _e4163), (_e1177 * _e4163), (_e1178 * _e4163)), vec3<f32>((_e4170 * _e4176), (_e4171 * _e4176), (_e4172 * _e4176)));
                    let _e4189 = max((_e4159 * _e4159), 0.000001f);
                    let _e4190 = (_e4189 * _e4189);
                    let _e4203 = acos(max(_e418, 0f));
                    let _e4206 = acos(max(_e3923, 0f));
                    let _e4230 = (max((1f - dot(vec3<f32>((max(((_e3945 + (_e3957 * _e3990)) - ((_e3959 - (_e3959 * _e1163)) * _e3983)), 0f) * _e1017), (max(((_e3946 + (_e3961 * _e3990)) - ((_e3963 - (_e3963 * _e1164)) * _e3983)), 0f) * _e1017), (max(((_e3947 + (_e3965 * _e3990)) - ((_e3967 - (_e3967 * _e1165)) * _e3983)), 0f) * _e1017)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4190 * 0.5f) / (_e4190 + 0.57f))) + (tan(min(_e4203, _e4206)) * ((((_e4190 * 0.45f) / (_e4190 + 0.09f)) * select(0f, _e4182, (_e4182 > 0f))) * sin(max(_e4203, _e4206))))) * 0.31830987f));
                    let _e4243 = (_e1109 * ((_e1003 * ((((max(((_e4012 + (_e4024 * _e4055)) - ((_e4026 - (_e4026 * _e1163)) * _e4048)), 0f) * _e1017) * _e4104) * _e4142) * _e1016)) + (_e1003 * (((_e20.x * _e87) * _e4230) * _e1016))));
                    let _e4244 = (_e1111 * ((_e1008 * ((((max(((_e4013 + (_e4028 * _e4055)) - ((_e4030 - (_e4030 * _e1164)) * _e4048)), 0f) * _e1017) * _e4104) * _e4142) * _e1016)) + (_e1008 * (((_e20.y * _e87) * _e4230) * _e1016))));
                    let _e4245 = (_e1113 * ((_e1013 * ((((max(((_e4014 + (_e4032 * _e4055)) - ((_e4034 - (_e4034 * _e1165)) * _e4048)), 0f) * _e1017) * _e4104) * _e4142) * _e1016)) + (_e1013 * (((_e20.z * _e87) * _e4230) * _e1016))));
                    if (_e68 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1299;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1297;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1295;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1293;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1291;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1289;
                    } else {
                        let _e4252 = mix(_e1162, _e1026, _e30.y);
                        let _e4253 = mix(_e1162, _e1027, _e30.y);
                        let _e4254 = mix(_e1162, _e1028, _e30.y);
                        let _e4258 = pow(abs(0.85714287f), 5f);
                        let _e4262 = select(_e4258, -(_e4258), (0.85714287f < 0f));
                        let _e4264 = (1f - _e4252);
                        let _e4266 = (_e4252 + (_e4264 * _e4262));
                        let _e4268 = (1f - _e4253);
                        let _e4270 = (_e4253 + (_e4268 * _e4262));
                        let _e4272 = (1f - _e4254);
                        let _e4274 = (_e4254 + (_e4272 * _e4262));
                        let _e4288 = ((_e3944 * pow(abs(_e3972), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4291 = pow(abs(_e3972), 5f);
                        let _e4295 = select(_e4291, -(_e4291), (_e3972 < 0f));
                        let _e4318 = (_e4077 * sqrt(_e1172));
                        let _e4321 = (_e1167 * (_e4077 * sqrt(_e1172)));
                        let _e4324 = dot(vec3<f32>(_e3914, _e3915, _e3916), vec3<f32>(_e815, _e816, _e817));
                        let _e4327 = dot(vec3<f32>(_e3914, _e3915, _e3916), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4329 = (_e4318 * _e4318);
                        let _e4332 = (_e4321 * _e4321);
                        let _e4335 = (_e4096 + (((_e4324 * _e4324) / _e4329) + ((_e4327 * _e4327) / _e4332)));
                        let _e4342 = (1f / (_e4335 * (((_e4318 * 3.1415927f) * _e4321) * _e4335)));
                        let _e4345 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                        let _e4348 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4351 = dot(vec3<f32>(_e3692, _e3693, _e3694), vec3<f32>(_e815, _e816, _e817));
                        let _e4354 = dot(vec3<f32>(_e3692, _e3693, _e3694), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4379 = (0.5f / max(((_e418 * sqrt(max((_e4122 + ((_e4329 * (_e4351 * _e4351)) + (_e4332 * (_e4354 * _e4354)))), 0.000001f))) + (_e3923 * sqrt(max((_e946 + ((_e4329 * (_e4345 * _e4345)) + (_e4332 * (_e4348 * _e4348)))), 0.000001f)))), 0.000001f));
                        let _e4395 = (_e1109 * (_e1003 * ((((max(((_e4252 + (_e4264 * _e4295)) - ((_e4266 - (_e4266 * _e1163)) * _e4288)), 0f) * _e1017) * _e4342) * _e4379) * _e1016)));
                        let _e4396 = (_e1111 * (_e1008 * ((((max(((_e4253 + (_e4268 * _e4295)) - ((_e4270 - (_e4270 * _e1164)) * _e4288)), 0f) * _e1017) * _e4342) * _e4379) * _e1016)));
                        let _e4397 = (_e1113 * (_e1013 * ((((max(((_e4254 + (_e4272 * _e4295)) - ((_e4274 - (_e4274 * _e1165)) * _e4288)), 0f) * _e1017) * _e4342) * _e4379) * _e1016)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1299 + (_e2645 * (_e3923 * _e4395)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1297 + (_e2646 * (_e3923 * _e4396)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1295 + (_e2647 * (_e3923 * _e4397)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1293 + (_e2645 * (_e3923 * (_e4243 - _e4395))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1291 + (_e2646 * (_e3923 * (_e4244 - _e4396))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1289 + (_e2647 * (_e3923 * (_e4245 - _e4397))));
                    }
                    let _e4426 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4428 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4430 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4432 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4434 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4436 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e1034 {
                        let _e4439 = pow(abs(_e3972), 5f);
                        let _e4447 = (_e1186 * sqrt(_e1193));
                        let _e4450 = (_e1188 * (_e1186 * sqrt(_e1193)));
                        let _e4453 = dot(vec3<f32>(_e3914, _e3915, _e3916), vec3<f32>(_e815, _e816, _e817));
                        let _e4456 = dot(vec3<f32>(_e3914, _e3915, _e3916), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4458 = (_e4447 * _e4447);
                        let _e4461 = (_e4450 * _e4450);
                        let _e4464 = (_e4096 + (((_e4453 * _e4453) / _e4458) + ((_e4456 * _e4456) / _e4461)));
                        let _e4474 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                        let _e4477 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4480 = dot(vec3<f32>(_e3692, _e3693, _e3694), vec3<f32>(_e815, _e816, _e817));
                        let _e4483 = dot(vec3<f32>(_e3692, _e3693, _e3694), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4510 = ((_e1183 + ((1f - _e1183) * select(_e4439, -(_e4439), (_e3972 < 0f)))) * ((1f / (_e4464 * (((_e4447 * 3.1415927f) * _e4450) * _e4464))) * (0.5f / max(((_e418 * sqrt(max((_e4122 + ((_e4458 * (_e4480 * _e4480)) + (_e4461 * (_e4483 * _e4483)))), 0.000001f))) + (_e3923 * sqrt(max((_e946 + ((_e4458 * (_e4474 * _e4474)) + (_e4461 * (_e4477 * _e4477)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4510 * bitcast<f32>(_e675)) * _e1014);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4510 * bitcast<f32>(_e680)) * _e1014);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4510 * bitcast<f32>(_e685)) * _e1014);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4527 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4529 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4531 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1197 <= 0f)) {
                        let _e4534 = (((_e1202 + -1f) * _e4096) + 1f);
                        let _e4555 = ((_e3944 * ((1f / ((_e1202 * (((1f / _e418) + (1f / _e3923)) + -2f)) + 1f)) * (_e1202 / ((_e4534 * _e4534) * 3.1415927f)))) / max(((_e418 * 4f) * _e3923), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4555 * bitcast<f32>(_e640)) * _e1197);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4555 * bitcast<f32>(_e645)) * _e1197);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4555 * bitcast<f32>(_e650)) * _e1197);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4572 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4574 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4576 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1212 <= 0f)) {
                        let _e4578 = ((_e782 * _e782) * sqrt(_e1172));
                        if !((_e1213 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e550), 0.000001f))) / _e1213);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e555), 0.000001f))) / _e1213);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e560), 0.000001f))) / _e1213);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4598 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4600 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4602 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4605 = pow(abs(_e1235), 5f);
                        let _e4614 = (_e4578 * _e4578);
                        let _e4619 = ((_e4096 * (_e4614 + -1f)) + 1f);
                        let _e4625 = (1f - _e4614);
                        let _e4644 = ((1f - (_e1162 + ((1f - _e1162) * select(_e4605, -(_e4605), (_e1235 < 0f))))) * ((_e4614 / (_e4619 * (_e4619 * 3.1415927f))) * (0.5f / max(((_e418 * sqrt(max((_e4614 + (_e4122 * _e4625)), 0.000001f))) + (_e3923 * sqrt(max((_e4614 + (_e946 * _e4625)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1213 * -(_e4598))) * _e4644) * bitcast<f32>(_e550)) * _e1212);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1213 * -(_e4600))) * _e4644) * bitcast<f32>(_e555)) * _e1212);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1213 * -(_e4602))) * _e4644) * bitcast<f32>(_e560)) * _e1212);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4673 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4675 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4677 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1018 <= 0f)) {
                        let _e4682 = length(vec3<f32>((_e1176 - _e4170), (_e1177 - _e4171), (_e1178 - _e4172)));
                        let _e4684 = sqrt(3f);
                        let _e4707 = -(_e4682);
                        let _e4715 = (max(((clamp(((_e418 * _e3923) + (((_e950 + max((1f - _e4122), 0f)) - (_e4682 * _e4682)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e600)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1246 * bitcast<f32>(_e595)), 0.000001f)) * _e4684) * _e4707)) * _e4715) * _e1029) * _e1018);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1246 * bitcast<f32>(_e620)), 0.000001f)) * _e4684) * _e4707)) * _e4715) * _e1030) * _e1018);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1246 * bitcast<f32>(_e625)), 0.000001f)) * _e4684) * _e4707)) * _e4715) * _e1031) * _e1018);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4735 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4737 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4739 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1305 + (_e2645 * (_e3923 * (((_e4243 + _e4527) + (_e4572 + _e4673)) + _e4735))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1303 + (_e2646 * (_e3923 * (((_e4244 + _e4529) + (_e4574 + _e4675)) + _e4737))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1301 + (_e2647 * (_e3923 * (((_e4245 + _e4531) + (_e4576 + _e4677)) + _e4739))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4426;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4428;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4430;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4432;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4434;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4436;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1305;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1303;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1301;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1299;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1297;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1295;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1293;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1291;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1289;
                }
                let _e4780 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4780;
                let _e4783 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4783;
                let _e4786 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4786;
                let _e4789 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4789;
                let _e4792 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4792;
                let _e4795 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4795;
                let _e4798 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4798;
                let _e4801 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4801;
                let _e4804 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4804;
                let _e4807 = (_e1287 + 1u);
                if (_e4807 == _e1123) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4780;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4783;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4786;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4789;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4792;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4795;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4798;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4801;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4804;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3444;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3444;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4807;
                    diff_acc_u002e_sroa_u002e_9_ = _e4804;
                    diff_acc_u002e_sroa_u002e_6_ = _e4801;
                    diff_acc_u002e_sroa_u002e_0_ = _e4798;
                    spec_acc_u002e_sroa_u002e_9_ = _e4795;
                    spec_acc_u002e_sroa_u002e_6_ = _e4792;
                    spec_acc_u002e_sroa_u002e_0_ = _e4789;
                    lo_u002e_sroa_u002e_9_ = _e4786;
                    lo_u002e_sroa_u002e_6_ = _e4783;
                    lo_u002e_sroa_u002e_0_ = _e4780;
                    continue;
                }
            }
        }
        let _e4869 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4871 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4873 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4875 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4877 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4879 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4881 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4883 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4885 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4887 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4897 = uniform_struct_0_1_.f0_.x;
        let _e4901 = uniform_struct_0_1_.f0_.y;
        let _e4905 = uniform_struct_0_1_.f0_.z;
        let _e4909 = (_e50 * (mix(_e20.x, (_e20.x * _e1017), _e30.y) * _e4897));
        let _e4910 = (_e50 * (mix(_e20.y, (_e20.y * _e1017), _e30.y) * _e4901));
        let _e4911 = (_e50 * (mix(_e20.z, (_e20.z * _e1017), _e30.y) * _e4905));
        let _e4912 = bitcast<f32>(_e710);
        if !((_e4912 <= 0f)) {
            let _e4916 = ((_e36.x * bitcast<f32>(_e715)) * _e4912);
            let _e4917 = ((_e36.y * bitcast<f32>(_e720)) * _e4912);
            let _e4918 = ((_e30.z * bitcast<f32>(_e725)) * _e4912);
            let _e4920 = (1f - _e418);
            let _e4923 = pow(abs(_e4920), 5f);
            let _e4933 = ((1f - _e1014) + ((1f - select(_e4923, -(_e4923), (_e4920 < 0f))) * _e1014));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4916 + ((((_e4916 * bitcast<f32>(_e675)) * _e4933) - _e4916) * _e1014));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4917 + ((((_e4917 * bitcast<f32>(_e680)) * _e4933) - _e4917) * _e1014));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4918 + ((((_e4918 * bitcast<f32>(_e685)) * _e4933) - _e4918) * _e1014));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4962 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4964 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4966 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4967 = bitcast<f32>(_e505);
        let _e4972 = ((_e4967 + -1f) / (_e4967 + 1f));
        let _e4973 = (_e4972 * _e4972);
        let _e4981 = (dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e409, _e410, _e411)) * 2f);
        let _e4990 = uniform_struct_0_1_.f4_;
        let _e4995 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e260 * _e4981) - _e409), ((_e261 * _e4981) - _e410), ((_e262 * _e4981) - _e411)), (_e782 * _e4990));
        let _e5001 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e260, _e261, _e262));
        let _e5007 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e418, _e782));
        let _e5012 = uniform_struct_0_1_.f3_;
        let _e5019 = (_e4995.x * ((mix(_e4973, _e1026, _e30.y) * _e5007.x) + _e5007.y));
        let _e5020 = (_e4995.y * ((mix(_e4973, _e1027, _e30.y) * _e5007.x) + _e5007.y));
        let _e5021 = (_e4995.z * ((mix(_e4973, _e1028, _e30.y) * _e5007.x) + _e5007.y));
        let _e5025 = max((1f - _e5007.y), 0f);
        let _e5038 = (_e50 * (_e5012 * (_e5019 + (((_e20.x * _e94) * _e5001.x) * _e5025))));
        let _e5039 = (_e50 * (_e5012 * (_e5020 + (((_e20.y * _e94) * _e5001.y) * _e5025))));
        let _e5040 = (_e50 * (_e5012 * (_e5021 + (((_e20.z * _e94) * _e5001.z) * _e5025))));
        let _e5041 = (_e5012 * _e5019);
        let _e5042 = (_e5012 * _e5020);
        let _e5043 = (_e5012 * _e5021);
        let _e5056 = !((bitcast<f32>(_e740) >= 0.5f));
        let _e5057 = select(_e4962, (((_e4869 + _e4909) + _e4962) + _e5038), _e5056);
        let _e5058 = select(_e4964, (((_e4871 + _e4910) + _e4964) + _e5039), _e5056);
        let _e5059 = select(_e4966, (((_e4873 + _e4911) + _e4966) + _e5040), _e5056);
        let _e5063 = ((_e5057 <= _e5057) && (0f <= 0f));
        if _e5063 {
            if (abs(_e5057) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e5057;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5073 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e5077 = ((_e5058 <= _e5058) && (0f <= 0f));
        if _e5077 {
            if (abs(_e5058) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e5058;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5087 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e5091 = ((_e5059 <= _e5059) && (0f <= 0f));
        if _e5091 {
            if (abs(_e5059) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e5059;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5101 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e5063 {
            if !((abs(_e5057) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5122 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5077 {
            if !((abs(_e5058) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5134 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5091 {
            if !((abs(_e5059) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5146 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5148 = select(_e5146, _e5134, (_e5134 > _e5146));
        let _e5150 = select(_e5148, _e5122, (_e5122 > _e5148));
        let _e5161 = select(0f, 1f, (dot(vec3<f32>(_e5073, _e5087, _e5101), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5195 = (select(0f, 1f, (_e68 == 4u)) * _e782);
        let _e5202 = (select(0f, 1f, (_e68 == 6u)) * _e4887);
        let _e5209 = ((_e5202 + (_e138 + (_e5195 + ((_e117 * ((_e4881 + _e4909) + (_e5038 - _e5041))) + ((_e112 * _e5041) + ((_e107 * _e4875) + (_e102 * _e5073))))))) + (_e137 * mix(mix(_e5073, 1f, _e5161), 1f, _e5150)));
        let _e5210 = ((_e5202 + (_e138 + (_e5195 + ((_e117 * ((_e4883 + _e4910) + (_e5039 - _e5042))) + ((_e112 * _e5042) + ((_e107 * _e4877) + (_e102 * _e5087))))))) + (_e137 * mix(mix(_e5087, 0f, _e5161), 0f, _e5150)));
        let _e5211 = ((_e5202 + (_e138 + (_e5195 + ((_e117 * ((_e4885 + _e4911) + (_e5040 - _e5043))) + ((_e112 * _e5043) + ((_e107 * _e4879) + (_e102 * _e5101))))))) + (_e137 * mix(mix(_e5101, 0f, _e5161), 1f, _e5150)));
        let _e5219 = (((_e5209 * 0.2126f) + (_e5210 * 0.7152f)) + (_e5211 * 0.0722f));
        let _e5226 = (_e267 / (select(_e5219, 0f, (_e5219 < 0f)) + 1f));
        let _e5230 = (_e194 + (_e5209 * _e5226));
        out_u002e_3_ = _e5230;
        let _e5232 = (_e196 + (_e5210 * _e5226));
        out_u002e_6_ = _e5232;
        let _e5234 = (_e198 + (_e5211 * _e5226));
        out_u002e_9_ = _e5234;
        let _e5237 = (_e176 + (_e267 * _e783));
        out_u002e_234_ = _e5237;
        let _e5239 = (_e178 + _e5226);
        out_u002e_235_ = _e5239;
        let _e5245 = select(0f, 1f, (_e192 == 0u));
        let _e5246 = mix(_e200, _e5209, _e5245);
        out_u002e_0_ = _e5246;
        let _e5248 = mix(_e202, _e5210, _e5245);
        out_u002e_0_1 = _e5248;
        let _e5250 = mix(_e204, _e5211, _e5245);
        out_u002e_0_2 = _e5250;
        let _e5254 = (_e180 + (_e5245 * (_e783 - _e180)));
        out_u002e_0_3 = _e5254;
        let _e5257 = (_e192 + 1u);
        if (_e5257 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5237;
            weight_u002e_sroa_u002e_0_ = _e5239;
            single_alpha_u002e_sroa_u002e_0_ = _e5254;
            covered_count_u002e_sroa_u002e_0_ = _e309;
            have_ref_u002e_sroa_u002e_0_ = select(_e184, _e267, (_e267 > _e184));
            disagree_acc_u002e_sroa_u002e_0_ = _e299;
            ref_depth_u002e_sroa_u002e_0_ = (_e188 + (_e274 * _e273));
            ref_id_u002e_sroa_u002e_0_ = select(_e190, _e223, _e270);
            s_u002e_sroa_u002e_0_ = _e5257;
            acc_u002e_sroa_u002e_0_ = _e5230;
            acc_u002e_sroa_u002e_4_ = _e5232;
            acc_u002e_sroa_u002e_7_ = _e5234;
            single_u002e_sroa_u002e_0_ = _e5246;
            single_u002e_sroa_u002e_4_ = _e5248;
            single_u002e_sroa_u002e_7_ = _e5250;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e206, _e260, _e273);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e208, _e261, _e273);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e210, _e262, _e273);
            continue;
        }
    }
    let _e5279 = out_u002e_16_;
    let _e5281 = out_u002e_15_;
    let _e5283 = out_u002e_235_;
    let _e5285 = out_u002e_3_;
    let _e5287 = out_u002e_6_;
    let _e5289 = out_u002e_9_;
    let _e5291 = out_u002e_0_;
    let _e5293 = out_u002e_0_1;
    let _e5295 = out_u002e_0_2;
    let _e5297 = out_u002e_234_;
    let _e5299 = out_u002e_0_3;
    let _e5304 = select(0f, 1f, (_e5279 == 0f));
    let _e5317 = select(0f, 1f, select(false, (select(1f, _e5281, (_e5281 < 1f)) == 0f), (_e5279 == 4f)));
    let _e5321 = (1f - select(_e5304, _e5317, (_e5317 > _e5304)));
    let _e5325 = select(_e5283, 0.000001f, (_e5283 < 0.000001f));
    let _e5327 = (1f / _e5325);
    fragment_out = vec4<f32>(mix(_e5291, (_e5285 * _e5327), _e5321), mix(_e5293, (_e5287 * _e5327), _e5321), mix(_e5295, (_e5289 * _e5327), _e5321), (_e5299 + (((_e5297 / _e5325) - _e5299) * _e5321)));
    let _e5341 = fragment_out;
    return _e5341;
}
