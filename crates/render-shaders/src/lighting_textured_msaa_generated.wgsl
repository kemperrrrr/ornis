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
    var out_u002e_18_: f32;
    var out_u002e_19_: f32;
    var out_u002e_240_: f32;
    var out_u002e_241_: f32;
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
    let _e142 = select(0f, 1f, (_e68 == 8u));
    let _e143 = (_e30.y * select(0f, 1f, (_e68 == 5u)));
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
        let _e181 = alpha_acc_u002e_sroa_u002e_0_;
        let _e183 = weight_u002e_sroa_u002e_0_;
        let _e185 = single_alpha_u002e_sroa_u002e_0_;
        let _e187 = covered_count_u002e_sroa_u002e_0_;
        let _e189 = have_ref_u002e_sroa_u002e_0_;
        let _e191 = disagree_acc_u002e_sroa_u002e_0_;
        let _e193 = ref_depth_u002e_sroa_u002e_0_;
        let _e195 = ref_id_u002e_sroa_u002e_0_;
        let _e197 = s_u002e_sroa_u002e_0_;
        let _e199 = acc_u002e_sroa_u002e_0_;
        let _e201 = acc_u002e_sroa_u002e_4_;
        let _e203 = acc_u002e_sroa_u002e_7_;
        let _e205 = single_u002e_sroa_u002e_0_;
        let _e207 = single_u002e_sroa_u002e_4_;
        let _e209 = single_u002e_sroa_u002e_7_;
        let _e211 = ref_normal_u002e_sroa_u002e_0_;
        let _e213 = ref_normal_u002e_sroa_u002e_4_;
        let _e215 = ref_normal_u002e_sroa_u002e_6_;
        let _e220 = textureLoad(tex_0_8_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e197);
        let _e225 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e197);
        let _e228 = (_e225.x & 4095u);
        let _e233 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e197);
        let _e238 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e197);
        let _e244 = ((1f - abs(_e233.x)) - abs(_e238.y));
        let _e249 = select(0f, -(_e244), (_e244 < 0f));
        let _e253 = -(_e249);
        let _e259 = (_e233.x + select(_e253, _e249, !((_e233.x >= 0f))));
        let _e260 = (_e238.y + select(_e253, _e249, !((_e238.y >= 0f))));
        let _e264 = (1f / length(vec3<f32>(_e259, _e260, _e244)));
        let _e265 = (_e264 * _e259);
        let _e266 = (_e264 * _e260);
        let _e267 = (_e244 * _e264);
        let _e271 = uniform_struct_0_0_.f8_.w;
        let _e278 = select((_e220 < 1f), (_e220 > 0f), (_e271 < 0.5f));
        let _e281 = select(0f, 1f, _e278);
        let _e284 = ((_e189 == 0f) & _e278);
        let _e287 = select(0f, 1f, _e284);
        let _e288 = (_e220 - _e193);
        let _e294 = select(0f, 1f, (abs(_e288) > 0.002f));
        let _e302 = select(0f, 1f, (dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e211, _e213, _e215)) < 0.999f));
        let _e306 = select(1f, 0f, (_e228 == _e195));
        let _e308 = select(_e302, _e306, (_e306 > _e302));
        let _e313 = (_e191 + (_e189 * (_e281 * select(_e294, _e308, (_e308 > _e294)))));
        out_u002e_18_ = _e313;
        let _e323 = (_e187 + _e281);
        out_u002e_19_ = _e323;
        let _e328 = uniform_struct_0_0_.f8_.w;
        let _e335 = select(_e220, 0.0001f, ((_e220 <= 0f) & (_e328 < 0.5f)));
        let _e339 = uniform_struct_0_0_.f4_.w;
        let _e343 = uniform_struct_0_0_.f5_.w;
        let _e347 = uniform_struct_0_0_.f6_.w;
        let _e351 = uniform_struct_0_0_.f7_.w;
        let _e357 = (_e351 + (((_e77 * _e339) + (_e81 * _e343)) + (_e347 * _e335)));
        let _e361 = uniform_struct_0_0_.f4_.x;
        let _e365 = uniform_struct_0_0_.f5_.x;
        let _e369 = uniform_struct_0_0_.f6_.x;
        let _e373 = uniform_struct_0_0_.f7_.x;
        let _e383 = uniform_struct_0_0_.f4_.y;
        let _e387 = uniform_struct_0_0_.f5_.y;
        let _e391 = uniform_struct_0_0_.f6_.y;
        let _e395 = uniform_struct_0_0_.f7_.y;
        let _e405 = uniform_struct_0_0_.f4_.z;
        let _e409 = uniform_struct_0_0_.f5_.z;
        let _e413 = uniform_struct_0_0_.f6_.z;
        let _e417 = uniform_struct_0_0_.f7_.z;
        let _e424 = ((_e373 + (((_e77 * _e361) + (_e81 * _e365)) + (_e335 * _e369))) / _e357);
        let _e425 = ((_e395 + (((_e77 * _e383) + (_e81 * _e387)) + (_e335 * _e391))) / _e357);
        let _e426 = ((_e417 + (((_e77 * _e405) + (_e81 * _e409)) + (_e335 * _e413))) / _e357);
        let _e427 = (_e54 - _e424);
        let _e428 = (_e58 - _e425);
        let _e429 = (_e62 - _e426);
        let _e433 = (1f / length(vec3<f32>(_e427, _e428, _e429)));
        let _e434 = (_e427 * _e433);
        let _e435 = (_e428 * _e433);
        let _e436 = (_e433 * _e429);
        let _e439 = dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e434, _e435, _e436));
        let _e441 = (_e439 > 0.000001f);
        let _e443 = select(0.000001f, _e439, _e441);
        let _e445 = (_e228 * 80u);
        let _e448 = storage_0_2_[_e445];
        let _e453 = storage_0_2_[(_e445 | 1u)];
        let _e478 = storage_0_2_[(_e445 | 8u)];
        let _e480 = (_e445 | 9u);
        let _e483 = storage_0_2_[_e480];
        let _e484 = bitcast<f32>(_e483);
        let _e485 = dpdx(_e265);
        let _e486 = dpdx(_e266);
        let _e487 = dpdx(_e267);
        let _e488 = dpdy(_e265);
        let _e489 = dpdy(_e266);
        let _e490 = dpdy(_e267);
        let _e501 = (((dot(vec3<f32>(_e485, _e486, _e487), vec3<f32>(_e485, _e486, _e487)) + dot(vec3<f32>(_e488, _e489, _e490), vec3<f32>(_e488, _e489, _e490))) * 0.15f) * 2f);
        let _e506 = (_e484 * _e484);
        let _e508 = ((_e506 * _e506) + select(0.2f, _e501, (_e501 < 0.2f)));
        let _e512 = select(_e508, 0f, (_e508 < 0f));
        let _e516 = select(_e512, 1f, (_e512 > 1f));
        let _e530 = storage_0_2_[(_e445 | 10u)];
        let _e535 = storage_0_2_[(_e445 | 11u)];
        let _e540 = storage_0_2_[(_e445 | 12u)];
        let _e545 = storage_0_2_[(_e445 | 13u)];
        let _e550 = storage_0_2_[(_e445 | 14u)];
        let _e555 = storage_0_2_[(_e445 + 16u)];
        let _e560 = storage_0_2_[(_e445 + 17u)];
        let _e575 = storage_0_2_[(_e445 + 20u)];
        let _e580 = storage_0_2_[(_e445 + 21u)];
        let _e585 = storage_0_2_[(_e445 + 22u)];
        let _e610 = storage_0_2_[(_e445 + 28u)];
        let _e615 = storage_0_2_[(_e445 + 29u)];
        let _e620 = storage_0_2_[(_e445 + 30u)];
        let _e625 = storage_0_2_[(_e445 + 31u)];
        let _e630 = storage_0_2_[(_e445 + 32u)];
        let _e635 = storage_0_2_[(_e445 + 33u)];
        let _e640 = storage_0_2_[(_e445 + 34u)];
        let _e645 = storage_0_2_[(_e445 + 36u)];
        let _e650 = storage_0_2_[(_e445 + 37u)];
        let _e655 = storage_0_2_[(_e445 + 40u)];
        let _e660 = storage_0_2_[(_e445 + 41u)];
        let _e665 = storage_0_2_[(_e445 + 44u)];
        let _e670 = storage_0_2_[(_e445 + 45u)];
        let _e675 = storage_0_2_[(_e445 + 46u)];
        let _e680 = storage_0_2_[(_e445 + 48u)];
        let _e685 = storage_0_2_[(_e445 + 49u)];
        let _e690 = storage_0_2_[(_e445 + 50u)];
        let _e695 = storage_0_2_[(_e445 + 51u)];
        let _e700 = storage_0_2_[(_e445 + 52u)];
        let _e705 = storage_0_2_[(_e445 + 53u)];
        let _e710 = storage_0_2_[(_e445 + 54u)];
        let _e715 = storage_0_2_[(_e445 + 56u)];
        let _e720 = storage_0_2_[(_e445 + 60u)];
        let _e725 = storage_0_2_[(_e445 + 61u)];
        let _e730 = storage_0_2_[(_e445 + 62u)];
        let _e735 = storage_0_2_[(_e445 + 64u)];
        let _e740 = storage_0_2_[(_e445 + 68u)];
        let _e745 = storage_0_2_[(_e445 + 69u)];
        let _e750 = storage_0_2_[(_e445 + 70u)];
        let _e755 = storage_0_2_[(_e445 + 72u)];
        let _e765 = storage_0_2_[(_e445 + 74u)];
        let _e772 = dpdx(_e265);
        let _e773 = dpdx(_e266);
        let _e774 = dpdx(_e267);
        let _e775 = dpdy(_e265);
        let _e776 = dpdy(_e266);
        let _e777 = dpdy(_e267);
        let _e788 = (((dot(vec3<f32>(_e772, _e773, _e774), vec3<f32>(_e772, _e773, _e774)) + dot(vec3<f32>(_e775, _e776, _e777), vec3<f32>(_e775, _e776, _e777))) * 0.15f) * 2f);
        let _e793 = ((_e82 * _e82) + select(0.2f, _e788, (_e788 < 0.2f)));
        let _e797 = select(_e793, 0f, (_e793 < 0f));
        let _e801 = select(_e797, 1f, (_e797 > 1f));
        let _e807 = sqrt(sqrt(select(0f, _e801, (_e801 > 0f))));
        let _e808 = bitcast<f32>(_e755);
        let _e831 = (cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e833 = (cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e835 = (cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e839 = (1f / length(vec3<f32>(_e831, _e833, _e835)));
        let _e840 = (_e831 * _e839);
        let _e841 = (_e833 * _e839);
        let _e842 = (_e835 * _e839);
        let _e858 = uniform_struct_0_0_.f0_.x;
        let _e862 = uniform_struct_0_0_.f1_.x;
        let _e866 = uniform_struct_0_0_.f2_.x;
        let _e870 = uniform_struct_0_0_.f3_.x;
        let _e880 = uniform_struct_0_0_.f0_.y;
        let _e884 = uniform_struct_0_0_.f1_.y;
        let _e888 = uniform_struct_0_0_.f2_.y;
        let _e892 = uniform_struct_0_0_.f3_.y;
        let _e902 = uniform_struct_0_0_.f0_.w;
        let _e906 = uniform_struct_0_0_.f1_.w;
        let _e910 = uniform_struct_0_0_.f2_.w;
        let _e914 = uniform_struct_0_0_.f3_.w;
        let _e920 = (_e914 + (((_e424 * _e902) + (_e425 * _e906)) + (_e426 * _e910)));
        let _e924 = select(0.5f, _e920, (_e920 > 0.5f));
        let _e965 = ((((min(u32(floor((((((_e892 + (((_e424 * _e880) + (_e425 * _e884)) + (_e426 * _e888))) / _e924) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e870 + (((_e424 * _e858) + (_e425 * _e862)) + (_e426 * _e866))) / _e924) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e924 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e967 = bitcast<f32>(_e730);
        let _e971 = (_e443 * _e443);
        let _e975 = max((1f - _e971), 0f);
        let _e977 = (sqrt(_e975) / _e967);
        let _e988 = ((_e967 + -1f) / (_e967 + 1f));
        let _e990 = (_e988 * _e988);
        let _e994 = (((bitcast<f32>(_e725) * 1000f) * (_e967 * 12.566371f)) * sqrt(max((1f - (_e977 * _e977)), 0f)));
        let _e1005 = (_e990 * 2f);
        let _e1011 = (1f - (_e990 * _e990));
        let _e1023 = clamp(bitcast<f32>(_e720), 0f, 1f);
        let _e1028 = ((_e1023 * ((((_e1005 * cos((_e994 / 650f))) / _e1011) + 1f) + -1f)) + 1f);
        let _e1033 = ((_e1023 * ((((_e1005 * cos((_e994 / 550f))) / _e1011) + 1f) + -1f)) + 1f);
        let _e1038 = ((_e1023 * ((((_e1005 * cos((_e994 / 450f))) / _e1011) + 1f) + -1f)) + 1f);
        let _e1039 = bitcast<f32>(_e680);
        let _e1040 = bitcast<f32>(_e715);
        let _e1041 = bitcast<f32>(_e448);
        let _e1042 = bitcast<f32>(_e478);
        let _e1043 = bitcast<f32>(_e610);
        let _e1048 = ((_e1040 + -1f) / (_e1040 + 1f));
        let _e1051 = (_e20.x * _e1041);
        let _e1052 = (_e20.y * _e1041);
        let _e1053 = (_e20.z * _e1041);
        let _e1054 = bitcast<f32>(_e630);
        let _e1055 = bitcast<f32>(_e635);
        let _e1056 = bitcast<f32>(_e640);
        let _e1059 = !((_e1039 <= 0f));
        if _e1059 {
            let _e1065 = (1f - ((1f - (_e1048 * _e1048)) / (_e1040 * _e1040)));
            let _e1067 = (1f - _e1065);
            let _e1068 = (_e1053 * _e1042);
            let _e1081 = (_e1052 * _e1042);
            let _e1094 = (_e1051 * _e1042);
            let _e1108 = (_e1039 * bitcast<f32>(_e695));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1108 * ((_e1067 / max((1f - ((_e1094 + (_e30.y * ((((_e20.x - _e1054) * _e1043) + _e1054) - _e1094))) * _e1065)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1108 * ((_e1067 / max((1f - ((_e1081 + (_e30.y * ((((_e20.y - _e1055) * _e1043) + _e1055) - _e1081))) * _e1065)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1108 * ((_e1067 / max((1f - ((_e1068 + (_e30.y * ((((_e20.z - _e1056) * _e1043) + _e1056) - _e1068))) * _e1065)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1134 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1136 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1138 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1141 = storage_0_22_[_e965];
        let _e1146 = storage_0_22_[(_e965 | 1u)];
        let _e1147 = (_e1146 * _e65);
        let _e1148 = (_e1147 + _e71);
        if (_e1148 == 0u) {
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
            let _e1179 = bitcast<f32>(_e453);
            let _e1180 = bitcast<f32>(_e530);
            let _e1186 = ((_e1180 + -1f) / (_e1180 + 1f));
            let _e1187 = (_e1186 * _e1186);
            let _e1188 = bitcast<f32>(_e540);
            let _e1189 = bitcast<f32>(_e545);
            let _e1190 = bitcast<f32>(_e550);
            let _e1192 = (1f - bitcast<f32>(_e535));
            let _e1197 = (2f / ((_e1192 * _e1192) + 1f));
            let _e1201 = (_e434 - (_e265 * _e443));
            let _e1202 = (_e435 - (_e266 * _e443));
            let _e1203 = (_e436 - (_e267 * _e443));
            let _e1207 = bitcast<f32>(_e685);
            let _e1208 = (_e1048 * _e1048);
            let _e1211 = (_e1207 * _e1207);
            let _e1213 = (1f - bitcast<f32>(_e690));
            let _e1218 = (2f / ((_e1213 * _e1213) + 1f));
            let _e1222 = bitcast<f32>(_e655);
            let _e1226 = bitcast<f32>(_e660);
            let _e1227 = (_e1226 * _e1226);
            let _e1237 = bitcast<f32>(_e555);
            let _e1238 = bitcast<f32>(_e560);
            let _e1260 = select(0.999999f, (1f - _e439), _e441);
            let _e1271 = bitcast<f32>(_e615);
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
                let _e1310 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1312 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1314 = diff_acc_u002e_sroa_u002e_9_;
                let _e1316 = diff_acc_u002e_sroa_u002e_6_;
                let _e1318 = diff_acc_u002e_sroa_u002e_0_;
                let _e1320 = spec_acc_u002e_sroa_u002e_9_;
                let _e1322 = spec_acc_u002e_sroa_u002e_6_;
                let _e1324 = spec_acc_u002e_sroa_u002e_0_;
                let _e1326 = lo_u002e_sroa_u002e_9_;
                let _e1328 = lo_u002e_sroa_u002e_6_;
                let _e1330 = lo_u002e_sroa_u002e_0_;
                if (_e1312 < _e71) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1312;
                } else {
                    let _e1336 = storage_0_21_[(((_e1141 * _e65) - _e71) + _e1312)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1336;
                }
                let _e1339 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1341 = (_e1339 * 36u);
                let _e1344 = storage_0_20_[_e1341];
                let _e1345 = bitcast<f32>(_e1344);
                let _e1348 = storage_0_20_[_e1341];
                let _e1349 = bitcast<f32>(_e1348);
                let _e1351 = (_e1341 + 8u);
                let _e1354 = storage_0_20_[_e1351];
                let _e1356 = (_e1341 + 9u);
                let _e1359 = storage_0_20_[_e1356];
                let _e1361 = (_e1341 + 10u);
                let _e1364 = storage_0_20_[_e1361];
                if (_e1349 < 2.5f) {
                    surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1354);
                    surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1359);
                    surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1364);
                } else {
                    let _e1377 = storage_0_20_[(_e1341 | 1u)];
                    let _e1378 = bitcast<f32>(_e1377);
                    let _e1383 = storage_0_20_[(_e1341 | 2u)];
                    let _e1384 = bitcast<f32>(_e1383);
                    let _e1389 = storage_0_20_[(_e1341 | 3u)];
                    let _e1390 = bitcast<f32>(_e1389);
                    if (_e1349 < 4f) {
                        let _e1397 = storage_0_20_[(_e1341 + 4u)];
                        let _e1402 = storage_0_20_[(_e1341 + 5u)];
                        let _e1407 = storage_0_20_[(_e1341 + 6u)];
                        let _e1408 = bitcast<f32>(_e1397);
                        let _e1409 = bitcast<f32>(_e1402);
                        let _e1410 = bitcast<f32>(_e1407);
                        let _e1414 = (1f / length(vec3<f32>(_e1408, _e1409, _e1410)));
                        let _e1415 = (_e1414 * _e1408);
                        let _e1416 = (_e1414 * _e1409);
                        let _e1417 = (_e1414 * _e1410);
                        let _e1422 = storage_0_20_[(_e1341 + 17u)];
                        let _e1423 = bitcast<f32>(_e1422);
                        let _e1428 = storage_0_20_[(_e1341 + 18u)];
                        let _e1429 = bitcast<f32>(_e1428);
                        let _e1430 = bitcast<f32>(_e1354);
                        let _e1431 = bitcast<f32>(_e1359);
                        let _e1432 = bitcast<f32>(_e1364);
                        let _e1433 = (_e424 - _e1430);
                        let _e1434 = (_e425 - _e1431);
                        let _e1435 = (_e426 - _e1432);
                        let _e1439 = (1f / length(vec3<f32>(_e1378, _e1384, _e1390)));
                        let _e1440 = (_e1439 * _e1378);
                        let _e1441 = (_e1439 * _e1384);
                        let _e1442 = (_e1439 * _e1390);
                        let _e1447 = clamp(dot(vec3<f32>(_e1433, _e1434, _e1435), vec3<f32>(_e1415, _e1416, _e1417)), -(_e1423), _e1423);
                        let _e1452 = clamp(dot(vec3<f32>(_e1433, _e1434, _e1435), vec3<f32>(_e1440, _e1441, _e1442)), -(_e1429), _e1429);
                        surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1415 * _e1447) + (_e1440 * _e1452)) + _e1430);
                        surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1416 * _e1447) + (_e1441 * _e1452)) + _e1431);
                        surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1417 * _e1447) + (_e1442 * _e1452)) + _e1432);
                    } else {
                        let _e1472 = storage_0_20_[(_e1341 + 17u)];
                        let _e1476 = (1f / length(vec3<f32>(_e1378, _e1384, _e1390)));
                        let _e1477 = (_e1476 * _e1378);
                        let _e1478 = (_e1476 * _e1384);
                        let _e1479 = (_e1476 * _e1390);
                        let _e1480 = bitcast<f32>(_e1354);
                        let _e1481 = bitcast<f32>(_e1359);
                        let _e1482 = bitcast<f32>(_e1364);
                        let _e1483 = (_e424 - _e1480);
                        let _e1484 = (_e425 - _e1481);
                        let _e1485 = (_e426 - _e1482);
                        let _e1488 = dot(vec3<f32>(_e1483, _e1484, _e1485), vec3<f32>(_e1477, _e1478, _e1479));
                        let _e1492 = (_e1483 - (_e1488 * _e1477));
                        let _e1493 = (_e1484 - (_e1488 * _e1478));
                        let _e1494 = (_e1485 - (_e1488 * _e1479));
                        let _e1496 = length(vec3<f32>(_e1492, _e1493, _e1494));
                        if (_e1496 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1472) / _e1496), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e1507 = pull_u002e_sroa_u002e_0_u002e_0_2;
                        surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1492 * _e1507) + _e1480);
                        surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1493 * _e1507) + _e1481);
                        surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1494 * _e1507) + _e1482);
                    }
                }
                let _e1518 = surface_u002e_sroa_u002e_0_u002e_0_;
                let _e1520 = surface_u002e_sroa_u002e_6_u002e_0_;
                let _e1522 = surface_u002e_sroa_u002e_9_u002e_0_;
                let _e1527 = length(vec3<f32>((_e1518 - _e424), (_e1520 - _e425), (_e1522 - _e426)));
                let _e1529 = (_e1345 < 0.5f);
                let _e1532 = select(1f, 0f, _e1529);
                let _e1534 = (_e1341 + 16u);
                let _e1537 = storage_0_20_[_e1534];
                let _e1538 = bitcast<f32>(_e1537);
                let _e1550 = storage_0_20_[(_e1341 + 12u)];
                let _e1555 = storage_0_20_[(_e1341 + 13u)];
                let _e1560 = storage_0_20_[(_e1341 + 14u)];
                let _e1565 = storage_0_20_[(_e1341 + 15u)];
                let _e1566 = bitcast<f32>(_e1565);
                let _e1569 = storage_0_20_[_e1351];
                let _e1572 = storage_0_20_[_e1356];
                let _e1575 = storage_0_20_[_e1361];
                let _e1577 = (_e424 - bitcast<f32>(_e1569));
                let _e1579 = (_e425 - bitcast<f32>(_e1572));
                let _e1581 = (_e426 - bitcast<f32>(_e1575));
                let _e1585 = (1f / length(vec3<f32>(_e1577, _e1579, _e1581)));
                let _e1590 = (_e1341 + 4u);
                let _e1593 = storage_0_20_[_e1590];
                let _e1595 = (_e1341 + 5u);
                let _e1598 = storage_0_20_[_e1595];
                let _e1600 = (_e1341 + 6u);
                let _e1603 = storage_0_20_[_e1600];
                let _e1604 = bitcast<f32>(_e1593);
                let _e1605 = bitcast<f32>(_e1598);
                let _e1606 = bitcast<f32>(_e1603);
                let _e1610 = (1f / length(vec3<f32>(_e1604, _e1605, _e1606)));
                let _e1621 = select(1f, 0f, (_e1345 < 1.5f));
                let _e1627 = (_e1341 + 18u);
                let _e1630 = storage_0_20_[_e1627];
                let _e1633 = (_e1341 + 17u);
                let _e1636 = storage_0_20_[_e1633];
                let _e1640 = mix(1f, smoothstep(bitcast<f32>(_e1630), bitcast<f32>(_e1636), dot(vec3<f32>((_e1610 * _e1604), (_e1610 * _e1605), (_e1610 * _e1606)), vec3<f32>((_e1577 * _e1585), (_e1579 * _e1585), (_e1581 * _e1585)))), select(0f, _e1621, (_e1345 < 2.5f)));
                let _e1641 = (_e1527 * _e1527);
                let _e1656 = (mix(1f, (1f - smoothstep((_e1538 * 0.99f), _e1538, _e1527)), _e1532) * mix(1f, (1f / select(_e1641, 0.000001f, (_e1641 < 0.000001f))), _e1532));
                let _e1660 = (_e1640 * ((bitcast<f32>(_e1550) * _e1566) * _e1656));
                let _e1661 = (_e1640 * ((bitcast<f32>(_e1555) * _e1566) * _e1656));
                let _e1662 = (_e1640 * ((bitcast<f32>(_e1560) * _e1566) * _e1656));
                let _e1666 = select((1f - _e1621), 0f, _e1529);
                if (((1f - _e1532) * select(1f, 0f, (_e1538 < 0.5f))) > 0.5f) {
                    let _e1681 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1686 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1691 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1694 = dot(vec3<f32>((_e424 - _e54), (_e425 - _e58), (_e426 - _e62)), vec3<f32>(_e1681, _e1686, _e1691));
                    let _e1699 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1704 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1709 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1714 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1718 = uniform_struct_0_1_.f6_.f3_;
                    let _e1722 = select(1f, 0f, (_e1694 < _e1704));
                    let _e1726 = select(1f, 0f, (_e1694 < _e1709));
                    let _e1730 = select(1f, 0f, (_e1694 < _e1714));
                    let _e1733 = u32(((_e1722 + _e1726) + _e1730));
                    let _e1736 = mix(mix(mix(_e1704, _e1709, _e1722), _e1714, _e1726), _e1718, _e1730);
                    let _e1746 = uniform_struct_0_1_.f6_.f0_[_e1733].f0_.x;
                    let _e1753 = uniform_struct_0_1_.f6_.f0_[_e1733].f1_.x;
                    let _e1760 = uniform_struct_0_1_.f6_.f0_[_e1733].f2_.x;
                    let _e1767 = uniform_struct_0_1_.f6_.f0_[_e1733].f3_.x;
                    let _e1780 = uniform_struct_0_1_.f6_.f0_[_e1733].f0_.y;
                    let _e1787 = uniform_struct_0_1_.f6_.f0_[_e1733].f1_.y;
                    let _e1794 = uniform_struct_0_1_.f6_.f0_[_e1733].f2_.y;
                    let _e1801 = uniform_struct_0_1_.f6_.f0_[_e1733].f3_.y;
                    let _e1814 = uniform_struct_0_1_.f6_.f0_[_e1733].f0_.z;
                    let _e1821 = uniform_struct_0_1_.f6_.f0_[_e1733].f1_.z;
                    let _e1828 = uniform_struct_0_1_.f6_.f0_[_e1733].f2_.z;
                    let _e1835 = uniform_struct_0_1_.f6_.f0_[_e1733].f3_.z;
                    let _e1848 = uniform_struct_0_1_.f6_.f0_[_e1733].f0_.w;
                    let _e1855 = uniform_struct_0_1_.f6_.f0_[_e1733].f1_.w;
                    let _e1862 = uniform_struct_0_1_.f6_.f0_[_e1733].f2_.w;
                    let _e1869 = uniform_struct_0_1_.f6_.f0_[_e1733].f3_.w;
                    let _e1875 = (_e1869 + (((_e424 * _e1848) + (_e425 * _e1855)) + (_e426 * _e1862)));
                    let _e1892 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1767 + (((_e424 * _e1746) + (_e425 * _e1753)) + (_e426 * _e1760))) / _e1875) * 0.5f) + 0.5f), (0.5f - (((_e1801 + (((_e424 * _e1780) + (_e425 * _e1787)) + (_e426 * _e1794))) / _e1875) * 0.5f))), _e1733, (((_e1835 + (((_e424 * _e1814) + (_e425 * _e1821)) + (_e426 * _e1828))) / _e1875) + -0.001f));
                    if (_e1733 < 3u) {
                        let _e1897 = ((_e1736 - mix(mix(mix(_e1699, _e1704, _e1722), _e1709, _e1726), _e1714, _e1730)) * 0.08f);
                        let _e1903 = ((_e1736 - _e1694) / select(_e1897, 0.000001f, (_e1897 < 0.000001f)));
                        let _e1907 = select(_e1903, 0f, (_e1903 < 0f));
                        let _e1913 = (_e1733 + 1u);
                        let _e1920 = uniform_struct_0_1_.f6_.f0_[_e1913].f0_.x;
                        let _e1927 = uniform_struct_0_1_.f6_.f0_[_e1913].f1_.x;
                        let _e1934 = uniform_struct_0_1_.f6_.f0_[_e1913].f2_.x;
                        let _e1941 = uniform_struct_0_1_.f6_.f0_[_e1913].f3_.x;
                        let _e1954 = uniform_struct_0_1_.f6_.f0_[_e1913].f0_.y;
                        let _e1961 = uniform_struct_0_1_.f6_.f0_[_e1913].f1_.y;
                        let _e1968 = uniform_struct_0_1_.f6_.f0_[_e1913].f2_.y;
                        let _e1975 = uniform_struct_0_1_.f6_.f0_[_e1913].f3_.y;
                        let _e1988 = uniform_struct_0_1_.f6_.f0_[_e1913].f0_.z;
                        let _e1995 = uniform_struct_0_1_.f6_.f0_[_e1913].f1_.z;
                        let _e2002 = uniform_struct_0_1_.f6_.f0_[_e1913].f2_.z;
                        let _e2009 = uniform_struct_0_1_.f6_.f0_[_e1913].f3_.z;
                        let _e2022 = uniform_struct_0_1_.f6_.f0_[_e1913].f0_.w;
                        let _e2029 = uniform_struct_0_1_.f6_.f0_[_e1913].f1_.w;
                        let _e2036 = uniform_struct_0_1_.f6_.f0_[_e1913].f2_.w;
                        let _e2043 = uniform_struct_0_1_.f6_.f0_[_e1913].f3_.w;
                        let _e2049 = (_e2043 + (((_e424 * _e2022) + (_e425 * _e2029)) + (_e426 * _e2036)));
                        let _e2066 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1941 + (((_e424 * _e1920) + (_e425 * _e1927)) + (_e426 * _e1934))) / _e2049) * 0.5f) + 0.5f), (0.5f - (((_e1975 + (((_e424 * _e1954) + (_e425 * _e1961)) + (_e426 * _e1968))) / _e2049) * 0.5f))), _e1913, (((_e2009 + (((_e424 * _e1988) + (_e425 * _e1995)) + (_e426 * _e2002))) / _e2049) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e2066, _e1892, select(_e1907, 1f, (_e1907 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1892;
                    }
                    let _e2071 = vis_u002e_sroa_u002e_0_u002e_0_;
                    _33_u002e_sroa_u002e_0_u002e_0_ = (_e1660 * _e2071);
                    _33_u002e_sroa_u002e_10_u002e_0_ = (_e1661 * _e2071);
                    _33_u002e_sroa_u002e_18_u002e_0_ = (_e1662 * _e2071);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_0_ = _e1660;
                    _33_u002e_sroa_u002e_10_u002e_0_ = _e1661;
                    _33_u002e_sroa_u002e_18_u002e_0_ = _e1662;
                }
                let _e2082 = _33_u002e_sroa_u002e_0_u002e_0_;
                let _e2084 = _33_u002e_sroa_u002e_10_u002e_0_;
                let _e2086 = _33_u002e_sroa_u002e_18_u002e_0_;
                let _e2088 = (_e1341 + 19u);
                let _e2091 = storage_0_20_[_e2088];
                if !((bitcast<f32>(_e2091) >= 0f)) {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2082;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2084;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2086;
                } else {
                    if !((_e1666 <= 0.5f)) {
                        _33_u002e_sroa_u002e_0_u002e_1_ = _e2082;
                        _33_u002e_sroa_u002e_10_u002e_1_ = _e2084;
                        _33_u002e_sroa_u002e_18_u002e_1_ = _e2086;
                    } else {
                        let _e2109 = storage_0_20_[(_e1341 + 20u)];
                        let _e2115 = storage_0_20_[(_e1341 + 24u)];
                        let _e2121 = storage_0_20_[(_e1341 + 28u)];
                        let _e2127 = storage_0_20_[(_e1341 + 32u)];
                        let _e2139 = storage_0_20_[(_e1341 + 21u)];
                        let _e2145 = storage_0_20_[(_e1341 + 25u)];
                        let _e2151 = storage_0_20_[(_e1341 + 29u)];
                        let _e2157 = storage_0_20_[(_e1341 + 33u)];
                        let _e2169 = storage_0_20_[(_e1341 + 22u)];
                        let _e2175 = storage_0_20_[(_e1341 + 26u)];
                        let _e2181 = storage_0_20_[(_e1341 + 30u)];
                        let _e2187 = storage_0_20_[(_e1341 + 34u)];
                        let _e2199 = storage_0_20_[(_e1341 + 23u)];
                        let _e2205 = storage_0_20_[(_e1341 + 27u)];
                        let _e2211 = storage_0_20_[(_e1341 + 31u)];
                        let _e2217 = storage_0_20_[(_e1341 + 35u)];
                        let _e2224 = ((((_e424 * bitcast<f32>(_e2199)) + (_e425 * bitcast<f32>(_e2205))) + (_e426 * bitcast<f32>(_e2211))) + bitcast<f32>(_e2217));
                        let _e2229 = (((((((_e424 * bitcast<f32>(_e2109)) + (_e425 * bitcast<f32>(_e2115))) + (_e426 * bitcast<f32>(_e2121))) + bitcast<f32>(_e2127)) / _e2224) * 0.5f) + 0.5f);
                        let _e2234 = (0.5f - ((((((_e424 * bitcast<f32>(_e2139)) + (_e425 * bitcast<f32>(_e2145))) + (_e426 * bitcast<f32>(_e2151))) + bitcast<f32>(_e2157)) / _e2224) * 0.5f));
                        let _e2239 = storage_0_20_[(_e1341 | 3u)];
                        let _e2240 = bitcast<f32>(_e2239);
                        let _e2243 = storage_0_20_[_e2088];
                        if (_e2240 > 0f) {
                            let _e2252 = storage_0_20_[(_e1341 | 1u)];
                            let _e2258 = storage_0_20_[(_e1341 | 2u)];
                            let _e2262 = storage_0_20_[_e2088];
                            let _e2267 = (((bitcast<f32>(_e2262) - _e2240) * 0.25f) / _e2240);
                            let _e2269 = (1f - _e2267);
                            let _e2271 = select(_e2229, _e2267, (_e2229 < _e2267));
                            let _e2275 = select(_e2234, _e2267, (_e2234 < _e2267));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2275, _e2269, (_e2275 > _e2269)) * _e2240) + bitcast<f32>(_e2258));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2271, _e2269, (_e2271 > _e2269)) * _e2240) + bitcast<f32>(_e2252));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2243));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2234;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2229;
                        }
                        let _e2290 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2292 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2294 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2301 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2294, _e2292), _e2290, ((((((_e424 * bitcast<f32>(_e2169)) + (_e425 * bitcast<f32>(_e2175))) + (_e426 * bitcast<f32>(_e2181))) + bitcast<f32>(_e2187)) / _e2224) + -0.001f));
                        _33_u002e_sroa_u002e_0_u002e_1_ = (_e2082 * _e2301);
                        _33_u002e_sroa_u002e_10_u002e_1_ = (_e2084 * _e2301);
                        _33_u002e_sroa_u002e_18_u002e_1_ = (_e2086 * _e2301);
                    }
                    let _e2309 = _33_u002e_sroa_u002e_0_u002e_1_;
                    let _e2311 = _33_u002e_sroa_u002e_10_u002e_1_;
                    let _e2313 = _33_u002e_sroa_u002e_18_u002e_1_;
                    if (_e1666 > 0.5f) {
                        let _e2318 = storage_0_20_[_e1351];
                        let _e2321 = storage_0_20_[_e1356];
                        let _e2324 = storage_0_20_[_e1361];
                        let _e2326 = (_e424 - bitcast<f32>(_e2318));
                        let _e2328 = (_e425 - bitcast<f32>(_e2321));
                        let _e2330 = (_e426 - bitcast<f32>(_e2324));
                        let _e2331 = abs(_e2326);
                        let _e2332 = abs(_e2328);
                        let _e2334 = select(_e2331, _e2332, (_e2332 > _e2331));
                        let _e2335 = abs(_e2330);
                        let _e2340 = storage_0_20_[_e1534];
                        let _e2346 = select(bitcast<f32>(_e2340), 1f, (bitcast<f32>(_e2340) < 1f));
                        let _e2348 = (_e2346 + -0.1f);
                        let _e2356 = (((_e2346 / _e2348) - ((_e2346 * 0.1f) / (select(_e2334, _e2335, (_e2335 > _e2334)) * _e2348))) + -0.001f);
                        let _e2361 = storage_0_20_[(_e1341 | 3u)];
                        let _e2362 = bitcast<f32>(_e2361);
                        if (_e2362 > 0f) {
                            let _e2365 = abs(_e2326);
                            let _e2366 = abs(_e2328);
                            let _e2367 = abs(_e2330);
                            let _e2369 = select(_e2366, _e2367, (_e2367 > _e2366));
                            let _e2371 = select(_e2365, _e2369, (_e2369 > _e2365));
                            let _e2372 = -(_e2330);
                            let _e2373 = -(_e2328);
                            if ((_e2365 >= _e2366) & (_e2365 >= _e2367)) {
                                if (_e2326 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2373;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2330;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2373;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2372;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2366 >= _e2367)) {
                                    if (_e2330 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2373;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2326);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2373;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2326;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2328 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2372;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2326;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2330;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2326;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2411 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2413 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2415 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2420 = (((_e2413 / _e2371) * 0.5f) + 0.5f);
                            let _e2425 = (((_e2411 / _e2371) * 0.5f) + 0.5f);
                            let _e2430 = storage_0_20_[(_e1341 | 1u)];
                            let _e2436 = storage_0_20_[(_e1341 | 2u)];
                            let _e2440 = storage_0_20_[_e2088];
                            let _e2441 = bitcast<f32>(_e2440);
                            let _e2445 = (((_e2441 - _e2362) * 0.25f) / _e2362);
                            let _e2447 = (1f - _e2445);
                            let _e2449 = select(_e2420, _e2445, (_e2420 < _e2445));
                            let _e2453 = select(_e2425, _e2445, (_e2425 < _e2445));
                            let _e2466 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2415 * _e2441) + bitcast<f32>(_e2430)) + (select(_e2449, _e2447, (_e2449 > _e2447)) * _e2362)), ((select(_e2453, _e2447, (_e2453 > _e2447)) * _e2362) + bitcast<f32>(_e2436))), 0u, _e2356);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2466;
                        } else {
                            let _e2470 = storage_0_20_[_e2088];
                            let _e2476 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2326, _e2328, _e2330), u32(bitcast<f32>(_e2470)), _e2356);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2476;
                        }
                        let _e2479 = _0_u002e_sroa_u002e_0_u002e_0_3;
                        _33_u002e_sroa_u002e_0_u002e_2_ = (_e2309 * _e2479);
                        _33_u002e_sroa_u002e_10_u002e_2_ = (_e2311 * _e2479);
                        _33_u002e_sroa_u002e_18_u002e_2_ = (_e2313 * _e2479);
                    } else {
                        _33_u002e_sroa_u002e_0_u002e_2_ = _e2309;
                        _33_u002e_sroa_u002e_10_u002e_2_ = _e2311;
                        _33_u002e_sroa_u002e_18_u002e_2_ = _e2313;
                    }
                }
                let _e2490 = _33_u002e_sroa_u002e_0_u002e_2_;
                let _e2492 = _33_u002e_sroa_u002e_10_u002e_2_;
                let _e2494 = _33_u002e_sroa_u002e_18_u002e_2_;
                let _e2499 = storage_0_20_[(_e1341 + 7u)];
                let _e2500 = bitcast<f32>(_e2499);
                if (_e2500 < 0.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2507 = storage_0_20_[_e1341];
                    let _e2508 = bitcast<f32>(_e2507);
                    if ((_e2508 < 0.5f) | !((_e2508 < 2.5f))) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        let _e2519 = storage_0_20_[_e1590];
                        let _e2522 = storage_0_20_[_e1595];
                        let _e2525 = storage_0_20_[_e1600];
                        let _e2526 = bitcast<f32>(_e2519);
                        let _e2527 = bitcast<f32>(_e2522);
                        let _e2528 = bitcast<f32>(_e2525);
                        let _e2532 = (1f / length(vec3<f32>(_e2526, _e2527, _e2528)));
                        let _e2533 = (_e2532 * _e2526);
                        let _e2534 = (_e2532 * _e2527);
                        let _e2535 = (_e2532 * _e2528);
                        let _e2538 = storage_0_20_[_e1351];
                        let _e2541 = storage_0_20_[_e1356];
                        let _e2544 = storage_0_20_[_e1361];
                        let _e2546 = (_e424 - bitcast<f32>(_e2538));
                        let _e2548 = (_e425 - bitcast<f32>(_e2541));
                        let _e2550 = (_e426 - bitcast<f32>(_e2544));
                        let _e2552 = length(vec3<f32>(_e2546, _e2548, _e2550));
                        let _e2558 = (1f / select(_e2552, 0.000001f, (_e2552 < 0.000001f)));
                        let _e2559 = (_e2546 * _e2558);
                        let _e2560 = (_e2548 * _e2558);
                        let _e2561 = (_e2550 * _e2558);
                        let _e2567 = select(1f, 0f, (abs(_e2534) < 0.99f));
                        let _e2570 = mix(0f, 1f, _e2567);
                        let _e2573 = mix(1f, 0f, _e2567);
                        let _e2576 = mix(0f, 0f, _e2567);
                        let _e2592 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2570, _e2573, _e2576), vec3<f32>(_e2533, _e2534, _e2535)).x, cross(vec3<f32>(_e2570, _e2573, _e2576), vec3<f32>(_e2533, _e2534, _e2535)).y, cross(vec3<f32>(_e2570, _e2573, _e2576), vec3<f32>(_e2533, _e2534, _e2535)).z)));
                        let _e2593 = (cross(vec3<f32>(_e2570, _e2573, _e2576), vec3<f32>(_e2533, _e2534, _e2535)).x * _e2592);
                        let _e2594 = (cross(vec3<f32>(_e2570, _e2573, _e2576), vec3<f32>(_e2533, _e2534, _e2535)).y * _e2592);
                        let _e2595 = (cross(vec3<f32>(_e2570, _e2573, _e2576), vec3<f32>(_e2533, _e2534, _e2535)).z * _e2592);
                        let _e2625 = (atan2(dot(vec3<f32>(_e2559, _e2560, _e2561), vec3<f32>(cross(vec3<f32>(_e2533, _e2534, _e2535), vec3<f32>(_e2593, _e2594, _e2595)).x, cross(vec3<f32>(_e2533, _e2534, _e2535), vec3<f32>(_e2593, _e2594, _e2595)).y, cross(vec3<f32>(_e2533, _e2534, _e2535), vec3<f32>(_e2593, _e2594, _e2595)).z)), dot(vec3<f32>(_e2559, _e2560, _e2561), vec3<f32>(_e2593, _e2594, _e2595))) * 57.295776f);
                        let _e2631 = u32(_e2500);
                        let _e2665 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2625, (_e2625 + 360f), (_e2625 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2631 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2533, _e2534, _e2535), vec3<f32>(_e2559, _e2560, _e2561)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2631 << 4u) & 4294967168u)))), 0i);
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2665.x;
                    }
                }
                let _e2669 = _0_u002e_sroa_u002e_0_u002e_0_4;
                let _e2670 = (_e2490 * _e2669);
                let _e2671 = (_e2492 * _e2669);
                let _e2672 = (_e2494 * _e2669);
                if (_e68 == 6u) {
                    let _e2675 = storage_0_20_[_e1341];
                    let _e2676 = bitcast<f32>(_e2675);
                    let _e2679 = storage_0_20_[_e1534];
                    let _e2683 = storage_0_20_[_e2088];
                    let _e2688 = select(1f, 0f, (_e2676 < 0.5f));
                    if (((1f - _e2688) * select(1f, 0f, (bitcast<f32>(_e2679) < 0.5f))) > 0.5f) {
                        let _e2705 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2710 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2715 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2718 = dot(vec3<f32>((_e424 - _e54), (_e425 - _e58), (_e426 - _e62)), vec3<f32>(_e2705, _e2710, _e2715));
                        let _e2723 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2728 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2733 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2738 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2742 = uniform_struct_0_1_.f6_.f3_;
                        let _e2746 = select(1f, 0f, (_e2718 < _e2728));
                        let _e2750 = select(1f, 0f, (_e2718 < _e2733));
                        let _e2754 = select(1f, 0f, (_e2718 < _e2738));
                        let _e2757 = u32(((_e2746 + _e2750) + _e2754));
                        let _e2760 = mix(mix(mix(_e2728, _e2733, _e2746), _e2738, _e2750), _e2742, _e2754);
                        let _e2770 = uniform_struct_0_1_.f6_.f0_[_e2757].f0_.x;
                        let _e2777 = uniform_struct_0_1_.f6_.f0_[_e2757].f1_.x;
                        let _e2784 = uniform_struct_0_1_.f6_.f0_[_e2757].f2_.x;
                        let _e2791 = uniform_struct_0_1_.f6_.f0_[_e2757].f3_.x;
                        let _e2804 = uniform_struct_0_1_.f6_.f0_[_e2757].f0_.y;
                        let _e2811 = uniform_struct_0_1_.f6_.f0_[_e2757].f1_.y;
                        let _e2818 = uniform_struct_0_1_.f6_.f0_[_e2757].f2_.y;
                        let _e2825 = uniform_struct_0_1_.f6_.f0_[_e2757].f3_.y;
                        let _e2838 = uniform_struct_0_1_.f6_.f0_[_e2757].f0_.z;
                        let _e2845 = uniform_struct_0_1_.f6_.f0_[_e2757].f1_.z;
                        let _e2852 = uniform_struct_0_1_.f6_.f0_[_e2757].f2_.z;
                        let _e2859 = uniform_struct_0_1_.f6_.f0_[_e2757].f3_.z;
                        let _e2872 = uniform_struct_0_1_.f6_.f0_[_e2757].f0_.w;
                        let _e2879 = uniform_struct_0_1_.f6_.f0_[_e2757].f1_.w;
                        let _e2886 = uniform_struct_0_1_.f6_.f0_[_e2757].f2_.w;
                        let _e2893 = uniform_struct_0_1_.f6_.f0_[_e2757].f3_.w;
                        let _e2899 = (_e2893 + (((_e424 * _e2872) + (_e425 * _e2879)) + (_e426 * _e2886)));
                        let _e2916 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2791 + (((_e424 * _e2770) + (_e425 * _e2777)) + (_e426 * _e2784))) / _e2899) * 0.5f) + 0.5f), (0.5f - (((_e2825 + (((_e424 * _e2804) + (_e425 * _e2811)) + (_e426 * _e2818))) / _e2899) * 0.5f))), _e2757, (((_e2859 + (((_e424 * _e2838) + (_e425 * _e2845)) + (_e426 * _e2852))) / _e2899) + -0.001f));
                        if (_e2757 < 3u) {
                            let _e2921 = ((_e2760 - mix(mix(mix(_e2723, _e2728, _e2746), _e2733, _e2750), _e2738, _e2754)) * 0.08f);
                            let _e2927 = ((_e2760 - _e2718) / select(_e2921, 0.000001f, (_e2921 < 0.000001f)));
                            let _e2931 = select(_e2927, 0f, (_e2927 < 0f));
                            let _e2937 = (_e2757 + 1u);
                            let _e2944 = uniform_struct_0_1_.f6_.f0_[_e2937].f0_.x;
                            let _e2951 = uniform_struct_0_1_.f6_.f0_[_e2937].f1_.x;
                            let _e2958 = uniform_struct_0_1_.f6_.f0_[_e2937].f2_.x;
                            let _e2965 = uniform_struct_0_1_.f6_.f0_[_e2937].f3_.x;
                            let _e2978 = uniform_struct_0_1_.f6_.f0_[_e2937].f0_.y;
                            let _e2985 = uniform_struct_0_1_.f6_.f0_[_e2937].f1_.y;
                            let _e2992 = uniform_struct_0_1_.f6_.f0_[_e2937].f2_.y;
                            let _e2999 = uniform_struct_0_1_.f6_.f0_[_e2937].f3_.y;
                            let _e3012 = uniform_struct_0_1_.f6_.f0_[_e2937].f0_.z;
                            let _e3019 = uniform_struct_0_1_.f6_.f0_[_e2937].f1_.z;
                            let _e3026 = uniform_struct_0_1_.f6_.f0_[_e2937].f2_.z;
                            let _e3033 = uniform_struct_0_1_.f6_.f0_[_e2937].f3_.z;
                            let _e3046 = uniform_struct_0_1_.f6_.f0_[_e2937].f0_.w;
                            let _e3053 = uniform_struct_0_1_.f6_.f0_[_e2937].f1_.w;
                            let _e3060 = uniform_struct_0_1_.f6_.f0_[_e2937].f2_.w;
                            let _e3067 = uniform_struct_0_1_.f6_.f0_[_e2937].f3_.w;
                            let _e3073 = (_e3067 + (((_e424 * _e3046) + (_e425 * _e3053)) + (_e426 * _e3060)));
                            let _e3090 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2965 + (((_e424 * _e2944) + (_e425 * _e2951)) + (_e426 * _e2958))) / _e3073) * 0.5f) + 0.5f), (0.5f - (((_e2999 + (((_e424 * _e2978) + (_e425 * _e2985)) + (_e426 * _e2992))) / _e3073) * 0.5f))), _e2937, (((_e3033 + (((_e424 * _e3012) + (_e425 * _e3019)) + (_e426 * _e3026))) / _e3073) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e3090, _e2916, select(_e2931, 1f, (_e2931 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e2916;
                        }
                    } else {
                        if (bitcast<f32>(_e2683) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                        } else {
                            if ((_e2676 < 1.5f) & (_e2688 > 0.5f)) {
                                let _e3104 = storage_0_20_[_e1351];
                                let _e3107 = storage_0_20_[_e1356];
                                let _e3110 = storage_0_20_[_e1361];
                                let _e3112 = (_e424 - bitcast<f32>(_e3104));
                                let _e3114 = (_e425 - bitcast<f32>(_e3107));
                                let _e3116 = (_e426 - bitcast<f32>(_e3110));
                                let _e3117 = abs(_e3112);
                                let _e3118 = abs(_e3114);
                                let _e3120 = select(_e3117, _e3118, (_e3118 > _e3117));
                                let _e3121 = abs(_e3116);
                                let _e3126 = storage_0_20_[_e1534];
                                let _e3132 = select(bitcast<f32>(_e3126), 1f, (bitcast<f32>(_e3126) < 1f));
                                let _e3134 = (_e3132 + -0.1f);
                                let _e3142 = (((_e3132 / _e3134) - ((_e3132 * 0.1f) / (select(_e3120, _e3121, (_e3121 > _e3120)) * _e3134))) + -0.001f);
                                let _e3147 = storage_0_20_[(_e1341 | 3u)];
                                let _e3148 = bitcast<f32>(_e3147);
                                if (_e3148 > 0f) {
                                    let _e3151 = abs(_e3112);
                                    let _e3152 = abs(_e3114);
                                    let _e3153 = abs(_e3116);
                                    let _e3155 = select(_e3152, _e3153, (_e3153 > _e3152));
                                    let _e3157 = select(_e3151, _e3155, (_e3155 > _e3151));
                                    let _e3158 = -(_e3116);
                                    let _e3159 = -(_e3114);
                                    if ((_e3151 >= _e3152) & (_e3151 >= _e3153)) {
                                        if (_e3112 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3159;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3116;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3159;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3158;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e3152 >= _e3153)) {
                                            if (_e3116 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3159;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e3112);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3159;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3112;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e3114 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3158;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3112;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3116;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3112;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e3197 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3199 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3201 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3206 = (((_e3199 / _e3157) * 0.5f) + 0.5f);
                                    let _e3211 = (((_e3197 / _e3157) * 0.5f) + 0.5f);
                                    let _e3216 = storage_0_20_[(_e1341 | 1u)];
                                    let _e3222 = storage_0_20_[(_e1341 | 2u)];
                                    let _e3226 = storage_0_20_[_e2088];
                                    let _e3227 = bitcast<f32>(_e3226);
                                    let _e3231 = (((_e3227 - _e3148) * 0.25f) / _e3148);
                                    let _e3233 = (1f - _e3231);
                                    let _e3235 = select(_e3206, _e3231, (_e3206 < _e3231));
                                    let _e3239 = select(_e3211, _e3231, (_e3211 < _e3231));
                                    let _e3252 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3201 * _e3227) + bitcast<f32>(_e3216)) + (select(_e3235, _e3233, (_e3235 > _e3233)) * _e3148)), ((select(_e3239, _e3233, (_e3239 > _e3233)) * _e3148) + bitcast<f32>(_e3222))), 0u, _e3142);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3252;
                                } else {
                                    let _e3256 = storage_0_20_[_e2088];
                                    let _e3262 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e3112, _e3114, _e3116), u32(bitcast<f32>(_e3256)), _e3142);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3262;
                                }
                            } else {
                                let _e3268 = storage_0_20_[(_e1341 + 20u)];
                                let _e3274 = storage_0_20_[(_e1341 + 24u)];
                                let _e3280 = storage_0_20_[(_e1341 + 28u)];
                                let _e3286 = storage_0_20_[(_e1341 + 32u)];
                                let _e3298 = storage_0_20_[(_e1341 + 21u)];
                                let _e3304 = storage_0_20_[(_e1341 + 25u)];
                                let _e3310 = storage_0_20_[(_e1341 + 29u)];
                                let _e3316 = storage_0_20_[(_e1341 + 33u)];
                                let _e3328 = storage_0_20_[(_e1341 + 22u)];
                                let _e3334 = storage_0_20_[(_e1341 + 26u)];
                                let _e3340 = storage_0_20_[(_e1341 + 30u)];
                                let _e3346 = storage_0_20_[(_e1341 + 34u)];
                                let _e3358 = storage_0_20_[(_e1341 + 23u)];
                                let _e3364 = storage_0_20_[(_e1341 + 27u)];
                                let _e3370 = storage_0_20_[(_e1341 + 31u)];
                                let _e3376 = storage_0_20_[(_e1341 + 35u)];
                                let _e3383 = ((((_e424 * bitcast<f32>(_e3358)) + (_e425 * bitcast<f32>(_e3364))) + (_e426 * bitcast<f32>(_e3370))) + bitcast<f32>(_e3376));
                                let _e3388 = (((((((_e424 * bitcast<f32>(_e3268)) + (_e425 * bitcast<f32>(_e3274))) + (_e426 * bitcast<f32>(_e3280))) + bitcast<f32>(_e3286)) / _e3383) * 0.5f) + 0.5f);
                                let _e3393 = (0.5f - ((((((_e424 * bitcast<f32>(_e3298)) + (_e425 * bitcast<f32>(_e3304))) + (_e426 * bitcast<f32>(_e3310))) + bitcast<f32>(_e3316)) / _e3383) * 0.5f));
                                let _e3398 = storage_0_20_[(_e1341 | 3u)];
                                let _e3399 = bitcast<f32>(_e3398);
                                let _e3402 = storage_0_20_[_e2088];
                                if (_e3399 > 0f) {
                                    let _e3411 = storage_0_20_[(_e1341 | 1u)];
                                    let _e3417 = storage_0_20_[(_e1341 | 2u)];
                                    let _e3421 = storage_0_20_[_e2088];
                                    let _e3426 = (((bitcast<f32>(_e3421) - _e3399) * 0.25f) / _e3399);
                                    let _e3428 = (1f - _e3426);
                                    let _e3430 = select(_e3388, _e3426, (_e3388 < _e3426));
                                    let _e3434 = select(_e3393, _e3426, (_e3393 < _e3426));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3434, _e3428, (_e3434 > _e3428)) * _e3399) + bitcast<f32>(_e3417));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3430, _e3428, (_e3430 > _e3428)) * _e3399) + bitcast<f32>(_e3411));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3402));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3393;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3388;
                                }
                                let _e3449 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3451 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3453 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3460 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3453, _e3451), _e3449, ((((((_e424 * bitcast<f32>(_e3328)) + (_e425 * bitcast<f32>(_e3334))) + (_e426 * bitcast<f32>(_e3340))) + bitcast<f32>(_e3346)) / _e3383) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3460;
                            }
                        }
                    }
                    let _e3463 = _0_u002e_sroa_u002e_0_u002e_0_5;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3463, _e1310, (_e1310 < _e3463));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1310;
                }
                let _e3469 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3469;
                let _e3473 = storage_0_20_[_e1341];
                let _e3474 = bitcast<f32>(_e3473);
                let _e3477 = storage_0_20_[_e1341];
                let _e3478 = bitcast<f32>(_e3477);
                let _e3481 = storage_0_20_[_e1351];
                let _e3484 = storage_0_20_[_e1356];
                let _e3487 = storage_0_20_[_e1361];
                if (_e3478 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3481);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3484);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3487);
                } else {
                    let _e3500 = storage_0_20_[(_e1341 | 1u)];
                    let _e3501 = bitcast<f32>(_e3500);
                    let _e3506 = storage_0_20_[(_e1341 | 2u)];
                    let _e3507 = bitcast<f32>(_e3506);
                    let _e3512 = storage_0_20_[(_e1341 | 3u)];
                    let _e3513 = bitcast<f32>(_e3512);
                    if (_e3478 < 4f) {
                        let _e3518 = storage_0_20_[_e1590];
                        let _e3521 = storage_0_20_[_e1595];
                        let _e3524 = storage_0_20_[_e1600];
                        let _e3525 = bitcast<f32>(_e3518);
                        let _e3526 = bitcast<f32>(_e3521);
                        let _e3527 = bitcast<f32>(_e3524);
                        let _e3531 = (1f / length(vec3<f32>(_e3525, _e3526, _e3527)));
                        let _e3532 = (_e3531 * _e3525);
                        let _e3533 = (_e3531 * _e3526);
                        let _e3534 = (_e3531 * _e3527);
                        let _e3537 = storage_0_20_[_e1633];
                        let _e3538 = bitcast<f32>(_e3537);
                        let _e3541 = storage_0_20_[_e1627];
                        let _e3542 = bitcast<f32>(_e3541);
                        let _e3543 = bitcast<f32>(_e3481);
                        let _e3544 = bitcast<f32>(_e3484);
                        let _e3545 = bitcast<f32>(_e3487);
                        let _e3546 = (_e424 - _e3543);
                        let _e3547 = (_e425 - _e3544);
                        let _e3548 = (_e426 - _e3545);
                        let _e3552 = (1f / length(vec3<f32>(_e3501, _e3507, _e3513)));
                        let _e3553 = (_e3552 * _e3501);
                        let _e3554 = (_e3552 * _e3507);
                        let _e3555 = (_e3552 * _e3513);
                        let _e3560 = clamp(dot(vec3<f32>(_e3546, _e3547, _e3548), vec3<f32>(_e3532, _e3533, _e3534)), -(_e3538), _e3538);
                        let _e3565 = clamp(dot(vec3<f32>(_e3546, _e3547, _e3548), vec3<f32>(_e3553, _e3554, _e3555)), -(_e3542), _e3542);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3532 * _e3560) + (_e3553 * _e3565)) + _e3543);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3533 * _e3560) + (_e3554 * _e3565)) + _e3544);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3534 * _e3560) + (_e3555 * _e3565)) + _e3545);
                    } else {
                        let _e3583 = storage_0_20_[_e1633];
                        let _e3587 = (1f / length(vec3<f32>(_e3501, _e3507, _e3513)));
                        let _e3588 = (_e3587 * _e3501);
                        let _e3589 = (_e3587 * _e3507);
                        let _e3590 = (_e3587 * _e3513);
                        let _e3591 = bitcast<f32>(_e3481);
                        let _e3592 = bitcast<f32>(_e3484);
                        let _e3593 = bitcast<f32>(_e3487);
                        let _e3594 = (_e424 - _e3591);
                        let _e3595 = (_e425 - _e3592);
                        let _e3596 = (_e426 - _e3593);
                        let _e3599 = dot(vec3<f32>(_e3594, _e3595, _e3596), vec3<f32>(_e3588, _e3589, _e3590));
                        let _e3603 = (_e3594 - (_e3599 * _e3588));
                        let _e3604 = (_e3595 - (_e3599 * _e3589));
                        let _e3605 = (_e3596 - (_e3599 * _e3590));
                        let _e3607 = length(vec3<f32>(_e3603, _e3604, _e3605));
                        if (_e3607 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3583) / _e3607), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3618 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3603 * _e3618) + _e3591);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3604 * _e3618) + _e3592);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3605 * _e3618) + _e3593);
                    }
                }
                let _e3629 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3631 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3633 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3634 = (_e3629 - _e424);
                let _e3635 = (_e3631 - _e425);
                let _e3636 = (_e3633 - _e426);
                let _e3638 = length(vec3<f32>(_e3634, _e3635, _e3636));
                let _e3644 = (1f / select(_e3638, 0.000001f, (_e3638 < 0.000001f)));
                let _e3652 = select(1f, 0f, (_e3474 < 0.5f));
                let _e3655 = storage_0_20_[_e1590];
                let _e3658 = storage_0_20_[_e1595];
                let _e3661 = storage_0_20_[_e1600];
                let _e3662 = bitcast<f32>(_e3655);
                let _e3663 = bitcast<f32>(_e3658);
                let _e3664 = bitcast<f32>(_e3661);
                let _e3668 = (1f / length(vec3<f32>(_e3662, _e3663, _e3664)));
                let _e3677 = storage_0_20_[_e1341];
                let _e3678 = bitcast<f32>(_e3677);
                if (_e3678 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3687 = storage_0_20_[_e1633];
                    let _e3688 = bitcast<f32>(_e3687);
                    if (_e3678 < 4f) {
                        let _e3691 = storage_0_20_[_e1627];
                        let _e3692 = bitcast<f32>(_e3691);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3688 * _e3688) + (_e3692 * _e3692)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3688;
                    }
                }
                let _e3700 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3703 = (!((_e3474 < 2.5f)) & (_e3700 < 0.000001f));
                let _e3710 = mix(select((_e3668 * _e3662), 0f, _e3703), (_e3634 * _e3644), _e3652);
                let _e3711 = mix(select((_e3668 * _e3663), 0f, _e3703), (_e3635 * _e3644), _e3652);
                let _e3712 = mix(select((_e3668 * _e3664), 1f, _e3703), (_e3636 * _e3644), _e3652);
                let _e3716 = (1f / length(vec3<f32>(_e3710, _e3711, _e3712)));
                let _e3717 = (_e3710 * _e3716);
                let _e3718 = (_e3711 * _e3716);
                let _e3719 = (_e3712 * _e3716);
                let _e3722 = storage_0_20_[_e1341];
                let _e3723 = bitcast<f32>(_e3722);
                if (_e3723 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3732 = storage_0_20_[_e1633];
                    let _e3733 = bitcast<f32>(_e3732);
                    if (_e3723 < 4f) {
                        let _e3736 = storage_0_20_[_e1627];
                        let _e3737 = bitcast<f32>(_e3736);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3733 * _e3733) + (_e3737 * _e3737)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3733;
                    }
                }
                let _e3745 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3745 <= 0f)) {
                    let _e3751 = storage_0_20_[_e1341];
                    let _e3752 = bitcast<f32>(_e3751);
                    let _e3755 = storage_0_20_[_e1351];
                    let _e3758 = storage_0_20_[_e1356];
                    let _e3761 = storage_0_20_[_e1361];
                    if (_e3752 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3755);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3758);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3761);
                    } else {
                        let _e3774 = storage_0_20_[(_e1341 | 1u)];
                        let _e3775 = bitcast<f32>(_e3774);
                        let _e3780 = storage_0_20_[(_e1341 | 2u)];
                        let _e3781 = bitcast<f32>(_e3780);
                        let _e3786 = storage_0_20_[(_e1341 | 3u)];
                        let _e3787 = bitcast<f32>(_e3786);
                        if (_e3752 < 4f) {
                            let _e3792 = storage_0_20_[_e1590];
                            let _e3795 = storage_0_20_[_e1595];
                            let _e3798 = storage_0_20_[_e1600];
                            let _e3799 = bitcast<f32>(_e3792);
                            let _e3800 = bitcast<f32>(_e3795);
                            let _e3801 = bitcast<f32>(_e3798);
                            let _e3805 = (1f / length(vec3<f32>(_e3799, _e3800, _e3801)));
                            let _e3806 = (_e3805 * _e3799);
                            let _e3807 = (_e3805 * _e3800);
                            let _e3808 = (_e3805 * _e3801);
                            let _e3811 = storage_0_20_[_e1633];
                            let _e3812 = bitcast<f32>(_e3811);
                            let _e3815 = storage_0_20_[_e1627];
                            let _e3816 = bitcast<f32>(_e3815);
                            let _e3817 = bitcast<f32>(_e3755);
                            let _e3818 = bitcast<f32>(_e3758);
                            let _e3819 = bitcast<f32>(_e3761);
                            let _e3820 = (_e424 - _e3817);
                            let _e3821 = (_e425 - _e3818);
                            let _e3822 = (_e426 - _e3819);
                            let _e3826 = (1f / length(vec3<f32>(_e3775, _e3781, _e3787)));
                            let _e3827 = (_e3826 * _e3775);
                            let _e3828 = (_e3826 * _e3781);
                            let _e3829 = (_e3826 * _e3787);
                            let _e3834 = clamp(dot(vec3<f32>(_e3820, _e3821, _e3822), vec3<f32>(_e3806, _e3807, _e3808)), -(_e3812), _e3812);
                            let _e3839 = clamp(dot(vec3<f32>(_e3820, _e3821, _e3822), vec3<f32>(_e3827, _e3828, _e3829)), -(_e3816), _e3816);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3806 * _e3834) + (_e3827 * _e3839)) + _e3817);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3807 * _e3834) + (_e3828 * _e3839)) + _e3818);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3808 * _e3834) + (_e3829 * _e3839)) + _e3819);
                        } else {
                            let _e3857 = storage_0_20_[_e1633];
                            let _e3861 = (1f / length(vec3<f32>(_e3775, _e3781, _e3787)));
                            let _e3862 = (_e3861 * _e3775);
                            let _e3863 = (_e3861 * _e3781);
                            let _e3864 = (_e3861 * _e3787);
                            let _e3865 = bitcast<f32>(_e3755);
                            let _e3866 = bitcast<f32>(_e3758);
                            let _e3867 = bitcast<f32>(_e3761);
                            let _e3868 = (_e424 - _e3865);
                            let _e3869 = (_e425 - _e3866);
                            let _e3870 = (_e426 - _e3867);
                            let _e3873 = dot(vec3<f32>(_e3868, _e3869, _e3870), vec3<f32>(_e3862, _e3863, _e3864));
                            let _e3877 = (_e3868 - (_e3873 * _e3862));
                            let _e3878 = (_e3869 - (_e3873 * _e3863));
                            let _e3879 = (_e3870 - (_e3873 * _e3864));
                            let _e3881 = length(vec3<f32>(_e3877, _e3878, _e3879));
                            if (_e3881 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3857) / _e3881), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3892 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3877 * _e3892) + _e3865);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3878 * _e3892) + _e3866);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3879 * _e3892) + _e3867);
                        }
                    }
                    let _e3903 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3905 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3907 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3912 = length(vec3<f32>((_e3903 - _e424), (_e3905 - _e425), (_e3907 - _e426)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3745 / select(_e3912, 0.000001f, (_e3912 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3925 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3930 = ((_e434 + _e3717) + 0f);
                let _e3932 = ((_e435 + _e3718) + 0f);
                let _e3934 = ((_e436 + _e3719) + 0.000001f);
                let _e3938 = (1f / length(vec3<f32>(_e3930, _e3932, _e3934)));
                let _e3939 = (_e3930 * _e3938);
                let _e3940 = (_e3932 * _e3938);
                let _e3941 = (_e3934 * _e3938);
                let _e3944 = dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e3717, _e3718, _e3719));
                let _e3948 = select(_e3944, 0.000001f, (_e3944 < 0.000001f));
                if (_e3948 > 0.000001f) {
                    let _e3951 = (_e807 + _e3925);
                    let _e3955 = select(1f, _e3951, (_e3951 < 1f));
                    let _e3958 = dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e3939, _e3940, _e3941));
                    let _e3962 = select(_e3958, 0.000001f, (_e3958 < 0.000001f));
                    let _e3965 = dot(vec3<f32>(_e434, _e435, _e436), vec3<f32>(_e3939, _e3940, _e3941));
                    let _e3969 = select(_e3965, 0.000001f, (_e3965 < 0.000001f));
                    let _e3970 = mix(_e1187, _e1051, _e30.y);
                    let _e3971 = mix(_e1187, _e1052, _e30.y);
                    let _e3972 = mix(_e1187, _e1053, _e30.y);
                    let _e3976 = pow(abs(0.85714287f), 5f);
                    let _e3980 = select(_e3976, -(_e3976), (0.85714287f < 0f));
                    let _e3982 = (1f - _e3970);
                    let _e3984 = (_e3970 + (_e3982 * _e3980));
                    let _e3986 = (1f - _e3971);
                    let _e3988 = (_e3971 + (_e3986 * _e3980));
                    let _e3990 = (1f - _e3972);
                    let _e3992 = (_e3972 + (_e3990 * _e3980));
                    let _e3997 = (1f - _e3969);
                    let _e4008 = ((_e3969 * pow(abs(_e3997), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4011 = pow(abs(_e3997), 5f);
                    let _e4015 = select(_e4011, -(_e4011), (_e3997 < 0f));
                    let _e4037 = mix(_e1187, _e1051, _e30.y);
                    let _e4038 = mix(_e1187, _e1052, _e30.y);
                    let _e4039 = mix(_e1187, _e1053, _e30.y);
                    let _e4043 = pow(abs(0.85714287f), 5f);
                    let _e4047 = select(_e4043, -(_e4043), (0.85714287f < 0f));
                    let _e4049 = (1f - _e4037);
                    let _e4051 = (_e4037 + (_e4049 * _e4047));
                    let _e4053 = (1f - _e4038);
                    let _e4055 = (_e4038 + (_e4053 * _e4047));
                    let _e4057 = (1f - _e4039);
                    let _e4059 = (_e4039 + (_e4057 * _e4047));
                    let _e4073 = ((_e3969 * pow(abs(_e3997), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4076 = pow(abs(_e3997), 5f);
                    let _e4080 = select(_e4076, -(_e4076), (_e3997 < 0f));
                    let _e4102 = (_e3955 * _e3955);
                    let _e4104 = (_e4102 * sqrt(_e1197));
                    let _e4107 = (_e1192 * (_e4102 * sqrt(_e1197)));
                    let _e4110 = dot(vec3<f32>(_e3939, _e3940, _e3941), vec3<f32>(_e840, _e841, _e842));
                    let _e4113 = dot(vec3<f32>(_e3939, _e3940, _e3941), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                    let _e4115 = (_e4104 * _e4104);
                    let _e4118 = (_e4107 * _e4107);
                    let _e4121 = (_e3962 * _e3962);
                    let _e4122 = (_e4121 + (((_e4110 * _e4110) / _e4115) + ((_e4113 * _e4113) / _e4118)));
                    let _e4129 = (1f / (_e4122 * (((_e4104 * 3.1415927f) * _e4107) * _e4122)));
                    let _e4132 = dot(vec3<f32>(_e434, _e435, _e436), vec3<f32>(_e840, _e841, _e842));
                    let _e4135 = dot(vec3<f32>(_e434, _e435, _e436), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                    let _e4138 = dot(vec3<f32>(_e3717, _e3718, _e3719), vec3<f32>(_e840, _e841, _e842));
                    let _e4141 = dot(vec3<f32>(_e3717, _e3718, _e3719), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                    let _e4147 = (_e3948 * _e3948);
                    let _e4167 = (0.5f / max(((_e443 * sqrt(max((_e4147 + ((_e4115 * (_e4138 * _e4138)) + (_e4118 * (_e4141 * _e4141)))), 0.000001f))) + (_e3948 * sqrt(max((_e971 + ((_e4115 * (_e4132 * _e4132)) + (_e4118 * (_e4135 * _e4135)))), 0.000001f)))), 0.000001f));
                    let _e4184 = select(_e3955, _e1179, (_e3955 < _e1179));
                    let _e4188 = (1f / length(vec3<f32>(_e1201, _e1202, _e1203)));
                    let _e4195 = (_e3717 - (_e265 * _e3948));
                    let _e4196 = (_e3718 - (_e266 * _e3948));
                    let _e4197 = (_e3719 - (_e267 * _e3948));
                    let _e4201 = (1f / length(vec3<f32>(_e4195, _e4196, _e4197)));
                    let _e4207 = dot(vec3<f32>((_e1201 * _e4188), (_e1202 * _e4188), (_e1203 * _e4188)), vec3<f32>((_e4195 * _e4201), (_e4196 * _e4201), (_e4197 * _e4201)));
                    let _e4214 = max((_e4184 * _e4184), 0.000001f);
                    let _e4215 = (_e4214 * _e4214);
                    let _e4228 = acos(max(_e443, 0f));
                    let _e4231 = acos(max(_e3948, 0f));
                    let _e4255 = (max((1f - dot(vec3<f32>((max(((_e3970 + (_e3982 * _e4015)) - ((_e3984 - (_e3984 * _e1188)) * _e4008)), 0f) * _e1042), (max(((_e3971 + (_e3986 * _e4015)) - ((_e3988 - (_e3988 * _e1189)) * _e4008)), 0f) * _e1042), (max(((_e3972 + (_e3990 * _e4015)) - ((_e3992 - (_e3992 * _e1190)) * _e4008)), 0f) * _e1042)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4215 * 0.5f) / (_e4215 + 0.57f))) + (tan(min(_e4228, _e4231)) * ((((_e4215 * 0.45f) / (_e4215 + 0.09f)) * select(0f, _e4207, (_e4207 > 0f))) * sin(max(_e4228, _e4231))))) * 0.31830987f));
                    let _e4268 = (_e1134 * ((_e1028 * ((((max(((_e4037 + (_e4049 * _e4080)) - ((_e4051 - (_e4051 * _e1188)) * _e4073)), 0f) * _e1042) * _e4129) * _e4167) * _e1041)) + (_e1028 * (((_e20.x * _e87) * _e4255) * _e1041))));
                    let _e4269 = (_e1136 * ((_e1033 * ((((max(((_e4038 + (_e4053 * _e4080)) - ((_e4055 - (_e4055 * _e1189)) * _e4073)), 0f) * _e1042) * _e4129) * _e4167) * _e1041)) + (_e1033 * (((_e20.y * _e87) * _e4255) * _e1041))));
                    let _e4270 = (_e1138 * ((_e1038 * ((((max(((_e4039 + (_e4057 * _e4080)) - ((_e4059 - (_e4059 * _e1190)) * _e4073)), 0f) * _e1042) * _e4129) * _e4167) * _e1041)) + (_e1038 * (((_e20.z * _e87) * _e4255) * _e1041))));
                    if (_e68 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1324;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1322;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1320;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1318;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1316;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1314;
                    } else {
                        let _e4277 = mix(_e1187, _e1051, _e30.y);
                        let _e4278 = mix(_e1187, _e1052, _e30.y);
                        let _e4279 = mix(_e1187, _e1053, _e30.y);
                        let _e4283 = pow(abs(0.85714287f), 5f);
                        let _e4287 = select(_e4283, -(_e4283), (0.85714287f < 0f));
                        let _e4289 = (1f - _e4277);
                        let _e4291 = (_e4277 + (_e4289 * _e4287));
                        let _e4293 = (1f - _e4278);
                        let _e4295 = (_e4278 + (_e4293 * _e4287));
                        let _e4297 = (1f - _e4279);
                        let _e4299 = (_e4279 + (_e4297 * _e4287));
                        let _e4313 = ((_e3969 * pow(abs(_e3997), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4316 = pow(abs(_e3997), 5f);
                        let _e4320 = select(_e4316, -(_e4316), (_e3997 < 0f));
                        let _e4343 = (_e4102 * sqrt(_e1197));
                        let _e4346 = (_e1192 * (_e4102 * sqrt(_e1197)));
                        let _e4349 = dot(vec3<f32>(_e3939, _e3940, _e3941), vec3<f32>(_e840, _e841, _e842));
                        let _e4352 = dot(vec3<f32>(_e3939, _e3940, _e3941), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                        let _e4354 = (_e4343 * _e4343);
                        let _e4357 = (_e4346 * _e4346);
                        let _e4360 = (_e4121 + (((_e4349 * _e4349) / _e4354) + ((_e4352 * _e4352) / _e4357)));
                        let _e4367 = (1f / (_e4360 * (((_e4343 * 3.1415927f) * _e4346) * _e4360)));
                        let _e4370 = dot(vec3<f32>(_e434, _e435, _e436), vec3<f32>(_e840, _e841, _e842));
                        let _e4373 = dot(vec3<f32>(_e434, _e435, _e436), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                        let _e4376 = dot(vec3<f32>(_e3717, _e3718, _e3719), vec3<f32>(_e840, _e841, _e842));
                        let _e4379 = dot(vec3<f32>(_e3717, _e3718, _e3719), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                        let _e4404 = (0.5f / max(((_e443 * sqrt(max((_e4147 + ((_e4354 * (_e4376 * _e4376)) + (_e4357 * (_e4379 * _e4379)))), 0.000001f))) + (_e3948 * sqrt(max((_e971 + ((_e4354 * (_e4370 * _e4370)) + (_e4357 * (_e4373 * _e4373)))), 0.000001f)))), 0.000001f));
                        let _e4420 = (_e1134 * (_e1028 * ((((max(((_e4277 + (_e4289 * _e4320)) - ((_e4291 - (_e4291 * _e1188)) * _e4313)), 0f) * _e1042) * _e4367) * _e4404) * _e1041)));
                        let _e4421 = (_e1136 * (_e1033 * ((((max(((_e4278 + (_e4293 * _e4320)) - ((_e4295 - (_e4295 * _e1189)) * _e4313)), 0f) * _e1042) * _e4367) * _e4404) * _e1041)));
                        let _e4422 = (_e1138 * (_e1038 * ((((max(((_e4279 + (_e4297 * _e4320)) - ((_e4299 - (_e4299 * _e1190)) * _e4313)), 0f) * _e1042) * _e4367) * _e4404) * _e1041)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1324 + (_e2670 * (_e3948 * _e4420)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1322 + (_e2671 * (_e3948 * _e4421)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1320 + (_e2672 * (_e3948 * _e4422)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1318 + (_e2670 * (_e3948 * (_e4268 - _e4420))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1316 + (_e2671 * (_e3948 * (_e4269 - _e4421))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1314 + (_e2672 * (_e3948 * (_e4270 - _e4422))));
                    }
                    let _e4451 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4453 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4455 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4457 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4459 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4461 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e1059 {
                        let _e4464 = pow(abs(_e3997), 5f);
                        let _e4472 = (_e1211 * sqrt(_e1218));
                        let _e4475 = (_e1213 * (_e1211 * sqrt(_e1218)));
                        let _e4478 = dot(vec3<f32>(_e3939, _e3940, _e3941), vec3<f32>(_e840, _e841, _e842));
                        let _e4481 = dot(vec3<f32>(_e3939, _e3940, _e3941), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                        let _e4483 = (_e4472 * _e4472);
                        let _e4486 = (_e4475 * _e4475);
                        let _e4489 = (_e4121 + (((_e4478 * _e4478) / _e4483) + ((_e4481 * _e4481) / _e4486)));
                        let _e4499 = dot(vec3<f32>(_e434, _e435, _e436), vec3<f32>(_e840, _e841, _e842));
                        let _e4502 = dot(vec3<f32>(_e434, _e435, _e436), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                        let _e4505 = dot(vec3<f32>(_e3717, _e3718, _e3719), vec3<f32>(_e840, _e841, _e842));
                        let _e4508 = dot(vec3<f32>(_e3717, _e3718, _e3719), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e840, _e841, _e842)).z));
                        let _e4535 = ((_e1208 + ((1f - _e1208) * select(_e4464, -(_e4464), (_e3997 < 0f)))) * ((1f / (_e4489 * (((_e4472 * 3.1415927f) * _e4475) * _e4489))) * (0.5f / max(((_e443 * sqrt(max((_e4147 + ((_e4483 * (_e4505 * _e4505)) + (_e4486 * (_e4508 * _e4508)))), 0.000001f))) + (_e3948 * sqrt(max((_e971 + ((_e4483 * (_e4499 * _e4499)) + (_e4486 * (_e4502 * _e4502)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4535 * bitcast<f32>(_e700)) * _e1039);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4535 * bitcast<f32>(_e705)) * _e1039);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4535 * bitcast<f32>(_e710)) * _e1039);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4552 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4554 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4556 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1222 <= 0f)) {
                        let _e4559 = (((_e1227 + -1f) * _e4121) + 1f);
                        let _e4580 = ((_e3969 * ((1f / ((_e1227 * (((1f / _e443) + (1f / _e3948)) + -2f)) + 1f)) * (_e1227 / ((_e4559 * _e4559) * 3.1415927f)))) / max(((_e443 * 4f) * _e3948), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4580 * bitcast<f32>(_e665)) * _e1222);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4580 * bitcast<f32>(_e670)) * _e1222);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4580 * bitcast<f32>(_e675)) * _e1222);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4597 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4599 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4601 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1237 <= 0f)) {
                        let _e4603 = ((_e807 * _e807) * sqrt(_e1197));
                        if !((_e1238 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e575), 0.000001f))) / _e1238);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e580), 0.000001f))) / _e1238);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e585), 0.000001f))) / _e1238);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4623 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4625 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4627 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4630 = pow(abs(_e1260), 5f);
                        let _e4639 = (_e4603 * _e4603);
                        let _e4644 = ((_e4121 * (_e4639 + -1f)) + 1f);
                        let _e4650 = (1f - _e4639);
                        let _e4669 = ((1f - (_e1187 + ((1f - _e1187) * select(_e4630, -(_e4630), (_e1260 < 0f))))) * ((_e4639 / (_e4644 * (_e4644 * 3.1415927f))) * (0.5f / max(((_e443 * sqrt(max((_e4639 + (_e4147 * _e4650)), 0.000001f))) + (_e3948 * sqrt(max((_e4639 + (_e971 * _e4650)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1238 * -(_e4623))) * _e4669) * bitcast<f32>(_e575)) * _e1237);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1238 * -(_e4625))) * _e4669) * bitcast<f32>(_e580)) * _e1237);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1238 * -(_e4627))) * _e4669) * bitcast<f32>(_e585)) * _e1237);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4698 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4700 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4702 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1043 <= 0f)) {
                        let _e4707 = length(vec3<f32>((_e1201 - _e4195), (_e1202 - _e4196), (_e1203 - _e4197)));
                        let _e4709 = sqrt(3f);
                        let _e4732 = -(_e4707);
                        let _e4740 = (max(((clamp(((_e443 * _e3948) + (((_e975 + max((1f - _e4147), 0f)) - (_e4707 * _e4707)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e625)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1271 * bitcast<f32>(_e620)), 0.000001f)) * _e4709) * _e4732)) * _e4740) * _e1054) * _e1043);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1271 * bitcast<f32>(_e645)), 0.000001f)) * _e4709) * _e4732)) * _e4740) * _e1055) * _e1043);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1271 * bitcast<f32>(_e650)), 0.000001f)) * _e4709) * _e4732)) * _e4740) * _e1056) * _e1043);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4760 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4762 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4764 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1330 + (_e2670 * (_e3948 * (((_e4268 + _e4552) + (_e4597 + _e4698)) + _e4760))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1328 + (_e2671 * (_e3948 * (((_e4269 + _e4554) + (_e4599 + _e4700)) + _e4762))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1326 + (_e2672 * (_e3948 * (((_e4270 + _e4556) + (_e4601 + _e4702)) + _e4764))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4451;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4453;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4455;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4457;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4459;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4461;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1330;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1328;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1326;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1324;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1322;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1320;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1318;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1316;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1314;
                }
                let _e4805 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4805;
                let _e4808 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4808;
                let _e4811 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4811;
                let _e4814 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4814;
                let _e4817 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4817;
                let _e4820 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4820;
                let _e4823 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4823;
                let _e4826 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4826;
                let _e4829 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4829;
                let _e4832 = (_e1312 + 1u);
                if (_e4832 == _e1148) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4805;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4808;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4811;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4814;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4817;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4820;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4823;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4826;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4829;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3469;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3469;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4832;
                    diff_acc_u002e_sroa_u002e_9_ = _e4829;
                    diff_acc_u002e_sroa_u002e_6_ = _e4826;
                    diff_acc_u002e_sroa_u002e_0_ = _e4823;
                    spec_acc_u002e_sroa_u002e_9_ = _e4820;
                    spec_acc_u002e_sroa_u002e_6_ = _e4817;
                    spec_acc_u002e_sroa_u002e_0_ = _e4814;
                    lo_u002e_sroa_u002e_9_ = _e4811;
                    lo_u002e_sroa_u002e_6_ = _e4808;
                    lo_u002e_sroa_u002e_0_ = _e4805;
                    continue;
                }
            }
        }
        let _e4894 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4896 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4898 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4900 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4902 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4904 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4906 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4908 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4910 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4912 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4922 = uniform_struct_0_1_.f0_.x;
        let _e4926 = uniform_struct_0_1_.f0_.y;
        let _e4930 = uniform_struct_0_1_.f0_.z;
        let _e4934 = (_e50 * (mix(_e20.x, (_e20.x * _e1042), _e30.y) * _e4922));
        let _e4935 = (_e50 * (mix(_e20.y, (_e20.y * _e1042), _e30.y) * _e4926));
        let _e4936 = (_e50 * (mix(_e20.z, (_e20.z * _e1042), _e30.y) * _e4930));
        let _e4937 = bitcast<f32>(_e735);
        if !((_e4937 <= 0f)) {
            let _e4941 = ((_e36.x * bitcast<f32>(_e740)) * _e4937);
            let _e4942 = ((_e36.y * bitcast<f32>(_e745)) * _e4937);
            let _e4943 = ((_e30.z * bitcast<f32>(_e750)) * _e4937);
            let _e4945 = (1f - _e443);
            let _e4948 = pow(abs(_e4945), 5f);
            let _e4958 = ((1f - _e1039) + ((1f - select(_e4948, -(_e4948), (_e4945 < 0f))) * _e1039));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4941 + ((((_e4941 * bitcast<f32>(_e700)) * _e4958) - _e4941) * _e1039));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4942 + ((((_e4942 * bitcast<f32>(_e705)) * _e4958) - _e4942) * _e1039));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4943 + ((((_e4943 * bitcast<f32>(_e710)) * _e4958) - _e4943) * _e1039));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4987 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4989 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4991 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4992 = bitcast<f32>(_e530);
        let _e4997 = ((_e4992 + -1f) / (_e4992 + 1f));
        let _e4998 = (_e4997 * _e4997);
        let _e5006 = (dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e434, _e435, _e436)) * 2f);
        let _e5015 = uniform_struct_0_1_.f4_;
        let _e5020 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e265 * _e5006) - _e434), ((_e266 * _e5006) - _e435), ((_e267 * _e5006) - _e436)), (_e807 * _e5015));
        let _e5026 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e265, _e266, _e267));
        let _e5032 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e443, _e807));
        let _e5037 = uniform_struct_0_1_.f3_;
        let _e5044 = (_e5020.x * ((mix(_e4998, _e1051, _e30.y) * _e5032.x) + _e5032.y));
        let _e5045 = (_e5020.y * ((mix(_e4998, _e1052, _e30.y) * _e5032.x) + _e5032.y));
        let _e5046 = (_e5020.z * ((mix(_e4998, _e1053, _e30.y) * _e5032.x) + _e5032.y));
        let _e5050 = max((1f - _e5032.y), 0f);
        let _e5063 = (_e50 * (_e5037 * (_e5044 + (((_e20.x * _e94) * _e5026.x) * _e5050))));
        let _e5064 = (_e50 * (_e5037 * (_e5045 + (((_e20.y * _e94) * _e5026.y) * _e5050))));
        let _e5065 = (_e50 * (_e5037 * (_e5046 + (((_e20.z * _e94) * _e5026.z) * _e5050))));
        let _e5066 = (_e5037 * _e5044);
        let _e5067 = (_e5037 * _e5045);
        let _e5068 = (_e5037 * _e5046);
        let _e5081 = !((bitcast<f32>(_e765) >= 0.5f));
        let _e5082 = select(_e4987, (((_e4894 + _e4934) + _e4987) + _e5063), _e5081);
        let _e5083 = select(_e4989, (((_e4896 + _e4935) + _e4989) + _e5064), _e5081);
        let _e5084 = select(_e4991, (((_e4898 + _e4936) + _e4991) + _e5065), _e5081);
        let _e5088 = ((_e5082 <= _e5082) && (0f <= 0f));
        if _e5088 {
            if (abs(_e5082) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e5082;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5098 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e5102 = ((_e5083 <= _e5083) && (0f <= 0f));
        if _e5102 {
            if (abs(_e5083) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e5083;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5112 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e5116 = ((_e5084 <= _e5084) && (0f <= 0f));
        if _e5116 {
            if (abs(_e5084) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e5084;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5126 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e5088 {
            if !((abs(_e5082) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5147 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5102 {
            if !((abs(_e5083) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5159 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5116 {
            if !((abs(_e5084) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5171 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5173 = select(_e5171, _e5159, (_e5159 > _e5171));
        let _e5175 = select(_e5173, _e5147, (_e5147 > _e5173));
        let _e5186 = select(0f, 1f, (dot(vec3<f32>(_e5098, _e5112, _e5126), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5220 = (select(0f, 1f, (_e68 == 4u)) * _e807);
        let _e5227 = (select(0f, 1f, (_e68 == 6u)) * _e4912);
        let _e5239 = (f32(_e1147) * 0.125f);
        let _e5245 = (select(1f, _e5239, (_e5239 < 1f)) * 3f);
        let _e5249 = select(1f, _e5245, (_e5245 < 1f));
        let _e5251 = (_e5245 + -1f);
        let _e5255 = select(0f, _e5251, (_e5251 > 0f));
        let _e5259 = select(1f, _e5255, (_e5255 < 1f));
        let _e5261 = (_e5245 + -2f);
        let _e5265 = select(0f, _e5261, (_e5261 > 0f));
        let _e5269 = select(1f, _e5265, (_e5265 < 1f));
        let _e5294 = (((_e5227 + (_e143 + (_e5220 + ((_e117 * ((_e4906 + _e4934) + (_e5063 - _e5066))) + ((_e112 * _e5066) + ((_e107 * _e4900) + (_e102 * _e5098))))))) + (_e137 * mix(mix(_e5098, 1f, _e5186), 1f, _e5175))) + (_e142 * mix(mix(mix(0f, 0f, _e5249), 1f, _e5259), 1f, _e5269)));
        let _e5295 = (((_e5227 + (_e143 + (_e5220 + ((_e117 * ((_e4908 + _e4935) + (_e5064 - _e5067))) + ((_e112 * _e5067) + ((_e107 * _e4902) + (_e102 * _e5112))))))) + (_e137 * mix(mix(_e5112, 0f, _e5186), 0f, _e5175))) + (_e142 * mix(mix(mix(0f, 1f, _e5249), 1f, _e5259), 0f, _e5269)));
        let _e5296 = (((_e5227 + (_e143 + (_e5220 + ((_e117 * ((_e4910 + _e4936) + (_e5065 - _e5068))) + ((_e112 * _e5068) + ((_e107 * _e4904) + (_e102 * _e5126))))))) + (_e137 * mix(mix(_e5126, 0f, _e5186), 1f, _e5175))) + (_e142 * mix(mix(mix(1f, 0f, _e5249), 0f, _e5259), 0f, _e5269)));
        let _e5304 = (((_e5294 * 0.2126f) + (_e5295 * 0.7152f)) + (_e5296 * 0.0722f));
        let _e5311 = (_e281 / (select(_e5304, 0f, (_e5304 < 0f)) + 1f));
        let _e5315 = (_e199 + (_e5294 * _e5311));
        out_u002e_3_ = _e5315;
        let _e5317 = (_e201 + (_e5295 * _e5311));
        out_u002e_6_ = _e5317;
        let _e5319 = (_e203 + (_e5296 * _e5311));
        out_u002e_9_ = _e5319;
        let _e5322 = (_e181 + (_e281 * _e808));
        out_u002e_240_ = _e5322;
        let _e5324 = (_e183 + _e5311);
        out_u002e_241_ = _e5324;
        let _e5330 = select(0f, 1f, (_e197 == 0u));
        let _e5331 = mix(_e205, _e5294, _e5330);
        out_u002e_0_ = _e5331;
        let _e5333 = mix(_e207, _e5295, _e5330);
        out_u002e_0_1 = _e5333;
        let _e5335 = mix(_e209, _e5296, _e5330);
        out_u002e_0_2 = _e5335;
        let _e5339 = (_e185 + (_e5330 * (_e808 - _e185)));
        out_u002e_0_3 = _e5339;
        let _e5342 = (_e197 + 1u);
        if (_e5342 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5322;
            weight_u002e_sroa_u002e_0_ = _e5324;
            single_alpha_u002e_sroa_u002e_0_ = _e5339;
            covered_count_u002e_sroa_u002e_0_ = _e323;
            have_ref_u002e_sroa_u002e_0_ = select(_e189, _e281, (_e281 > _e189));
            disagree_acc_u002e_sroa_u002e_0_ = _e313;
            ref_depth_u002e_sroa_u002e_0_ = (_e193 + (_e288 * _e287));
            ref_id_u002e_sroa_u002e_0_ = select(_e195, _e228, _e284);
            s_u002e_sroa_u002e_0_ = _e5342;
            acc_u002e_sroa_u002e_0_ = _e5315;
            acc_u002e_sroa_u002e_4_ = _e5317;
            acc_u002e_sroa_u002e_7_ = _e5319;
            single_u002e_sroa_u002e_0_ = _e5331;
            single_u002e_sroa_u002e_4_ = _e5333;
            single_u002e_sroa_u002e_7_ = _e5335;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e211, _e265, _e287);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e213, _e266, _e287);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e215, _e267, _e287);
            continue;
        }
    }
    let _e5364 = out_u002e_19_;
    let _e5366 = out_u002e_18_;
    let _e5368 = out_u002e_241_;
    let _e5370 = out_u002e_3_;
    let _e5372 = out_u002e_6_;
    let _e5374 = out_u002e_9_;
    let _e5376 = out_u002e_0_;
    let _e5378 = out_u002e_0_1;
    let _e5380 = out_u002e_0_2;
    let _e5382 = out_u002e_240_;
    let _e5384 = out_u002e_0_3;
    let _e5389 = select(0f, 1f, (_e5364 == 0f));
    let _e5402 = select(0f, 1f, select(false, (select(1f, _e5366, (_e5366 < 1f)) == 0f), (_e5364 == 4f)));
    let _e5406 = (1f - select(_e5389, _e5402, (_e5402 > _e5389)));
    let _e5410 = select(_e5368, 0.000001f, (_e5368 < 0.000001f));
    let _e5412 = (1f / _e5410);
    fragment_out = vec4<f32>(mix(_e5376, (_e5370 * _e5412), _e5406), mix(_e5378, (_e5372 * _e5412), _e5406), mix(_e5380, (_e5374 * _e5412), _e5406), (_e5384 + (((_e5382 / _e5410) - _e5384) * _e5406)));
    let _e5426 = fragment_out;
    return _e5426;
}
