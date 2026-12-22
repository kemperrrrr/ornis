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
    var out_u002e_226_: f32;
    var out_u002e_227_: f32;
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
                    radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1635 * _e2046);
                    radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1636 * _e2046);
                    radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1637 * _e2046);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_0_ = _e1635;
                    radiance_u002e_sroa_u002e_12_u002e_0_ = _e1636;
                    radiance_u002e_sroa_u002e_20_u002e_0_ = _e1637;
                }
                let _e2057 = radiance_u002e_sroa_u002e_0_u002e_0_;
                let _e2059 = radiance_u002e_sroa_u002e_12_u002e_0_;
                let _e2061 = radiance_u002e_sroa_u002e_20_u002e_0_;
                let _e2063 = (_e1316 + 19u);
                let _e2066 = storage_0_20_[_e2063];
                if !((bitcast<f32>(_e2066) >= 0f)) {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e2057;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e2059;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e2061;
                } else {
                    if !((_e1641 <= 0.5f)) {
                        radiance_u002e_sroa_u002e_0_u002e_1_ = _e2057;
                        radiance_u002e_sroa_u002e_12_u002e_1_ = _e2059;
                        radiance_u002e_sroa_u002e_20_u002e_1_ = _e2061;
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
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e2057 * _e2276);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e2059 * _e2276);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e2061 * _e2276);
                    }
                    let _e2284 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2286 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2288 = radiance_u002e_sroa_u002e_20_u002e_1_;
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
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2284 * _e2454);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2286 * _e2454);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2288 * _e2454);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2284;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2286;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2288;
                    }
                }
                let _e2465 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2467 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2469 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e68 == 6u) {
                    let _e2472 = storage_0_20_[_e1316];
                    let _e2473 = bitcast<f32>(_e2472);
                    let _e2476 = storage_0_20_[_e1509];
                    let _e2480 = storage_0_20_[_e2063];
                    let _e2485 = select(1f, 0f, (_e2473 < 0.5f));
                    if (((1f - _e2485) * select(1f, 0f, (bitcast<f32>(_e2476) < 0.5f))) > 0.5f) {
                        let _e2502 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2507 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2512 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2515 = dot(vec3<f32>((_e399 - _e54), (_e400 - _e58), (_e401 - _e62)), vec3<f32>(_e2502, _e2507, _e2512));
                        let _e2520 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2525 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2530 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2535 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2539 = uniform_struct_0_1_.f6_.f3_;
                        let _e2543 = select(1f, 0f, (_e2515 < _e2525));
                        let _e2547 = select(1f, 0f, (_e2515 < _e2530));
                        let _e2551 = select(1f, 0f, (_e2515 < _e2535));
                        let _e2554 = u32(((_e2543 + _e2547) + _e2551));
                        let _e2557 = mix(mix(mix(_e2525, _e2530, _e2543), _e2535, _e2547), _e2539, _e2551);
                        let _e2567 = uniform_struct_0_1_.f6_.f0_[_e2554].f0_.x;
                        let _e2574 = uniform_struct_0_1_.f6_.f0_[_e2554].f1_.x;
                        let _e2581 = uniform_struct_0_1_.f6_.f0_[_e2554].f2_.x;
                        let _e2588 = uniform_struct_0_1_.f6_.f0_[_e2554].f3_.x;
                        let _e2601 = uniform_struct_0_1_.f6_.f0_[_e2554].f0_.y;
                        let _e2608 = uniform_struct_0_1_.f6_.f0_[_e2554].f1_.y;
                        let _e2615 = uniform_struct_0_1_.f6_.f0_[_e2554].f2_.y;
                        let _e2622 = uniform_struct_0_1_.f6_.f0_[_e2554].f3_.y;
                        let _e2635 = uniform_struct_0_1_.f6_.f0_[_e2554].f0_.z;
                        let _e2642 = uniform_struct_0_1_.f6_.f0_[_e2554].f1_.z;
                        let _e2649 = uniform_struct_0_1_.f6_.f0_[_e2554].f2_.z;
                        let _e2656 = uniform_struct_0_1_.f6_.f0_[_e2554].f3_.z;
                        let _e2669 = uniform_struct_0_1_.f6_.f0_[_e2554].f0_.w;
                        let _e2676 = uniform_struct_0_1_.f6_.f0_[_e2554].f1_.w;
                        let _e2683 = uniform_struct_0_1_.f6_.f0_[_e2554].f2_.w;
                        let _e2690 = uniform_struct_0_1_.f6_.f0_[_e2554].f3_.w;
                        let _e2696 = (_e2690 + (((_e399 * _e2669) + (_e400 * _e2676)) + (_e401 * _e2683)));
                        let _e2713 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2588 + (((_e399 * _e2567) + (_e400 * _e2574)) + (_e401 * _e2581))) / _e2696) * 0.5f) + 0.5f), (0.5f - (((_e2622 + (((_e399 * _e2601) + (_e400 * _e2608)) + (_e401 * _e2615))) / _e2696) * 0.5f))), _e2554, (((_e2656 + (((_e399 * _e2635) + (_e400 * _e2642)) + (_e401 * _e2649))) / _e2696) + -0.001f));
                        if (_e2554 < 3u) {
                            let _e2718 = ((_e2557 - mix(mix(mix(_e2520, _e2525, _e2543), _e2530, _e2547), _e2535, _e2551)) * 0.08f);
                            let _e2724 = ((_e2557 - _e2515) / select(_e2718, 0.000001f, (_e2718 < 0.000001f)));
                            let _e2728 = select(_e2724, 0f, (_e2724 < 0f));
                            let _e2734 = (_e2554 + 1u);
                            let _e2741 = uniform_struct_0_1_.f6_.f0_[_e2734].f0_.x;
                            let _e2748 = uniform_struct_0_1_.f6_.f0_[_e2734].f1_.x;
                            let _e2755 = uniform_struct_0_1_.f6_.f0_[_e2734].f2_.x;
                            let _e2762 = uniform_struct_0_1_.f6_.f0_[_e2734].f3_.x;
                            let _e2775 = uniform_struct_0_1_.f6_.f0_[_e2734].f0_.y;
                            let _e2782 = uniform_struct_0_1_.f6_.f0_[_e2734].f1_.y;
                            let _e2789 = uniform_struct_0_1_.f6_.f0_[_e2734].f2_.y;
                            let _e2796 = uniform_struct_0_1_.f6_.f0_[_e2734].f3_.y;
                            let _e2809 = uniform_struct_0_1_.f6_.f0_[_e2734].f0_.z;
                            let _e2816 = uniform_struct_0_1_.f6_.f0_[_e2734].f1_.z;
                            let _e2823 = uniform_struct_0_1_.f6_.f0_[_e2734].f2_.z;
                            let _e2830 = uniform_struct_0_1_.f6_.f0_[_e2734].f3_.z;
                            let _e2843 = uniform_struct_0_1_.f6_.f0_[_e2734].f0_.w;
                            let _e2850 = uniform_struct_0_1_.f6_.f0_[_e2734].f1_.w;
                            let _e2857 = uniform_struct_0_1_.f6_.f0_[_e2734].f2_.w;
                            let _e2864 = uniform_struct_0_1_.f6_.f0_[_e2734].f3_.w;
                            let _e2870 = (_e2864 + (((_e399 * _e2843) + (_e400 * _e2850)) + (_e401 * _e2857)));
                            let _e2887 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2762 + (((_e399 * _e2741) + (_e400 * _e2748)) + (_e401 * _e2755))) / _e2870) * 0.5f) + 0.5f), (0.5f - (((_e2796 + (((_e399 * _e2775) + (_e400 * _e2782)) + (_e401 * _e2789))) / _e2870) * 0.5f))), _e2734, (((_e2830 + (((_e399 * _e2809) + (_e400 * _e2816)) + (_e401 * _e2823))) / _e2870) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_4 = mix(_e2887, _e2713, select(_e2728, 1f, (_e2728 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = _e2713;
                        }
                    } else {
                        if (bitcast<f32>(_e2480) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                        } else {
                            if ((_e2473 < 1.5f) & (_e2485 > 0.5f)) {
                                let _e2901 = storage_0_20_[_e1326];
                                let _e2904 = storage_0_20_[_e1331];
                                let _e2907 = storage_0_20_[_e1336];
                                let _e2909 = (_e399 - bitcast<f32>(_e2901));
                                let _e2911 = (_e400 - bitcast<f32>(_e2904));
                                let _e2913 = (_e401 - bitcast<f32>(_e2907));
                                let _e2914 = abs(_e2909);
                                let _e2915 = abs(_e2911);
                                let _e2917 = select(_e2914, _e2915, (_e2915 > _e2914));
                                let _e2918 = abs(_e2913);
                                let _e2923 = storage_0_20_[_e1509];
                                let _e2929 = select(bitcast<f32>(_e2923), 1f, (bitcast<f32>(_e2923) < 1f));
                                let _e2931 = (_e2929 + -0.1f);
                                let _e2939 = (((_e2929 / _e2931) - ((_e2929 * 0.1f) / (select(_e2917, _e2918, (_e2918 > _e2917)) * _e2931))) + -0.001f);
                                let _e2944 = storage_0_20_[(_e1316 | 3u)];
                                let _e2945 = bitcast<f32>(_e2944);
                                if (_e2945 > 0f) {
                                    let _e2948 = abs(_e2909);
                                    let _e2949 = abs(_e2911);
                                    let _e2950 = abs(_e2913);
                                    let _e2952 = select(_e2949, _e2950, (_e2950 > _e2949));
                                    let _e2954 = select(_e2948, _e2952, (_e2952 > _e2948));
                                    let _e2955 = -(_e2913);
                                    let _e2956 = -(_e2911);
                                    if ((_e2948 >= _e2949) & (_e2948 >= _e2950)) {
                                        if (_e2909 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2956;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2913;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2956;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2955;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e2949 >= _e2950)) {
                                            if (_e2913 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2956;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2909);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2956;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2909;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e2911 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2955;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2909;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2913;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2909;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e2994 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2996 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2998 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3003 = (((_e2996 / _e2954) * 0.5f) + 0.5f);
                                    let _e3008 = (((_e2994 / _e2954) * 0.5f) + 0.5f);
                                    let _e3013 = storage_0_20_[(_e1316 | 1u)];
                                    let _e3019 = storage_0_20_[(_e1316 | 2u)];
                                    let _e3023 = storage_0_20_[_e2063];
                                    let _e3024 = bitcast<f32>(_e3023);
                                    let _e3028 = (((_e3024 - _e2945) * 0.25f) / _e2945);
                                    let _e3030 = (1f - _e3028);
                                    let _e3032 = select(_e3003, _e3028, (_e3003 < _e3028));
                                    let _e3036 = select(_e3008, _e3028, (_e3008 < _e3028));
                                    let _e3049 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2998 * _e3024) + bitcast<f32>(_e3013)) + (select(_e3032, _e3030, (_e3032 > _e3030)) * _e2945)), ((select(_e3036, _e3030, (_e3036 > _e3030)) * _e2945) + bitcast<f32>(_e3019))), 0u, _e2939);
                                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e3049;
                                } else {
                                    let _e3053 = storage_0_20_[_e2063];
                                    let _e3059 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2909, _e2911, _e2913), u32(bitcast<f32>(_e3053)), _e2939);
                                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e3059;
                                }
                            } else {
                                let _e3065 = storage_0_20_[(_e1316 + 20u)];
                                let _e3071 = storage_0_20_[(_e1316 + 24u)];
                                let _e3077 = storage_0_20_[(_e1316 + 28u)];
                                let _e3083 = storage_0_20_[(_e1316 + 32u)];
                                let _e3095 = storage_0_20_[(_e1316 + 21u)];
                                let _e3101 = storage_0_20_[(_e1316 + 25u)];
                                let _e3107 = storage_0_20_[(_e1316 + 29u)];
                                let _e3113 = storage_0_20_[(_e1316 + 33u)];
                                let _e3125 = storage_0_20_[(_e1316 + 22u)];
                                let _e3131 = storage_0_20_[(_e1316 + 26u)];
                                let _e3137 = storage_0_20_[(_e1316 + 30u)];
                                let _e3143 = storage_0_20_[(_e1316 + 34u)];
                                let _e3155 = storage_0_20_[(_e1316 + 23u)];
                                let _e3161 = storage_0_20_[(_e1316 + 27u)];
                                let _e3167 = storage_0_20_[(_e1316 + 31u)];
                                let _e3173 = storage_0_20_[(_e1316 + 35u)];
                                let _e3180 = ((((_e399 * bitcast<f32>(_e3155)) + (_e400 * bitcast<f32>(_e3161))) + (_e401 * bitcast<f32>(_e3167))) + bitcast<f32>(_e3173));
                                let _e3185 = (((((((_e399 * bitcast<f32>(_e3065)) + (_e400 * bitcast<f32>(_e3071))) + (_e401 * bitcast<f32>(_e3077))) + bitcast<f32>(_e3083)) / _e3180) * 0.5f) + 0.5f);
                                let _e3190 = (0.5f - ((((((_e399 * bitcast<f32>(_e3095)) + (_e400 * bitcast<f32>(_e3101))) + (_e401 * bitcast<f32>(_e3107))) + bitcast<f32>(_e3113)) / _e3180) * 0.5f));
                                let _e3195 = storage_0_20_[(_e1316 | 3u)];
                                let _e3196 = bitcast<f32>(_e3195);
                                let _e3199 = storage_0_20_[_e2063];
                                if (_e3196 > 0f) {
                                    let _e3208 = storage_0_20_[(_e1316 | 1u)];
                                    let _e3214 = storage_0_20_[(_e1316 | 2u)];
                                    let _e3218 = storage_0_20_[_e2063];
                                    let _e3223 = (((bitcast<f32>(_e3218) - _e3196) * 0.25f) / _e3196);
                                    let _e3225 = (1f - _e3223);
                                    let _e3227 = select(_e3185, _e3223, (_e3185 < _e3223));
                                    let _e3231 = select(_e3190, _e3223, (_e3190 < _e3223));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3231, _e3225, (_e3231 > _e3225)) * _e3196) + bitcast<f32>(_e3214));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3227, _e3225, (_e3227 > _e3225)) * _e3196) + bitcast<f32>(_e3208));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3199));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3190;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3185;
                                }
                                let _e3246 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3248 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3250 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3257 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3250, _e3248), _e3246, ((((((_e399 * bitcast<f32>(_e3125)) + (_e400 * bitcast<f32>(_e3131))) + (_e401 * bitcast<f32>(_e3137))) + bitcast<f32>(_e3143)) / _e3180) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_4 = _e3257;
                            }
                        }
                    }
                    let _e3260 = _0_u002e_sroa_u002e_0_u002e_0_4;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3260, _e1285, (_e1285 < _e3260));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1285;
                }
                let _e3266 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3266;
                let _e3270 = storage_0_20_[_e1316];
                let _e3271 = bitcast<f32>(_e3270);
                let _e3274 = storage_0_20_[_e1316];
                let _e3275 = bitcast<f32>(_e3274);
                let _e3278 = storage_0_20_[_e1326];
                let _e3281 = storage_0_20_[_e1331];
                let _e3284 = storage_0_20_[_e1336];
                if (_e3275 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3278);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3281);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3284);
                } else {
                    let _e3297 = storage_0_20_[(_e1316 | 1u)];
                    let _e3298 = bitcast<f32>(_e3297);
                    let _e3303 = storage_0_20_[(_e1316 | 2u)];
                    let _e3304 = bitcast<f32>(_e3303);
                    let _e3309 = storage_0_20_[(_e1316 | 3u)];
                    let _e3310 = bitcast<f32>(_e3309);
                    if (_e3275 < 4f) {
                        let _e3315 = storage_0_20_[_e1565];
                        let _e3318 = storage_0_20_[_e1570];
                        let _e3321 = storage_0_20_[_e1575];
                        let _e3322 = bitcast<f32>(_e3315);
                        let _e3323 = bitcast<f32>(_e3318);
                        let _e3324 = bitcast<f32>(_e3321);
                        let _e3328 = (1f / length(vec3<f32>(_e3322, _e3323, _e3324)));
                        let _e3329 = (_e3328 * _e3322);
                        let _e3330 = (_e3328 * _e3323);
                        let _e3331 = (_e3328 * _e3324);
                        let _e3334 = storage_0_20_[_e1608];
                        let _e3335 = bitcast<f32>(_e3334);
                        let _e3338 = storage_0_20_[_e1602];
                        let _e3339 = bitcast<f32>(_e3338);
                        let _e3340 = bitcast<f32>(_e3278);
                        let _e3341 = bitcast<f32>(_e3281);
                        let _e3342 = bitcast<f32>(_e3284);
                        let _e3343 = (_e399 - _e3340);
                        let _e3344 = (_e400 - _e3341);
                        let _e3345 = (_e401 - _e3342);
                        let _e3349 = (1f / length(vec3<f32>(_e3298, _e3304, _e3310)));
                        let _e3350 = (_e3349 * _e3298);
                        let _e3351 = (_e3349 * _e3304);
                        let _e3352 = (_e3349 * _e3310);
                        let _e3357 = clamp(dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(_e3329, _e3330, _e3331)), -(_e3335), _e3335);
                        let _e3362 = clamp(dot(vec3<f32>(_e3343, _e3344, _e3345), vec3<f32>(_e3350, _e3351, _e3352)), -(_e3339), _e3339);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3329 * _e3357) + (_e3350 * _e3362)) + _e3340);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3330 * _e3357) + (_e3351 * _e3362)) + _e3341);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3331 * _e3357) + (_e3352 * _e3362)) + _e3342);
                    } else {
                        let _e3380 = storage_0_20_[_e1608];
                        let _e3384 = (1f / length(vec3<f32>(_e3298, _e3304, _e3310)));
                        let _e3385 = (_e3384 * _e3298);
                        let _e3386 = (_e3384 * _e3304);
                        let _e3387 = (_e3384 * _e3310);
                        let _e3388 = bitcast<f32>(_e3278);
                        let _e3389 = bitcast<f32>(_e3281);
                        let _e3390 = bitcast<f32>(_e3284);
                        let _e3391 = (_e399 - _e3388);
                        let _e3392 = (_e400 - _e3389);
                        let _e3393 = (_e401 - _e3390);
                        let _e3396 = dot(vec3<f32>(_e3391, _e3392, _e3393), vec3<f32>(_e3385, _e3386, _e3387));
                        let _e3400 = (_e3391 - (_e3396 * _e3385));
                        let _e3401 = (_e3392 - (_e3396 * _e3386));
                        let _e3402 = (_e3393 - (_e3396 * _e3387));
                        let _e3404 = length(vec3<f32>(_e3400, _e3401, _e3402));
                        if (_e3404 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3380) / _e3404), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3415 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3400 * _e3415) + _e3388);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3401 * _e3415) + _e3389);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3402 * _e3415) + _e3390);
                    }
                }
                let _e3426 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3428 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3430 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3431 = (_e3426 - _e399);
                let _e3432 = (_e3428 - _e400);
                let _e3433 = (_e3430 - _e401);
                let _e3435 = length(vec3<f32>(_e3431, _e3432, _e3433));
                let _e3441 = (1f / select(_e3435, 0.000001f, (_e3435 < 0.000001f)));
                let _e3449 = select(1f, 0f, (_e3271 < 0.5f));
                let _e3452 = storage_0_20_[_e1565];
                let _e3455 = storage_0_20_[_e1570];
                let _e3458 = storage_0_20_[_e1575];
                let _e3459 = bitcast<f32>(_e3452);
                let _e3460 = bitcast<f32>(_e3455);
                let _e3461 = bitcast<f32>(_e3458);
                let _e3465 = (1f / length(vec3<f32>(_e3459, _e3460, _e3461)));
                let _e3474 = storage_0_20_[_e1316];
                let _e3475 = bitcast<f32>(_e3474);
                if (_e3475 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3484 = storage_0_20_[_e1608];
                    let _e3485 = bitcast<f32>(_e3484);
                    if (_e3475 < 4f) {
                        let _e3488 = storage_0_20_[_e1602];
                        let _e3489 = bitcast<f32>(_e3488);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3485 * _e3485) + (_e3489 * _e3489)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3485;
                    }
                }
                let _e3497 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3500 = (!((_e3271 < 2.5f)) & (_e3497 < 0.000001f));
                let _e3507 = mix(select((_e3465 * _e3459), 0f, _e3500), (_e3431 * _e3441), _e3449);
                let _e3508 = mix(select((_e3465 * _e3460), 0f, _e3500), (_e3432 * _e3441), _e3449);
                let _e3509 = mix(select((_e3465 * _e3461), 1f, _e3500), (_e3433 * _e3441), _e3449);
                let _e3513 = (1f / length(vec3<f32>(_e3507, _e3508, _e3509)));
                let _e3514 = (_e3507 * _e3513);
                let _e3515 = (_e3508 * _e3513);
                let _e3516 = (_e3509 * _e3513);
                let _e3519 = storage_0_20_[_e1316];
                let _e3520 = bitcast<f32>(_e3519);
                if (_e3520 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3529 = storage_0_20_[_e1608];
                    let _e3530 = bitcast<f32>(_e3529);
                    if (_e3520 < 4f) {
                        let _e3533 = storage_0_20_[_e1602];
                        let _e3534 = bitcast<f32>(_e3533);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3530 * _e3530) + (_e3534 * _e3534)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3530;
                    }
                }
                let _e3542 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3542 <= 0f)) {
                    let _e3548 = storage_0_20_[_e1316];
                    let _e3549 = bitcast<f32>(_e3548);
                    let _e3552 = storage_0_20_[_e1326];
                    let _e3555 = storage_0_20_[_e1331];
                    let _e3558 = storage_0_20_[_e1336];
                    if (_e3549 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3552);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3555);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3558);
                    } else {
                        let _e3571 = storage_0_20_[(_e1316 | 1u)];
                        let _e3572 = bitcast<f32>(_e3571);
                        let _e3577 = storage_0_20_[(_e1316 | 2u)];
                        let _e3578 = bitcast<f32>(_e3577);
                        let _e3583 = storage_0_20_[(_e1316 | 3u)];
                        let _e3584 = bitcast<f32>(_e3583);
                        if (_e3549 < 4f) {
                            let _e3589 = storage_0_20_[_e1565];
                            let _e3592 = storage_0_20_[_e1570];
                            let _e3595 = storage_0_20_[_e1575];
                            let _e3596 = bitcast<f32>(_e3589);
                            let _e3597 = bitcast<f32>(_e3592);
                            let _e3598 = bitcast<f32>(_e3595);
                            let _e3602 = (1f / length(vec3<f32>(_e3596, _e3597, _e3598)));
                            let _e3603 = (_e3602 * _e3596);
                            let _e3604 = (_e3602 * _e3597);
                            let _e3605 = (_e3602 * _e3598);
                            let _e3608 = storage_0_20_[_e1608];
                            let _e3609 = bitcast<f32>(_e3608);
                            let _e3612 = storage_0_20_[_e1602];
                            let _e3613 = bitcast<f32>(_e3612);
                            let _e3614 = bitcast<f32>(_e3552);
                            let _e3615 = bitcast<f32>(_e3555);
                            let _e3616 = bitcast<f32>(_e3558);
                            let _e3617 = (_e399 - _e3614);
                            let _e3618 = (_e400 - _e3615);
                            let _e3619 = (_e401 - _e3616);
                            let _e3623 = (1f / length(vec3<f32>(_e3572, _e3578, _e3584)));
                            let _e3624 = (_e3623 * _e3572);
                            let _e3625 = (_e3623 * _e3578);
                            let _e3626 = (_e3623 * _e3584);
                            let _e3631 = clamp(dot(vec3<f32>(_e3617, _e3618, _e3619), vec3<f32>(_e3603, _e3604, _e3605)), -(_e3609), _e3609);
                            let _e3636 = clamp(dot(vec3<f32>(_e3617, _e3618, _e3619), vec3<f32>(_e3624, _e3625, _e3626)), -(_e3613), _e3613);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3603 * _e3631) + (_e3624 * _e3636)) + _e3614);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3604 * _e3631) + (_e3625 * _e3636)) + _e3615);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3605 * _e3631) + (_e3626 * _e3636)) + _e3616);
                        } else {
                            let _e3654 = storage_0_20_[_e1608];
                            let _e3658 = (1f / length(vec3<f32>(_e3572, _e3578, _e3584)));
                            let _e3659 = (_e3658 * _e3572);
                            let _e3660 = (_e3658 * _e3578);
                            let _e3661 = (_e3658 * _e3584);
                            let _e3662 = bitcast<f32>(_e3552);
                            let _e3663 = bitcast<f32>(_e3555);
                            let _e3664 = bitcast<f32>(_e3558);
                            let _e3665 = (_e399 - _e3662);
                            let _e3666 = (_e400 - _e3663);
                            let _e3667 = (_e401 - _e3664);
                            let _e3670 = dot(vec3<f32>(_e3665, _e3666, _e3667), vec3<f32>(_e3659, _e3660, _e3661));
                            let _e3674 = (_e3665 - (_e3670 * _e3659));
                            let _e3675 = (_e3666 - (_e3670 * _e3660));
                            let _e3676 = (_e3667 - (_e3670 * _e3661));
                            let _e3678 = length(vec3<f32>(_e3674, _e3675, _e3676));
                            if (_e3678 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3654) / _e3678), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3689 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3674 * _e3689) + _e3662);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3675 * _e3689) + _e3663);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3676 * _e3689) + _e3664);
                        }
                    }
                    let _e3700 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3702 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3704 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3709 = length(vec3<f32>((_e3700 - _e399), (_e3702 - _e400), (_e3704 - _e401)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3542 / select(_e3709, 0.000001f, (_e3709 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3722 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3727 = ((_e409 + _e3514) + 0f);
                let _e3729 = ((_e410 + _e3515) + 0f);
                let _e3731 = ((_e411 + _e3516) + 0.000001f);
                let _e3735 = (1f / length(vec3<f32>(_e3727, _e3729, _e3731)));
                let _e3736 = (_e3727 * _e3735);
                let _e3737 = (_e3729 * _e3735);
                let _e3738 = (_e3731 * _e3735);
                let _e3741 = dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e3514, _e3515, _e3516));
                let _e3745 = select(_e3741, 0.000001f, (_e3741 < 0.000001f));
                if (_e3745 > 0.000001f) {
                    let _e3748 = (_e782 + _e3722);
                    let _e3752 = select(1f, _e3748, (_e3748 < 1f));
                    let _e3755 = dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e3736, _e3737, _e3738));
                    let _e3759 = select(_e3755, 0.000001f, (_e3755 < 0.000001f));
                    let _e3762 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e3736, _e3737, _e3738));
                    let _e3766 = select(_e3762, 0.000001f, (_e3762 < 0.000001f));
                    let _e3767 = mix(_e1162, _e1026, _e30.y);
                    let _e3768 = mix(_e1162, _e1027, _e30.y);
                    let _e3769 = mix(_e1162, _e1028, _e30.y);
                    let _e3773 = pow(abs(0.85714287f), 5f);
                    let _e3777 = select(_e3773, -(_e3773), (0.85714287f < 0f));
                    let _e3779 = (1f - _e3767);
                    let _e3781 = (_e3767 + (_e3779 * _e3777));
                    let _e3783 = (1f - _e3768);
                    let _e3785 = (_e3768 + (_e3783 * _e3777));
                    let _e3787 = (1f - _e3769);
                    let _e3789 = (_e3769 + (_e3787 * _e3777));
                    let _e3794 = (1f - _e3766);
                    let _e3805 = ((_e3766 * pow(abs(_e3794), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3808 = pow(abs(_e3794), 5f);
                    let _e3812 = select(_e3808, -(_e3808), (_e3794 < 0f));
                    let _e3834 = mix(_e1162, _e1026, _e30.y);
                    let _e3835 = mix(_e1162, _e1027, _e30.y);
                    let _e3836 = mix(_e1162, _e1028, _e30.y);
                    let _e3840 = pow(abs(0.85714287f), 5f);
                    let _e3844 = select(_e3840, -(_e3840), (0.85714287f < 0f));
                    let _e3846 = (1f - _e3834);
                    let _e3848 = (_e3834 + (_e3846 * _e3844));
                    let _e3850 = (1f - _e3835);
                    let _e3852 = (_e3835 + (_e3850 * _e3844));
                    let _e3854 = (1f - _e3836);
                    let _e3856 = (_e3836 + (_e3854 * _e3844));
                    let _e3870 = ((_e3766 * pow(abs(_e3794), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3873 = pow(abs(_e3794), 5f);
                    let _e3877 = select(_e3873, -(_e3873), (_e3794 < 0f));
                    let _e3899 = (_e3752 * _e3752);
                    let _e3901 = (_e3899 * sqrt(_e1172));
                    let _e3904 = (_e1167 * (_e3899 * sqrt(_e1172)));
                    let _e3907 = dot(vec3<f32>(_e3736, _e3737, _e3738), vec3<f32>(_e815, _e816, _e817));
                    let _e3910 = dot(vec3<f32>(_e3736, _e3737, _e3738), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e3912 = (_e3901 * _e3901);
                    let _e3915 = (_e3904 * _e3904);
                    let _e3918 = (_e3759 * _e3759);
                    let _e3919 = (_e3918 + (((_e3907 * _e3907) / _e3912) + ((_e3910 * _e3910) / _e3915)));
                    let _e3926 = (1f / (_e3919 * (((_e3901 * 3.1415927f) * _e3904) * _e3919)));
                    let _e3929 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                    let _e3932 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e3935 = dot(vec3<f32>(_e3514, _e3515, _e3516), vec3<f32>(_e815, _e816, _e817));
                    let _e3938 = dot(vec3<f32>(_e3514, _e3515, _e3516), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e3944 = (_e3745 * _e3745);
                    let _e3964 = (0.5f / max(((_e418 * sqrt(max((_e3944 + ((_e3912 * (_e3935 * _e3935)) + (_e3915 * (_e3938 * _e3938)))), 0.000001f))) + (_e3745 * sqrt(max((_e946 + ((_e3912 * (_e3929 * _e3929)) + (_e3915 * (_e3932 * _e3932)))), 0.000001f)))), 0.000001f));
                    let _e3981 = select(_e3752, _e1154, (_e3752 < _e1154));
                    let _e3985 = (1f / length(vec3<f32>(_e1176, _e1177, _e1178)));
                    let _e3992 = (_e3514 - (_e260 * _e3745));
                    let _e3993 = (_e3515 - (_e261 * _e3745));
                    let _e3994 = (_e3516 - (_e262 * _e3745));
                    let _e3998 = (1f / length(vec3<f32>(_e3992, _e3993, _e3994)));
                    let _e4004 = dot(vec3<f32>((_e1176 * _e3985), (_e1177 * _e3985), (_e1178 * _e3985)), vec3<f32>((_e3992 * _e3998), (_e3993 * _e3998), (_e3994 * _e3998)));
                    let _e4011 = max((_e3981 * _e3981), 0.000001f);
                    let _e4012 = (_e4011 * _e4011);
                    let _e4025 = acos(max(_e418, 0f));
                    let _e4028 = acos(max(_e3745, 0f));
                    let _e4052 = (max((1f - dot(vec3<f32>((max(((_e3767 + (_e3779 * _e3812)) - ((_e3781 - (_e3781 * _e1163)) * _e3805)), 0f) * _e1017), (max(((_e3768 + (_e3783 * _e3812)) - ((_e3785 - (_e3785 * _e1164)) * _e3805)), 0f) * _e1017), (max(((_e3769 + (_e3787 * _e3812)) - ((_e3789 - (_e3789 * _e1165)) * _e3805)), 0f) * _e1017)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4012 * 0.5f) / (_e4012 + 0.57f))) + (tan(min(_e4025, _e4028)) * ((((_e4012 * 0.45f) / (_e4012 + 0.09f)) * select(0f, _e4004, (_e4004 > 0f))) * sin(max(_e4025, _e4028))))) * 0.31830987f));
                    let _e4065 = (_e1109 * ((_e1003 * ((((max(((_e3834 + (_e3846 * _e3877)) - ((_e3848 - (_e3848 * _e1163)) * _e3870)), 0f) * _e1017) * _e3926) * _e3964) * _e1016)) + (_e1003 * (((_e20.x * _e87) * _e4052) * _e1016))));
                    let _e4066 = (_e1111 * ((_e1008 * ((((max(((_e3835 + (_e3850 * _e3877)) - ((_e3852 - (_e3852 * _e1164)) * _e3870)), 0f) * _e1017) * _e3926) * _e3964) * _e1016)) + (_e1008 * (((_e20.y * _e87) * _e4052) * _e1016))));
                    let _e4067 = (_e1113 * ((_e1013 * ((((max(((_e3836 + (_e3854 * _e3877)) - ((_e3856 - (_e3856 * _e1165)) * _e3870)), 0f) * _e1017) * _e3926) * _e3964) * _e1016)) + (_e1013 * (((_e20.z * _e87) * _e4052) * _e1016))));
                    if (_e68 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1299;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1297;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1295;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1293;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1291;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1289;
                    } else {
                        let _e4074 = mix(_e1162, _e1026, _e30.y);
                        let _e4075 = mix(_e1162, _e1027, _e30.y);
                        let _e4076 = mix(_e1162, _e1028, _e30.y);
                        let _e4080 = pow(abs(0.85714287f), 5f);
                        let _e4084 = select(_e4080, -(_e4080), (0.85714287f < 0f));
                        let _e4086 = (1f - _e4074);
                        let _e4088 = (_e4074 + (_e4086 * _e4084));
                        let _e4090 = (1f - _e4075);
                        let _e4092 = (_e4075 + (_e4090 * _e4084));
                        let _e4094 = (1f - _e4076);
                        let _e4096 = (_e4076 + (_e4094 * _e4084));
                        let _e4110 = ((_e3766 * pow(abs(_e3794), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4113 = pow(abs(_e3794), 5f);
                        let _e4117 = select(_e4113, -(_e4113), (_e3794 < 0f));
                        let _e4140 = (_e3899 * sqrt(_e1172));
                        let _e4143 = (_e1167 * (_e3899 * sqrt(_e1172)));
                        let _e4146 = dot(vec3<f32>(_e3736, _e3737, _e3738), vec3<f32>(_e815, _e816, _e817));
                        let _e4149 = dot(vec3<f32>(_e3736, _e3737, _e3738), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4151 = (_e4140 * _e4140);
                        let _e4154 = (_e4143 * _e4143);
                        let _e4157 = (_e3918 + (((_e4146 * _e4146) / _e4151) + ((_e4149 * _e4149) / _e4154)));
                        let _e4164 = (1f / (_e4157 * (((_e4140 * 3.1415927f) * _e4143) * _e4157)));
                        let _e4167 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                        let _e4170 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4173 = dot(vec3<f32>(_e3514, _e3515, _e3516), vec3<f32>(_e815, _e816, _e817));
                        let _e4176 = dot(vec3<f32>(_e3514, _e3515, _e3516), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4201 = (0.5f / max(((_e418 * sqrt(max((_e3944 + ((_e4151 * (_e4173 * _e4173)) + (_e4154 * (_e4176 * _e4176)))), 0.000001f))) + (_e3745 * sqrt(max((_e946 + ((_e4151 * (_e4167 * _e4167)) + (_e4154 * (_e4170 * _e4170)))), 0.000001f)))), 0.000001f));
                        let _e4217 = (_e1109 * (_e1003 * ((((max(((_e4074 + (_e4086 * _e4117)) - ((_e4088 - (_e4088 * _e1163)) * _e4110)), 0f) * _e1017) * _e4164) * _e4201) * _e1016)));
                        let _e4218 = (_e1111 * (_e1008 * ((((max(((_e4075 + (_e4090 * _e4117)) - ((_e4092 - (_e4092 * _e1164)) * _e4110)), 0f) * _e1017) * _e4164) * _e4201) * _e1016)));
                        let _e4219 = (_e1113 * (_e1013 * ((((max(((_e4076 + (_e4094 * _e4117)) - ((_e4096 - (_e4096 * _e1165)) * _e4110)), 0f) * _e1017) * _e4164) * _e4201) * _e1016)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1299 + (_e2465 * (_e3745 * _e4217)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1297 + (_e2467 * (_e3745 * _e4218)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1295 + (_e2469 * (_e3745 * _e4219)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1293 + (_e2465 * (_e3745 * (_e4065 - _e4217))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1291 + (_e2467 * (_e3745 * (_e4066 - _e4218))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1289 + (_e2469 * (_e3745 * (_e4067 - _e4219))));
                    }
                    let _e4248 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4250 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4252 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4254 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4256 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4258 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e1034 {
                        let _e4261 = pow(abs(_e3794), 5f);
                        let _e4269 = (_e1186 * sqrt(_e1193));
                        let _e4272 = (_e1188 * (_e1186 * sqrt(_e1193)));
                        let _e4275 = dot(vec3<f32>(_e3736, _e3737, _e3738), vec3<f32>(_e815, _e816, _e817));
                        let _e4278 = dot(vec3<f32>(_e3736, _e3737, _e3738), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4280 = (_e4269 * _e4269);
                        let _e4283 = (_e4272 * _e4272);
                        let _e4286 = (_e3918 + (((_e4275 * _e4275) / _e4280) + ((_e4278 * _e4278) / _e4283)));
                        let _e4296 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                        let _e4299 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4302 = dot(vec3<f32>(_e3514, _e3515, _e3516), vec3<f32>(_e815, _e816, _e817));
                        let _e4305 = dot(vec3<f32>(_e3514, _e3515, _e3516), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e4332 = ((_e1183 + ((1f - _e1183) * select(_e4261, -(_e4261), (_e3794 < 0f)))) * ((1f / (_e4286 * (((_e4269 * 3.1415927f) * _e4272) * _e4286))) * (0.5f / max(((_e418 * sqrt(max((_e3944 + ((_e4280 * (_e4302 * _e4302)) + (_e4283 * (_e4305 * _e4305)))), 0.000001f))) + (_e3745 * sqrt(max((_e946 + ((_e4280 * (_e4296 * _e4296)) + (_e4283 * (_e4299 * _e4299)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4332 * bitcast<f32>(_e675)) * _e1014);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4332 * bitcast<f32>(_e680)) * _e1014);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4332 * bitcast<f32>(_e685)) * _e1014);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4349 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4351 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4353 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1197 <= 0f)) {
                        let _e4356 = (((_e1202 + -1f) * _e3918) + 1f);
                        let _e4377 = ((_e3766 * ((1f / ((_e1202 * (((1f / _e418) + (1f / _e3745)) + -2f)) + 1f)) * (_e1202 / ((_e4356 * _e4356) * 3.1415927f)))) / max(((_e418 * 4f) * _e3745), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4377 * bitcast<f32>(_e640)) * _e1197);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4377 * bitcast<f32>(_e645)) * _e1197);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4377 * bitcast<f32>(_e650)) * _e1197);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4394 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4396 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4398 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1212 <= 0f)) {
                        let _e4400 = ((_e782 * _e782) * sqrt(_e1172));
                        if !((_e1213 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e550), 0.000001f))) / _e1213);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e555), 0.000001f))) / _e1213);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e560), 0.000001f))) / _e1213);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4420 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4422 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4424 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4427 = pow(abs(_e1235), 5f);
                        let _e4436 = (_e4400 * _e4400);
                        let _e4441 = ((_e3918 * (_e4436 + -1f)) + 1f);
                        let _e4447 = (1f - _e4436);
                        let _e4466 = ((1f - (_e1162 + ((1f - _e1162) * select(_e4427, -(_e4427), (_e1235 < 0f))))) * ((_e4436 / (_e4441 * (_e4441 * 3.1415927f))) * (0.5f / max(((_e418 * sqrt(max((_e4436 + (_e3944 * _e4447)), 0.000001f))) + (_e3745 * sqrt(max((_e4436 + (_e946 * _e4447)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1213 * -(_e4420))) * _e4466) * bitcast<f32>(_e550)) * _e1212);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1213 * -(_e4422))) * _e4466) * bitcast<f32>(_e555)) * _e1212);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1213 * -(_e4424))) * _e4466) * bitcast<f32>(_e560)) * _e1212);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4495 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4497 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4499 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1018 <= 0f)) {
                        let _e4504 = length(vec3<f32>((_e1176 - _e3992), (_e1177 - _e3993), (_e1178 - _e3994)));
                        let _e4506 = sqrt(3f);
                        let _e4529 = -(_e4504);
                        let _e4537 = (max(((clamp(((_e418 * _e3745) + (((_e950 + max((1f - _e3944), 0f)) - (_e4504 * _e4504)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e600)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1246 * bitcast<f32>(_e595)), 0.000001f)) * _e4506) * _e4529)) * _e4537) * _e1029) * _e1018);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1246 * bitcast<f32>(_e620)), 0.000001f)) * _e4506) * _e4529)) * _e4537) * _e1030) * _e1018);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1246 * bitcast<f32>(_e625)), 0.000001f)) * _e4506) * _e4529)) * _e4537) * _e1031) * _e1018);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4557 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4559 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4561 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1305 + (_e2465 * (_e3745 * (((_e4065 + _e4349) + (_e4394 + _e4495)) + _e4557))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1303 + (_e2467 * (_e3745 * (((_e4066 + _e4351) + (_e4396 + _e4497)) + _e4559))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1301 + (_e2469 * (_e3745 * (((_e4067 + _e4353) + (_e4398 + _e4499)) + _e4561))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4248;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4250;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4252;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4254;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4256;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4258;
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
                let _e4602 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4602;
                let _e4605 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4605;
                let _e4608 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4608;
                let _e4611 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4611;
                let _e4614 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4614;
                let _e4617 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4617;
                let _e4620 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4620;
                let _e4623 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4623;
                let _e4626 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4626;
                let _e4629 = (_e1287 + 1u);
                if (_e4629 == _e1123) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4602;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4605;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4608;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4611;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4614;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4617;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4620;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4623;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4626;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3266;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3266;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4629;
                    diff_acc_u002e_sroa_u002e_9_ = _e4626;
                    diff_acc_u002e_sroa_u002e_6_ = _e4623;
                    diff_acc_u002e_sroa_u002e_0_ = _e4620;
                    spec_acc_u002e_sroa_u002e_9_ = _e4617;
                    spec_acc_u002e_sroa_u002e_6_ = _e4614;
                    spec_acc_u002e_sroa_u002e_0_ = _e4611;
                    lo_u002e_sroa_u002e_9_ = _e4608;
                    lo_u002e_sroa_u002e_6_ = _e4605;
                    lo_u002e_sroa_u002e_0_ = _e4602;
                    continue;
                }
            }
        }
        let _e4691 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4693 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4695 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4697 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4699 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4701 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4703 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4705 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4707 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4709 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4719 = uniform_struct_0_1_.f0_.x;
        let _e4723 = uniform_struct_0_1_.f0_.y;
        let _e4727 = uniform_struct_0_1_.f0_.z;
        let _e4731 = (_e50 * (mix(_e20.x, (_e20.x * _e1017), _e30.y) * _e4719));
        let _e4732 = (_e50 * (mix(_e20.y, (_e20.y * _e1017), _e30.y) * _e4723));
        let _e4733 = (_e50 * (mix(_e20.z, (_e20.z * _e1017), _e30.y) * _e4727));
        let _e4734 = bitcast<f32>(_e710);
        if !((_e4734 <= 0f)) {
            let _e4738 = ((_e36.x * bitcast<f32>(_e715)) * _e4734);
            let _e4739 = ((_e36.y * bitcast<f32>(_e720)) * _e4734);
            let _e4740 = ((_e30.z * bitcast<f32>(_e725)) * _e4734);
            let _e4742 = (1f - _e418);
            let _e4745 = pow(abs(_e4742), 5f);
            let _e4755 = ((1f - _e1014) + ((1f - select(_e4745, -(_e4745), (_e4742 < 0f))) * _e1014));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4738 + ((((_e4738 * bitcast<f32>(_e675)) * _e4755) - _e4738) * _e1014));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4739 + ((((_e4739 * bitcast<f32>(_e680)) * _e4755) - _e4739) * _e1014));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4740 + ((((_e4740 * bitcast<f32>(_e685)) * _e4755) - _e4740) * _e1014));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4784 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4786 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4788 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4789 = bitcast<f32>(_e505);
        let _e4794 = ((_e4789 + -1f) / (_e4789 + 1f));
        let _e4795 = (_e4794 * _e4794);
        let _e4803 = (dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e409, _e410, _e411)) * 2f);
        let _e4812 = uniform_struct_0_1_.f4_;
        let _e4817 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e260 * _e4803) - _e409), ((_e261 * _e4803) - _e410), ((_e262 * _e4803) - _e411)), (_e782 * _e4812));
        let _e4823 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e260, _e261, _e262));
        let _e4829 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e418, _e782));
        let _e4834 = uniform_struct_0_1_.f3_;
        let _e4841 = (_e4817.x * ((mix(_e4795, _e1026, _e30.y) * _e4829.x) + _e4829.y));
        let _e4842 = (_e4817.y * ((mix(_e4795, _e1027, _e30.y) * _e4829.x) + _e4829.y));
        let _e4843 = (_e4817.z * ((mix(_e4795, _e1028, _e30.y) * _e4829.x) + _e4829.y));
        let _e4847 = max((1f - _e4829.y), 0f);
        let _e4860 = (_e50 * (_e4834 * (_e4841 + (((_e20.x * _e94) * _e4823.x) * _e4847))));
        let _e4861 = (_e50 * (_e4834 * (_e4842 + (((_e20.y * _e94) * _e4823.y) * _e4847))));
        let _e4862 = (_e50 * (_e4834 * (_e4843 + (((_e20.z * _e94) * _e4823.z) * _e4847))));
        let _e4863 = (_e4834 * _e4841);
        let _e4864 = (_e4834 * _e4842);
        let _e4865 = (_e4834 * _e4843);
        let _e4878 = !((bitcast<f32>(_e740) >= 0.5f));
        let _e4879 = select(_e4784, (((_e4691 + _e4731) + _e4784) + _e4860), _e4878);
        let _e4880 = select(_e4786, (((_e4693 + _e4732) + _e4786) + _e4861), _e4878);
        let _e4881 = select(_e4788, (((_e4695 + _e4733) + _e4788) + _e4862), _e4878);
        let _e4885 = ((_e4879 <= _e4879) && (0f <= 0f));
        if _e4885 {
            if (abs(_e4879) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e4879;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4895 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4899 = ((_e4880 <= _e4880) && (0f <= 0f));
        if _e4899 {
            if (abs(_e4880) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e4880;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4909 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4913 = ((_e4881 <= _e4881) && (0f <= 0f));
        if _e4913 {
            if (abs(_e4881) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e4881;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4923 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4885 {
            if !((abs(_e4879) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4944 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4899 {
            if !((abs(_e4880) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4956 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4913 {
            if !((abs(_e4881) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4968 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4970 = select(_e4968, _e4956, (_e4956 > _e4968));
        let _e4972 = select(_e4970, _e4944, (_e4944 > _e4970));
        let _e4983 = select(0f, 1f, (dot(vec3<f32>(_e4895, _e4909, _e4923), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5017 = (select(0f, 1f, (_e68 == 4u)) * _e782);
        let _e5024 = (select(0f, 1f, (_e68 == 6u)) * _e4709);
        let _e5031 = ((_e5024 + (_e138 + (_e5017 + ((_e117 * ((_e4703 + _e4731) + (_e4860 - _e4863))) + ((_e112 * _e4863) + ((_e107 * _e4697) + (_e102 * _e4895))))))) + (_e137 * mix(mix(_e4895, 1f, _e4983), 1f, _e4972)));
        let _e5032 = ((_e5024 + (_e138 + (_e5017 + ((_e117 * ((_e4705 + _e4732) + (_e4861 - _e4864))) + ((_e112 * _e4864) + ((_e107 * _e4699) + (_e102 * _e4909))))))) + (_e137 * mix(mix(_e4909, 0f, _e4983), 0f, _e4972)));
        let _e5033 = ((_e5024 + (_e138 + (_e5017 + ((_e117 * ((_e4707 + _e4733) + (_e4862 - _e4865))) + ((_e112 * _e4865) + ((_e107 * _e4701) + (_e102 * _e4923))))))) + (_e137 * mix(mix(_e4923, 0f, _e4983), 1f, _e4972)));
        let _e5041 = (((_e5031 * 0.2126f) + (_e5032 * 0.7152f)) + (_e5033 * 0.0722f));
        let _e5048 = (_e267 / (select(_e5041, 0f, (_e5041 < 0f)) + 1f));
        let _e5052 = (_e194 + (_e5031 * _e5048));
        out_u002e_3_ = _e5052;
        let _e5054 = (_e196 + (_e5032 * _e5048));
        out_u002e_6_ = _e5054;
        let _e5056 = (_e198 + (_e5033 * _e5048));
        out_u002e_9_ = _e5056;
        let _e5059 = (_e176 + (_e267 * _e783));
        out_u002e_226_ = _e5059;
        let _e5061 = (_e178 + _e5048);
        out_u002e_227_ = _e5061;
        let _e5067 = select(0f, 1f, (_e192 == 0u));
        let _e5068 = mix(_e200, _e5031, _e5067);
        out_u002e_0_ = _e5068;
        let _e5070 = mix(_e202, _e5032, _e5067);
        out_u002e_0_1 = _e5070;
        let _e5072 = mix(_e204, _e5033, _e5067);
        out_u002e_0_2 = _e5072;
        let _e5076 = (_e180 + (_e5067 * (_e783 - _e180)));
        out_u002e_0_3 = _e5076;
        let _e5079 = (_e192 + 1u);
        if (_e5079 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5059;
            weight_u002e_sroa_u002e_0_ = _e5061;
            single_alpha_u002e_sroa_u002e_0_ = _e5076;
            covered_count_u002e_sroa_u002e_0_ = _e309;
            have_ref_u002e_sroa_u002e_0_ = select(_e184, _e267, (_e267 > _e184));
            disagree_acc_u002e_sroa_u002e_0_ = _e299;
            ref_depth_u002e_sroa_u002e_0_ = (_e188 + (_e274 * _e273));
            ref_id_u002e_sroa_u002e_0_ = select(_e190, _e223, _e270);
            s_u002e_sroa_u002e_0_ = _e5079;
            acc_u002e_sroa_u002e_0_ = _e5052;
            acc_u002e_sroa_u002e_4_ = _e5054;
            acc_u002e_sroa_u002e_7_ = _e5056;
            single_u002e_sroa_u002e_0_ = _e5068;
            single_u002e_sroa_u002e_4_ = _e5070;
            single_u002e_sroa_u002e_7_ = _e5072;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e206, _e260, _e273);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e208, _e261, _e273);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e210, _e262, _e273);
            continue;
        }
    }
    let _e5101 = out_u002e_16_;
    let _e5103 = out_u002e_15_;
    let _e5105 = out_u002e_227_;
    let _e5107 = out_u002e_3_;
    let _e5109 = out_u002e_6_;
    let _e5111 = out_u002e_9_;
    let _e5113 = out_u002e_0_;
    let _e5115 = out_u002e_0_1;
    let _e5117 = out_u002e_0_2;
    let _e5119 = out_u002e_226_;
    let _e5121 = out_u002e_0_3;
    let _e5126 = select(0f, 1f, (_e5101 == 0f));
    let _e5139 = select(0f, 1f, select(false, (select(1f, _e5103, (_e5103 < 1f)) == 0f), (_e5101 == 4f)));
    let _e5143 = (1f - select(_e5126, _e5139, (_e5139 > _e5126)));
    let _e5147 = select(_e5105, 0.000001f, (_e5105 < 0.000001f));
    let _e5149 = (1f / _e5147);
    fragment_out = vec4<f32>(mix(_e5113, (_e5107 * _e5149), _e5143), mix(_e5115, (_e5109 * _e5149), _e5143), mix(_e5117, (_e5111 * _e5149), _e5143), (_e5121 + (((_e5119 / _e5147) - _e5121) * _e5143)));
    let _e5163 = fragment_out;
    return _e5163;
}
