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
    var out_u002e_188_: f32;
    var out_u002e_189_: f32;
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
            let _e1166 = (_e782 * _e782);
            let _e1168 = (1f - bitcast<f32>(_e510));
            let _e1173 = (2f / ((_e1168 * _e1168) + 1f));
            let _e1175 = select(_e782, _e1154, (_e782 < _e1154));
            let _e1179 = (_e409 - (_e260 * _e418));
            let _e1180 = (_e410 - (_e261 * _e418));
            let _e1181 = (_e411 - (_e262 * _e418));
            let _e1184 = max((_e1175 * _e1175), 0.000001f);
            let _e1185 = (_e1184 * _e1184);
            let _e1201 = bitcast<f32>(_e660);
            let _e1202 = (_e1023 * _e1023);
            let _e1205 = (_e1201 * _e1201);
            let _e1207 = (1f - bitcast<f32>(_e665));
            let _e1212 = (2f / ((_e1207 * _e1207) + 1f));
            let _e1216 = bitcast<f32>(_e630);
            let _e1220 = bitcast<f32>(_e635);
            let _e1221 = (_e1220 * _e1220);
            let _e1231 = bitcast<f32>(_e530);
            let _e1232 = bitcast<f32>(_e535);
            let _e1253 = select(0.999999f, (1f - _e414), _e416);
            let _e1264 = bitcast<f32>(_e590);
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
                let _e1303 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1305 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1307 = diff_acc_u002e_sroa_u002e_9_;
                let _e1309 = diff_acc_u002e_sroa_u002e_6_;
                let _e1311 = diff_acc_u002e_sroa_u002e_0_;
                let _e1313 = spec_acc_u002e_sroa_u002e_9_;
                let _e1315 = spec_acc_u002e_sroa_u002e_6_;
                let _e1317 = spec_acc_u002e_sroa_u002e_0_;
                let _e1319 = lo_u002e_sroa_u002e_9_;
                let _e1321 = lo_u002e_sroa_u002e_6_;
                let _e1323 = lo_u002e_sroa_u002e_0_;
                if (_e1305 < _e71) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1305;
                } else {
                    let _e1329 = storage_0_21_[(((_e1116 * _e65) - _e71) + _e1305)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1329;
                }
                let _e1332 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1334 = (_e1332 * 36u);
                let _e1337 = storage_0_20_[_e1334];
                let _e1338 = bitcast<f32>(_e1337);
                let _e1340 = (_e1334 + 8u);
                let _e1343 = storage_0_20_[_e1340];
                let _e1345 = (_e1334 + 9u);
                let _e1348 = storage_0_20_[_e1345];
                let _e1350 = (_e1334 + 10u);
                let _e1353 = storage_0_20_[_e1350];
                let _e1361 = length(vec3<f32>((bitcast<f32>(_e1343) - _e399), (bitcast<f32>(_e1348) - _e400), (bitcast<f32>(_e1353) - _e401)));
                let _e1363 = (_e1338 < 0.5f);
                let _e1366 = select(1f, 0f, _e1363);
                let _e1368 = (_e1334 + 16u);
                let _e1371 = storage_0_20_[_e1368];
                let _e1372 = bitcast<f32>(_e1371);
                let _e1384 = storage_0_20_[(_e1334 + 12u)];
                let _e1389 = storage_0_20_[(_e1334 + 13u)];
                let _e1394 = storage_0_20_[(_e1334 + 14u)];
                let _e1399 = storage_0_20_[(_e1334 + 15u)];
                let _e1400 = bitcast<f32>(_e1399);
                let _e1403 = storage_0_20_[_e1340];
                let _e1406 = storage_0_20_[_e1345];
                let _e1409 = storage_0_20_[_e1350];
                let _e1411 = (_e399 - bitcast<f32>(_e1403));
                let _e1413 = (_e400 - bitcast<f32>(_e1406));
                let _e1415 = (_e401 - bitcast<f32>(_e1409));
                let _e1419 = (1f / length(vec3<f32>(_e1411, _e1413, _e1415)));
                let _e1424 = (_e1334 + 4u);
                let _e1427 = storage_0_20_[_e1424];
                let _e1429 = (_e1334 + 5u);
                let _e1432 = storage_0_20_[_e1429];
                let _e1434 = (_e1334 + 6u);
                let _e1437 = storage_0_20_[_e1434];
                let _e1438 = bitcast<f32>(_e1427);
                let _e1439 = bitcast<f32>(_e1432);
                let _e1440 = bitcast<f32>(_e1437);
                let _e1444 = (1f / length(vec3<f32>(_e1438, _e1439, _e1440)));
                let _e1455 = storage_0_20_[(_e1334 + 18u)];
                let _e1461 = storage_0_20_[(_e1334 + 17u)];
                let _e1468 = select(1f, 0f, (_e1338 < 1.5f));
                let _e1470 = mix(1f, smoothstep(bitcast<f32>(_e1455), bitcast<f32>(_e1461), dot(vec3<f32>((_e1444 * _e1438), (_e1444 * _e1439), (_e1444 * _e1440)), vec3<f32>((_e1411 * _e1419), (_e1413 * _e1419), (_e1415 * _e1419)))), _e1468);
                let _e1471 = (_e1361 * _e1361);
                let _e1486 = (mix(1f, (1f - smoothstep((_e1372 * 0.99f), _e1372, _e1361)), _e1366) * mix(1f, (1f / select(_e1471, 0.000001f, (_e1471 < 0.000001f))), _e1366));
                let _e1490 = (_e1470 * ((bitcast<f32>(_e1384) * _e1400) * _e1486));
                let _e1491 = (_e1470 * ((bitcast<f32>(_e1389) * _e1400) * _e1486));
                let _e1492 = (_e1470 * ((bitcast<f32>(_e1394) * _e1400) * _e1486));
                let _e1496 = select((1f - _e1468), 0f, _e1363);
                if (((1f - _e1366) * select(1f, 0f, (_e1372 < 0.5f))) > 0.5f) {
                    let _e1511 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1516 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1521 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1524 = dot(vec3<f32>((_e399 - _e54), (_e400 - _e58), (_e401 - _e62)), vec3<f32>(_e1511, _e1516, _e1521));
                    let _e1529 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1534 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1539 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1544 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1548 = uniform_struct_0_1_.f6_.f3_;
                    let _e1552 = select(1f, 0f, (_e1524 < _e1534));
                    let _e1556 = select(1f, 0f, (_e1524 < _e1539));
                    let _e1560 = select(1f, 0f, (_e1524 < _e1544));
                    let _e1563 = u32(((_e1552 + _e1556) + _e1560));
                    let _e1566 = mix(mix(mix(_e1534, _e1539, _e1552), _e1544, _e1556), _e1548, _e1560);
                    let _e1576 = uniform_struct_0_1_.f6_.f0_[_e1563].f0_.x;
                    let _e1583 = uniform_struct_0_1_.f6_.f0_[_e1563].f1_.x;
                    let _e1590 = uniform_struct_0_1_.f6_.f0_[_e1563].f2_.x;
                    let _e1597 = uniform_struct_0_1_.f6_.f0_[_e1563].f3_.x;
                    let _e1610 = uniform_struct_0_1_.f6_.f0_[_e1563].f0_.y;
                    let _e1617 = uniform_struct_0_1_.f6_.f0_[_e1563].f1_.y;
                    let _e1624 = uniform_struct_0_1_.f6_.f0_[_e1563].f2_.y;
                    let _e1631 = uniform_struct_0_1_.f6_.f0_[_e1563].f3_.y;
                    let _e1644 = uniform_struct_0_1_.f6_.f0_[_e1563].f0_.z;
                    let _e1651 = uniform_struct_0_1_.f6_.f0_[_e1563].f1_.z;
                    let _e1658 = uniform_struct_0_1_.f6_.f0_[_e1563].f2_.z;
                    let _e1665 = uniform_struct_0_1_.f6_.f0_[_e1563].f3_.z;
                    let _e1678 = uniform_struct_0_1_.f6_.f0_[_e1563].f0_.w;
                    let _e1685 = uniform_struct_0_1_.f6_.f0_[_e1563].f1_.w;
                    let _e1692 = uniform_struct_0_1_.f6_.f0_[_e1563].f2_.w;
                    let _e1699 = uniform_struct_0_1_.f6_.f0_[_e1563].f3_.w;
                    let _e1705 = (_e1699 + (((_e399 * _e1678) + (_e400 * _e1685)) + (_e401 * _e1692)));
                    let _e1722 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1597 + (((_e399 * _e1576) + (_e400 * _e1583)) + (_e401 * _e1590))) / _e1705) * 0.5f) + 0.5f), (0.5f - (((_e1631 + (((_e399 * _e1610) + (_e400 * _e1617)) + (_e401 * _e1624))) / _e1705) * 0.5f))), _e1563, (((_e1665 + (((_e399 * _e1644) + (_e400 * _e1651)) + (_e401 * _e1658))) / _e1705) + -0.001f));
                    if (_e1563 < 3u) {
                        let _e1727 = ((_e1566 - mix(mix(mix(_e1529, _e1534, _e1552), _e1539, _e1556), _e1544, _e1560)) * 0.08f);
                        let _e1733 = ((_e1566 - _e1524) / select(_e1727, 0.000001f, (_e1727 < 0.000001f)));
                        let _e1737 = select(_e1733, 0f, (_e1733 < 0f));
                        let _e1743 = (_e1563 + 1u);
                        let _e1750 = uniform_struct_0_1_.f6_.f0_[_e1743].f0_.x;
                        let _e1757 = uniform_struct_0_1_.f6_.f0_[_e1743].f1_.x;
                        let _e1764 = uniform_struct_0_1_.f6_.f0_[_e1743].f2_.x;
                        let _e1771 = uniform_struct_0_1_.f6_.f0_[_e1743].f3_.x;
                        let _e1784 = uniform_struct_0_1_.f6_.f0_[_e1743].f0_.y;
                        let _e1791 = uniform_struct_0_1_.f6_.f0_[_e1743].f1_.y;
                        let _e1798 = uniform_struct_0_1_.f6_.f0_[_e1743].f2_.y;
                        let _e1805 = uniform_struct_0_1_.f6_.f0_[_e1743].f3_.y;
                        let _e1818 = uniform_struct_0_1_.f6_.f0_[_e1743].f0_.z;
                        let _e1825 = uniform_struct_0_1_.f6_.f0_[_e1743].f1_.z;
                        let _e1832 = uniform_struct_0_1_.f6_.f0_[_e1743].f2_.z;
                        let _e1839 = uniform_struct_0_1_.f6_.f0_[_e1743].f3_.z;
                        let _e1852 = uniform_struct_0_1_.f6_.f0_[_e1743].f0_.w;
                        let _e1859 = uniform_struct_0_1_.f6_.f0_[_e1743].f1_.w;
                        let _e1866 = uniform_struct_0_1_.f6_.f0_[_e1743].f2_.w;
                        let _e1873 = uniform_struct_0_1_.f6_.f0_[_e1743].f3_.w;
                        let _e1879 = (_e1873 + (((_e399 * _e1852) + (_e400 * _e1859)) + (_e401 * _e1866)));
                        let _e1896 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1771 + (((_e399 * _e1750) + (_e400 * _e1757)) + (_e401 * _e1764))) / _e1879) * 0.5f) + 0.5f), (0.5f - (((_e1805 + (((_e399 * _e1784) + (_e400 * _e1791)) + (_e401 * _e1798))) / _e1879) * 0.5f))), _e1743, (((_e1839 + (((_e399 * _e1818) + (_e400 * _e1825)) + (_e401 * _e1832))) / _e1879) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1896, _e1722, select(_e1737, 1f, (_e1737 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1722;
                    }
                    let _e1901 = vis_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1490 * _e1901);
                    radiance_u002e_sroa_u002e_12_u002e_0_ = (_e1491 * _e1901);
                    radiance_u002e_sroa_u002e_20_u002e_0_ = (_e1492 * _e1901);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_0_ = _e1490;
                    radiance_u002e_sroa_u002e_12_u002e_0_ = _e1491;
                    radiance_u002e_sroa_u002e_20_u002e_0_ = _e1492;
                }
                let _e1912 = radiance_u002e_sroa_u002e_0_u002e_0_;
                let _e1914 = radiance_u002e_sroa_u002e_12_u002e_0_;
                let _e1916 = radiance_u002e_sroa_u002e_20_u002e_0_;
                let _e1918 = (_e1334 + 19u);
                let _e1921 = storage_0_20_[_e1918];
                if !((bitcast<f32>(_e1921) >= 0f)) {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1912;
                    radiance_u002e_sroa_u002e_12_u002e_2_ = _e1914;
                    radiance_u002e_sroa_u002e_20_u002e_2_ = _e1916;
                } else {
                    if !((_e1496 <= 0.5f)) {
                        radiance_u002e_sroa_u002e_0_u002e_1_ = _e1912;
                        radiance_u002e_sroa_u002e_12_u002e_1_ = _e1914;
                        radiance_u002e_sroa_u002e_20_u002e_1_ = _e1916;
                    } else {
                        let _e1939 = storage_0_20_[(_e1334 + 20u)];
                        let _e1945 = storage_0_20_[(_e1334 + 24u)];
                        let _e1951 = storage_0_20_[(_e1334 + 28u)];
                        let _e1957 = storage_0_20_[(_e1334 + 32u)];
                        let _e1969 = storage_0_20_[(_e1334 + 21u)];
                        let _e1975 = storage_0_20_[(_e1334 + 25u)];
                        let _e1981 = storage_0_20_[(_e1334 + 29u)];
                        let _e1987 = storage_0_20_[(_e1334 + 33u)];
                        let _e1999 = storage_0_20_[(_e1334 + 22u)];
                        let _e2005 = storage_0_20_[(_e1334 + 26u)];
                        let _e2011 = storage_0_20_[(_e1334 + 30u)];
                        let _e2017 = storage_0_20_[(_e1334 + 34u)];
                        let _e2029 = storage_0_20_[(_e1334 + 23u)];
                        let _e2035 = storage_0_20_[(_e1334 + 27u)];
                        let _e2041 = storage_0_20_[(_e1334 + 31u)];
                        let _e2047 = storage_0_20_[(_e1334 + 35u)];
                        let _e2054 = ((((_e399 * bitcast<f32>(_e2029)) + (_e400 * bitcast<f32>(_e2035))) + (_e401 * bitcast<f32>(_e2041))) + bitcast<f32>(_e2047));
                        let _e2059 = (((((((_e399 * bitcast<f32>(_e1939)) + (_e400 * bitcast<f32>(_e1945))) + (_e401 * bitcast<f32>(_e1951))) + bitcast<f32>(_e1957)) / _e2054) * 0.5f) + 0.5f);
                        let _e2064 = (0.5f - ((((((_e399 * bitcast<f32>(_e1969)) + (_e400 * bitcast<f32>(_e1975))) + (_e401 * bitcast<f32>(_e1981))) + bitcast<f32>(_e1987)) / _e2054) * 0.5f));
                        let _e2069 = storage_0_20_[(_e1334 | 3u)];
                        let _e2070 = bitcast<f32>(_e2069);
                        let _e2073 = storage_0_20_[_e1918];
                        if (_e2070 > 0f) {
                            let _e2082 = storage_0_20_[(_e1334 | 1u)];
                            let _e2088 = storage_0_20_[(_e1334 | 2u)];
                            let _e2092 = storage_0_20_[_e1918];
                            let _e2097 = (((bitcast<f32>(_e2092) - _e2070) * 0.25f) / _e2070);
                            let _e2099 = (1f - _e2097);
                            let _e2101 = select(_e2059, _e2097, (_e2059 < _e2097));
                            let _e2105 = select(_e2064, _e2097, (_e2064 < _e2097));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2105, _e2099, (_e2105 > _e2099)) * _e2070) + bitcast<f32>(_e2088));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2101, _e2099, (_e2101 > _e2099)) * _e2070) + bitcast<f32>(_e2082));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2073));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2064;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2059;
                        }
                        let _e2120 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2122 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2124 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2131 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2124, _e2122), _e2120, ((((((_e399 * bitcast<f32>(_e1999)) + (_e400 * bitcast<f32>(_e2005))) + (_e401 * bitcast<f32>(_e2011))) + bitcast<f32>(_e2017)) / _e2054) + -0.001f));
                        radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1912 * _e2131);
                        radiance_u002e_sroa_u002e_12_u002e_1_ = (_e1914 * _e2131);
                        radiance_u002e_sroa_u002e_20_u002e_1_ = (_e1916 * _e2131);
                    }
                    let _e2139 = radiance_u002e_sroa_u002e_0_u002e_1_;
                    let _e2141 = radiance_u002e_sroa_u002e_12_u002e_1_;
                    let _e2143 = radiance_u002e_sroa_u002e_20_u002e_1_;
                    if (_e1496 > 0.5f) {
                        let _e2148 = storage_0_20_[_e1340];
                        let _e2151 = storage_0_20_[_e1345];
                        let _e2154 = storage_0_20_[_e1350];
                        let _e2156 = (_e399 - bitcast<f32>(_e2148));
                        let _e2158 = (_e400 - bitcast<f32>(_e2151));
                        let _e2160 = (_e401 - bitcast<f32>(_e2154));
                        let _e2161 = abs(_e2156);
                        let _e2162 = abs(_e2158);
                        let _e2164 = select(_e2161, _e2162, (_e2162 > _e2161));
                        let _e2165 = abs(_e2160);
                        let _e2170 = storage_0_20_[_e1368];
                        let _e2176 = select(bitcast<f32>(_e2170), 1f, (bitcast<f32>(_e2170) < 1f));
                        let _e2178 = (_e2176 + -0.1f);
                        let _e2186 = (((_e2176 / _e2178) - ((_e2176 * 0.1f) / (select(_e2164, _e2165, (_e2165 > _e2164)) * _e2178))) + -0.001f);
                        let _e2191 = storage_0_20_[(_e1334 | 3u)];
                        let _e2192 = bitcast<f32>(_e2191);
                        if (_e2192 > 0f) {
                            let _e2195 = abs(_e2156);
                            let _e2196 = abs(_e2158);
                            let _e2197 = abs(_e2160);
                            let _e2199 = select(_e2196, _e2197, (_e2197 > _e2196));
                            let _e2201 = select(_e2195, _e2199, (_e2199 > _e2195));
                            let _e2202 = -(_e2160);
                            let _e2203 = -(_e2158);
                            if ((_e2195 >= _e2196) & (_e2195 >= _e2197)) {
                                if (_e2156 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2203;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2160;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2203;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2202;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2196 >= _e2197)) {
                                    if (_e2160 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2203;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2156);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2203;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2156;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2158 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2202;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2156;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2160;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2156;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2241 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2243 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2245 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2250 = (((_e2243 / _e2201) * 0.5f) + 0.5f);
                            let _e2255 = (((_e2241 / _e2201) * 0.5f) + 0.5f);
                            let _e2260 = storage_0_20_[(_e1334 | 1u)];
                            let _e2266 = storage_0_20_[(_e1334 | 2u)];
                            let _e2270 = storage_0_20_[_e1918];
                            let _e2271 = bitcast<f32>(_e2270);
                            let _e2275 = (((_e2271 - _e2192) * 0.25f) / _e2192);
                            let _e2277 = (1f - _e2275);
                            let _e2279 = select(_e2250, _e2275, (_e2250 < _e2275));
                            let _e2283 = select(_e2255, _e2275, (_e2255 < _e2275));
                            let _e2296 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2245 * _e2271) + bitcast<f32>(_e2260)) + (select(_e2279, _e2277, (_e2279 > _e2277)) * _e2192)), ((select(_e2283, _e2277, (_e2283 > _e2277)) * _e2192) + bitcast<f32>(_e2266))), 0u, _e2186);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2296;
                        } else {
                            let _e2300 = storage_0_20_[_e1918];
                            let _e2306 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2156, _e2158, _e2160), u32(bitcast<f32>(_e2300)), _e2186);
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e2306;
                        }
                        let _e2309 = _0_u002e_sroa_u002e_0_u002e_0_;
                        radiance_u002e_sroa_u002e_0_u002e_2_ = (_e2139 * _e2309);
                        radiance_u002e_sroa_u002e_12_u002e_2_ = (_e2141 * _e2309);
                        radiance_u002e_sroa_u002e_20_u002e_2_ = (_e2143 * _e2309);
                    } else {
                        radiance_u002e_sroa_u002e_0_u002e_2_ = _e2139;
                        radiance_u002e_sroa_u002e_12_u002e_2_ = _e2141;
                        radiance_u002e_sroa_u002e_20_u002e_2_ = _e2143;
                    }
                }
                let _e2320 = radiance_u002e_sroa_u002e_0_u002e_2_;
                let _e2322 = radiance_u002e_sroa_u002e_12_u002e_2_;
                let _e2324 = radiance_u002e_sroa_u002e_20_u002e_2_;
                if (_e68 == 6u) {
                    let _e2327 = storage_0_20_[_e1334];
                    let _e2328 = bitcast<f32>(_e2327);
                    let _e2331 = storage_0_20_[_e1368];
                    let _e2335 = storage_0_20_[_e1918];
                    let _e2340 = select(1f, 0f, (_e2328 < 0.5f));
                    if (((1f - _e2340) * select(1f, 0f, (bitcast<f32>(_e2331) < 0.5f))) > 0.5f) {
                        let _e2357 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2362 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2367 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2370 = dot(vec3<f32>((_e399 - _e54), (_e400 - _e58), (_e401 - _e62)), vec3<f32>(_e2357, _e2362, _e2367));
                        let _e2375 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2380 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2385 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2390 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2394 = uniform_struct_0_1_.f6_.f3_;
                        let _e2398 = select(1f, 0f, (_e2370 < _e2380));
                        let _e2402 = select(1f, 0f, (_e2370 < _e2385));
                        let _e2406 = select(1f, 0f, (_e2370 < _e2390));
                        let _e2409 = u32(((_e2398 + _e2402) + _e2406));
                        let _e2412 = mix(mix(mix(_e2380, _e2385, _e2398), _e2390, _e2402), _e2394, _e2406);
                        let _e2422 = uniform_struct_0_1_.f6_.f0_[_e2409].f0_.x;
                        let _e2429 = uniform_struct_0_1_.f6_.f0_[_e2409].f1_.x;
                        let _e2436 = uniform_struct_0_1_.f6_.f0_[_e2409].f2_.x;
                        let _e2443 = uniform_struct_0_1_.f6_.f0_[_e2409].f3_.x;
                        let _e2456 = uniform_struct_0_1_.f6_.f0_[_e2409].f0_.y;
                        let _e2463 = uniform_struct_0_1_.f6_.f0_[_e2409].f1_.y;
                        let _e2470 = uniform_struct_0_1_.f6_.f0_[_e2409].f2_.y;
                        let _e2477 = uniform_struct_0_1_.f6_.f0_[_e2409].f3_.y;
                        let _e2490 = uniform_struct_0_1_.f6_.f0_[_e2409].f0_.z;
                        let _e2497 = uniform_struct_0_1_.f6_.f0_[_e2409].f1_.z;
                        let _e2504 = uniform_struct_0_1_.f6_.f0_[_e2409].f2_.z;
                        let _e2511 = uniform_struct_0_1_.f6_.f0_[_e2409].f3_.z;
                        let _e2524 = uniform_struct_0_1_.f6_.f0_[_e2409].f0_.w;
                        let _e2531 = uniform_struct_0_1_.f6_.f0_[_e2409].f1_.w;
                        let _e2538 = uniform_struct_0_1_.f6_.f0_[_e2409].f2_.w;
                        let _e2545 = uniform_struct_0_1_.f6_.f0_[_e2409].f3_.w;
                        let _e2551 = (_e2545 + (((_e399 * _e2524) + (_e400 * _e2531)) + (_e401 * _e2538)));
                        let _e2568 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2443 + (((_e399 * _e2422) + (_e400 * _e2429)) + (_e401 * _e2436))) / _e2551) * 0.5f) + 0.5f), (0.5f - (((_e2477 + (((_e399 * _e2456) + (_e400 * _e2463)) + (_e401 * _e2470))) / _e2551) * 0.5f))), _e2409, (((_e2511 + (((_e399 * _e2490) + (_e400 * _e2497)) + (_e401 * _e2504))) / _e2551) + -0.001f));
                        if (_e2409 < 3u) {
                            let _e2573 = ((_e2412 - mix(mix(mix(_e2375, _e2380, _e2398), _e2385, _e2402), _e2390, _e2406)) * 0.08f);
                            let _e2579 = ((_e2412 - _e2370) / select(_e2573, 0.000001f, (_e2573 < 0.000001f)));
                            let _e2583 = select(_e2579, 0f, (_e2579 < 0f));
                            let _e2589 = (_e2409 + 1u);
                            let _e2596 = uniform_struct_0_1_.f6_.f0_[_e2589].f0_.x;
                            let _e2603 = uniform_struct_0_1_.f6_.f0_[_e2589].f1_.x;
                            let _e2610 = uniform_struct_0_1_.f6_.f0_[_e2589].f2_.x;
                            let _e2617 = uniform_struct_0_1_.f6_.f0_[_e2589].f3_.x;
                            let _e2630 = uniform_struct_0_1_.f6_.f0_[_e2589].f0_.y;
                            let _e2637 = uniform_struct_0_1_.f6_.f0_[_e2589].f1_.y;
                            let _e2644 = uniform_struct_0_1_.f6_.f0_[_e2589].f2_.y;
                            let _e2651 = uniform_struct_0_1_.f6_.f0_[_e2589].f3_.y;
                            let _e2664 = uniform_struct_0_1_.f6_.f0_[_e2589].f0_.z;
                            let _e2671 = uniform_struct_0_1_.f6_.f0_[_e2589].f1_.z;
                            let _e2678 = uniform_struct_0_1_.f6_.f0_[_e2589].f2_.z;
                            let _e2685 = uniform_struct_0_1_.f6_.f0_[_e2589].f3_.z;
                            let _e2698 = uniform_struct_0_1_.f6_.f0_[_e2589].f0_.w;
                            let _e2705 = uniform_struct_0_1_.f6_.f0_[_e2589].f1_.w;
                            let _e2712 = uniform_struct_0_1_.f6_.f0_[_e2589].f2_.w;
                            let _e2719 = uniform_struct_0_1_.f6_.f0_[_e2589].f3_.w;
                            let _e2725 = (_e2719 + (((_e399 * _e2698) + (_e400 * _e2705)) + (_e401 * _e2712)));
                            let _e2742 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2617 + (((_e399 * _e2596) + (_e400 * _e2603)) + (_e401 * _e2610))) / _e2725) * 0.5f) + 0.5f), (0.5f - (((_e2651 + (((_e399 * _e2630) + (_e400 * _e2637)) + (_e401 * _e2644))) / _e2725) * 0.5f))), _e2589, (((_e2685 + (((_e399 * _e2664) + (_e400 * _e2671)) + (_e401 * _e2678))) / _e2725) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = mix(_e2742, _e2568, select(_e2583, 1f, (_e2583 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = _e2568;
                        }
                    } else {
                        if (bitcast<f32>(_e2335) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                        } else {
                            if ((_e2328 < 1.5f) & (_e2340 > 0.5f)) {
                                let _e2756 = storage_0_20_[_e1340];
                                let _e2759 = storage_0_20_[_e1345];
                                let _e2762 = storage_0_20_[_e1350];
                                let _e2764 = (_e399 - bitcast<f32>(_e2756));
                                let _e2766 = (_e400 - bitcast<f32>(_e2759));
                                let _e2768 = (_e401 - bitcast<f32>(_e2762));
                                let _e2769 = abs(_e2764);
                                let _e2770 = abs(_e2766);
                                let _e2772 = select(_e2769, _e2770, (_e2770 > _e2769));
                                let _e2773 = abs(_e2768);
                                let _e2778 = storage_0_20_[_e1368];
                                let _e2784 = select(bitcast<f32>(_e2778), 1f, (bitcast<f32>(_e2778) < 1f));
                                let _e2786 = (_e2784 + -0.1f);
                                let _e2794 = (((_e2784 / _e2786) - ((_e2784 * 0.1f) / (select(_e2772, _e2773, (_e2773 > _e2772)) * _e2786))) + -0.001f);
                                let _e2799 = storage_0_20_[(_e1334 | 3u)];
                                let _e2800 = bitcast<f32>(_e2799);
                                if (_e2800 > 0f) {
                                    let _e2803 = abs(_e2764);
                                    let _e2804 = abs(_e2766);
                                    let _e2805 = abs(_e2768);
                                    let _e2807 = select(_e2804, _e2805, (_e2805 > _e2804));
                                    let _e2809 = select(_e2803, _e2807, (_e2807 > _e2803));
                                    let _e2810 = -(_e2768);
                                    let _e2811 = -(_e2766);
                                    if ((_e2803 >= _e2804) & (_e2803 >= _e2805)) {
                                        if (_e2764 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2811;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2768;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2811;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2810;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e2804 >= _e2805)) {
                                            if (_e2768 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2811;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2764);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2811;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2764;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e2766 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2810;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2764;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e2768;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e2764;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e2849 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2851 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2853 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e2858 = (((_e2851 / _e2809) * 0.5f) + 0.5f);
                                    let _e2863 = (((_e2849 / _e2809) * 0.5f) + 0.5f);
                                    let _e2868 = storage_0_20_[(_e1334 | 1u)];
                                    let _e2874 = storage_0_20_[(_e1334 | 2u)];
                                    let _e2878 = storage_0_20_[_e1918];
                                    let _e2879 = bitcast<f32>(_e2878);
                                    let _e2883 = (((_e2879 - _e2800) * 0.25f) / _e2800);
                                    let _e2885 = (1f - _e2883);
                                    let _e2887 = select(_e2858, _e2883, (_e2858 < _e2883));
                                    let _e2891 = select(_e2863, _e2883, (_e2863 < _e2883));
                                    let _e2904 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2853 * _e2879) + bitcast<f32>(_e2868)) + (select(_e2887, _e2885, (_e2887 > _e2885)) * _e2800)), ((select(_e2891, _e2885, (_e2891 > _e2885)) * _e2800) + bitcast<f32>(_e2874))), 0u, _e2794);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2904;
                                } else {
                                    let _e2908 = storage_0_20_[_e1918];
                                    let _e2914 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2764, _e2766, _e2768), u32(bitcast<f32>(_e2908)), _e2794);
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2914;
                                }
                            } else {
                                let _e2920 = storage_0_20_[(_e1334 + 20u)];
                                let _e2926 = storage_0_20_[(_e1334 + 24u)];
                                let _e2932 = storage_0_20_[(_e1334 + 28u)];
                                let _e2938 = storage_0_20_[(_e1334 + 32u)];
                                let _e2950 = storage_0_20_[(_e1334 + 21u)];
                                let _e2956 = storage_0_20_[(_e1334 + 25u)];
                                let _e2962 = storage_0_20_[(_e1334 + 29u)];
                                let _e2968 = storage_0_20_[(_e1334 + 33u)];
                                let _e2980 = storage_0_20_[(_e1334 + 22u)];
                                let _e2986 = storage_0_20_[(_e1334 + 26u)];
                                let _e2992 = storage_0_20_[(_e1334 + 30u)];
                                let _e2998 = storage_0_20_[(_e1334 + 34u)];
                                let _e3010 = storage_0_20_[(_e1334 + 23u)];
                                let _e3016 = storage_0_20_[(_e1334 + 27u)];
                                let _e3022 = storage_0_20_[(_e1334 + 31u)];
                                let _e3028 = storage_0_20_[(_e1334 + 35u)];
                                let _e3035 = ((((_e399 * bitcast<f32>(_e3010)) + (_e400 * bitcast<f32>(_e3016))) + (_e401 * bitcast<f32>(_e3022))) + bitcast<f32>(_e3028));
                                let _e3040 = (((((((_e399 * bitcast<f32>(_e2920)) + (_e400 * bitcast<f32>(_e2926))) + (_e401 * bitcast<f32>(_e2932))) + bitcast<f32>(_e2938)) / _e3035) * 0.5f) + 0.5f);
                                let _e3045 = (0.5f - ((((((_e399 * bitcast<f32>(_e2950)) + (_e400 * bitcast<f32>(_e2956))) + (_e401 * bitcast<f32>(_e2962))) + bitcast<f32>(_e2968)) / _e3035) * 0.5f));
                                let _e3050 = storage_0_20_[(_e1334 | 3u)];
                                let _e3051 = bitcast<f32>(_e3050);
                                let _e3054 = storage_0_20_[_e1918];
                                if (_e3051 > 0f) {
                                    let _e3063 = storage_0_20_[(_e1334 | 1u)];
                                    let _e3069 = storage_0_20_[(_e1334 | 2u)];
                                    let _e3073 = storage_0_20_[_e1918];
                                    let _e3078 = (((bitcast<f32>(_e3073) - _e3051) * 0.25f) / _e3051);
                                    let _e3080 = (1f - _e3078);
                                    let _e3082 = select(_e3040, _e3078, (_e3040 < _e3078));
                                    let _e3086 = select(_e3045, _e3078, (_e3045 < _e3078));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3086, _e3080, (_e3086 > _e3080)) * _e3051) + bitcast<f32>(_e3069));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3082, _e3080, (_e3082 > _e3080)) * _e3051) + bitcast<f32>(_e3063));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3054));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3045;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3040;
                                }
                                let _e3101 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3103 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3105 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3112 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3105, _e3103), _e3101, ((((((_e399 * bitcast<f32>(_e2980)) + (_e400 * bitcast<f32>(_e2986))) + (_e401 * bitcast<f32>(_e2992))) + bitcast<f32>(_e2998)) / _e3035) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_1 = _e3112;
                            }
                        }
                    }
                    let _e3115 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3115, _e1303, (_e1303 < _e3115));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1303;
                }
                let _e3121 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3121;
                let _e3125 = storage_0_20_[_e1340];
                let _e3128 = storage_0_20_[_e1345];
                let _e3131 = storage_0_20_[_e1350];
                let _e3133 = (bitcast<f32>(_e3125) - _e399);
                let _e3135 = (bitcast<f32>(_e3128) - _e400);
                let _e3137 = (bitcast<f32>(_e3131) - _e401);
                let _e3140 = storage_0_20_[_e1334];
                let _e3146 = select(1f, 0f, (bitcast<f32>(_e3140) < 0.5f));
                let _e3149 = storage_0_20_[_e1424];
                let _e3152 = storage_0_20_[_e1429];
                let _e3155 = storage_0_20_[_e1434];
                let _e3156 = bitcast<f32>(_e3149);
                let _e3157 = bitcast<f32>(_e3152);
                let _e3158 = bitcast<f32>(_e3155);
                let _e3162 = (1f / length(vec3<f32>(_e3156, _e3157, _e3158)));
                let _e3169 = (1f / length(vec3<f32>(_e3133, _e3135, _e3137)));
                let _e3173 = mix((_e3162 * _e3156), (_e3133 * _e3169), _e3146);
                let _e3174 = mix((_e3162 * _e3157), (_e3135 * _e3169), _e3146);
                let _e3175 = mix((_e3162 * _e3158), (_e3137 * _e3169), _e3146);
                let _e3179 = (1f / length(vec3<f32>(_e3173, _e3174, _e3175)));
                let _e3180 = (_e3173 * _e3179);
                let _e3181 = (_e3174 * _e3179);
                let _e3182 = (_e3175 * _e3179);
                let _e3187 = ((_e409 + _e3180) + 0f);
                let _e3189 = ((_e410 + _e3181) + 0f);
                let _e3191 = ((_e411 + _e3182) + 0.000001f);
                let _e3195 = (1f / length(vec3<f32>(_e3187, _e3189, _e3191)));
                let _e3196 = (_e3195 * _e3187);
                let _e3197 = (_e3195 * _e3189);
                let _e3198 = (_e3195 * _e3191);
                let _e3201 = dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e3180, _e3181, _e3182));
                let _e3205 = select(_e3201, 0.000001f, (_e3201 < 0.000001f));
                if (_e3205 > 0.000001f) {
                    let _e3210 = dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e3196, _e3197, _e3198));
                    let _e3214 = select(_e3210, 0.000001f, (_e3210 < 0.000001f));
                    let _e3217 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e3196, _e3197, _e3198));
                    let _e3221 = select(_e3217, 0.000001f, (_e3217 < 0.000001f));
                    let _e3222 = mix(_e1162, _e1026, _e30.y);
                    let _e3223 = mix(_e1162, _e1027, _e30.y);
                    let _e3224 = mix(_e1162, _e1028, _e30.y);
                    let _e3228 = pow(abs(0.85714287f), 5f);
                    let _e3232 = select(_e3228, -(_e3228), (0.85714287f < 0f));
                    let _e3234 = (1f - _e3222);
                    let _e3236 = (_e3222 + (_e3234 * _e3232));
                    let _e3238 = (1f - _e3223);
                    let _e3240 = (_e3223 + (_e3238 * _e3232));
                    let _e3242 = (1f - _e3224);
                    let _e3244 = (_e3224 + (_e3242 * _e3232));
                    let _e3249 = (1f - _e3221);
                    let _e3260 = ((_e3221 * pow(abs(_e3249), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3263 = pow(abs(_e3249), 5f);
                    let _e3267 = select(_e3263, -(_e3263), (_e3249 < 0f));
                    let _e3289 = mix(_e1162, _e1026, _e30.y);
                    let _e3290 = mix(_e1162, _e1027, _e30.y);
                    let _e3291 = mix(_e1162, _e1028, _e30.y);
                    let _e3295 = pow(abs(0.85714287f), 5f);
                    let _e3299 = select(_e3295, -(_e3295), (0.85714287f < 0f));
                    let _e3301 = (1f - _e3289);
                    let _e3303 = (_e3289 + (_e3301 * _e3299));
                    let _e3305 = (1f - _e3290);
                    let _e3307 = (_e3290 + (_e3305 * _e3299));
                    let _e3309 = (1f - _e3291);
                    let _e3311 = (_e3291 + (_e3309 * _e3299));
                    let _e3325 = ((_e3221 * pow(abs(_e3249), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3328 = pow(abs(_e3249), 5f);
                    let _e3332 = select(_e3328, -(_e3328), (_e3249 < 0f));
                    let _e3355 = (_e1166 * sqrt(_e1173));
                    let _e3358 = (_e1168 * (_e1166 * sqrt(_e1173)));
                    let _e3361 = dot(vec3<f32>(_e3196, _e3197, _e3198), vec3<f32>(_e815, _e816, _e817));
                    let _e3364 = dot(vec3<f32>(_e3196, _e3197, _e3198), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e3366 = (_e3355 * _e3355);
                    let _e3369 = (_e3358 * _e3358);
                    let _e3372 = (_e3214 * _e3214);
                    let _e3373 = (_e3372 + (((_e3361 * _e3361) / _e3366) + ((_e3364 * _e3364) / _e3369)));
                    let _e3380 = (1f / (_e3373 * (((_e3355 * 3.1415927f) * _e3358) * _e3373)));
                    let _e3383 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                    let _e3386 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e3389 = dot(vec3<f32>(_e3180, _e3181, _e3182), vec3<f32>(_e815, _e816, _e817));
                    let _e3392 = dot(vec3<f32>(_e3180, _e3181, _e3182), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                    let _e3398 = (_e3205 * _e3205);
                    let _e3418 = (0.5f / max(((_e418 * sqrt(max((_e3398 + ((_e3366 * (_e3389 * _e3389)) + (_e3369 * (_e3392 * _e3392)))), 0.000001f))) + (_e3205 * sqrt(max((_e946 + ((_e3366 * (_e3383 * _e3383)) + (_e3369 * (_e3386 * _e3386)))), 0.000001f)))), 0.000001f));
                    let _e3437 = (1f / length(vec3<f32>(_e1179, _e1180, _e1181)));
                    let _e3444 = (_e3180 - (_e260 * _e3205));
                    let _e3445 = (_e3181 - (_e261 * _e3205));
                    let _e3446 = (_e3182 - (_e262 * _e3205));
                    let _e3450 = (1f / length(vec3<f32>(_e3444, _e3445, _e3446)));
                    let _e3456 = dot(vec3<f32>((_e1179 * _e3437), (_e1180 * _e3437), (_e1181 * _e3437)), vec3<f32>((_e3444 * _e3450), (_e3445 * _e3450), (_e3446 * _e3450)));
                    let _e3461 = acos(max(_e418, 0f));
                    let _e3464 = acos(max(_e3205, 0f));
                    let _e3488 = (max((1f - dot(vec3<f32>((max(((_e3222 + (_e3234 * _e3267)) - ((_e3236 - (_e3236 * _e1163)) * _e3260)), 0f) * _e1017), (max(((_e3223 + (_e3238 * _e3267)) - ((_e3240 - (_e3240 * _e1164)) * _e3260)), 0f) * _e1017), (max(((_e3224 + (_e3242 * _e3267)) - ((_e3244 - (_e3244 * _e1165)) * _e3260)), 0f) * _e1017)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e1185 * 0.5f) / (_e1185 + 0.57f))) + (tan(min(_e3461, _e3464)) * ((((_e1185 * 0.45f) / (_e1185 + 0.09f)) * select(0f, _e3456, (_e3456 > 0f))) * sin(max(_e3461, _e3464))))) * 0.31830987f));
                    let _e3501 = (_e1109 * ((_e1003 * ((((max(((_e3289 + (_e3301 * _e3332)) - ((_e3303 - (_e3303 * _e1163)) * _e3325)), 0f) * _e1017) * _e3380) * _e3418) * _e1016)) + (_e1003 * (((_e20.x * _e87) * _e3488) * _e1016))));
                    let _e3502 = (_e1111 * ((_e1008 * ((((max(((_e3290 + (_e3305 * _e3332)) - ((_e3307 - (_e3307 * _e1164)) * _e3325)), 0f) * _e1017) * _e3380) * _e3418) * _e1016)) + (_e1008 * (((_e20.y * _e87) * _e3488) * _e1016))));
                    let _e3503 = (_e1113 * ((_e1013 * ((((max(((_e3291 + (_e3309 * _e3332)) - ((_e3311 - (_e3311 * _e1165)) * _e3325)), 0f) * _e1017) * _e3380) * _e3418) * _e1016)) + (_e1013 * (((_e20.z * _e87) * _e3488) * _e1016))));
                    if (_e68 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1317;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1315;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1313;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1311;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1309;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1307;
                    } else {
                        let _e3510 = mix(_e1162, _e1026, _e30.y);
                        let _e3511 = mix(_e1162, _e1027, _e30.y);
                        let _e3512 = mix(_e1162, _e1028, _e30.y);
                        let _e3516 = pow(abs(0.85714287f), 5f);
                        let _e3520 = select(_e3516, -(_e3516), (0.85714287f < 0f));
                        let _e3522 = (1f - _e3510);
                        let _e3524 = (_e3510 + (_e3522 * _e3520));
                        let _e3526 = (1f - _e3511);
                        let _e3528 = (_e3511 + (_e3526 * _e3520));
                        let _e3530 = (1f - _e3512);
                        let _e3532 = (_e3512 + (_e3530 * _e3520));
                        let _e3546 = ((_e3221 * pow(abs(_e3249), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e3549 = pow(abs(_e3249), 5f);
                        let _e3553 = select(_e3549, -(_e3549), (_e3249 < 0f));
                        let _e3576 = (_e1166 * sqrt(_e1173));
                        let _e3579 = (_e1168 * (_e1166 * sqrt(_e1173)));
                        let _e3582 = dot(vec3<f32>(_e3196, _e3197, _e3198), vec3<f32>(_e815, _e816, _e817));
                        let _e3585 = dot(vec3<f32>(_e3196, _e3197, _e3198), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e3587 = (_e3576 * _e3576);
                        let _e3590 = (_e3579 * _e3579);
                        let _e3593 = (_e3372 + (((_e3582 * _e3582) / _e3587) + ((_e3585 * _e3585) / _e3590)));
                        let _e3600 = (1f / (_e3593 * (((_e3576 * 3.1415927f) * _e3579) * _e3593)));
                        let _e3603 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                        let _e3606 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e3609 = dot(vec3<f32>(_e3180, _e3181, _e3182), vec3<f32>(_e815, _e816, _e817));
                        let _e3612 = dot(vec3<f32>(_e3180, _e3181, _e3182), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e3637 = (0.5f / max(((_e418 * sqrt(max((_e3398 + ((_e3587 * (_e3609 * _e3609)) + (_e3590 * (_e3612 * _e3612)))), 0.000001f))) + (_e3205 * sqrt(max((_e946 + ((_e3587 * (_e3603 * _e3603)) + (_e3590 * (_e3606 * _e3606)))), 0.000001f)))), 0.000001f));
                        let _e3653 = (_e1109 * (_e1003 * ((((max(((_e3510 + (_e3522 * _e3553)) - ((_e3524 - (_e3524 * _e1163)) * _e3546)), 0f) * _e1017) * _e3600) * _e3637) * _e1016)));
                        let _e3654 = (_e1111 * (_e1008 * ((((max(((_e3511 + (_e3526 * _e3553)) - ((_e3528 - (_e3528 * _e1164)) * _e3546)), 0f) * _e1017) * _e3600) * _e3637) * _e1016)));
                        let _e3655 = (_e1113 * (_e1013 * ((((max(((_e3512 + (_e3530 * _e3553)) - ((_e3532 - (_e3532 * _e1165)) * _e3546)), 0f) * _e1017) * _e3600) * _e3637) * _e1016)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1317 + (_e2320 * (_e3205 * _e3653)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1315 + (_e2322 * (_e3205 * _e3654)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1313 + (_e2324 * (_e3205 * _e3655)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1311 + (_e2320 * (_e3205 * (_e3501 - _e3653))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1309 + (_e2322 * (_e3205 * (_e3502 - _e3654))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1307 + (_e2324 * (_e3205 * (_e3503 - _e3655))));
                    }
                    let _e3684 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3686 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3688 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e3690 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e3692 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e3694 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e1034 {
                        let _e3697 = pow(abs(_e3249), 5f);
                        let _e3705 = (_e1205 * sqrt(_e1212));
                        let _e3708 = (_e1207 * (_e1205 * sqrt(_e1212)));
                        let _e3711 = dot(vec3<f32>(_e3196, _e3197, _e3198), vec3<f32>(_e815, _e816, _e817));
                        let _e3714 = dot(vec3<f32>(_e3196, _e3197, _e3198), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e3716 = (_e3705 * _e3705);
                        let _e3719 = (_e3708 * _e3708);
                        let _e3722 = (_e3372 + (((_e3711 * _e3711) / _e3716) + ((_e3714 * _e3714) / _e3719)));
                        let _e3732 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(_e815, _e816, _e817));
                        let _e3735 = dot(vec3<f32>(_e409, _e410, _e411), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e3738 = dot(vec3<f32>(_e3180, _e3181, _e3182), vec3<f32>(_e815, _e816, _e817));
                        let _e3741 = dot(vec3<f32>(_e3180, _e3181, _e3182), vec3<f32>(cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).x, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).y, cross(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e815, _e816, _e817)).z));
                        let _e3768 = ((_e1202 + ((1f - _e1202) * select(_e3697, -(_e3697), (_e3249 < 0f)))) * ((1f / (_e3722 * (((_e3705 * 3.1415927f) * _e3708) * _e3722))) * (0.5f / max(((_e418 * sqrt(max((_e3398 + ((_e3716 * (_e3738 * _e3738)) + (_e3719 * (_e3741 * _e3741)))), 0.000001f))) + (_e3205 * sqrt(max((_e946 + ((_e3716 * (_e3732 * _e3732)) + (_e3719 * (_e3735 * _e3735)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3768 * bitcast<f32>(_e675)) * _e1014);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3768 * bitcast<f32>(_e680)) * _e1014);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3768 * bitcast<f32>(_e685)) * _e1014);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3785 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3787 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3789 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1216 <= 0f)) {
                        let _e3792 = (((_e1221 + -1f) * _e3372) + 1f);
                        let _e3813 = ((_e3221 * ((1f / ((_e1221 * (((1f / _e418) + (1f / _e3205)) + -2f)) + 1f)) * (_e1221 / ((_e3792 * _e3792) * 3.1415927f)))) / max(((_e418 * 4f) * _e3205), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e3813 * bitcast<f32>(_e640)) * _e1216);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e3813 * bitcast<f32>(_e645)) * _e1216);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e3813 * bitcast<f32>(_e650)) * _e1216);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3830 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3832 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3834 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1231 <= 0f)) {
                        let _e3836 = (_e1166 * sqrt(_e1173));
                        if !((_e1232 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e550), 0.000001f))) / _e1232);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e555), 0.000001f))) / _e1232);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e560), 0.000001f))) / _e1232);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e3856 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e3858 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e3860 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e3863 = pow(abs(_e1253), 5f);
                        let _e3872 = (_e3836 * _e3836);
                        let _e3877 = ((_e3372 * (_e3872 + -1f)) + 1f);
                        let _e3883 = (1f - _e3872);
                        let _e3902 = ((1f - (_e1162 + ((1f - _e1162) * select(_e3863, -(_e3863), (_e1253 < 0f))))) * ((_e3872 / (_e3877 * (_e3877 * 3.1415927f))) * (0.5f / max(((_e418 * sqrt(max((_e3872 + (_e3398 * _e3883)), 0.000001f))) + (_e3205 * sqrt(max((_e3872 + (_e946 * _e3883)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1232 * -(_e3856))) * _e3902) * bitcast<f32>(_e550)) * _e1231);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1232 * -(_e3858))) * _e3902) * bitcast<f32>(_e555)) * _e1231);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1232 * -(_e3860))) * _e3902) * bitcast<f32>(_e560)) * _e1231);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3931 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3933 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3935 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1018 <= 0f)) {
                        let _e3940 = length(vec3<f32>((_e1179 - _e3444), (_e1180 - _e3445), (_e1181 - _e3446)));
                        let _e3942 = sqrt(3f);
                        let _e3965 = -(_e3940);
                        let _e3973 = (max(((clamp(((_e418 * _e3205) + (((_e950 + max((1f - _e3398), 0f)) - (_e3940 * _e3940)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e600)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1264 * bitcast<f32>(_e595)), 0.000001f)) * _e3942) * _e3965)) * _e3973) * _e1029) * _e1018);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1264 * bitcast<f32>(_e620)), 0.000001f)) * _e3942) * _e3965)) * _e3973) * _e1030) * _e1018);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1264 * bitcast<f32>(_e625)), 0.000001f)) * _e3942) * _e3965)) * _e3973) * _e1031) * _e1018);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3993 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e3995 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e3997 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1323 + (_e2320 * (_e3205 * (((_e3501 + _e3785) + (_e3830 + _e3931)) + _e3993))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1321 + (_e2322 * (_e3205 * (((_e3502 + _e3787) + (_e3832 + _e3933)) + _e3995))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1319 + (_e2324 * (_e3205 * (((_e3503 + _e3789) + (_e3834 + _e3935)) + _e3997))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e3684;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e3686;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e3688;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e3690;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e3692;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e3694;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1323;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1321;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1319;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1317;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1315;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1313;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1311;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1309;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1307;
                }
                let _e4038 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4038;
                let _e4041 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4041;
                let _e4044 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4044;
                let _e4047 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4047;
                let _e4050 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4050;
                let _e4053 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4053;
                let _e4056 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4056;
                let _e4059 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4059;
                let _e4062 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4062;
                let _e4065 = (_e1305 + 1u);
                if (_e4065 == _e1123) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4038;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4041;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4044;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4047;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4050;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4053;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4056;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4059;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4062;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3121;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3121;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4065;
                    diff_acc_u002e_sroa_u002e_9_ = _e4062;
                    diff_acc_u002e_sroa_u002e_6_ = _e4059;
                    diff_acc_u002e_sroa_u002e_0_ = _e4056;
                    spec_acc_u002e_sroa_u002e_9_ = _e4053;
                    spec_acc_u002e_sroa_u002e_6_ = _e4050;
                    spec_acc_u002e_sroa_u002e_0_ = _e4047;
                    lo_u002e_sroa_u002e_9_ = _e4044;
                    lo_u002e_sroa_u002e_6_ = _e4041;
                    lo_u002e_sroa_u002e_0_ = _e4038;
                    continue;
                }
            }
        }
        let _e4127 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4129 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4131 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4133 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4135 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4137 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4139 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4141 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4143 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4145 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4155 = uniform_struct_0_1_.f0_.x;
        let _e4159 = uniform_struct_0_1_.f0_.y;
        let _e4163 = uniform_struct_0_1_.f0_.z;
        let _e4167 = (_e50 * (mix(_e20.x, (_e20.x * _e1017), _e30.y) * _e4155));
        let _e4168 = (_e50 * (mix(_e20.y, (_e20.y * _e1017), _e30.y) * _e4159));
        let _e4169 = (_e50 * (mix(_e20.z, (_e20.z * _e1017), _e30.y) * _e4163));
        let _e4170 = bitcast<f32>(_e710);
        if !((_e4170 <= 0f)) {
            let _e4174 = ((_e36.x * bitcast<f32>(_e715)) * _e4170);
            let _e4175 = ((_e36.y * bitcast<f32>(_e720)) * _e4170);
            let _e4176 = ((_e30.z * bitcast<f32>(_e725)) * _e4170);
            let _e4178 = (1f - _e418);
            let _e4181 = pow(abs(_e4178), 5f);
            let _e4191 = ((1f - _e1014) + ((1f - select(_e4181, -(_e4181), (_e4178 < 0f))) * _e1014));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4174 + ((((_e4174 * bitcast<f32>(_e675)) * _e4191) - _e4174) * _e1014));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4175 + ((((_e4175 * bitcast<f32>(_e680)) * _e4191) - _e4175) * _e1014));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4176 + ((((_e4176 * bitcast<f32>(_e685)) * _e4191) - _e4176) * _e1014));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4220 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4222 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4224 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4225 = bitcast<f32>(_e505);
        let _e4230 = ((_e4225 + -1f) / (_e4225 + 1f));
        let _e4231 = (_e4230 * _e4230);
        let _e4239 = (dot(vec3<f32>(_e260, _e261, _e262), vec3<f32>(_e409, _e410, _e411)) * 2f);
        let _e4248 = uniform_struct_0_1_.f4_;
        let _e4253 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e260 * _e4239) - _e409), ((_e261 * _e4239) - _e410), ((_e262 * _e4239) - _e411)), (_e782 * _e4248));
        let _e4259 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e260, _e261, _e262));
        let _e4265 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e418, _e782));
        let _e4270 = uniform_struct_0_1_.f3_;
        let _e4277 = (_e4253.x * ((mix(_e4231, _e1026, _e30.y) * _e4265.x) + _e4265.y));
        let _e4278 = (_e4253.y * ((mix(_e4231, _e1027, _e30.y) * _e4265.x) + _e4265.y));
        let _e4279 = (_e4253.z * ((mix(_e4231, _e1028, _e30.y) * _e4265.x) + _e4265.y));
        let _e4283 = max((1f - _e4265.y), 0f);
        let _e4296 = (_e50 * (_e4270 * (_e4277 + (((_e20.x * _e94) * _e4259.x) * _e4283))));
        let _e4297 = (_e50 * (_e4270 * (_e4278 + (((_e20.y * _e94) * _e4259.y) * _e4283))));
        let _e4298 = (_e50 * (_e4270 * (_e4279 + (((_e20.z * _e94) * _e4259.z) * _e4283))));
        let _e4299 = (_e4270 * _e4277);
        let _e4300 = (_e4270 * _e4278);
        let _e4301 = (_e4270 * _e4279);
        let _e4314 = !((bitcast<f32>(_e740) >= 0.5f));
        let _e4315 = select(_e4220, (((_e4127 + _e4167) + _e4220) + _e4296), _e4314);
        let _e4316 = select(_e4222, (((_e4129 + _e4168) + _e4222) + _e4297), _e4314);
        let _e4317 = select(_e4224, (((_e4131 + _e4169) + _e4224) + _e4298), _e4314);
        let _e4321 = ((_e4315 <= _e4315) && (0f <= 0f));
        if _e4321 {
            if (abs(_e4315) < 100000000000000000000f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e4315;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4331 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e4335 = ((_e4316 <= _e4316) && (0f <= 0f));
        if _e4335 {
            if (abs(_e4316) < 100000000000000000000f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e4316;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4345 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e4349 = ((_e4317 <= _e4317) && (0f <= 0f));
        if _e4349 {
            if (abs(_e4317) < 100000000000000000000f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e4317;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e4359 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e4321 {
            if !((abs(_e4315) < 100000000000000000000f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4380 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4335 {
            if !((abs(_e4316) < 100000000000000000000f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4392 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e4349 {
            if !((abs(_e4317) < 100000000000000000000f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e4404 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4406 = select(_e4404, _e4392, (_e4392 > _e4404));
        let _e4408 = select(_e4406, _e4380, (_e4380 > _e4406));
        let _e4419 = select(0f, 1f, (dot(vec3<f32>(_e4331, _e4345, _e4359), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e4453 = (select(0f, 1f, (_e68 == 4u)) * _e782);
        let _e4460 = (select(0f, 1f, (_e68 == 6u)) * _e4145);
        let _e4467 = ((_e4460 + (_e138 + (_e4453 + ((_e117 * ((_e4139 + _e4167) + (_e4296 - _e4299))) + ((_e112 * _e4299) + ((_e107 * _e4133) + (_e102 * _e4331))))))) + (_e137 * mix(mix(_e4331, 1f, _e4419), 1f, _e4408)));
        let _e4468 = ((_e4460 + (_e138 + (_e4453 + ((_e117 * ((_e4141 + _e4168) + (_e4297 - _e4300))) + ((_e112 * _e4300) + ((_e107 * _e4135) + (_e102 * _e4345))))))) + (_e137 * mix(mix(_e4345, 0f, _e4419), 0f, _e4408)));
        let _e4469 = ((_e4460 + (_e138 + (_e4453 + ((_e117 * ((_e4143 + _e4169) + (_e4298 - _e4301))) + ((_e112 * _e4301) + ((_e107 * _e4137) + (_e102 * _e4359))))))) + (_e137 * mix(mix(_e4359, 0f, _e4419), 1f, _e4408)));
        let _e4477 = (((_e4467 * 0.2126f) + (_e4468 * 0.7152f)) + (_e4469 * 0.0722f));
        let _e4484 = (_e267 / (select(_e4477, 0f, (_e4477 < 0f)) + 1f));
        let _e4488 = (_e194 + (_e4467 * _e4484));
        out_u002e_3_ = _e4488;
        let _e4490 = (_e196 + (_e4468 * _e4484));
        out_u002e_6_ = _e4490;
        let _e4492 = (_e198 + (_e4469 * _e4484));
        out_u002e_9_ = _e4492;
        let _e4495 = (_e176 + (_e267 * _e783));
        out_u002e_188_ = _e4495;
        let _e4497 = (_e178 + _e4484);
        out_u002e_189_ = _e4497;
        let _e4503 = select(0f, 1f, (_e192 == 0u));
        let _e4504 = mix(_e200, _e4467, _e4503);
        out_u002e_0_ = _e4504;
        let _e4506 = mix(_e202, _e4468, _e4503);
        out_u002e_0_1 = _e4506;
        let _e4508 = mix(_e204, _e4469, _e4503);
        out_u002e_0_2 = _e4508;
        let _e4512 = (_e180 + (_e4503 * (_e783 - _e180)));
        out_u002e_0_3 = _e4512;
        let _e4515 = (_e192 + 1u);
        if (_e4515 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e4495;
            weight_u002e_sroa_u002e_0_ = _e4497;
            single_alpha_u002e_sroa_u002e_0_ = _e4512;
            covered_count_u002e_sroa_u002e_0_ = _e309;
            have_ref_u002e_sroa_u002e_0_ = select(_e184, _e267, (_e267 > _e184));
            disagree_acc_u002e_sroa_u002e_0_ = _e299;
            ref_depth_u002e_sroa_u002e_0_ = (_e188 + (_e274 * _e273));
            ref_id_u002e_sroa_u002e_0_ = select(_e190, _e223, _e270);
            s_u002e_sroa_u002e_0_ = _e4515;
            acc_u002e_sroa_u002e_0_ = _e4488;
            acc_u002e_sroa_u002e_4_ = _e4490;
            acc_u002e_sroa_u002e_7_ = _e4492;
            single_u002e_sroa_u002e_0_ = _e4504;
            single_u002e_sroa_u002e_4_ = _e4506;
            single_u002e_sroa_u002e_7_ = _e4508;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e206, _e260, _e273);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e208, _e261, _e273);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e210, _e262, _e273);
            continue;
        }
    }
    let _e4537 = out_u002e_16_;
    let _e4539 = out_u002e_15_;
    let _e4541 = out_u002e_189_;
    let _e4543 = out_u002e_3_;
    let _e4545 = out_u002e_6_;
    let _e4547 = out_u002e_9_;
    let _e4549 = out_u002e_0_;
    let _e4551 = out_u002e_0_1;
    let _e4553 = out_u002e_0_2;
    let _e4555 = out_u002e_188_;
    let _e4557 = out_u002e_0_3;
    let _e4562 = select(0f, 1f, (_e4537 == 0f));
    let _e4575 = select(0f, 1f, select(false, (select(1f, _e4539, (_e4539 < 1f)) == 0f), (_e4537 == 4f)));
    let _e4579 = (1f - select(_e4562, _e4575, (_e4575 > _e4562)));
    let _e4583 = select(_e4541, 0.000001f, (_e4541 < 0.000001f));
    let _e4585 = (1f / _e4583);
    fragment_out = vec4<f32>(mix(_e4549, (_e4543 * _e4585), _e4579), mix(_e4551, (_e4545 * _e4585), _e4579), mix(_e4553, (_e4547 * _e4585), _e4579), (_e4557 + (((_e4555 / _e4583) - _e4557) * _e4579)));
    let _e4599 = fragment_out;
    return _e4599;
}
