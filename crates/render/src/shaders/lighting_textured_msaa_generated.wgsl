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
    var out_u002e_16_: f32;
    var out_u002e_17_: f32;
    var out_u002e_238_: f32;
    var out_u002e_239_: f32;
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
        let _e269 = (_e220 < 1f);
        let _e272 = select(0f, 1f, _e269);
        let _e275 = ((_e189 == 0f) & _e269);
        let _e278 = select(0f, 1f, _e275);
        let _e279 = (_e220 - _e193);
        let _e285 = select(0f, 1f, (abs(_e279) > 0.002f));
        let _e293 = select(0f, 1f, (dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e211, _e213, _e215)) < 0.999f));
        let _e297 = select(1f, 0f, (_e228 == _e195));
        let _e299 = select(_e293, _e297, (_e297 > _e293));
        let _e304 = (_e191 + (_e189 * (_e272 * select(_e285, _e299, (_e299 > _e285)))));
        out_u002e_16_ = _e304;
        let _e314 = (_e187 + _e272);
        out_u002e_17_ = _e314;
        let _e319 = uniform_struct_0_0_.f4_.w;
        let _e323 = uniform_struct_0_0_.f5_.w;
        let _e327 = uniform_struct_0_0_.f6_.w;
        let _e331 = uniform_struct_0_0_.f7_.w;
        let _e337 = (_e331 + (((_e77 * _e319) + (_e81 * _e323)) + (_e220 * _e327)));
        let _e341 = uniform_struct_0_0_.f4_.x;
        let _e345 = uniform_struct_0_0_.f5_.x;
        let _e349 = uniform_struct_0_0_.f6_.x;
        let _e353 = uniform_struct_0_0_.f7_.x;
        let _e363 = uniform_struct_0_0_.f4_.y;
        let _e367 = uniform_struct_0_0_.f5_.y;
        let _e371 = uniform_struct_0_0_.f6_.y;
        let _e375 = uniform_struct_0_0_.f7_.y;
        let _e385 = uniform_struct_0_0_.f4_.z;
        let _e389 = uniform_struct_0_0_.f5_.z;
        let _e393 = uniform_struct_0_0_.f6_.z;
        let _e397 = uniform_struct_0_0_.f7_.z;
        let _e404 = ((_e353 + (((_e77 * _e341) + (_e81 * _e345)) + (_e220 * _e349))) / _e337);
        let _e405 = ((_e375 + (((_e77 * _e363) + (_e81 * _e367)) + (_e220 * _e371))) / _e337);
        let _e406 = ((_e397 + (((_e77 * _e385) + (_e81 * _e389)) + (_e220 * _e393))) / _e337);
        let _e407 = (_e54 - _e404);
        let _e408 = (_e58 - _e405);
        let _e409 = (_e62 - _e406);
        let _e413 = (1f / length(vec3<f32>(_e407, _e408, _e409)));
        let _e414 = (_e407 * _e413);
        let _e415 = (_e408 * _e413);
        let _e416 = (_e413 * _e409);
        let _e419 = dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e414, _e415, _e416));
        let _e421 = (_e419 > 0.000001f);
        let _e423 = select(0.000001f, _e419, _e421);
        let _e425 = (_e228 * 80u);
        let _e428 = storage_0_2_[_e425];
        let _e433 = storage_0_2_[(_e425 | 1u)];
        let _e458 = storage_0_2_[(_e425 | 8u)];
        let _e460 = (_e425 | 9u);
        let _e463 = storage_0_2_[_e460];
        let _e464 = bitcast<f32>(_e463);
        let _e465 = dpdx(_e265);
        let _e466 = dpdx(_e266);
        let _e467 = dpdx(_e267);
        let _e468 = dpdy(_e265);
        let _e469 = dpdy(_e266);
        let _e470 = dpdy(_e267);
        let _e481 = (((dot(vec3<f32>(_e465, _e466, _e467), vec3<f32>(_e465, _e466, _e467)) + dot(vec3<f32>(_e468, _e469, _e470), vec3<f32>(_e468, _e469, _e470))) * 0.15f) * 2f);
        let _e486 = (_e464 * _e464);
        let _e488 = ((_e486 * _e486) + select(0.2f, _e481, (_e481 < 0.2f)));
        let _e492 = select(_e488, 0f, (_e488 < 0f));
        let _e496 = select(_e492, 1f, (_e492 > 1f));
        let _e510 = storage_0_2_[(_e425 | 10u)];
        let _e515 = storage_0_2_[(_e425 | 11u)];
        let _e520 = storage_0_2_[(_e425 | 12u)];
        let _e525 = storage_0_2_[(_e425 | 13u)];
        let _e530 = storage_0_2_[(_e425 | 14u)];
        let _e535 = storage_0_2_[(_e425 + 16u)];
        let _e540 = storage_0_2_[(_e425 + 17u)];
        let _e555 = storage_0_2_[(_e425 + 20u)];
        let _e560 = storage_0_2_[(_e425 + 21u)];
        let _e565 = storage_0_2_[(_e425 + 22u)];
        let _e590 = storage_0_2_[(_e425 + 28u)];
        let _e595 = storage_0_2_[(_e425 + 29u)];
        let _e600 = storage_0_2_[(_e425 + 30u)];
        let _e605 = storage_0_2_[(_e425 + 31u)];
        let _e610 = storage_0_2_[(_e425 + 32u)];
        let _e615 = storage_0_2_[(_e425 + 33u)];
        let _e620 = storage_0_2_[(_e425 + 34u)];
        let _e625 = storage_0_2_[(_e425 + 36u)];
        let _e630 = storage_0_2_[(_e425 + 37u)];
        let _e635 = storage_0_2_[(_e425 + 40u)];
        let _e640 = storage_0_2_[(_e425 + 41u)];
        let _e645 = storage_0_2_[(_e425 + 44u)];
        let _e650 = storage_0_2_[(_e425 + 45u)];
        let _e655 = storage_0_2_[(_e425 + 46u)];
        let _e660 = storage_0_2_[(_e425 + 48u)];
        let _e665 = storage_0_2_[(_e425 + 49u)];
        let _e670 = storage_0_2_[(_e425 + 50u)];
        let _e675 = storage_0_2_[(_e425 + 51u)];
        let _e680 = storage_0_2_[(_e425 + 52u)];
        let _e685 = storage_0_2_[(_e425 + 53u)];
        let _e690 = storage_0_2_[(_e425 + 54u)];
        let _e695 = storage_0_2_[(_e425 + 56u)];
        let _e700 = storage_0_2_[(_e425 + 60u)];
        let _e705 = storage_0_2_[(_e425 + 61u)];
        let _e710 = storage_0_2_[(_e425 + 62u)];
        let _e715 = storage_0_2_[(_e425 + 64u)];
        let _e720 = storage_0_2_[(_e425 + 68u)];
        let _e725 = storage_0_2_[(_e425 + 69u)];
        let _e730 = storage_0_2_[(_e425 + 70u)];
        let _e735 = storage_0_2_[(_e425 + 72u)];
        let _e745 = storage_0_2_[(_e425 + 74u)];
        let _e752 = dpdx(_e265);
        let _e753 = dpdx(_e266);
        let _e754 = dpdx(_e267);
        let _e755 = dpdy(_e265);
        let _e756 = dpdy(_e266);
        let _e757 = dpdy(_e267);
        let _e768 = (((dot(vec3<f32>(_e752, _e753, _e754), vec3<f32>(_e752, _e753, _e754)) + dot(vec3<f32>(_e755, _e756, _e757), vec3<f32>(_e755, _e756, _e757))) * 0.15f) * 2f);
        let _e773 = ((_e82 * _e82) + select(0.2f, _e768, (_e768 < 0.2f)));
        let _e777 = select(_e773, 0f, (_e773 < 0f));
        let _e781 = select(_e777, 1f, (_e777 > 1f));
        let _e787 = sqrt(sqrt(select(0f, _e781, (_e781 > 0f))));
        let _e788 = bitcast<f32>(_e735);
        let _e811 = (cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e813 = (cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e815 = (cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e819 = (1f / length(vec3<f32>(_e811, _e813, _e815)));
        let _e820 = (_e811 * _e819);
        let _e821 = (_e813 * _e819);
        let _e822 = (_e815 * _e819);
        let _e838 = uniform_struct_0_0_.f0_.x;
        let _e842 = uniform_struct_0_0_.f1_.x;
        let _e846 = uniform_struct_0_0_.f2_.x;
        let _e850 = uniform_struct_0_0_.f3_.x;
        let _e860 = uniform_struct_0_0_.f0_.y;
        let _e864 = uniform_struct_0_0_.f1_.y;
        let _e868 = uniform_struct_0_0_.f2_.y;
        let _e872 = uniform_struct_0_0_.f3_.y;
        let _e882 = uniform_struct_0_0_.f0_.w;
        let _e886 = uniform_struct_0_0_.f1_.w;
        let _e890 = uniform_struct_0_0_.f2_.w;
        let _e894 = uniform_struct_0_0_.f3_.w;
        let _e900 = (_e894 + (((_e404 * _e882) + (_e405 * _e886)) + (_e406 * _e890)));
        let _e904 = select(0.5f, _e900, (_e900 > 0.5f));
        let _e945 = ((((min(u32(floor((((((_e872 + (((_e404 * _e860) + (_e405 * _e864)) + (_e406 * _e868))) / _e904) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e850 + (((_e404 * _e838) + (_e405 * _e842)) + (_e406 * _e846))) / _e904) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e904 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e947 = bitcast<f32>(_e710);
        let _e951 = (_e423 * _e423);
        let _e955 = max((1f - _e951), 0f);
        let _e957 = (sqrt(_e955) / _e947);
        let _e968 = ((_e947 + -1f) / (_e947 + 1f));
        let _e970 = (_e968 * _e968);
        let _e974 = (((bitcast<f32>(_e705) * 1000f) * (_e947 * 12.566371f)) * sqrt(max((1f - (_e957 * _e957)), 0f)));
        let _e985 = (_e970 * 2f);
        let _e991 = (1f - (_e970 * _e970));
        let _e1003 = clamp(bitcast<f32>(_e700), 0f, 1f);
        let _e1008 = ((_e1003 * ((((_e985 * cos((_e974 / 650f))) / _e991) + 1f) + -1f)) + 1f);
        let _e1013 = ((_e1003 * ((((_e985 * cos((_e974 / 550f))) / _e991) + 1f) + -1f)) + 1f);
        let _e1018 = ((_e1003 * ((((_e985 * cos((_e974 / 450f))) / _e991) + 1f) + -1f)) + 1f);
        let _e1019 = bitcast<f32>(_e660);
        let _e1020 = bitcast<f32>(_e695);
        let _e1021 = bitcast<f32>(_e428);
        let _e1022 = bitcast<f32>(_e458);
        let _e1023 = bitcast<f32>(_e590);
        let _e1028 = ((_e1020 + -1f) / (_e1020 + 1f));
        let _e1031 = (_e20.x * _e1021);
        let _e1032 = (_e20.y * _e1021);
        let _e1033 = (_e20.z * _e1021);
        let _e1034 = bitcast<f32>(_e610);
        let _e1035 = bitcast<f32>(_e615);
        let _e1036 = bitcast<f32>(_e620);
        let _e1039 = !((_e1019 <= 0f));
        if _e1039 {
            let _e1045 = (1f - ((1f - (_e1028 * _e1028)) / (_e1020 * _e1020)));
            let _e1047 = (1f - _e1045);
            let _e1048 = (_e1033 * _e1022);
            let _e1061 = (_e1032 * _e1022);
            let _e1074 = (_e1031 * _e1022);
            let _e1088 = (_e1019 * bitcast<f32>(_e675));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1088 * ((_e1047 / max((1f - ((_e1074 + (_e30.y * ((((_e20.x - _e1034) * _e1023) + _e1034) - _e1074))) * _e1045)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1088 * ((_e1047 / max((1f - ((_e1061 + (_e30.y * ((((_e20.y - _e1035) * _e1023) + _e1035) - _e1061))) * _e1045)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1088 * ((_e1047 / max((1f - ((_e1048 + (_e30.y * ((((_e20.z - _e1036) * _e1023) + _e1036) - _e1048))) * _e1045)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1114 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1116 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1118 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1121 = storage_0_22_[_e945];
        let _e1126 = storage_0_22_[(_e945 | 1u)];
        let _e1127 = (_e1126 * _e65);
        let _e1128 = (_e1127 + _e71);
        if (_e1128 == 0u) {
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
            let _e1159 = bitcast<f32>(_e433);
            let _e1160 = bitcast<f32>(_e510);
            let _e1166 = ((_e1160 + -1f) / (_e1160 + 1f));
            let _e1167 = (_e1166 * _e1166);
            let _e1168 = bitcast<f32>(_e520);
            let _e1169 = bitcast<f32>(_e525);
            let _e1170 = bitcast<f32>(_e530);
            let _e1172 = (1f - bitcast<f32>(_e515));
            let _e1177 = (2f / ((_e1172 * _e1172) + 1f));
            let _e1181 = (_e414 - (_e265 * _e423));
            let _e1182 = (_e415 - (_e266 * _e423));
            let _e1183 = (_e416 - (_e267 * _e423));
            let _e1187 = bitcast<f32>(_e665);
            let _e1188 = (_e1028 * _e1028);
            let _e1191 = (_e1187 * _e1187);
            let _e1193 = (1f - bitcast<f32>(_e670));
            let _e1198 = (2f / ((_e1193 * _e1193) + 1f));
            let _e1202 = bitcast<f32>(_e635);
            let _e1206 = bitcast<f32>(_e640);
            let _e1207 = (_e1206 * _e1206);
            let _e1217 = bitcast<f32>(_e535);
            let _e1218 = bitcast<f32>(_e540);
            let _e1240 = select(0.999999f, (1f - _e419), _e421);
            let _e1251 = bitcast<f32>(_e595);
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
                let _e1290 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1292 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1294 = diff_acc_u002e_sroa_u002e_9_;
                let _e1296 = diff_acc_u002e_sroa_u002e_6_;
                let _e1298 = diff_acc_u002e_sroa_u002e_0_;
                let _e1300 = spec_acc_u002e_sroa_u002e_9_;
                let _e1302 = spec_acc_u002e_sroa_u002e_6_;
                let _e1304 = spec_acc_u002e_sroa_u002e_0_;
                let _e1306 = lo_u002e_sroa_u002e_9_;
                let _e1308 = lo_u002e_sroa_u002e_6_;
                let _e1310 = lo_u002e_sroa_u002e_0_;
                if (_e1292 < _e71) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1292;
                } else {
                    let _e1316 = storage_0_21_[(((_e1121 * _e65) - _e71) + _e1292)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1316;
                }
                let _e1319 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1321 = (_e1319 * 36u);
                let _e1324 = storage_0_20_[_e1321];
                let _e1325 = bitcast<f32>(_e1324);
                let _e1328 = storage_0_20_[_e1321];
                let _e1329 = bitcast<f32>(_e1328);
                let _e1331 = (_e1321 + 8u);
                let _e1334 = storage_0_20_[_e1331];
                let _e1336 = (_e1321 + 9u);
                let _e1339 = storage_0_20_[_e1336];
                let _e1341 = (_e1321 + 10u);
                let _e1344 = storage_0_20_[_e1341];
                if (_e1329 < 2.5f) {
                    surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1334);
                    surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1339);
                    surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1344);
                } else {
                    let _e1357 = storage_0_20_[(_e1321 | 1u)];
                    let _e1358 = bitcast<f32>(_e1357);
                    let _e1363 = storage_0_20_[(_e1321 | 2u)];
                    let _e1364 = bitcast<f32>(_e1363);
                    let _e1369 = storage_0_20_[(_e1321 | 3u)];
                    let _e1370 = bitcast<f32>(_e1369);
                    if (_e1329 < 4f) {
                        let _e1377 = storage_0_20_[(_e1321 + 4u)];
                        let _e1382 = storage_0_20_[(_e1321 + 5u)];
                        let _e1387 = storage_0_20_[(_e1321 + 6u)];
                        let _e1388 = bitcast<f32>(_e1377);
                        let _e1389 = bitcast<f32>(_e1382);
                        let _e1390 = bitcast<f32>(_e1387);
                        let _e1394 = (1f / length(vec3<f32>(_e1388, _e1389, _e1390)));
                        let _e1395 = (_e1394 * _e1388);
                        let _e1396 = (_e1394 * _e1389);
                        let _e1397 = (_e1394 * _e1390);
                        let _e1402 = storage_0_20_[(_e1321 + 17u)];
                        let _e1403 = bitcast<f32>(_e1402);
                        let _e1408 = storage_0_20_[(_e1321 + 18u)];
                        let _e1409 = bitcast<f32>(_e1408);
                        let _e1410 = bitcast<f32>(_e1334);
                        let _e1411 = bitcast<f32>(_e1339);
                        let _e1412 = bitcast<f32>(_e1344);
                        let _e1413 = (_e404 - _e1410);
                        let _e1414 = (_e405 - _e1411);
                        let _e1415 = (_e406 - _e1412);
                        let _e1419 = (1f / length(vec3<f32>(_e1358, _e1364, _e1370)));
                        let _e1420 = (_e1419 * _e1358);
                        let _e1421 = (_e1419 * _e1364);
                        let _e1422 = (_e1419 * _e1370);
                        let _e1427 = clamp(dot(vec3<f32>(_e1413, _e1414, _e1415), vec3<f32>(_e1395, _e1396, _e1397)), -(_e1403), _e1403);
                        let _e1432 = clamp(dot(vec3<f32>(_e1413, _e1414, _e1415), vec3<f32>(_e1420, _e1421, _e1422)), -(_e1409), _e1409);
                        surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1395 * _e1427) + (_e1420 * _e1432)) + _e1410);
                        surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1396 * _e1427) + (_e1421 * _e1432)) + _e1411);
                        surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1397 * _e1427) + (_e1422 * _e1432)) + _e1412);
                    } else {
                        let _e1452 = storage_0_20_[(_e1321 + 17u)];
                        let _e1456 = (1f / length(vec3<f32>(_e1358, _e1364, _e1370)));
                        let _e1457 = (_e1456 * _e1358);
                        let _e1458 = (_e1456 * _e1364);
                        let _e1459 = (_e1456 * _e1370);
                        let _e1460 = bitcast<f32>(_e1334);
                        let _e1461 = bitcast<f32>(_e1339);
                        let _e1462 = bitcast<f32>(_e1344);
                        let _e1463 = (_e404 - _e1460);
                        let _e1464 = (_e405 - _e1461);
                        let _e1465 = (_e406 - _e1462);
                        let _e1468 = dot(vec3<f32>(_e1463, _e1464, _e1465), vec3<f32>(_e1457, _e1458, _e1459));
                        let _e1472 = (_e1463 - (_e1468 * _e1457));
                        let _e1473 = (_e1464 - (_e1468 * _e1458));
                        let _e1474 = (_e1465 - (_e1468 * _e1459));
                        let _e1476 = length(vec3<f32>(_e1472, _e1473, _e1474));
                        if (_e1476 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1452) / _e1476), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e1487 = pull_u002e_sroa_u002e_0_u002e_0_2;
                        surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1472 * _e1487) + _e1460);
                        surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1473 * _e1487) + _e1461);
                        surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1474 * _e1487) + _e1462);
                    }
                }
                let _e1498 = surface_u002e_sroa_u002e_0_u002e_0_;
                let _e1500 = surface_u002e_sroa_u002e_6_u002e_0_;
                let _e1502 = surface_u002e_sroa_u002e_9_u002e_0_;
                let _e1507 = length(vec3<f32>((_e1498 - _e404), (_e1500 - _e405), (_e1502 - _e406)));
                let _e1509 = (_e1325 < 0.5f);
                let _e1512 = select(1f, 0f, _e1509);
                let _e1514 = (_e1321 + 16u);
                let _e1517 = storage_0_20_[_e1514];
                let _e1518 = bitcast<f32>(_e1517);
                let _e1530 = storage_0_20_[(_e1321 + 12u)];
                let _e1535 = storage_0_20_[(_e1321 + 13u)];
                let _e1540 = storage_0_20_[(_e1321 + 14u)];
                let _e1545 = storage_0_20_[(_e1321 + 15u)];
                let _e1546 = bitcast<f32>(_e1545);
                let _e1549 = storage_0_20_[_e1331];
                let _e1552 = storage_0_20_[_e1336];
                let _e1555 = storage_0_20_[_e1341];
                let _e1557 = (_e404 - bitcast<f32>(_e1549));
                let _e1559 = (_e405 - bitcast<f32>(_e1552));
                let _e1561 = (_e406 - bitcast<f32>(_e1555));
                let _e1565 = (1f / length(vec3<f32>(_e1557, _e1559, _e1561)));
                let _e1570 = (_e1321 + 4u);
                let _e1573 = storage_0_20_[_e1570];
                let _e1575 = (_e1321 + 5u);
                let _e1578 = storage_0_20_[_e1575];
                let _e1580 = (_e1321 + 6u);
                let _e1583 = storage_0_20_[_e1580];
                let _e1584 = bitcast<f32>(_e1573);
                let _e1585 = bitcast<f32>(_e1578);
                let _e1586 = bitcast<f32>(_e1583);
                let _e1590 = (1f / length(vec3<f32>(_e1584, _e1585, _e1586)));
                let _e1601 = select(1f, 0f, (_e1325 < 1.5f));
                let _e1607 = (_e1321 + 18u);
                let _e1610 = storage_0_20_[_e1607];
                let _e1613 = (_e1321 + 17u);
                let _e1616 = storage_0_20_[_e1613];
                let _e1620 = mix(1f, smoothstep(bitcast<f32>(_e1610), bitcast<f32>(_e1616), dot(vec3<f32>((_e1590 * _e1584), (_e1590 * _e1585), (_e1590 * _e1586)), vec3<f32>((_e1557 * _e1565), (_e1559 * _e1565), (_e1561 * _e1565)))), select(0f, _e1601, (_e1325 < 2.5f)));
                let _e1621 = (_e1507 * _e1507);
                let _e1636 = (mix(1f, (1f - smoothstep((_e1518 * 0.99f), _e1518, _e1507)), _e1512) * mix(1f, (1f / select(_e1621, 0.000001f, (_e1621 < 0.000001f))), _e1512));
                let _e1640 = (_e1620 * ((bitcast<f32>(_e1530) * _e1546) * _e1636));
                let _e1641 = (_e1620 * ((bitcast<f32>(_e1535) * _e1546) * _e1636));
                let _e1642 = (_e1620 * ((bitcast<f32>(_e1540) * _e1546) * _e1636));
                let _e1646 = select((1f - _e1601), 0f, _e1509);
                if (((1f - _e1512) * select(1f, 0f, (_e1518 < 0.5f))) > 0.5f) {
                    let _e1661 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1666 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1671 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1674 = dot(vec3<f32>((_e404 - _e54), (_e405 - _e58), (_e406 - _e62)), vec3<f32>(_e1661, _e1666, _e1671));
                    let _e1679 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1684 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1689 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1694 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1698 = uniform_struct_0_1_.f6_.f3_;
                    let _e1702 = select(1f, 0f, (_e1674 < _e1684));
                    let _e1706 = select(1f, 0f, (_e1674 < _e1689));
                    let _e1710 = select(1f, 0f, (_e1674 < _e1694));
                    let _e1713 = u32(((_e1702 + _e1706) + _e1710));
                    let _e1716 = mix(mix(mix(_e1684, _e1689, _e1702), _e1694, _e1706), _e1698, _e1710);
                    let _e1726 = uniform_struct_0_1_.f6_.f0_[_e1713].f0_.x;
                    let _e1733 = uniform_struct_0_1_.f6_.f0_[_e1713].f1_.x;
                    let _e1740 = uniform_struct_0_1_.f6_.f0_[_e1713].f2_.x;
                    let _e1747 = uniform_struct_0_1_.f6_.f0_[_e1713].f3_.x;
                    let _e1760 = uniform_struct_0_1_.f6_.f0_[_e1713].f0_.y;
                    let _e1767 = uniform_struct_0_1_.f6_.f0_[_e1713].f1_.y;
                    let _e1774 = uniform_struct_0_1_.f6_.f0_[_e1713].f2_.y;
                    let _e1781 = uniform_struct_0_1_.f6_.f0_[_e1713].f3_.y;
                    let _e1794 = uniform_struct_0_1_.f6_.f0_[_e1713].f0_.z;
                    let _e1801 = uniform_struct_0_1_.f6_.f0_[_e1713].f1_.z;
                    let _e1808 = uniform_struct_0_1_.f6_.f0_[_e1713].f2_.z;
                    let _e1815 = uniform_struct_0_1_.f6_.f0_[_e1713].f3_.z;
                    let _e1828 = uniform_struct_0_1_.f6_.f0_[_e1713].f0_.w;
                    let _e1835 = uniform_struct_0_1_.f6_.f0_[_e1713].f1_.w;
                    let _e1842 = uniform_struct_0_1_.f6_.f0_[_e1713].f2_.w;
                    let _e1849 = uniform_struct_0_1_.f6_.f0_[_e1713].f3_.w;
                    let _e1855 = (_e1849 + (((_e404 * _e1828) + (_e405 * _e1835)) + (_e406 * _e1842)));
                    let _e1872 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1747 + (((_e404 * _e1726) + (_e405 * _e1733)) + (_e406 * _e1740))) / _e1855) * 0.5f) + 0.5f), (0.5f - (((_e1781 + (((_e404 * _e1760) + (_e405 * _e1767)) + (_e406 * _e1774))) / _e1855) * 0.5f))), _e1713, (((_e1815 + (((_e404 * _e1794) + (_e405 * _e1801)) + (_e406 * _e1808))) / _e1855) + -0.001f));
                    if (_e1713 < 3u) {
                        let _e1877 = ((_e1716 - mix(mix(mix(_e1679, _e1684, _e1702), _e1689, _e1706), _e1694, _e1710)) * 0.08f);
                        let _e1883 = ((_e1716 - _e1674) / select(_e1877, 0.000001f, (_e1877 < 0.000001f)));
                        let _e1887 = select(_e1883, 0f, (_e1883 < 0f));
                        let _e1893 = (_e1713 + 1u);
                        let _e1900 = uniform_struct_0_1_.f6_.f0_[_e1893].f0_.x;
                        let _e1907 = uniform_struct_0_1_.f6_.f0_[_e1893].f1_.x;
                        let _e1914 = uniform_struct_0_1_.f6_.f0_[_e1893].f2_.x;
                        let _e1921 = uniform_struct_0_1_.f6_.f0_[_e1893].f3_.x;
                        let _e1934 = uniform_struct_0_1_.f6_.f0_[_e1893].f0_.y;
                        let _e1941 = uniform_struct_0_1_.f6_.f0_[_e1893].f1_.y;
                        let _e1948 = uniform_struct_0_1_.f6_.f0_[_e1893].f2_.y;
                        let _e1955 = uniform_struct_0_1_.f6_.f0_[_e1893].f3_.y;
                        let _e1968 = uniform_struct_0_1_.f6_.f0_[_e1893].f0_.z;
                        let _e1975 = uniform_struct_0_1_.f6_.f0_[_e1893].f1_.z;
                        let _e1982 = uniform_struct_0_1_.f6_.f0_[_e1893].f2_.z;
                        let _e1989 = uniform_struct_0_1_.f6_.f0_[_e1893].f3_.z;
                        let _e2002 = uniform_struct_0_1_.f6_.f0_[_e1893].f0_.w;
                        let _e2009 = uniform_struct_0_1_.f6_.f0_[_e1893].f1_.w;
                        let _e2016 = uniform_struct_0_1_.f6_.f0_[_e1893].f2_.w;
                        let _e2023 = uniform_struct_0_1_.f6_.f0_[_e1893].f3_.w;
                        let _e2029 = (_e2023 + (((_e404 * _e2002) + (_e405 * _e2009)) + (_e406 * _e2016)));
                        let _e2046 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1921 + (((_e404 * _e1900) + (_e405 * _e1907)) + (_e406 * _e1914))) / _e2029) * 0.5f) + 0.5f), (0.5f - (((_e1955 + (((_e404 * _e1934) + (_e405 * _e1941)) + (_e406 * _e1948))) / _e2029) * 0.5f))), _e1893, (((_e1989 + (((_e404 * _e1968) + (_e405 * _e1975)) + (_e406 * _e1982))) / _e2029) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e2046, _e1872, select(_e1887, 1f, (_e1887 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1872;
                    }
                    let _e2051 = vis_u002e_sroa_u002e_0_u002e_0_;
                    _33_u002e_sroa_u002e_0_u002e_0_ = (_e1640 * _e2051);
                    _33_u002e_sroa_u002e_10_u002e_0_ = (_e1641 * _e2051);
                    _33_u002e_sroa_u002e_18_u002e_0_ = (_e1642 * _e2051);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_0_ = _e1640;
                    _33_u002e_sroa_u002e_10_u002e_0_ = _e1641;
                    _33_u002e_sroa_u002e_18_u002e_0_ = _e1642;
                }
                let _e2062 = _33_u002e_sroa_u002e_0_u002e_0_;
                let _e2064 = _33_u002e_sroa_u002e_10_u002e_0_;
                let _e2066 = _33_u002e_sroa_u002e_18_u002e_0_;
                let _e2068 = (_e1321 + 19u);
                let _e2071 = storage_0_20_[_e2068];
                if !((bitcast<f32>(_e2071) >= 0f)) {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2062;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2064;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2066;
                } else {
                    if !((_e1646 <= 0.5f)) {
                        _33_u002e_sroa_u002e_0_u002e_1_ = _e2062;
                        _33_u002e_sroa_u002e_10_u002e_1_ = _e2064;
                        _33_u002e_sroa_u002e_18_u002e_1_ = _e2066;
                    } else {
                        let _e2089 = storage_0_20_[(_e1321 + 20u)];
                        let _e2095 = storage_0_20_[(_e1321 + 24u)];
                        let _e2101 = storage_0_20_[(_e1321 + 28u)];
                        let _e2107 = storage_0_20_[(_e1321 + 32u)];
                        let _e2119 = storage_0_20_[(_e1321 + 21u)];
                        let _e2125 = storage_0_20_[(_e1321 + 25u)];
                        let _e2131 = storage_0_20_[(_e1321 + 29u)];
                        let _e2137 = storage_0_20_[(_e1321 + 33u)];
                        let _e2149 = storage_0_20_[(_e1321 + 22u)];
                        let _e2155 = storage_0_20_[(_e1321 + 26u)];
                        let _e2161 = storage_0_20_[(_e1321 + 30u)];
                        let _e2167 = storage_0_20_[(_e1321 + 34u)];
                        let _e2179 = storage_0_20_[(_e1321 + 23u)];
                        let _e2185 = storage_0_20_[(_e1321 + 27u)];
                        let _e2191 = storage_0_20_[(_e1321 + 31u)];
                        let _e2197 = storage_0_20_[(_e1321 + 35u)];
                        let _e2204 = ((((_e404 * bitcast<f32>(_e2179)) + (_e405 * bitcast<f32>(_e2185))) + (_e406 * bitcast<f32>(_e2191))) + bitcast<f32>(_e2197));
                        let _e2209 = (((((((_e404 * bitcast<f32>(_e2089)) + (_e405 * bitcast<f32>(_e2095))) + (_e406 * bitcast<f32>(_e2101))) + bitcast<f32>(_e2107)) / _e2204) * 0.5f) + 0.5f);
                        let _e2214 = (0.5f - ((((((_e404 * bitcast<f32>(_e2119)) + (_e405 * bitcast<f32>(_e2125))) + (_e406 * bitcast<f32>(_e2131))) + bitcast<f32>(_e2137)) / _e2204) * 0.5f));
                        let _e2219 = storage_0_20_[(_e1321 | 3u)];
                        let _e2220 = bitcast<f32>(_e2219);
                        let _e2223 = storage_0_20_[_e2068];
                        if (_e2220 > 0f) {
                            let _e2232 = storage_0_20_[(_e1321 | 1u)];
                            let _e2238 = storage_0_20_[(_e1321 | 2u)];
                            let _e2242 = storage_0_20_[_e2068];
                            let _e2247 = (((bitcast<f32>(_e2242) - _e2220) * 0.25f) / _e2220);
                            let _e2249 = (1f - _e2247);
                            let _e2251 = select(_e2209, _e2247, (_e2209 < _e2247));
                            let _e2255 = select(_e2214, _e2247, (_e2214 < _e2247));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2255, _e2249, (_e2255 > _e2249)) * _e2220) + bitcast<f32>(_e2238));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2251, _e2249, (_e2251 > _e2249)) * _e2220) + bitcast<f32>(_e2232));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2223));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2214;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2209;
                        }
                        let _e2270 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2272 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2274 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2281 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2274, _e2272), _e2270, ((((((_e404 * bitcast<f32>(_e2149)) + (_e405 * bitcast<f32>(_e2155))) + (_e406 * bitcast<f32>(_e2161))) + bitcast<f32>(_e2167)) / _e2204) + -0.001f));
                        _33_u002e_sroa_u002e_0_u002e_1_ = (_e2062 * _e2281);
                        _33_u002e_sroa_u002e_10_u002e_1_ = (_e2064 * _e2281);
                        _33_u002e_sroa_u002e_18_u002e_1_ = (_e2066 * _e2281);
                    }
                    let _e2289 = _33_u002e_sroa_u002e_0_u002e_1_;
                    let _e2291 = _33_u002e_sroa_u002e_10_u002e_1_;
                    let _e2293 = _33_u002e_sroa_u002e_18_u002e_1_;
                    if (_e1646 > 0.5f) {
                        let _e2298 = storage_0_20_[_e1331];
                        let _e2301 = storage_0_20_[_e1336];
                        let _e2304 = storage_0_20_[_e1341];
                        let _e2306 = (_e404 - bitcast<f32>(_e2298));
                        let _e2308 = (_e405 - bitcast<f32>(_e2301));
                        let _e2310 = (_e406 - bitcast<f32>(_e2304));
                        let _e2311 = abs(_e2306);
                        let _e2312 = abs(_e2308);
                        let _e2314 = select(_e2311, _e2312, (_e2312 > _e2311));
                        let _e2315 = abs(_e2310);
                        let _e2320 = storage_0_20_[_e1514];
                        let _e2326 = select(bitcast<f32>(_e2320), 1f, (bitcast<f32>(_e2320) < 1f));
                        let _e2328 = (_e2326 + -0.1f);
                        let _e2336 = (((_e2326 / _e2328) - ((_e2326 * 0.1f) / (select(_e2314, _e2315, (_e2315 > _e2314)) * _e2328))) + -0.001f);
                        let _e2341 = storage_0_20_[(_e1321 | 3u)];
                        let _e2342 = bitcast<f32>(_e2341);
                        if (_e2342 > 0f) {
                            let _e2345 = abs(_e2306);
                            let _e2346 = abs(_e2308);
                            let _e2347 = abs(_e2310);
                            let _e2349 = select(_e2346, _e2347, (_e2347 > _e2346));
                            let _e2351 = select(_e2345, _e2349, (_e2349 > _e2345));
                            let _e2352 = -(_e2310);
                            let _e2353 = -(_e2308);
                            if ((_e2345 >= _e2346) & (_e2345 >= _e2347)) {
                                if (_e2306 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2353;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2310;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2353;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2352;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2346 >= _e2347)) {
                                    if (_e2310 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2353;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2306);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2353;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2306;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2308 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2352;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2306;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2310;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2306;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2391 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2393 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2395 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2400 = (((_e2393 / _e2351) * 0.5f) + 0.5f);
                            let _e2405 = (((_e2391 / _e2351) * 0.5f) + 0.5f);
                            let _e2410 = storage_0_20_[(_e1321 | 1u)];
                            let _e2416 = storage_0_20_[(_e1321 | 2u)];
                            let _e2420 = storage_0_20_[_e2068];
                            let _e2421 = bitcast<f32>(_e2420);
                            let _e2425 = (((_e2421 - _e2342) * 0.25f) / _e2342);
                            let _e2427 = (1f - _e2425);
                            let _e2429 = select(_e2400, _e2425, (_e2400 < _e2425));
                            let _e2433 = select(_e2405, _e2425, (_e2405 < _e2425));
                            let _e2446 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2395 * _e2421) + bitcast<f32>(_e2410)) + (select(_e2429, _e2427, (_e2429 > _e2427)) * _e2342)), ((select(_e2433, _e2427, (_e2433 > _e2427)) * _e2342) + bitcast<f32>(_e2416))), 0u, _e2336);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2446;
                        } else {
                            let _e2450 = storage_0_20_[_e2068];
                            let _e2456 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2306, _e2308, _e2310), u32(bitcast<f32>(_e2450)), _e2336);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2456;
                        }
                        let _e2459 = _0_u002e_sroa_u002e_0_u002e_0_3;
                        _33_u002e_sroa_u002e_0_u002e_2_ = (_e2289 * _e2459);
                        _33_u002e_sroa_u002e_10_u002e_2_ = (_e2291 * _e2459);
                        _33_u002e_sroa_u002e_18_u002e_2_ = (_e2293 * _e2459);
                    } else {
                        _33_u002e_sroa_u002e_0_u002e_2_ = _e2289;
                        _33_u002e_sroa_u002e_10_u002e_2_ = _e2291;
                        _33_u002e_sroa_u002e_18_u002e_2_ = _e2293;
                    }
                }
                let _e2470 = _33_u002e_sroa_u002e_0_u002e_2_;
                let _e2472 = _33_u002e_sroa_u002e_10_u002e_2_;
                let _e2474 = _33_u002e_sroa_u002e_18_u002e_2_;
                let _e2479 = storage_0_20_[(_e1321 + 7u)];
                let _e2480 = bitcast<f32>(_e2479);
                if (_e2480 < 0.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2487 = storage_0_20_[_e1321];
                    let _e2488 = bitcast<f32>(_e2487);
                    if ((_e2488 < 0.5f) | !((_e2488 < 2.5f))) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        let _e2499 = storage_0_20_[_e1570];
                        let _e2502 = storage_0_20_[_e1575];
                        let _e2505 = storage_0_20_[_e1580];
                        let _e2506 = bitcast<f32>(_e2499);
                        let _e2507 = bitcast<f32>(_e2502);
                        let _e2508 = bitcast<f32>(_e2505);
                        let _e2512 = (1f / length(vec3<f32>(_e2506, _e2507, _e2508)));
                        let _e2513 = (_e2512 * _e2506);
                        let _e2514 = (_e2512 * _e2507);
                        let _e2515 = (_e2512 * _e2508);
                        let _e2518 = storage_0_20_[_e1331];
                        let _e2521 = storage_0_20_[_e1336];
                        let _e2524 = storage_0_20_[_e1341];
                        let _e2526 = (_e404 - bitcast<f32>(_e2518));
                        let _e2528 = (_e405 - bitcast<f32>(_e2521));
                        let _e2530 = (_e406 - bitcast<f32>(_e2524));
                        let _e2532 = length(vec3<f32>(_e2526, _e2528, _e2530));
                        let _e2538 = (1f / select(_e2532, 0.000001f, (_e2532 < 0.000001f)));
                        let _e2539 = (_e2526 * _e2538);
                        let _e2540 = (_e2528 * _e2538);
                        let _e2541 = (_e2530 * _e2538);
                        let _e2547 = select(1f, 0f, (abs(_e2514) < 0.99f));
                        let _e2550 = mix(0f, 1f, _e2547);
                        let _e2553 = mix(1f, 0f, _e2547);
                        let _e2556 = mix(0f, 0f, _e2547);
                        let _e2572 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2550, _e2553, _e2556), vec3<f32>(_e2513, _e2514, _e2515)).x, cross(vec3<f32>(_e2550, _e2553, _e2556), vec3<f32>(_e2513, _e2514, _e2515)).y, cross(vec3<f32>(_e2550, _e2553, _e2556), vec3<f32>(_e2513, _e2514, _e2515)).z)));
                        let _e2573 = (cross(vec3<f32>(_e2550, _e2553, _e2556), vec3<f32>(_e2513, _e2514, _e2515)).x * _e2572);
                        let _e2574 = (cross(vec3<f32>(_e2550, _e2553, _e2556), vec3<f32>(_e2513, _e2514, _e2515)).y * _e2572);
                        let _e2575 = (cross(vec3<f32>(_e2550, _e2553, _e2556), vec3<f32>(_e2513, _e2514, _e2515)).z * _e2572);
                        let _e2605 = (atan2(dot(vec3<f32>(_e2539, _e2540, _e2541), vec3<f32>(cross(vec3<f32>(_e2513, _e2514, _e2515), vec3<f32>(_e2573, _e2574, _e2575)).x, cross(vec3<f32>(_e2513, _e2514, _e2515), vec3<f32>(_e2573, _e2574, _e2575)).y, cross(vec3<f32>(_e2513, _e2514, _e2515), vec3<f32>(_e2573, _e2574, _e2575)).z)), dot(vec3<f32>(_e2539, _e2540, _e2541), vec3<f32>(_e2573, _e2574, _e2575))) * 57.295776f);
                        let _e2611 = u32(_e2480);
                        let _e2645 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2605, (_e2605 + 360f), (_e2605 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2611 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2513, _e2514, _e2515), vec3<f32>(_e2539, _e2540, _e2541)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2611 << 4u) & 4294967168u)))), 0i);
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2645.x;
                    }
                }
                let _e2649 = _0_u002e_sroa_u002e_0_u002e_0_4;
                let _e2650 = (_e2470 * _e2649);
                let _e2651 = (_e2472 * _e2649);
                let _e2652 = (_e2474 * _e2649);
                if (_e68 == 6u) {
                    let _e2655 = storage_0_20_[_e1321];
                    let _e2656 = bitcast<f32>(_e2655);
                    let _e2659 = storage_0_20_[_e1514];
                    let _e2663 = storage_0_20_[_e2068];
                    let _e2668 = select(1f, 0f, (_e2656 < 0.5f));
                    if (((1f - _e2668) * select(1f, 0f, (bitcast<f32>(_e2659) < 0.5f))) > 0.5f) {
                        let _e2685 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2690 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2695 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2698 = dot(vec3<f32>((_e404 - _e54), (_e405 - _e58), (_e406 - _e62)), vec3<f32>(_e2685, _e2690, _e2695));
                        let _e2703 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2708 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2713 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2718 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2722 = uniform_struct_0_1_.f6_.f3_;
                        let _e2726 = select(1f, 0f, (_e2698 < _e2708));
                        let _e2730 = select(1f, 0f, (_e2698 < _e2713));
                        let _e2734 = select(1f, 0f, (_e2698 < _e2718));
                        let _e2737 = u32(((_e2726 + _e2730) + _e2734));
                        let _e2740 = mix(mix(mix(_e2708, _e2713, _e2726), _e2718, _e2730), _e2722, _e2734);
                        let _e2750 = uniform_struct_0_1_.f6_.f0_[_e2737].f0_.x;
                        let _e2757 = uniform_struct_0_1_.f6_.f0_[_e2737].f1_.x;
                        let _e2764 = uniform_struct_0_1_.f6_.f0_[_e2737].f2_.x;
                        let _e2771 = uniform_struct_0_1_.f6_.f0_[_e2737].f3_.x;
                        let _e2784 = uniform_struct_0_1_.f6_.f0_[_e2737].f0_.y;
                        let _e2791 = uniform_struct_0_1_.f6_.f0_[_e2737].f1_.y;
                        let _e2798 = uniform_struct_0_1_.f6_.f0_[_e2737].f2_.y;
                        let _e2805 = uniform_struct_0_1_.f6_.f0_[_e2737].f3_.y;
                        let _e2818 = uniform_struct_0_1_.f6_.f0_[_e2737].f0_.z;
                        let _e2825 = uniform_struct_0_1_.f6_.f0_[_e2737].f1_.z;
                        let _e2832 = uniform_struct_0_1_.f6_.f0_[_e2737].f2_.z;
                        let _e2839 = uniform_struct_0_1_.f6_.f0_[_e2737].f3_.z;
                        let _e2852 = uniform_struct_0_1_.f6_.f0_[_e2737].f0_.w;
                        let _e2859 = uniform_struct_0_1_.f6_.f0_[_e2737].f1_.w;
                        let _e2866 = uniform_struct_0_1_.f6_.f0_[_e2737].f2_.w;
                        let _e2873 = uniform_struct_0_1_.f6_.f0_[_e2737].f3_.w;
                        let _e2879 = (_e2873 + (((_e404 * _e2852) + (_e405 * _e2859)) + (_e406 * _e2866)));
                        let _e2896 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2771 + (((_e404 * _e2750) + (_e405 * _e2757)) + (_e406 * _e2764))) / _e2879) * 0.5f) + 0.5f), (0.5f - (((_e2805 + (((_e404 * _e2784) + (_e405 * _e2791)) + (_e406 * _e2798))) / _e2879) * 0.5f))), _e2737, (((_e2839 + (((_e404 * _e2818) + (_e405 * _e2825)) + (_e406 * _e2832))) / _e2879) + -0.001f));
                        if (_e2737 < 3u) {
                            let _e2901 = ((_e2740 - mix(mix(mix(_e2703, _e2708, _e2726), _e2713, _e2730), _e2718, _e2734)) * 0.08f);
                            let _e2907 = ((_e2740 - _e2698) / select(_e2901, 0.000001f, (_e2901 < 0.000001f)));
                            let _e2911 = select(_e2907, 0f, (_e2907 < 0f));
                            let _e2917 = (_e2737 + 1u);
                            let _e2924 = uniform_struct_0_1_.f6_.f0_[_e2917].f0_.x;
                            let _e2931 = uniform_struct_0_1_.f6_.f0_[_e2917].f1_.x;
                            let _e2938 = uniform_struct_0_1_.f6_.f0_[_e2917].f2_.x;
                            let _e2945 = uniform_struct_0_1_.f6_.f0_[_e2917].f3_.x;
                            let _e2958 = uniform_struct_0_1_.f6_.f0_[_e2917].f0_.y;
                            let _e2965 = uniform_struct_0_1_.f6_.f0_[_e2917].f1_.y;
                            let _e2972 = uniform_struct_0_1_.f6_.f0_[_e2917].f2_.y;
                            let _e2979 = uniform_struct_0_1_.f6_.f0_[_e2917].f3_.y;
                            let _e2992 = uniform_struct_0_1_.f6_.f0_[_e2917].f0_.z;
                            let _e2999 = uniform_struct_0_1_.f6_.f0_[_e2917].f1_.z;
                            let _e3006 = uniform_struct_0_1_.f6_.f0_[_e2917].f2_.z;
                            let _e3013 = uniform_struct_0_1_.f6_.f0_[_e2917].f3_.z;
                            let _e3026 = uniform_struct_0_1_.f6_.f0_[_e2917].f0_.w;
                            let _e3033 = uniform_struct_0_1_.f6_.f0_[_e2917].f1_.w;
                            let _e3040 = uniform_struct_0_1_.f6_.f0_[_e2917].f2_.w;
                            let _e3047 = uniform_struct_0_1_.f6_.f0_[_e2917].f3_.w;
                            let _e3053 = (_e3047 + (((_e404 * _e3026) + (_e405 * _e3033)) + (_e406 * _e3040)));
                            let _e3070 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2945 + (((_e404 * _e2924) + (_e405 * _e2931)) + (_e406 * _e2938))) / _e3053) * 0.5f) + 0.5f), (0.5f - (((_e2979 + (((_e404 * _e2958) + (_e405 * _e2965)) + (_e406 * _e2972))) / _e3053) * 0.5f))), _e2917, (((_e3013 + (((_e404 * _e2992) + (_e405 * _e2999)) + (_e406 * _e3006))) / _e3053) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e3070, _e2896, select(_e2911, 1f, (_e2911 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e2896;
                        }
                    } else {
                        if (bitcast<f32>(_e2663) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                        } else {
                            if ((_e2656 < 1.5f) & (_e2668 > 0.5f)) {
                                let _e3084 = storage_0_20_[_e1331];
                                let _e3087 = storage_0_20_[_e1336];
                                let _e3090 = storage_0_20_[_e1341];
                                let _e3092 = (_e404 - bitcast<f32>(_e3084));
                                let _e3094 = (_e405 - bitcast<f32>(_e3087));
                                let _e3096 = (_e406 - bitcast<f32>(_e3090));
                                let _e3097 = abs(_e3092);
                                let _e3098 = abs(_e3094);
                                let _e3100 = select(_e3097, _e3098, (_e3098 > _e3097));
                                let _e3101 = abs(_e3096);
                                let _e3106 = storage_0_20_[_e1514];
                                let _e3112 = select(bitcast<f32>(_e3106), 1f, (bitcast<f32>(_e3106) < 1f));
                                let _e3114 = (_e3112 + -0.1f);
                                let _e3122 = (((_e3112 / _e3114) - ((_e3112 * 0.1f) / (select(_e3100, _e3101, (_e3101 > _e3100)) * _e3114))) + -0.001f);
                                let _e3127 = storage_0_20_[(_e1321 | 3u)];
                                let _e3128 = bitcast<f32>(_e3127);
                                if (_e3128 > 0f) {
                                    let _e3131 = abs(_e3092);
                                    let _e3132 = abs(_e3094);
                                    let _e3133 = abs(_e3096);
                                    let _e3135 = select(_e3132, _e3133, (_e3133 > _e3132));
                                    let _e3137 = select(_e3131, _e3135, (_e3135 > _e3131));
                                    let _e3138 = -(_e3096);
                                    let _e3139 = -(_e3094);
                                    if ((_e3131 >= _e3132) & (_e3131 >= _e3133)) {
                                        if (_e3092 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3139;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3096;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3139;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3138;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e3132 >= _e3133)) {
                                            if (_e3096 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3139;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e3092);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3139;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3092;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e3094 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3138;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3092;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3096;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3092;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e3177 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3179 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3181 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3186 = (((_e3179 / _e3137) * 0.5f) + 0.5f);
                                    let _e3191 = (((_e3177 / _e3137) * 0.5f) + 0.5f);
                                    let _e3196 = storage_0_20_[(_e1321 | 1u)];
                                    let _e3202 = storage_0_20_[(_e1321 | 2u)];
                                    let _e3206 = storage_0_20_[_e2068];
                                    let _e3207 = bitcast<f32>(_e3206);
                                    let _e3211 = (((_e3207 - _e3128) * 0.25f) / _e3128);
                                    let _e3213 = (1f - _e3211);
                                    let _e3215 = select(_e3186, _e3211, (_e3186 < _e3211));
                                    let _e3219 = select(_e3191, _e3211, (_e3191 < _e3211));
                                    let _e3232 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3181 * _e3207) + bitcast<f32>(_e3196)) + (select(_e3215, _e3213, (_e3215 > _e3213)) * _e3128)), ((select(_e3219, _e3213, (_e3219 > _e3213)) * _e3128) + bitcast<f32>(_e3202))), 0u, _e3122);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3232;
                                } else {
                                    let _e3236 = storage_0_20_[_e2068];
                                    let _e3242 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e3092, _e3094, _e3096), u32(bitcast<f32>(_e3236)), _e3122);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3242;
                                }
                            } else {
                                let _e3248 = storage_0_20_[(_e1321 + 20u)];
                                let _e3254 = storage_0_20_[(_e1321 + 24u)];
                                let _e3260 = storage_0_20_[(_e1321 + 28u)];
                                let _e3266 = storage_0_20_[(_e1321 + 32u)];
                                let _e3278 = storage_0_20_[(_e1321 + 21u)];
                                let _e3284 = storage_0_20_[(_e1321 + 25u)];
                                let _e3290 = storage_0_20_[(_e1321 + 29u)];
                                let _e3296 = storage_0_20_[(_e1321 + 33u)];
                                let _e3308 = storage_0_20_[(_e1321 + 22u)];
                                let _e3314 = storage_0_20_[(_e1321 + 26u)];
                                let _e3320 = storage_0_20_[(_e1321 + 30u)];
                                let _e3326 = storage_0_20_[(_e1321 + 34u)];
                                let _e3338 = storage_0_20_[(_e1321 + 23u)];
                                let _e3344 = storage_0_20_[(_e1321 + 27u)];
                                let _e3350 = storage_0_20_[(_e1321 + 31u)];
                                let _e3356 = storage_0_20_[(_e1321 + 35u)];
                                let _e3363 = ((((_e404 * bitcast<f32>(_e3338)) + (_e405 * bitcast<f32>(_e3344))) + (_e406 * bitcast<f32>(_e3350))) + bitcast<f32>(_e3356));
                                let _e3368 = (((((((_e404 * bitcast<f32>(_e3248)) + (_e405 * bitcast<f32>(_e3254))) + (_e406 * bitcast<f32>(_e3260))) + bitcast<f32>(_e3266)) / _e3363) * 0.5f) + 0.5f);
                                let _e3373 = (0.5f - ((((((_e404 * bitcast<f32>(_e3278)) + (_e405 * bitcast<f32>(_e3284))) + (_e406 * bitcast<f32>(_e3290))) + bitcast<f32>(_e3296)) / _e3363) * 0.5f));
                                let _e3378 = storage_0_20_[(_e1321 | 3u)];
                                let _e3379 = bitcast<f32>(_e3378);
                                let _e3382 = storage_0_20_[_e2068];
                                if (_e3379 > 0f) {
                                    let _e3391 = storage_0_20_[(_e1321 | 1u)];
                                    let _e3397 = storage_0_20_[(_e1321 | 2u)];
                                    let _e3401 = storage_0_20_[_e2068];
                                    let _e3406 = (((bitcast<f32>(_e3401) - _e3379) * 0.25f) / _e3379);
                                    let _e3408 = (1f - _e3406);
                                    let _e3410 = select(_e3368, _e3406, (_e3368 < _e3406));
                                    let _e3414 = select(_e3373, _e3406, (_e3373 < _e3406));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3414, _e3408, (_e3414 > _e3408)) * _e3379) + bitcast<f32>(_e3397));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3410, _e3408, (_e3410 > _e3408)) * _e3379) + bitcast<f32>(_e3391));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3382));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3373;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3368;
                                }
                                let _e3429 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3431 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3433 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3440 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3433, _e3431), _e3429, ((((((_e404 * bitcast<f32>(_e3308)) + (_e405 * bitcast<f32>(_e3314))) + (_e406 * bitcast<f32>(_e3320))) + bitcast<f32>(_e3326)) / _e3363) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3440;
                            }
                        }
                    }
                    let _e3443 = _0_u002e_sroa_u002e_0_u002e_0_5;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3443, _e1290, (_e1290 < _e3443));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1290;
                }
                let _e3449 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3449;
                let _e3453 = storage_0_20_[_e1321];
                let _e3454 = bitcast<f32>(_e3453);
                let _e3457 = storage_0_20_[_e1321];
                let _e3458 = bitcast<f32>(_e3457);
                let _e3461 = storage_0_20_[_e1331];
                let _e3464 = storage_0_20_[_e1336];
                let _e3467 = storage_0_20_[_e1341];
                if (_e3458 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3461);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3464);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3467);
                } else {
                    let _e3480 = storage_0_20_[(_e1321 | 1u)];
                    let _e3481 = bitcast<f32>(_e3480);
                    let _e3486 = storage_0_20_[(_e1321 | 2u)];
                    let _e3487 = bitcast<f32>(_e3486);
                    let _e3492 = storage_0_20_[(_e1321 | 3u)];
                    let _e3493 = bitcast<f32>(_e3492);
                    if (_e3458 < 4f) {
                        let _e3498 = storage_0_20_[_e1570];
                        let _e3501 = storage_0_20_[_e1575];
                        let _e3504 = storage_0_20_[_e1580];
                        let _e3505 = bitcast<f32>(_e3498);
                        let _e3506 = bitcast<f32>(_e3501);
                        let _e3507 = bitcast<f32>(_e3504);
                        let _e3511 = (1f / length(vec3<f32>(_e3505, _e3506, _e3507)));
                        let _e3512 = (_e3511 * _e3505);
                        let _e3513 = (_e3511 * _e3506);
                        let _e3514 = (_e3511 * _e3507);
                        let _e3517 = storage_0_20_[_e1613];
                        let _e3518 = bitcast<f32>(_e3517);
                        let _e3521 = storage_0_20_[_e1607];
                        let _e3522 = bitcast<f32>(_e3521);
                        let _e3523 = bitcast<f32>(_e3461);
                        let _e3524 = bitcast<f32>(_e3464);
                        let _e3525 = bitcast<f32>(_e3467);
                        let _e3526 = (_e404 - _e3523);
                        let _e3527 = (_e405 - _e3524);
                        let _e3528 = (_e406 - _e3525);
                        let _e3532 = (1f / length(vec3<f32>(_e3481, _e3487, _e3493)));
                        let _e3533 = (_e3532 * _e3481);
                        let _e3534 = (_e3532 * _e3487);
                        let _e3535 = (_e3532 * _e3493);
                        let _e3540 = clamp(dot(vec3<f32>(_e3526, _e3527, _e3528), vec3<f32>(_e3512, _e3513, _e3514)), -(_e3518), _e3518);
                        let _e3545 = clamp(dot(vec3<f32>(_e3526, _e3527, _e3528), vec3<f32>(_e3533, _e3534, _e3535)), -(_e3522), _e3522);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3512 * _e3540) + (_e3533 * _e3545)) + _e3523);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3513 * _e3540) + (_e3534 * _e3545)) + _e3524);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3514 * _e3540) + (_e3535 * _e3545)) + _e3525);
                    } else {
                        let _e3563 = storage_0_20_[_e1613];
                        let _e3567 = (1f / length(vec3<f32>(_e3481, _e3487, _e3493)));
                        let _e3568 = (_e3567 * _e3481);
                        let _e3569 = (_e3567 * _e3487);
                        let _e3570 = (_e3567 * _e3493);
                        let _e3571 = bitcast<f32>(_e3461);
                        let _e3572 = bitcast<f32>(_e3464);
                        let _e3573 = bitcast<f32>(_e3467);
                        let _e3574 = (_e404 - _e3571);
                        let _e3575 = (_e405 - _e3572);
                        let _e3576 = (_e406 - _e3573);
                        let _e3579 = dot(vec3<f32>(_e3574, _e3575, _e3576), vec3<f32>(_e3568, _e3569, _e3570));
                        let _e3583 = (_e3574 - (_e3579 * _e3568));
                        let _e3584 = (_e3575 - (_e3579 * _e3569));
                        let _e3585 = (_e3576 - (_e3579 * _e3570));
                        let _e3587 = length(vec3<f32>(_e3583, _e3584, _e3585));
                        if (_e3587 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3563) / _e3587), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3598 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3583 * _e3598) + _e3571);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3584 * _e3598) + _e3572);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3585 * _e3598) + _e3573);
                    }
                }
                let _e3609 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3611 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3613 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3614 = (_e3609 - _e404);
                let _e3615 = (_e3611 - _e405);
                let _e3616 = (_e3613 - _e406);
                let _e3618 = length(vec3<f32>(_e3614, _e3615, _e3616));
                let _e3624 = (1f / select(_e3618, 0.000001f, (_e3618 < 0.000001f)));
                let _e3632 = select(1f, 0f, (_e3454 < 0.5f));
                let _e3635 = storage_0_20_[_e1570];
                let _e3638 = storage_0_20_[_e1575];
                let _e3641 = storage_0_20_[_e1580];
                let _e3642 = bitcast<f32>(_e3635);
                let _e3643 = bitcast<f32>(_e3638);
                let _e3644 = bitcast<f32>(_e3641);
                let _e3648 = (1f / length(vec3<f32>(_e3642, _e3643, _e3644)));
                let _e3657 = storage_0_20_[_e1321];
                let _e3658 = bitcast<f32>(_e3657);
                if (_e3658 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3667 = storage_0_20_[_e1613];
                    let _e3668 = bitcast<f32>(_e3667);
                    if (_e3658 < 4f) {
                        let _e3671 = storage_0_20_[_e1607];
                        let _e3672 = bitcast<f32>(_e3671);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3668 * _e3668) + (_e3672 * _e3672)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3668;
                    }
                }
                let _e3680 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3683 = (!((_e3454 < 2.5f)) & (_e3680 < 0.000001f));
                let _e3690 = mix(select((_e3648 * _e3642), 0f, _e3683), (_e3614 * _e3624), _e3632);
                let _e3691 = mix(select((_e3648 * _e3643), 0f, _e3683), (_e3615 * _e3624), _e3632);
                let _e3692 = mix(select((_e3648 * _e3644), 1f, _e3683), (_e3616 * _e3624), _e3632);
                let _e3696 = (1f / length(vec3<f32>(_e3690, _e3691, _e3692)));
                let _e3697 = (_e3690 * _e3696);
                let _e3698 = (_e3691 * _e3696);
                let _e3699 = (_e3692 * _e3696);
                let _e3702 = storage_0_20_[_e1321];
                let _e3703 = bitcast<f32>(_e3702);
                if (_e3703 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3712 = storage_0_20_[_e1613];
                    let _e3713 = bitcast<f32>(_e3712);
                    if (_e3703 < 4f) {
                        let _e3716 = storage_0_20_[_e1607];
                        let _e3717 = bitcast<f32>(_e3716);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3713 * _e3713) + (_e3717 * _e3717)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3713;
                    }
                }
                let _e3725 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3725 <= 0f)) {
                    let _e3731 = storage_0_20_[_e1321];
                    let _e3732 = bitcast<f32>(_e3731);
                    let _e3735 = storage_0_20_[_e1331];
                    let _e3738 = storage_0_20_[_e1336];
                    let _e3741 = storage_0_20_[_e1341];
                    if (_e3732 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3735);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3738);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3741);
                    } else {
                        let _e3754 = storage_0_20_[(_e1321 | 1u)];
                        let _e3755 = bitcast<f32>(_e3754);
                        let _e3760 = storage_0_20_[(_e1321 | 2u)];
                        let _e3761 = bitcast<f32>(_e3760);
                        let _e3766 = storage_0_20_[(_e1321 | 3u)];
                        let _e3767 = bitcast<f32>(_e3766);
                        if (_e3732 < 4f) {
                            let _e3772 = storage_0_20_[_e1570];
                            let _e3775 = storage_0_20_[_e1575];
                            let _e3778 = storage_0_20_[_e1580];
                            let _e3779 = bitcast<f32>(_e3772);
                            let _e3780 = bitcast<f32>(_e3775);
                            let _e3781 = bitcast<f32>(_e3778);
                            let _e3785 = (1f / length(vec3<f32>(_e3779, _e3780, _e3781)));
                            let _e3786 = (_e3785 * _e3779);
                            let _e3787 = (_e3785 * _e3780);
                            let _e3788 = (_e3785 * _e3781);
                            let _e3791 = storage_0_20_[_e1613];
                            let _e3792 = bitcast<f32>(_e3791);
                            let _e3795 = storage_0_20_[_e1607];
                            let _e3796 = bitcast<f32>(_e3795);
                            let _e3797 = bitcast<f32>(_e3735);
                            let _e3798 = bitcast<f32>(_e3738);
                            let _e3799 = bitcast<f32>(_e3741);
                            let _e3800 = (_e404 - _e3797);
                            let _e3801 = (_e405 - _e3798);
                            let _e3802 = (_e406 - _e3799);
                            let _e3806 = (1f / length(vec3<f32>(_e3755, _e3761, _e3767)));
                            let _e3807 = (_e3806 * _e3755);
                            let _e3808 = (_e3806 * _e3761);
                            let _e3809 = (_e3806 * _e3767);
                            let _e3814 = clamp(dot(vec3<f32>(_e3800, _e3801, _e3802), vec3<f32>(_e3786, _e3787, _e3788)), -(_e3792), _e3792);
                            let _e3819 = clamp(dot(vec3<f32>(_e3800, _e3801, _e3802), vec3<f32>(_e3807, _e3808, _e3809)), -(_e3796), _e3796);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3786 * _e3814) + (_e3807 * _e3819)) + _e3797);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3787 * _e3814) + (_e3808 * _e3819)) + _e3798);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3788 * _e3814) + (_e3809 * _e3819)) + _e3799);
                        } else {
                            let _e3837 = storage_0_20_[_e1613];
                            let _e3841 = (1f / length(vec3<f32>(_e3755, _e3761, _e3767)));
                            let _e3842 = (_e3841 * _e3755);
                            let _e3843 = (_e3841 * _e3761);
                            let _e3844 = (_e3841 * _e3767);
                            let _e3845 = bitcast<f32>(_e3735);
                            let _e3846 = bitcast<f32>(_e3738);
                            let _e3847 = bitcast<f32>(_e3741);
                            let _e3848 = (_e404 - _e3845);
                            let _e3849 = (_e405 - _e3846);
                            let _e3850 = (_e406 - _e3847);
                            let _e3853 = dot(vec3<f32>(_e3848, _e3849, _e3850), vec3<f32>(_e3842, _e3843, _e3844));
                            let _e3857 = (_e3848 - (_e3853 * _e3842));
                            let _e3858 = (_e3849 - (_e3853 * _e3843));
                            let _e3859 = (_e3850 - (_e3853 * _e3844));
                            let _e3861 = length(vec3<f32>(_e3857, _e3858, _e3859));
                            if (_e3861 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3837) / _e3861), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3872 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3857 * _e3872) + _e3845);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3858 * _e3872) + _e3846);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3859 * _e3872) + _e3847);
                        }
                    }
                    let _e3883 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3885 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3887 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3892 = length(vec3<f32>((_e3883 - _e404), (_e3885 - _e405), (_e3887 - _e406)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3725 / select(_e3892, 0.000001f, (_e3892 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3905 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3910 = ((_e414 + _e3697) + 0f);
                let _e3912 = ((_e415 + _e3698) + 0f);
                let _e3914 = ((_e416 + _e3699) + 0.000001f);
                let _e3918 = (1f / length(vec3<f32>(_e3910, _e3912, _e3914)));
                let _e3919 = (_e3910 * _e3918);
                let _e3920 = (_e3912 * _e3918);
                let _e3921 = (_e3914 * _e3918);
                let _e3924 = dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e3697, _e3698, _e3699));
                let _e3928 = select(_e3924, 0.000001f, (_e3924 < 0.000001f));
                if (_e3928 > 0.000001f) {
                    let _e3931 = (_e787 + _e3905);
                    let _e3935 = select(1f, _e3931, (_e3931 < 1f));
                    let _e3938 = dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e3919, _e3920, _e3921));
                    let _e3942 = select(_e3938, 0.000001f, (_e3938 < 0.000001f));
                    let _e3945 = dot(vec3<f32>(_e414, _e415, _e416), vec3<f32>(_e3919, _e3920, _e3921));
                    let _e3949 = select(_e3945, 0.000001f, (_e3945 < 0.000001f));
                    let _e3950 = mix(_e1167, _e1031, _e30.y);
                    let _e3951 = mix(_e1167, _e1032, _e30.y);
                    let _e3952 = mix(_e1167, _e1033, _e30.y);
                    let _e3956 = pow(abs(0.85714287f), 5f);
                    let _e3960 = select(_e3956, -(_e3956), (0.85714287f < 0f));
                    let _e3962 = (1f - _e3950);
                    let _e3964 = (_e3950 + (_e3962 * _e3960));
                    let _e3966 = (1f - _e3951);
                    let _e3968 = (_e3951 + (_e3966 * _e3960));
                    let _e3970 = (1f - _e3952);
                    let _e3972 = (_e3952 + (_e3970 * _e3960));
                    let _e3977 = (1f - _e3949);
                    let _e3988 = ((_e3949 * pow(abs(_e3977), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3991 = pow(abs(_e3977), 5f);
                    let _e3995 = select(_e3991, -(_e3991), (_e3977 < 0f));
                    let _e4017 = mix(_e1167, _e1031, _e30.y);
                    let _e4018 = mix(_e1167, _e1032, _e30.y);
                    let _e4019 = mix(_e1167, _e1033, _e30.y);
                    let _e4023 = pow(abs(0.85714287f), 5f);
                    let _e4027 = select(_e4023, -(_e4023), (0.85714287f < 0f));
                    let _e4029 = (1f - _e4017);
                    let _e4031 = (_e4017 + (_e4029 * _e4027));
                    let _e4033 = (1f - _e4018);
                    let _e4035 = (_e4018 + (_e4033 * _e4027));
                    let _e4037 = (1f - _e4019);
                    let _e4039 = (_e4019 + (_e4037 * _e4027));
                    let _e4053 = ((_e3949 * pow(abs(_e3977), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4056 = pow(abs(_e3977), 5f);
                    let _e4060 = select(_e4056, -(_e4056), (_e3977 < 0f));
                    let _e4082 = (_e3935 * _e3935);
                    let _e4084 = (_e4082 * sqrt(_e1177));
                    let _e4087 = (_e1172 * (_e4082 * sqrt(_e1177)));
                    let _e4090 = dot(vec3<f32>(_e3919, _e3920, _e3921), vec3<f32>(_e820, _e821, _e822));
                    let _e4093 = dot(vec3<f32>(_e3919, _e3920, _e3921), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                    let _e4095 = (_e4084 * _e4084);
                    let _e4098 = (_e4087 * _e4087);
                    let _e4101 = (_e3942 * _e3942);
                    let _e4102 = (_e4101 + (((_e4090 * _e4090) / _e4095) + ((_e4093 * _e4093) / _e4098)));
                    let _e4109 = (1f / (_e4102 * (((_e4084 * 3.1415927f) * _e4087) * _e4102)));
                    let _e4112 = dot(vec3<f32>(_e414, _e415, _e416), vec3<f32>(_e820, _e821, _e822));
                    let _e4115 = dot(vec3<f32>(_e414, _e415, _e416), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                    let _e4118 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(_e820, _e821, _e822));
                    let _e4121 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                    let _e4127 = (_e3928 * _e3928);
                    let _e4147 = (0.5f / max(((_e423 * sqrt(max((_e4127 + ((_e4095 * (_e4118 * _e4118)) + (_e4098 * (_e4121 * _e4121)))), 0.000001f))) + (_e3928 * sqrt(max((_e951 + ((_e4095 * (_e4112 * _e4112)) + (_e4098 * (_e4115 * _e4115)))), 0.000001f)))), 0.000001f));
                    let _e4164 = select(_e3935, _e1159, (_e3935 < _e1159));
                    let _e4168 = (1f / length(vec3<f32>(_e1181, _e1182, _e1183)));
                    let _e4175 = (_e3697 - (_e265 * _e3928));
                    let _e4176 = (_e3698 - (_e266 * _e3928));
                    let _e4177 = (_e3699 - (_e267 * _e3928));
                    let _e4181 = (1f / length(vec3<f32>(_e4175, _e4176, _e4177)));
                    let _e4187 = dot(vec3<f32>((_e1181 * _e4168), (_e1182 * _e4168), (_e1183 * _e4168)), vec3<f32>((_e4175 * _e4181), (_e4176 * _e4181), (_e4177 * _e4181)));
                    let _e4194 = max((_e4164 * _e4164), 0.000001f);
                    let _e4195 = (_e4194 * _e4194);
                    let _e4208 = acos(max(_e423, 0f));
                    let _e4211 = acos(max(_e3928, 0f));
                    let _e4235 = (max((1f - dot(vec3<f32>((max(((_e3950 + (_e3962 * _e3995)) - ((_e3964 - (_e3964 * _e1168)) * _e3988)), 0f) * _e1022), (max(((_e3951 + (_e3966 * _e3995)) - ((_e3968 - (_e3968 * _e1169)) * _e3988)), 0f) * _e1022), (max(((_e3952 + (_e3970 * _e3995)) - ((_e3972 - (_e3972 * _e1170)) * _e3988)), 0f) * _e1022)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4195 * 0.5f) / (_e4195 + 0.57f))) + (tan(min(_e4208, _e4211)) * ((((_e4195 * 0.45f) / (_e4195 + 0.09f)) * select(0f, _e4187, (_e4187 > 0f))) * sin(max(_e4208, _e4211))))) * 0.31830987f));
                    let _e4248 = (_e1114 * ((_e1008 * ((((max(((_e4017 + (_e4029 * _e4060)) - ((_e4031 - (_e4031 * _e1168)) * _e4053)), 0f) * _e1022) * _e4109) * _e4147) * _e1021)) + (_e1008 * (((_e20.x * _e87) * _e4235) * _e1021))));
                    let _e4249 = (_e1116 * ((_e1013 * ((((max(((_e4018 + (_e4033 * _e4060)) - ((_e4035 - (_e4035 * _e1169)) * _e4053)), 0f) * _e1022) * _e4109) * _e4147) * _e1021)) + (_e1013 * (((_e20.y * _e87) * _e4235) * _e1021))));
                    let _e4250 = (_e1118 * ((_e1018 * ((((max(((_e4019 + (_e4037 * _e4060)) - ((_e4039 - (_e4039 * _e1170)) * _e4053)), 0f) * _e1022) * _e4109) * _e4147) * _e1021)) + (_e1018 * (((_e20.z * _e87) * _e4235) * _e1021))));
                    if (_e68 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1304;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1302;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1300;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1298;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1296;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1294;
                    } else {
                        let _e4257 = mix(_e1167, _e1031, _e30.y);
                        let _e4258 = mix(_e1167, _e1032, _e30.y);
                        let _e4259 = mix(_e1167, _e1033, _e30.y);
                        let _e4263 = pow(abs(0.85714287f), 5f);
                        let _e4267 = select(_e4263, -(_e4263), (0.85714287f < 0f));
                        let _e4269 = (1f - _e4257);
                        let _e4271 = (_e4257 + (_e4269 * _e4267));
                        let _e4273 = (1f - _e4258);
                        let _e4275 = (_e4258 + (_e4273 * _e4267));
                        let _e4277 = (1f - _e4259);
                        let _e4279 = (_e4259 + (_e4277 * _e4267));
                        let _e4293 = ((_e3949 * pow(abs(_e3977), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4296 = pow(abs(_e3977), 5f);
                        let _e4300 = select(_e4296, -(_e4296), (_e3977 < 0f));
                        let _e4323 = (_e4082 * sqrt(_e1177));
                        let _e4326 = (_e1172 * (_e4082 * sqrt(_e1177)));
                        let _e4329 = dot(vec3<f32>(_e3919, _e3920, _e3921), vec3<f32>(_e820, _e821, _e822));
                        let _e4332 = dot(vec3<f32>(_e3919, _e3920, _e3921), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                        let _e4334 = (_e4323 * _e4323);
                        let _e4337 = (_e4326 * _e4326);
                        let _e4340 = (_e4101 + (((_e4329 * _e4329) / _e4334) + ((_e4332 * _e4332) / _e4337)));
                        let _e4347 = (1f / (_e4340 * (((_e4323 * 3.1415927f) * _e4326) * _e4340)));
                        let _e4350 = dot(vec3<f32>(_e414, _e415, _e416), vec3<f32>(_e820, _e821, _e822));
                        let _e4353 = dot(vec3<f32>(_e414, _e415, _e416), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                        let _e4356 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(_e820, _e821, _e822));
                        let _e4359 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                        let _e4384 = (0.5f / max(((_e423 * sqrt(max((_e4127 + ((_e4334 * (_e4356 * _e4356)) + (_e4337 * (_e4359 * _e4359)))), 0.000001f))) + (_e3928 * sqrt(max((_e951 + ((_e4334 * (_e4350 * _e4350)) + (_e4337 * (_e4353 * _e4353)))), 0.000001f)))), 0.000001f));
                        let _e4400 = (_e1114 * (_e1008 * ((((max(((_e4257 + (_e4269 * _e4300)) - ((_e4271 - (_e4271 * _e1168)) * _e4293)), 0f) * _e1022) * _e4347) * _e4384) * _e1021)));
                        let _e4401 = (_e1116 * (_e1013 * ((((max(((_e4258 + (_e4273 * _e4300)) - ((_e4275 - (_e4275 * _e1169)) * _e4293)), 0f) * _e1022) * _e4347) * _e4384) * _e1021)));
                        let _e4402 = (_e1118 * (_e1018 * ((((max(((_e4259 + (_e4277 * _e4300)) - ((_e4279 - (_e4279 * _e1170)) * _e4293)), 0f) * _e1022) * _e4347) * _e4384) * _e1021)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1304 + (_e2650 * (_e3928 * _e4400)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1302 + (_e2651 * (_e3928 * _e4401)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1300 + (_e2652 * (_e3928 * _e4402)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1298 + (_e2650 * (_e3928 * (_e4248 - _e4400))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1296 + (_e2651 * (_e3928 * (_e4249 - _e4401))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1294 + (_e2652 * (_e3928 * (_e4250 - _e4402))));
                    }
                    let _e4431 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4433 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4435 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4437 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4439 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4441 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e1039 {
                        let _e4444 = pow(abs(_e3977), 5f);
                        let _e4452 = (_e1191 * sqrt(_e1198));
                        let _e4455 = (_e1193 * (_e1191 * sqrt(_e1198)));
                        let _e4458 = dot(vec3<f32>(_e3919, _e3920, _e3921), vec3<f32>(_e820, _e821, _e822));
                        let _e4461 = dot(vec3<f32>(_e3919, _e3920, _e3921), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                        let _e4463 = (_e4452 * _e4452);
                        let _e4466 = (_e4455 * _e4455);
                        let _e4469 = (_e4101 + (((_e4458 * _e4458) / _e4463) + ((_e4461 * _e4461) / _e4466)));
                        let _e4479 = dot(vec3<f32>(_e414, _e415, _e416), vec3<f32>(_e820, _e821, _e822));
                        let _e4482 = dot(vec3<f32>(_e414, _e415, _e416), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                        let _e4485 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(_e820, _e821, _e822));
                        let _e4488 = dot(vec3<f32>(_e3697, _e3698, _e3699), vec3<f32>(cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).x, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).y, cross(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e820, _e821, _e822)).z));
                        let _e4515 = ((_e1188 + ((1f - _e1188) * select(_e4444, -(_e4444), (_e3977 < 0f)))) * ((1f / (_e4469 * (((_e4452 * 3.1415927f) * _e4455) * _e4469))) * (0.5f / max(((_e423 * sqrt(max((_e4127 + ((_e4463 * (_e4485 * _e4485)) + (_e4466 * (_e4488 * _e4488)))), 0.000001f))) + (_e3928 * sqrt(max((_e951 + ((_e4463 * (_e4479 * _e4479)) + (_e4466 * (_e4482 * _e4482)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4515 * bitcast<f32>(_e680)) * _e1019);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4515 * bitcast<f32>(_e685)) * _e1019);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4515 * bitcast<f32>(_e690)) * _e1019);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4532 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4534 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4536 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1202 <= 0f)) {
                        let _e4539 = (((_e1207 + -1f) * _e4101) + 1f);
                        let _e4560 = ((_e3949 * ((1f / ((_e1207 * (((1f / _e423) + (1f / _e3928)) + -2f)) + 1f)) * (_e1207 / ((_e4539 * _e4539) * 3.1415927f)))) / max(((_e423 * 4f) * _e3928), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4560 * bitcast<f32>(_e645)) * _e1202);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4560 * bitcast<f32>(_e650)) * _e1202);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4560 * bitcast<f32>(_e655)) * _e1202);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4577 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4579 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4581 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1217 <= 0f)) {
                        let _e4583 = ((_e787 * _e787) * sqrt(_e1177));
                        if !((_e1218 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e555), 0.000001f))) / _e1218);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e560), 0.000001f))) / _e1218);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e565), 0.000001f))) / _e1218);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4603 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4605 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4607 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4610 = pow(abs(_e1240), 5f);
                        let _e4619 = (_e4583 * _e4583);
                        let _e4624 = ((_e4101 * (_e4619 + -1f)) + 1f);
                        let _e4630 = (1f - _e4619);
                        let _e4649 = ((1f - (_e1167 + ((1f - _e1167) * select(_e4610, -(_e4610), (_e1240 < 0f))))) * ((_e4619 / (_e4624 * (_e4624 * 3.1415927f))) * (0.5f / max(((_e423 * sqrt(max((_e4619 + (_e4127 * _e4630)), 0.000001f))) + (_e3928 * sqrt(max((_e4619 + (_e951 * _e4630)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1218 * -(_e4603))) * _e4649) * bitcast<f32>(_e555)) * _e1217);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1218 * -(_e4605))) * _e4649) * bitcast<f32>(_e560)) * _e1217);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1218 * -(_e4607))) * _e4649) * bitcast<f32>(_e565)) * _e1217);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4678 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4680 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4682 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1023 <= 0f)) {
                        let _e4687 = length(vec3<f32>((_e1181 - _e4175), (_e1182 - _e4176), (_e1183 - _e4177)));
                        let _e4689 = sqrt(3f);
                        let _e4712 = -(_e4687);
                        let _e4720 = (max(((clamp(((_e423 * _e3928) + (((_e955 + max((1f - _e4127), 0f)) - (_e4687 * _e4687)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e605)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1251 * bitcast<f32>(_e600)), 0.000001f)) * _e4689) * _e4712)) * _e4720) * _e1034) * _e1023);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1251 * bitcast<f32>(_e625)), 0.000001f)) * _e4689) * _e4712)) * _e4720) * _e1035) * _e1023);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1251 * bitcast<f32>(_e630)), 0.000001f)) * _e4689) * _e4712)) * _e4720) * _e1036) * _e1023);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4740 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4742 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4744 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1310 + (_e2650 * (_e3928 * (((_e4248 + _e4532) + (_e4577 + _e4678)) + _e4740))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1308 + (_e2651 * (_e3928 * (((_e4249 + _e4534) + (_e4579 + _e4680)) + _e4742))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1306 + (_e2652 * (_e3928 * (((_e4250 + _e4536) + (_e4581 + _e4682)) + _e4744))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4431;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4433;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4435;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4437;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4439;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4441;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1310;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1308;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1306;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1304;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1302;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1300;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1298;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1296;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1294;
                }
                let _e4785 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4785;
                let _e4788 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4788;
                let _e4791 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4791;
                let _e4794 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4794;
                let _e4797 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4797;
                let _e4800 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4800;
                let _e4803 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4803;
                let _e4806 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4806;
                let _e4809 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4809;
                let _e4812 = (_e1292 + 1u);
                if (_e4812 == _e1128) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4785;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4788;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4791;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4794;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4797;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4800;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4803;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4806;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4809;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3449;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3449;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4812;
                    diff_acc_u002e_sroa_u002e_9_ = _e4809;
                    diff_acc_u002e_sroa_u002e_6_ = _e4806;
                    diff_acc_u002e_sroa_u002e_0_ = _e4803;
                    spec_acc_u002e_sroa_u002e_9_ = _e4800;
                    spec_acc_u002e_sroa_u002e_6_ = _e4797;
                    spec_acc_u002e_sroa_u002e_0_ = _e4794;
                    lo_u002e_sroa_u002e_9_ = _e4791;
                    lo_u002e_sroa_u002e_6_ = _e4788;
                    lo_u002e_sroa_u002e_0_ = _e4785;
                    continue;
                }
            }
        }
        let _e4874 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4876 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4878 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4880 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4882 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4884 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4886 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4888 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4890 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4892 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4902 = uniform_struct_0_1_.f0_.x;
        let _e4906 = uniform_struct_0_1_.f0_.y;
        let _e4910 = uniform_struct_0_1_.f0_.z;
        let _e4914 = (_e50 * (mix(_e20.x, (_e20.x * _e1022), _e30.y) * _e4902));
        let _e4915 = (_e50 * (mix(_e20.y, (_e20.y * _e1022), _e30.y) * _e4906));
        let _e4916 = (_e50 * (mix(_e20.z, (_e20.z * _e1022), _e30.y) * _e4910));
        let _e4917 = bitcast<f32>(_e715);
        if !((_e4917 <= 0f)) {
            let _e4921 = ((_e36.x * bitcast<f32>(_e720)) * _e4917);
            let _e4922 = ((_e36.y * bitcast<f32>(_e725)) * _e4917);
            let _e4923 = ((_e30.z * bitcast<f32>(_e730)) * _e4917);
            let _e4925 = (1f - _e423);
            let _e4928 = pow(abs(_e4925), 5f);
            let _e4938 = ((1f - _e1019) + ((1f - select(_e4928, -(_e4928), (_e4925 < 0f))) * _e1019));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4921 + ((((_e4921 * bitcast<f32>(_e680)) * _e4938) - _e4921) * _e1019));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4922 + ((((_e4922 * bitcast<f32>(_e685)) * _e4938) - _e4922) * _e1019));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4923 + ((((_e4923 * bitcast<f32>(_e690)) * _e4938) - _e4923) * _e1019));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4967 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4969 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4971 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4972 = bitcast<f32>(_e510);
        let _e4977 = ((_e4972 + -1f) / (_e4972 + 1f));
        let _e4978 = (_e4977 * _e4977);
        let _e4986 = (dot(vec3<f32>(_e265, _e266, _e267), vec3<f32>(_e414, _e415, _e416)) * 2f);
        let _e4995 = uniform_struct_0_1_.f4_;
        let _e5000 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e265 * _e4986) - _e414), ((_e266 * _e4986) - _e415), ((_e267 * _e4986) - _e416)), (_e787 * _e4995));
        let _e5006 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e265, _e266, _e267));
        let _e5012 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e423, _e787));
        let _e5017 = uniform_struct_0_1_.f3_;
        let _e5024 = (_e5000.x * ((mix(_e4978, _e1031, _e30.y) * _e5012.x) + _e5012.y));
        let _e5025 = (_e5000.y * ((mix(_e4978, _e1032, _e30.y) * _e5012.x) + _e5012.y));
        let _e5026 = (_e5000.z * ((mix(_e4978, _e1033, _e30.y) * _e5012.x) + _e5012.y));
        let _e5030 = max((1f - _e5012.y), 0f);
        let _e5043 = (_e50 * (_e5017 * (_e5024 + (((_e20.x * _e94) * _e5006.x) * _e5030))));
        let _e5044 = (_e50 * (_e5017 * (_e5025 + (((_e20.y * _e94) * _e5006.y) * _e5030))));
        let _e5045 = (_e50 * (_e5017 * (_e5026 + (((_e20.z * _e94) * _e5006.z) * _e5030))));
        let _e5046 = (_e5017 * _e5024);
        let _e5047 = (_e5017 * _e5025);
        let _e5048 = (_e5017 * _e5026);
        let _e5061 = !((bitcast<f32>(_e745) >= 0.5f));
        let _e5062 = select(_e4967, (((_e4874 + _e4914) + _e4967) + _e5043), _e5061);
        let _e5063 = select(_e4969, (((_e4876 + _e4915) + _e4969) + _e5044), _e5061);
        let _e5064 = select(_e4971, (((_e4878 + _e4916) + _e4971) + _e5045), _e5061);
        let _e5068 = ((_e5062 <= _e5062) && (0f <= 0f));
        if _e5068 {
            if (abs(_e5062) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e5062;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5078 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e5082 = ((_e5063 <= _e5063) && (0f <= 0f));
        if _e5082 {
            if (abs(_e5063) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e5063;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5092 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e5096 = ((_e5064 <= _e5064) && (0f <= 0f));
        if _e5096 {
            if (abs(_e5064) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e5064;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5106 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e5068 {
            if !((abs(_e5062) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5127 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5082 {
            if !((abs(_e5063) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5139 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5096 {
            if !((abs(_e5064) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5151 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5153 = select(_e5151, _e5139, (_e5139 > _e5151));
        let _e5155 = select(_e5153, _e5127, (_e5127 > _e5153));
        let _e5166 = select(0f, 1f, (dot(vec3<f32>(_e5078, _e5092, _e5106), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5200 = (select(0f, 1f, (_e68 == 4u)) * _e787);
        let _e5207 = (select(0f, 1f, (_e68 == 6u)) * _e4892);
        let _e5219 = (f32(_e1127) * 0.125f);
        let _e5225 = (select(1f, _e5219, (_e5219 < 1f)) * 3f);
        let _e5229 = select(1f, _e5225, (_e5225 < 1f));
        let _e5231 = (_e5225 + -1f);
        let _e5235 = select(0f, _e5231, (_e5231 > 0f));
        let _e5239 = select(1f, _e5235, (_e5235 < 1f));
        let _e5241 = (_e5225 + -2f);
        let _e5245 = select(0f, _e5241, (_e5241 > 0f));
        let _e5249 = select(1f, _e5245, (_e5245 < 1f));
        let _e5274 = (((_e5207 + (_e143 + (_e5200 + ((_e117 * ((_e4886 + _e4914) + (_e5043 - _e5046))) + ((_e112 * _e5046) + ((_e107 * _e4880) + (_e102 * _e5078))))))) + (_e137 * mix(mix(_e5078, 1f, _e5166), 1f, _e5155))) + (_e142 * mix(mix(mix(0f, 0f, _e5229), 1f, _e5239), 1f, _e5249)));
        let _e5275 = (((_e5207 + (_e143 + (_e5200 + ((_e117 * ((_e4888 + _e4915) + (_e5044 - _e5047))) + ((_e112 * _e5047) + ((_e107 * _e4882) + (_e102 * _e5092))))))) + (_e137 * mix(mix(_e5092, 0f, _e5166), 0f, _e5155))) + (_e142 * mix(mix(mix(0f, 1f, _e5229), 1f, _e5239), 0f, _e5249)));
        let _e5276 = (((_e5207 + (_e143 + (_e5200 + ((_e117 * ((_e4890 + _e4916) + (_e5045 - _e5048))) + ((_e112 * _e5048) + ((_e107 * _e4884) + (_e102 * _e5106))))))) + (_e137 * mix(mix(_e5106, 0f, _e5166), 1f, _e5155))) + (_e142 * mix(mix(mix(1f, 0f, _e5229), 0f, _e5239), 0f, _e5249)));
        let _e5284 = (((_e5274 * 0.2126f) + (_e5275 * 0.7152f)) + (_e5276 * 0.0722f));
        let _e5291 = (_e272 / (select(_e5284, 0f, (_e5284 < 0f)) + 1f));
        let _e5295 = (_e199 + (_e5274 * _e5291));
        out_u002e_3_ = _e5295;
        let _e5297 = (_e201 + (_e5275 * _e5291));
        out_u002e_6_ = _e5297;
        let _e5299 = (_e203 + (_e5276 * _e5291));
        out_u002e_9_ = _e5299;
        let _e5302 = (_e181 + (_e272 * _e788));
        out_u002e_238_ = _e5302;
        let _e5304 = (_e183 + _e5291);
        out_u002e_239_ = _e5304;
        let _e5310 = select(0f, 1f, (_e197 == 0u));
        let _e5311 = mix(_e205, _e5274, _e5310);
        out_u002e_0_ = _e5311;
        let _e5313 = mix(_e207, _e5275, _e5310);
        out_u002e_0_1 = _e5313;
        let _e5315 = mix(_e209, _e5276, _e5310);
        out_u002e_0_2 = _e5315;
        let _e5319 = (_e185 + (_e5310 * (_e788 - _e185)));
        out_u002e_0_3 = _e5319;
        let _e5322 = (_e197 + 1u);
        if (_e5322 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5302;
            weight_u002e_sroa_u002e_0_ = _e5304;
            single_alpha_u002e_sroa_u002e_0_ = _e5319;
            covered_count_u002e_sroa_u002e_0_ = _e314;
            have_ref_u002e_sroa_u002e_0_ = select(_e189, _e272, (_e272 > _e189));
            disagree_acc_u002e_sroa_u002e_0_ = _e304;
            ref_depth_u002e_sroa_u002e_0_ = (_e193 + (_e279 * _e278));
            ref_id_u002e_sroa_u002e_0_ = select(_e195, _e228, _e275);
            s_u002e_sroa_u002e_0_ = _e5322;
            acc_u002e_sroa_u002e_0_ = _e5295;
            acc_u002e_sroa_u002e_4_ = _e5297;
            acc_u002e_sroa_u002e_7_ = _e5299;
            single_u002e_sroa_u002e_0_ = _e5311;
            single_u002e_sroa_u002e_4_ = _e5313;
            single_u002e_sroa_u002e_7_ = _e5315;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e211, _e265, _e278);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e213, _e266, _e278);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e215, _e267, _e278);
            continue;
        }
    }
    let _e5344 = out_u002e_17_;
    let _e5346 = out_u002e_16_;
    let _e5348 = out_u002e_239_;
    let _e5350 = out_u002e_3_;
    let _e5352 = out_u002e_6_;
    let _e5354 = out_u002e_9_;
    let _e5356 = out_u002e_0_;
    let _e5358 = out_u002e_0_1;
    let _e5360 = out_u002e_0_2;
    let _e5362 = out_u002e_238_;
    let _e5364 = out_u002e_0_3;
    let _e5369 = select(0f, 1f, (_e5344 == 0f));
    let _e5382 = select(0f, 1f, select(false, (select(1f, _e5346, (_e5346 < 1f)) == 0f), (_e5344 == 4f)));
    let _e5386 = (1f - select(_e5369, _e5382, (_e5382 > _e5369)));
    let _e5390 = select(_e5348, 0.000001f, (_e5348 < 0.000001f));
    let _e5392 = (1f / _e5390);
    fragment_out = vec4<f32>(mix(_e5356, (_e5350 * _e5392), _e5386), mix(_e5358, (_e5352 * _e5392), _e5386), mix(_e5360, (_e5354 * _e5392), _e5386), (_e5364 + (((_e5362 / _e5390) - _e5364) * _e5386)));
    let _e5406 = fragment_out;
    return _e5406;
}
