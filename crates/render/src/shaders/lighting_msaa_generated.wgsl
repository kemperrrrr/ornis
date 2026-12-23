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
    var out_u002e_16_: f32;
    var out_u002e_17_: f32;
    var out_u002e_241_: f32;
    var out_u002e_242_: f32;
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
    let _e113 = select(0f, 1f, (_e51 == 8u));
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
        let _e151 = alpha_acc_u002e_sroa_u002e_0_;
        let _e153 = weight_u002e_sroa_u002e_0_;
        let _e155 = single_alpha_u002e_sroa_u002e_0_;
        let _e157 = covered_count_u002e_sroa_u002e_0_;
        let _e159 = have_ref_u002e_sroa_u002e_0_;
        let _e161 = disagree_acc_u002e_sroa_u002e_0_;
        let _e163 = ref_depth_u002e_sroa_u002e_0_;
        let _e165 = ref_id_u002e_sroa_u002e_0_;
        let _e167 = s_u002e_sroa_u002e_0_;
        let _e169 = acc_u002e_sroa_u002e_0_;
        let _e171 = acc_u002e_sroa_u002e_4_;
        let _e173 = acc_u002e_sroa_u002e_7_;
        let _e175 = single_u002e_sroa_u002e_0_;
        let _e177 = single_u002e_sroa_u002e_4_;
        let _e179 = single_u002e_sroa_u002e_7_;
        let _e181 = ref_normal_u002e_sroa_u002e_0_;
        let _e183 = ref_normal_u002e_sroa_u002e_4_;
        let _e185 = ref_normal_u002e_sroa_u002e_6_;
        let _e190 = textureLoad(tex_0_8_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e167);
        let _e195 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e167);
        let _e198 = (_e195.x & 4095u);
        let _e203 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e167);
        let _e208 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), _e167);
        let _e214 = ((1f - abs(_e203.x)) - abs(_e208.y));
        let _e219 = select(0f, -(_e214), (_e214 < 0f));
        let _e223 = -(_e219);
        let _e229 = (_e203.x + select(_e223, _e219, !((_e203.x >= 0f))));
        let _e230 = (_e208.y + select(_e223, _e219, !((_e208.y >= 0f))));
        let _e234 = (1f / length(vec3<f32>(_e229, _e230, _e214)));
        let _e235 = (_e234 * _e229);
        let _e236 = (_e234 * _e230);
        let _e237 = (_e214 * _e234);
        let _e239 = (_e190 < 1f);
        let _e242 = select(0f, 1f, _e239);
        let _e245 = ((_e159 == 0f) & _e239);
        let _e248 = select(0f, 1f, _e245);
        let _e249 = (_e190 - _e163);
        let _e255 = select(0f, 1f, (abs(_e249) > 0.002f));
        let _e263 = select(0f, 1f, (dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e181, _e183, _e185)) < 0.999f));
        let _e267 = select(1f, 0f, (_e198 == _e165));
        let _e269 = select(_e263, _e267, (_e267 > _e263));
        let _e274 = (_e161 + (_e159 * (_e242 * select(_e255, _e269, (_e269 > _e255)))));
        out_u002e_16_ = _e274;
        let _e284 = (_e157 + _e242);
        out_u002e_17_ = _e284;
        let _e289 = uniform_struct_0_0_.f4_.w;
        let _e293 = uniform_struct_0_0_.f5_.w;
        let _e297 = uniform_struct_0_0_.f6_.w;
        let _e301 = uniform_struct_0_0_.f7_.w;
        let _e307 = (_e301 + (((_e60 * _e289) + (_e64 * _e293)) + (_e190 * _e297)));
        let _e311 = uniform_struct_0_0_.f4_.x;
        let _e315 = uniform_struct_0_0_.f5_.x;
        let _e319 = uniform_struct_0_0_.f6_.x;
        let _e323 = uniform_struct_0_0_.f7_.x;
        let _e333 = uniform_struct_0_0_.f4_.y;
        let _e337 = uniform_struct_0_0_.f5_.y;
        let _e341 = uniform_struct_0_0_.f6_.y;
        let _e345 = uniform_struct_0_0_.f7_.y;
        let _e355 = uniform_struct_0_0_.f4_.z;
        let _e359 = uniform_struct_0_0_.f5_.z;
        let _e363 = uniform_struct_0_0_.f6_.z;
        let _e367 = uniform_struct_0_0_.f7_.z;
        let _e374 = ((_e323 + (((_e60 * _e311) + (_e64 * _e315)) + (_e190 * _e319))) / _e307);
        let _e375 = ((_e345 + (((_e60 * _e333) + (_e64 * _e337)) + (_e190 * _e341))) / _e307);
        let _e376 = ((_e367 + (((_e60 * _e355) + (_e64 * _e359)) + (_e190 * _e363))) / _e307);
        let _e377 = (_e37 - _e374);
        let _e378 = (_e41 - _e375);
        let _e379 = (_e45 - _e376);
        let _e383 = (1f / length(vec3<f32>(_e377, _e378, _e379)));
        let _e384 = (_e377 * _e383);
        let _e385 = (_e378 * _e383);
        let _e386 = (_e383 * _e379);
        let _e389 = dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e384, _e385, _e386));
        let _e391 = (_e389 > 0.000001f);
        let _e393 = select(0.000001f, _e389, _e391);
        let _e395 = (_e198 * 80u);
        let _e398 = storage_0_2_[_e395];
        let _e403 = storage_0_2_[(_e395 | 1u)];
        let _e408 = storage_0_2_[(_e395 | 2u)];
        let _e413 = storage_0_2_[(_e395 | 4u)];
        let _e418 = storage_0_2_[(_e395 | 5u)];
        let _e423 = storage_0_2_[(_e395 | 6u)];
        let _e428 = storage_0_2_[(_e395 | 8u)];
        let _e430 = (_e395 | 9u);
        let _e433 = storage_0_2_[_e430];
        let _e434 = bitcast<f32>(_e433);
        let _e435 = dpdx(_e235);
        let _e436 = dpdx(_e236);
        let _e437 = dpdx(_e237);
        let _e438 = dpdy(_e235);
        let _e439 = dpdy(_e236);
        let _e440 = dpdy(_e237);
        let _e451 = (((dot(vec3<f32>(_e435, _e436, _e437), vec3<f32>(_e435, _e436, _e437)) + dot(vec3<f32>(_e438, _e439, _e440), vec3<f32>(_e438, _e439, _e440))) * 0.15f) * 2f);
        let _e456 = (_e434 * _e434);
        let _e458 = ((_e456 * _e456) + select(0.2f, _e451, (_e451 < 0.2f)));
        let _e462 = select(_e458, 0f, (_e458 < 0f));
        let _e466 = select(_e462, 1f, (_e462 > 1f));
        let _e472 = sqrt(sqrt(select(0f, _e466, (_e466 > 0f))));
        let _e480 = storage_0_2_[(_e395 | 10u)];
        let _e485 = storage_0_2_[(_e395 | 11u)];
        let _e490 = storage_0_2_[(_e395 | 12u)];
        let _e495 = storage_0_2_[(_e395 | 13u)];
        let _e500 = storage_0_2_[(_e395 | 14u)];
        let _e505 = storage_0_2_[(_e395 + 16u)];
        let _e510 = storage_0_2_[(_e395 + 17u)];
        let _e525 = storage_0_2_[(_e395 + 20u)];
        let _e530 = storage_0_2_[(_e395 + 21u)];
        let _e535 = storage_0_2_[(_e395 + 22u)];
        let _e560 = storage_0_2_[(_e395 + 28u)];
        let _e565 = storage_0_2_[(_e395 + 29u)];
        let _e570 = storage_0_2_[(_e395 + 30u)];
        let _e575 = storage_0_2_[(_e395 + 31u)];
        let _e580 = storage_0_2_[(_e395 + 32u)];
        let _e585 = storage_0_2_[(_e395 + 33u)];
        let _e590 = storage_0_2_[(_e395 + 34u)];
        let _e595 = storage_0_2_[(_e395 + 36u)];
        let _e600 = storage_0_2_[(_e395 + 37u)];
        let _e605 = storage_0_2_[(_e395 + 40u)];
        let _e610 = storage_0_2_[(_e395 + 41u)];
        let _e615 = storage_0_2_[(_e395 + 44u)];
        let _e620 = storage_0_2_[(_e395 + 45u)];
        let _e625 = storage_0_2_[(_e395 + 46u)];
        let _e630 = storage_0_2_[(_e395 + 48u)];
        let _e635 = storage_0_2_[(_e395 + 49u)];
        let _e640 = storage_0_2_[(_e395 + 50u)];
        let _e645 = storage_0_2_[(_e395 + 51u)];
        let _e650 = storage_0_2_[(_e395 + 52u)];
        let _e655 = storage_0_2_[(_e395 + 53u)];
        let _e660 = storage_0_2_[(_e395 + 54u)];
        let _e665 = storage_0_2_[(_e395 + 56u)];
        let _e670 = storage_0_2_[(_e395 + 60u)];
        let _e675 = storage_0_2_[(_e395 + 61u)];
        let _e680 = storage_0_2_[(_e395 + 62u)];
        let _e685 = storage_0_2_[(_e395 + 64u)];
        let _e690 = storage_0_2_[(_e395 + 68u)];
        let _e695 = storage_0_2_[(_e395 + 69u)];
        let _e700 = storage_0_2_[(_e395 + 70u)];
        let _e705 = storage_0_2_[(_e395 + 72u)];
        let _e715 = storage_0_2_[(_e395 + 74u)];
        let _e716 = bitcast<f32>(_e705);
        let _e739 = (cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e741 = (cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e743 = (cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e747 = (1f / length(vec3<f32>(_e739, _e741, _e743)));
        let _e748 = (_e739 * _e747);
        let _e749 = (_e741 * _e747);
        let _e750 = (_e743 * _e747);
        let _e766 = uniform_struct_0_0_.f0_.x;
        let _e770 = uniform_struct_0_0_.f1_.x;
        let _e774 = uniform_struct_0_0_.f2_.x;
        let _e778 = uniform_struct_0_0_.f3_.x;
        let _e788 = uniform_struct_0_0_.f0_.y;
        let _e792 = uniform_struct_0_0_.f1_.y;
        let _e796 = uniform_struct_0_0_.f2_.y;
        let _e800 = uniform_struct_0_0_.f3_.y;
        let _e810 = uniform_struct_0_0_.f0_.w;
        let _e814 = uniform_struct_0_0_.f1_.w;
        let _e818 = uniform_struct_0_0_.f2_.w;
        let _e822 = uniform_struct_0_0_.f3_.w;
        let _e828 = (_e822 + (((_e374 * _e810) + (_e375 * _e814)) + (_e376 * _e818)));
        let _e832 = select(0.5f, _e828, (_e828 > 0.5f));
        let _e873 = ((((min(u32(floor((((((_e800 + (((_e374 * _e788) + (_e375 * _e792)) + (_e376 * _e796))) / _e832) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e778 + (((_e374 * _e766) + (_e375 * _e770)) + (_e376 * _e774))) / _e832) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e832 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e875 = bitcast<f32>(_e680);
        let _e879 = (_e393 * _e393);
        let _e883 = max((1f - _e879), 0f);
        let _e885 = (sqrt(_e883) / _e875);
        let _e896 = ((_e875 + -1f) / (_e875 + 1f));
        let _e898 = (_e896 * _e896);
        let _e902 = (((bitcast<f32>(_e675) * 1000f) * (_e875 * 12.566371f)) * sqrt(max((1f - (_e885 * _e885)), 0f)));
        let _e913 = (_e898 * 2f);
        let _e919 = (1f - (_e898 * _e898));
        let _e931 = clamp(bitcast<f32>(_e670), 0f, 1f);
        let _e936 = ((_e931 * ((((_e913 * cos((_e902 / 650f))) / _e919) + 1f) + -1f)) + 1f);
        let _e941 = ((_e931 * ((((_e913 * cos((_e902 / 550f))) / _e919) + 1f) + -1f)) + 1f);
        let _e946 = ((_e931 * ((((_e913 * cos((_e902 / 450f))) / _e919) + 1f) + -1f)) + 1f);
        let _e947 = bitcast<f32>(_e630);
        let _e948 = bitcast<f32>(_e665);
        let _e949 = bitcast<f32>(_e408);
        let _e950 = bitcast<f32>(_e398);
        let _e951 = bitcast<f32>(_e428);
        let _e952 = bitcast<f32>(_e560);
        let _e957 = ((_e948 + -1f) / (_e948 + 1f));
        let _e960 = bitcast<f32>(_e413);
        let _e961 = bitcast<f32>(_e418);
        let _e962 = bitcast<f32>(_e423);
        let _e963 = (_e950 * _e960);
        let _e964 = (_e950 * _e961);
        let _e965 = (_e950 * _e962);
        let _e966 = bitcast<f32>(_e580);
        let _e967 = bitcast<f32>(_e585);
        let _e968 = bitcast<f32>(_e590);
        let _e971 = !((_e947 <= 0f));
        if _e971 {
            let _e977 = (1f - ((1f - (_e957 * _e957)) / (_e948 * _e948)));
            let _e979 = (1f - _e977);
            let _e980 = (_e965 * _e951);
            let _e993 = (_e964 * _e951);
            let _e1006 = (_e963 * _e951);
            let _e1020 = (_e947 * bitcast<f32>(_e645));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1020 * ((_e979 / max((1f - ((_e1006 + (((((_e960 - _e966) * _e952) + _e966) - _e1006) * _e949)) * _e977)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1020 * ((_e979 / max((1f - ((_e993 + (((((_e961 - _e967) * _e952) + _e967) - _e993) * _e949)) * _e977)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1020 * ((_e979 / max((1f - ((_e980 + (((((_e962 - _e968) * _e952) + _e968) - _e980) * _e949)) * _e977)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1046 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1048 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1050 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1053 = storage_0_22_[_e873];
        let _e1058 = storage_0_22_[(_e873 | 1u)];
        let _e1059 = (_e1058 * _e48);
        let _e1060 = (_e1059 + _e54);
        if (_e1060 == 0u) {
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
            let _e1091 = bitcast<f32>(_e403);
            let _e1092 = bitcast<f32>(_e480);
            let _e1098 = ((_e1092 + -1f) / (_e1092 + 1f));
            let _e1099 = (_e1098 * _e1098);
            let _e1100 = bitcast<f32>(_e490);
            let _e1101 = bitcast<f32>(_e495);
            let _e1102 = bitcast<f32>(_e500);
            let _e1104 = (1f - bitcast<f32>(_e485));
            let _e1109 = (2f / ((_e1104 * _e1104) + 1f));
            let _e1113 = (_e384 - (_e235 * _e393));
            let _e1114 = (_e385 - (_e236 * _e393));
            let _e1115 = (_e386 - (_e237 * _e393));
            let _e1117 = (1f - _e949);
            let _e1124 = bitcast<f32>(_e635);
            let _e1125 = (_e957 * _e957);
            let _e1128 = (_e1124 * _e1124);
            let _e1130 = (1f - bitcast<f32>(_e640));
            let _e1135 = (2f / ((_e1130 * _e1130) + 1f));
            let _e1139 = bitcast<f32>(_e605);
            let _e1143 = bitcast<f32>(_e610);
            let _e1144 = (_e1143 * _e1143);
            let _e1154 = bitcast<f32>(_e505);
            let _e1155 = bitcast<f32>(_e510);
            let _e1177 = select(0.999999f, (1f - _e389), _e391);
            let _e1188 = bitcast<f32>(_e565);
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
                let _e1227 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1229 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1231 = diff_acc_u002e_sroa_u002e_9_;
                let _e1233 = diff_acc_u002e_sroa_u002e_6_;
                let _e1235 = diff_acc_u002e_sroa_u002e_0_;
                let _e1237 = spec_acc_u002e_sroa_u002e_9_;
                let _e1239 = spec_acc_u002e_sroa_u002e_6_;
                let _e1241 = spec_acc_u002e_sroa_u002e_0_;
                let _e1243 = lo_u002e_sroa_u002e_9_;
                let _e1245 = lo_u002e_sroa_u002e_6_;
                let _e1247 = lo_u002e_sroa_u002e_0_;
                if (_e1229 < _e54) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1229;
                } else {
                    let _e1253 = storage_0_21_[(((_e1053 * _e48) - _e54) + _e1229)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1253;
                }
                let _e1256 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1258 = (_e1256 * 36u);
                let _e1261 = storage_0_20_[_e1258];
                let _e1262 = bitcast<f32>(_e1261);
                let _e1265 = storage_0_20_[_e1258];
                let _e1266 = bitcast<f32>(_e1265);
                let _e1268 = (_e1258 + 8u);
                let _e1271 = storage_0_20_[_e1268];
                let _e1273 = (_e1258 + 9u);
                let _e1276 = storage_0_20_[_e1273];
                let _e1278 = (_e1258 + 10u);
                let _e1281 = storage_0_20_[_e1278];
                if (_e1266 < 2.5f) {
                    surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1271);
                    surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1276);
                    surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1281);
                } else {
                    let _e1294 = storage_0_20_[(_e1258 | 1u)];
                    let _e1295 = bitcast<f32>(_e1294);
                    let _e1300 = storage_0_20_[(_e1258 | 2u)];
                    let _e1301 = bitcast<f32>(_e1300);
                    let _e1306 = storage_0_20_[(_e1258 | 3u)];
                    let _e1307 = bitcast<f32>(_e1306);
                    if (_e1266 < 4f) {
                        let _e1314 = storage_0_20_[(_e1258 + 4u)];
                        let _e1319 = storage_0_20_[(_e1258 + 5u)];
                        let _e1324 = storage_0_20_[(_e1258 + 6u)];
                        let _e1325 = bitcast<f32>(_e1314);
                        let _e1326 = bitcast<f32>(_e1319);
                        let _e1327 = bitcast<f32>(_e1324);
                        let _e1331 = (1f / length(vec3<f32>(_e1325, _e1326, _e1327)));
                        let _e1332 = (_e1331 * _e1325);
                        let _e1333 = (_e1331 * _e1326);
                        let _e1334 = (_e1331 * _e1327);
                        let _e1339 = storage_0_20_[(_e1258 + 17u)];
                        let _e1340 = bitcast<f32>(_e1339);
                        let _e1345 = storage_0_20_[(_e1258 + 18u)];
                        let _e1346 = bitcast<f32>(_e1345);
                        let _e1347 = bitcast<f32>(_e1271);
                        let _e1348 = bitcast<f32>(_e1276);
                        let _e1349 = bitcast<f32>(_e1281);
                        let _e1350 = (_e374 - _e1347);
                        let _e1351 = (_e375 - _e1348);
                        let _e1352 = (_e376 - _e1349);
                        let _e1356 = (1f / length(vec3<f32>(_e1295, _e1301, _e1307)));
                        let _e1357 = (_e1356 * _e1295);
                        let _e1358 = (_e1356 * _e1301);
                        let _e1359 = (_e1356 * _e1307);
                        let _e1364 = clamp(dot(vec3<f32>(_e1350, _e1351, _e1352), vec3<f32>(_e1332, _e1333, _e1334)), -(_e1340), _e1340);
                        let _e1369 = clamp(dot(vec3<f32>(_e1350, _e1351, _e1352), vec3<f32>(_e1357, _e1358, _e1359)), -(_e1346), _e1346);
                        surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1332 * _e1364) + (_e1357 * _e1369)) + _e1347);
                        surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1333 * _e1364) + (_e1358 * _e1369)) + _e1348);
                        surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1334 * _e1364) + (_e1359 * _e1369)) + _e1349);
                    } else {
                        let _e1389 = storage_0_20_[(_e1258 + 17u)];
                        let _e1393 = (1f / length(vec3<f32>(_e1295, _e1301, _e1307)));
                        let _e1394 = (_e1393 * _e1295);
                        let _e1395 = (_e1393 * _e1301);
                        let _e1396 = (_e1393 * _e1307);
                        let _e1397 = bitcast<f32>(_e1271);
                        let _e1398 = bitcast<f32>(_e1276);
                        let _e1399 = bitcast<f32>(_e1281);
                        let _e1400 = (_e374 - _e1397);
                        let _e1401 = (_e375 - _e1398);
                        let _e1402 = (_e376 - _e1399);
                        let _e1405 = dot(vec3<f32>(_e1400, _e1401, _e1402), vec3<f32>(_e1394, _e1395, _e1396));
                        let _e1409 = (_e1400 - (_e1405 * _e1394));
                        let _e1410 = (_e1401 - (_e1405 * _e1395));
                        let _e1411 = (_e1402 - (_e1405 * _e1396));
                        let _e1413 = length(vec3<f32>(_e1409, _e1410, _e1411));
                        if (_e1413 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1389) / _e1413), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e1424 = pull_u002e_sroa_u002e_0_u002e_0_2;
                        surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1409 * _e1424) + _e1397);
                        surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1410 * _e1424) + _e1398);
                        surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1411 * _e1424) + _e1399);
                    }
                }
                let _e1435 = surface_u002e_sroa_u002e_0_u002e_0_;
                let _e1437 = surface_u002e_sroa_u002e_6_u002e_0_;
                let _e1439 = surface_u002e_sroa_u002e_9_u002e_0_;
                let _e1444 = length(vec3<f32>((_e1435 - _e374), (_e1437 - _e375), (_e1439 - _e376)));
                let _e1446 = (_e1262 < 0.5f);
                let _e1449 = select(1f, 0f, _e1446);
                let _e1451 = (_e1258 + 16u);
                let _e1454 = storage_0_20_[_e1451];
                let _e1455 = bitcast<f32>(_e1454);
                let _e1467 = storage_0_20_[(_e1258 + 12u)];
                let _e1472 = storage_0_20_[(_e1258 + 13u)];
                let _e1477 = storage_0_20_[(_e1258 + 14u)];
                let _e1482 = storage_0_20_[(_e1258 + 15u)];
                let _e1483 = bitcast<f32>(_e1482);
                let _e1486 = storage_0_20_[_e1268];
                let _e1489 = storage_0_20_[_e1273];
                let _e1492 = storage_0_20_[_e1278];
                let _e1494 = (_e374 - bitcast<f32>(_e1486));
                let _e1496 = (_e375 - bitcast<f32>(_e1489));
                let _e1498 = (_e376 - bitcast<f32>(_e1492));
                let _e1502 = (1f / length(vec3<f32>(_e1494, _e1496, _e1498)));
                let _e1507 = (_e1258 + 4u);
                let _e1510 = storage_0_20_[_e1507];
                let _e1512 = (_e1258 + 5u);
                let _e1515 = storage_0_20_[_e1512];
                let _e1517 = (_e1258 + 6u);
                let _e1520 = storage_0_20_[_e1517];
                let _e1521 = bitcast<f32>(_e1510);
                let _e1522 = bitcast<f32>(_e1515);
                let _e1523 = bitcast<f32>(_e1520);
                let _e1527 = (1f / length(vec3<f32>(_e1521, _e1522, _e1523)));
                let _e1538 = select(1f, 0f, (_e1262 < 1.5f));
                let _e1544 = (_e1258 + 18u);
                let _e1547 = storage_0_20_[_e1544];
                let _e1550 = (_e1258 + 17u);
                let _e1553 = storage_0_20_[_e1550];
                let _e1557 = mix(1f, smoothstep(bitcast<f32>(_e1547), bitcast<f32>(_e1553), dot(vec3<f32>((_e1527 * _e1521), (_e1527 * _e1522), (_e1527 * _e1523)), vec3<f32>((_e1494 * _e1502), (_e1496 * _e1502), (_e1498 * _e1502)))), select(0f, _e1538, (_e1262 < 2.5f)));
                let _e1558 = (_e1444 * _e1444);
                let _e1573 = (mix(1f, (1f - smoothstep((_e1455 * 0.99f), _e1455, _e1444)), _e1449) * mix(1f, (1f / select(_e1558, 0.000001f, (_e1558 < 0.000001f))), _e1449));
                let _e1577 = (_e1557 * ((bitcast<f32>(_e1467) * _e1483) * _e1573));
                let _e1578 = (_e1557 * ((bitcast<f32>(_e1472) * _e1483) * _e1573));
                let _e1579 = (_e1557 * ((bitcast<f32>(_e1477) * _e1483) * _e1573));
                let _e1583 = select((1f - _e1538), 0f, _e1446);
                if (((1f - _e1449) * select(1f, 0f, (_e1455 < 0.5f))) > 0.5f) {
                    let _e1598 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1603 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1608 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1611 = dot(vec3<f32>((_e374 - _e37), (_e375 - _e41), (_e376 - _e45)), vec3<f32>(_e1598, _e1603, _e1608));
                    let _e1616 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1621 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1626 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1631 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1635 = uniform_struct_0_1_.f6_.f3_;
                    let _e1639 = select(1f, 0f, (_e1611 < _e1621));
                    let _e1643 = select(1f, 0f, (_e1611 < _e1626));
                    let _e1647 = select(1f, 0f, (_e1611 < _e1631));
                    let _e1650 = u32(((_e1639 + _e1643) + _e1647));
                    let _e1653 = mix(mix(mix(_e1621, _e1626, _e1639), _e1631, _e1643), _e1635, _e1647);
                    let _e1663 = uniform_struct_0_1_.f6_.f0_[_e1650].f0_.x;
                    let _e1670 = uniform_struct_0_1_.f6_.f0_[_e1650].f1_.x;
                    let _e1677 = uniform_struct_0_1_.f6_.f0_[_e1650].f2_.x;
                    let _e1684 = uniform_struct_0_1_.f6_.f0_[_e1650].f3_.x;
                    let _e1697 = uniform_struct_0_1_.f6_.f0_[_e1650].f0_.y;
                    let _e1704 = uniform_struct_0_1_.f6_.f0_[_e1650].f1_.y;
                    let _e1711 = uniform_struct_0_1_.f6_.f0_[_e1650].f2_.y;
                    let _e1718 = uniform_struct_0_1_.f6_.f0_[_e1650].f3_.y;
                    let _e1731 = uniform_struct_0_1_.f6_.f0_[_e1650].f0_.z;
                    let _e1738 = uniform_struct_0_1_.f6_.f0_[_e1650].f1_.z;
                    let _e1745 = uniform_struct_0_1_.f6_.f0_[_e1650].f2_.z;
                    let _e1752 = uniform_struct_0_1_.f6_.f0_[_e1650].f3_.z;
                    let _e1765 = uniform_struct_0_1_.f6_.f0_[_e1650].f0_.w;
                    let _e1772 = uniform_struct_0_1_.f6_.f0_[_e1650].f1_.w;
                    let _e1779 = uniform_struct_0_1_.f6_.f0_[_e1650].f2_.w;
                    let _e1786 = uniform_struct_0_1_.f6_.f0_[_e1650].f3_.w;
                    let _e1792 = (_e1786 + (((_e374 * _e1765) + (_e375 * _e1772)) + (_e376 * _e1779)));
                    let _e1809 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1684 + (((_e374 * _e1663) + (_e375 * _e1670)) + (_e376 * _e1677))) / _e1792) * 0.5f) + 0.5f), (0.5f - (((_e1718 + (((_e374 * _e1697) + (_e375 * _e1704)) + (_e376 * _e1711))) / _e1792) * 0.5f))), _e1650, (((_e1752 + (((_e374 * _e1731) + (_e375 * _e1738)) + (_e376 * _e1745))) / _e1792) + -0.001f));
                    if (_e1650 < 3u) {
                        let _e1814 = ((_e1653 - mix(mix(mix(_e1616, _e1621, _e1639), _e1626, _e1643), _e1631, _e1647)) * 0.08f);
                        let _e1820 = ((_e1653 - _e1611) / select(_e1814, 0.000001f, (_e1814 < 0.000001f)));
                        let _e1824 = select(_e1820, 0f, (_e1820 < 0f));
                        let _e1830 = (_e1650 + 1u);
                        let _e1837 = uniform_struct_0_1_.f6_.f0_[_e1830].f0_.x;
                        let _e1844 = uniform_struct_0_1_.f6_.f0_[_e1830].f1_.x;
                        let _e1851 = uniform_struct_0_1_.f6_.f0_[_e1830].f2_.x;
                        let _e1858 = uniform_struct_0_1_.f6_.f0_[_e1830].f3_.x;
                        let _e1871 = uniform_struct_0_1_.f6_.f0_[_e1830].f0_.y;
                        let _e1878 = uniform_struct_0_1_.f6_.f0_[_e1830].f1_.y;
                        let _e1885 = uniform_struct_0_1_.f6_.f0_[_e1830].f2_.y;
                        let _e1892 = uniform_struct_0_1_.f6_.f0_[_e1830].f3_.y;
                        let _e1905 = uniform_struct_0_1_.f6_.f0_[_e1830].f0_.z;
                        let _e1912 = uniform_struct_0_1_.f6_.f0_[_e1830].f1_.z;
                        let _e1919 = uniform_struct_0_1_.f6_.f0_[_e1830].f2_.z;
                        let _e1926 = uniform_struct_0_1_.f6_.f0_[_e1830].f3_.z;
                        let _e1939 = uniform_struct_0_1_.f6_.f0_[_e1830].f0_.w;
                        let _e1946 = uniform_struct_0_1_.f6_.f0_[_e1830].f1_.w;
                        let _e1953 = uniform_struct_0_1_.f6_.f0_[_e1830].f2_.w;
                        let _e1960 = uniform_struct_0_1_.f6_.f0_[_e1830].f3_.w;
                        let _e1966 = (_e1960 + (((_e374 * _e1939) + (_e375 * _e1946)) + (_e376 * _e1953)));
                        let _e1983 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1858 + (((_e374 * _e1837) + (_e375 * _e1844)) + (_e376 * _e1851))) / _e1966) * 0.5f) + 0.5f), (0.5f - (((_e1892 + (((_e374 * _e1871) + (_e375 * _e1878)) + (_e376 * _e1885))) / _e1966) * 0.5f))), _e1830, (((_e1926 + (((_e374 * _e1905) + (_e375 * _e1912)) + (_e376 * _e1919))) / _e1966) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1983, _e1809, select(_e1824, 1f, (_e1824 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1809;
                    }
                    let _e1988 = vis_u002e_sroa_u002e_0_u002e_0_;
                    _33_u002e_sroa_u002e_0_u002e_0_ = (_e1577 * _e1988);
                    _33_u002e_sroa_u002e_10_u002e_0_ = (_e1578 * _e1988);
                    _33_u002e_sroa_u002e_18_u002e_0_ = (_e1579 * _e1988);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_0_ = _e1577;
                    _33_u002e_sroa_u002e_10_u002e_0_ = _e1578;
                    _33_u002e_sroa_u002e_18_u002e_0_ = _e1579;
                }
                let _e1999 = _33_u002e_sroa_u002e_0_u002e_0_;
                let _e2001 = _33_u002e_sroa_u002e_10_u002e_0_;
                let _e2003 = _33_u002e_sroa_u002e_18_u002e_0_;
                let _e2005 = (_e1258 + 19u);
                let _e2008 = storage_0_20_[_e2005];
                if !((bitcast<f32>(_e2008) >= 0f)) {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e1999;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2001;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2003;
                } else {
                    if !((_e1583 <= 0.5f)) {
                        _33_u002e_sroa_u002e_0_u002e_1_ = _e1999;
                        _33_u002e_sroa_u002e_10_u002e_1_ = _e2001;
                        _33_u002e_sroa_u002e_18_u002e_1_ = _e2003;
                    } else {
                        let _e2026 = storage_0_20_[(_e1258 + 20u)];
                        let _e2032 = storage_0_20_[(_e1258 + 24u)];
                        let _e2038 = storage_0_20_[(_e1258 + 28u)];
                        let _e2044 = storage_0_20_[(_e1258 + 32u)];
                        let _e2056 = storage_0_20_[(_e1258 + 21u)];
                        let _e2062 = storage_0_20_[(_e1258 + 25u)];
                        let _e2068 = storage_0_20_[(_e1258 + 29u)];
                        let _e2074 = storage_0_20_[(_e1258 + 33u)];
                        let _e2086 = storage_0_20_[(_e1258 + 22u)];
                        let _e2092 = storage_0_20_[(_e1258 + 26u)];
                        let _e2098 = storage_0_20_[(_e1258 + 30u)];
                        let _e2104 = storage_0_20_[(_e1258 + 34u)];
                        let _e2116 = storage_0_20_[(_e1258 + 23u)];
                        let _e2122 = storage_0_20_[(_e1258 + 27u)];
                        let _e2128 = storage_0_20_[(_e1258 + 31u)];
                        let _e2134 = storage_0_20_[(_e1258 + 35u)];
                        let _e2141 = ((((_e374 * bitcast<f32>(_e2116)) + (_e375 * bitcast<f32>(_e2122))) + (_e376 * bitcast<f32>(_e2128))) + bitcast<f32>(_e2134));
                        let _e2146 = (((((((_e374 * bitcast<f32>(_e2026)) + (_e375 * bitcast<f32>(_e2032))) + (_e376 * bitcast<f32>(_e2038))) + bitcast<f32>(_e2044)) / _e2141) * 0.5f) + 0.5f);
                        let _e2151 = (0.5f - ((((((_e374 * bitcast<f32>(_e2056)) + (_e375 * bitcast<f32>(_e2062))) + (_e376 * bitcast<f32>(_e2068))) + bitcast<f32>(_e2074)) / _e2141) * 0.5f));
                        let _e2156 = storage_0_20_[(_e1258 | 3u)];
                        let _e2157 = bitcast<f32>(_e2156);
                        let _e2160 = storage_0_20_[_e2005];
                        if (_e2157 > 0f) {
                            let _e2169 = storage_0_20_[(_e1258 | 1u)];
                            let _e2175 = storage_0_20_[(_e1258 | 2u)];
                            let _e2179 = storage_0_20_[_e2005];
                            let _e2184 = (((bitcast<f32>(_e2179) - _e2157) * 0.25f) / _e2157);
                            let _e2186 = (1f - _e2184);
                            let _e2188 = select(_e2146, _e2184, (_e2146 < _e2184));
                            let _e2192 = select(_e2151, _e2184, (_e2151 < _e2184));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2192, _e2186, (_e2192 > _e2186)) * _e2157) + bitcast<f32>(_e2175));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2188, _e2186, (_e2188 > _e2186)) * _e2157) + bitcast<f32>(_e2169));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2160));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2151;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2146;
                        }
                        let _e2207 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2209 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2211 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2218 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2211, _e2209), _e2207, ((((((_e374 * bitcast<f32>(_e2086)) + (_e375 * bitcast<f32>(_e2092))) + (_e376 * bitcast<f32>(_e2098))) + bitcast<f32>(_e2104)) / _e2141) + -0.001f));
                        _33_u002e_sroa_u002e_0_u002e_1_ = (_e1999 * _e2218);
                        _33_u002e_sroa_u002e_10_u002e_1_ = (_e2001 * _e2218);
                        _33_u002e_sroa_u002e_18_u002e_1_ = (_e2003 * _e2218);
                    }
                    let _e2226 = _33_u002e_sroa_u002e_0_u002e_1_;
                    let _e2228 = _33_u002e_sroa_u002e_10_u002e_1_;
                    let _e2230 = _33_u002e_sroa_u002e_18_u002e_1_;
                    if (_e1583 > 0.5f) {
                        let _e2235 = storage_0_20_[_e1268];
                        let _e2238 = storage_0_20_[_e1273];
                        let _e2241 = storage_0_20_[_e1278];
                        let _e2243 = (_e374 - bitcast<f32>(_e2235));
                        let _e2245 = (_e375 - bitcast<f32>(_e2238));
                        let _e2247 = (_e376 - bitcast<f32>(_e2241));
                        let _e2248 = abs(_e2243);
                        let _e2249 = abs(_e2245);
                        let _e2251 = select(_e2248, _e2249, (_e2249 > _e2248));
                        let _e2252 = abs(_e2247);
                        let _e2257 = storage_0_20_[_e1451];
                        let _e2263 = select(bitcast<f32>(_e2257), 1f, (bitcast<f32>(_e2257) < 1f));
                        let _e2265 = (_e2263 + -0.1f);
                        let _e2273 = (((_e2263 / _e2265) - ((_e2263 * 0.1f) / (select(_e2251, _e2252, (_e2252 > _e2251)) * _e2265))) + -0.001f);
                        let _e2278 = storage_0_20_[(_e1258 | 3u)];
                        let _e2279 = bitcast<f32>(_e2278);
                        if (_e2279 > 0f) {
                            let _e2282 = abs(_e2243);
                            let _e2283 = abs(_e2245);
                            let _e2284 = abs(_e2247);
                            let _e2286 = select(_e2283, _e2284, (_e2284 > _e2283));
                            let _e2288 = select(_e2282, _e2286, (_e2286 > _e2282));
                            let _e2289 = -(_e2247);
                            let _e2290 = -(_e2245);
                            if ((_e2282 >= _e2283) & (_e2282 >= _e2284)) {
                                if (_e2243 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2290;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2247;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2290;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2289;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2283 >= _e2284)) {
                                    if (_e2247 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2290;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2243);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2290;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2243;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2245 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2289;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2243;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2247;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2243;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2328 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2330 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2332 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2337 = (((_e2330 / _e2288) * 0.5f) + 0.5f);
                            let _e2342 = (((_e2328 / _e2288) * 0.5f) + 0.5f);
                            let _e2347 = storage_0_20_[(_e1258 | 1u)];
                            let _e2353 = storage_0_20_[(_e1258 | 2u)];
                            let _e2357 = storage_0_20_[_e2005];
                            let _e2358 = bitcast<f32>(_e2357);
                            let _e2362 = (((_e2358 - _e2279) * 0.25f) / _e2279);
                            let _e2364 = (1f - _e2362);
                            let _e2366 = select(_e2337, _e2362, (_e2337 < _e2362));
                            let _e2370 = select(_e2342, _e2362, (_e2342 < _e2362));
                            let _e2383 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2332 * _e2358) + bitcast<f32>(_e2347)) + (select(_e2366, _e2364, (_e2366 > _e2364)) * _e2279)), ((select(_e2370, _e2364, (_e2370 > _e2364)) * _e2279) + bitcast<f32>(_e2353))), 0u, _e2273);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2383;
                        } else {
                            let _e2387 = storage_0_20_[_e2005];
                            let _e2393 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2243, _e2245, _e2247), u32(bitcast<f32>(_e2387)), _e2273);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2393;
                        }
                        let _e2396 = _0_u002e_sroa_u002e_0_u002e_0_3;
                        _33_u002e_sroa_u002e_0_u002e_2_ = (_e2226 * _e2396);
                        _33_u002e_sroa_u002e_10_u002e_2_ = (_e2228 * _e2396);
                        _33_u002e_sroa_u002e_18_u002e_2_ = (_e2230 * _e2396);
                    } else {
                        _33_u002e_sroa_u002e_0_u002e_2_ = _e2226;
                        _33_u002e_sroa_u002e_10_u002e_2_ = _e2228;
                        _33_u002e_sroa_u002e_18_u002e_2_ = _e2230;
                    }
                }
                let _e2407 = _33_u002e_sroa_u002e_0_u002e_2_;
                let _e2409 = _33_u002e_sroa_u002e_10_u002e_2_;
                let _e2411 = _33_u002e_sroa_u002e_18_u002e_2_;
                let _e2416 = storage_0_20_[(_e1258 + 7u)];
                let _e2417 = bitcast<f32>(_e2416);
                if (_e2417 < 0.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2424 = storage_0_20_[_e1258];
                    let _e2425 = bitcast<f32>(_e2424);
                    if ((_e2425 < 0.5f) | !((_e2425 < 2.5f))) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        let _e2436 = storage_0_20_[_e1507];
                        let _e2439 = storage_0_20_[_e1512];
                        let _e2442 = storage_0_20_[_e1517];
                        let _e2443 = bitcast<f32>(_e2436);
                        let _e2444 = bitcast<f32>(_e2439);
                        let _e2445 = bitcast<f32>(_e2442);
                        let _e2449 = (1f / length(vec3<f32>(_e2443, _e2444, _e2445)));
                        let _e2450 = (_e2449 * _e2443);
                        let _e2451 = (_e2449 * _e2444);
                        let _e2452 = (_e2449 * _e2445);
                        let _e2455 = storage_0_20_[_e1268];
                        let _e2458 = storage_0_20_[_e1273];
                        let _e2461 = storage_0_20_[_e1278];
                        let _e2463 = (_e374 - bitcast<f32>(_e2455));
                        let _e2465 = (_e375 - bitcast<f32>(_e2458));
                        let _e2467 = (_e376 - bitcast<f32>(_e2461));
                        let _e2469 = length(vec3<f32>(_e2463, _e2465, _e2467));
                        let _e2475 = (1f / select(_e2469, 0.000001f, (_e2469 < 0.000001f)));
                        let _e2476 = (_e2463 * _e2475);
                        let _e2477 = (_e2465 * _e2475);
                        let _e2478 = (_e2467 * _e2475);
                        let _e2484 = select(1f, 0f, (abs(_e2451) < 0.99f));
                        let _e2487 = mix(0f, 1f, _e2484);
                        let _e2490 = mix(1f, 0f, _e2484);
                        let _e2493 = mix(0f, 0f, _e2484);
                        let _e2509 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2487, _e2490, _e2493), vec3<f32>(_e2450, _e2451, _e2452)).x, cross(vec3<f32>(_e2487, _e2490, _e2493), vec3<f32>(_e2450, _e2451, _e2452)).y, cross(vec3<f32>(_e2487, _e2490, _e2493), vec3<f32>(_e2450, _e2451, _e2452)).z)));
                        let _e2510 = (cross(vec3<f32>(_e2487, _e2490, _e2493), vec3<f32>(_e2450, _e2451, _e2452)).x * _e2509);
                        let _e2511 = (cross(vec3<f32>(_e2487, _e2490, _e2493), vec3<f32>(_e2450, _e2451, _e2452)).y * _e2509);
                        let _e2512 = (cross(vec3<f32>(_e2487, _e2490, _e2493), vec3<f32>(_e2450, _e2451, _e2452)).z * _e2509);
                        let _e2542 = (atan2(dot(vec3<f32>(_e2476, _e2477, _e2478), vec3<f32>(cross(vec3<f32>(_e2450, _e2451, _e2452), vec3<f32>(_e2510, _e2511, _e2512)).x, cross(vec3<f32>(_e2450, _e2451, _e2452), vec3<f32>(_e2510, _e2511, _e2512)).y, cross(vec3<f32>(_e2450, _e2451, _e2452), vec3<f32>(_e2510, _e2511, _e2512)).z)), dot(vec3<f32>(_e2476, _e2477, _e2478), vec3<f32>(_e2510, _e2511, _e2512))) * 57.295776f);
                        let _e2548 = u32(_e2417);
                        let _e2582 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2542, (_e2542 + 360f), (_e2542 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2548 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2450, _e2451, _e2452), vec3<f32>(_e2476, _e2477, _e2478)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2548 << 4u) & 4294967168u)))), 0i);
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2582.x;
                    }
                }
                let _e2586 = _0_u002e_sroa_u002e_0_u002e_0_4;
                let _e2587 = (_e2407 * _e2586);
                let _e2588 = (_e2409 * _e2586);
                let _e2589 = (_e2411 * _e2586);
                if (_e51 == 6u) {
                    let _e2592 = storage_0_20_[_e1258];
                    let _e2593 = bitcast<f32>(_e2592);
                    let _e2596 = storage_0_20_[_e1451];
                    let _e2600 = storage_0_20_[_e2005];
                    let _e2605 = select(1f, 0f, (_e2593 < 0.5f));
                    if (((1f - _e2605) * select(1f, 0f, (bitcast<f32>(_e2596) < 0.5f))) > 0.5f) {
                        let _e2622 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2627 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2632 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2635 = dot(vec3<f32>((_e374 - _e37), (_e375 - _e41), (_e376 - _e45)), vec3<f32>(_e2622, _e2627, _e2632));
                        let _e2640 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2645 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2650 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2655 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2659 = uniform_struct_0_1_.f6_.f3_;
                        let _e2663 = select(1f, 0f, (_e2635 < _e2645));
                        let _e2667 = select(1f, 0f, (_e2635 < _e2650));
                        let _e2671 = select(1f, 0f, (_e2635 < _e2655));
                        let _e2674 = u32(((_e2663 + _e2667) + _e2671));
                        let _e2677 = mix(mix(mix(_e2645, _e2650, _e2663), _e2655, _e2667), _e2659, _e2671);
                        let _e2687 = uniform_struct_0_1_.f6_.f0_[_e2674].f0_.x;
                        let _e2694 = uniform_struct_0_1_.f6_.f0_[_e2674].f1_.x;
                        let _e2701 = uniform_struct_0_1_.f6_.f0_[_e2674].f2_.x;
                        let _e2708 = uniform_struct_0_1_.f6_.f0_[_e2674].f3_.x;
                        let _e2721 = uniform_struct_0_1_.f6_.f0_[_e2674].f0_.y;
                        let _e2728 = uniform_struct_0_1_.f6_.f0_[_e2674].f1_.y;
                        let _e2735 = uniform_struct_0_1_.f6_.f0_[_e2674].f2_.y;
                        let _e2742 = uniform_struct_0_1_.f6_.f0_[_e2674].f3_.y;
                        let _e2755 = uniform_struct_0_1_.f6_.f0_[_e2674].f0_.z;
                        let _e2762 = uniform_struct_0_1_.f6_.f0_[_e2674].f1_.z;
                        let _e2769 = uniform_struct_0_1_.f6_.f0_[_e2674].f2_.z;
                        let _e2776 = uniform_struct_0_1_.f6_.f0_[_e2674].f3_.z;
                        let _e2789 = uniform_struct_0_1_.f6_.f0_[_e2674].f0_.w;
                        let _e2796 = uniform_struct_0_1_.f6_.f0_[_e2674].f1_.w;
                        let _e2803 = uniform_struct_0_1_.f6_.f0_[_e2674].f2_.w;
                        let _e2810 = uniform_struct_0_1_.f6_.f0_[_e2674].f3_.w;
                        let _e2816 = (_e2810 + (((_e374 * _e2789) + (_e375 * _e2796)) + (_e376 * _e2803)));
                        let _e2833 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2708 + (((_e374 * _e2687) + (_e375 * _e2694)) + (_e376 * _e2701))) / _e2816) * 0.5f) + 0.5f), (0.5f - (((_e2742 + (((_e374 * _e2721) + (_e375 * _e2728)) + (_e376 * _e2735))) / _e2816) * 0.5f))), _e2674, (((_e2776 + (((_e374 * _e2755) + (_e375 * _e2762)) + (_e376 * _e2769))) / _e2816) + -0.001f));
                        if (_e2674 < 3u) {
                            let _e2838 = ((_e2677 - mix(mix(mix(_e2640, _e2645, _e2663), _e2650, _e2667), _e2655, _e2671)) * 0.08f);
                            let _e2844 = ((_e2677 - _e2635) / select(_e2838, 0.000001f, (_e2838 < 0.000001f)));
                            let _e2848 = select(_e2844, 0f, (_e2844 < 0f));
                            let _e2854 = (_e2674 + 1u);
                            let _e2861 = uniform_struct_0_1_.f6_.f0_[_e2854].f0_.x;
                            let _e2868 = uniform_struct_0_1_.f6_.f0_[_e2854].f1_.x;
                            let _e2875 = uniform_struct_0_1_.f6_.f0_[_e2854].f2_.x;
                            let _e2882 = uniform_struct_0_1_.f6_.f0_[_e2854].f3_.x;
                            let _e2895 = uniform_struct_0_1_.f6_.f0_[_e2854].f0_.y;
                            let _e2902 = uniform_struct_0_1_.f6_.f0_[_e2854].f1_.y;
                            let _e2909 = uniform_struct_0_1_.f6_.f0_[_e2854].f2_.y;
                            let _e2916 = uniform_struct_0_1_.f6_.f0_[_e2854].f3_.y;
                            let _e2929 = uniform_struct_0_1_.f6_.f0_[_e2854].f0_.z;
                            let _e2936 = uniform_struct_0_1_.f6_.f0_[_e2854].f1_.z;
                            let _e2943 = uniform_struct_0_1_.f6_.f0_[_e2854].f2_.z;
                            let _e2950 = uniform_struct_0_1_.f6_.f0_[_e2854].f3_.z;
                            let _e2963 = uniform_struct_0_1_.f6_.f0_[_e2854].f0_.w;
                            let _e2970 = uniform_struct_0_1_.f6_.f0_[_e2854].f1_.w;
                            let _e2977 = uniform_struct_0_1_.f6_.f0_[_e2854].f2_.w;
                            let _e2984 = uniform_struct_0_1_.f6_.f0_[_e2854].f3_.w;
                            let _e2990 = (_e2984 + (((_e374 * _e2963) + (_e375 * _e2970)) + (_e376 * _e2977)));
                            let _e3007 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2882 + (((_e374 * _e2861) + (_e375 * _e2868)) + (_e376 * _e2875))) / _e2990) * 0.5f) + 0.5f), (0.5f - (((_e2916 + (((_e374 * _e2895) + (_e375 * _e2902)) + (_e376 * _e2909))) / _e2990) * 0.5f))), _e2854, (((_e2950 + (((_e374 * _e2929) + (_e375 * _e2936)) + (_e376 * _e2943))) / _e2990) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e3007, _e2833, select(_e2848, 1f, (_e2848 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e2833;
                        }
                    } else {
                        if (bitcast<f32>(_e2600) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                        } else {
                            if ((_e2593 < 1.5f) & (_e2605 > 0.5f)) {
                                let _e3021 = storage_0_20_[_e1268];
                                let _e3024 = storage_0_20_[_e1273];
                                let _e3027 = storage_0_20_[_e1278];
                                let _e3029 = (_e374 - bitcast<f32>(_e3021));
                                let _e3031 = (_e375 - bitcast<f32>(_e3024));
                                let _e3033 = (_e376 - bitcast<f32>(_e3027));
                                let _e3034 = abs(_e3029);
                                let _e3035 = abs(_e3031);
                                let _e3037 = select(_e3034, _e3035, (_e3035 > _e3034));
                                let _e3038 = abs(_e3033);
                                let _e3043 = storage_0_20_[_e1451];
                                let _e3049 = select(bitcast<f32>(_e3043), 1f, (bitcast<f32>(_e3043) < 1f));
                                let _e3051 = (_e3049 + -0.1f);
                                let _e3059 = (((_e3049 / _e3051) - ((_e3049 * 0.1f) / (select(_e3037, _e3038, (_e3038 > _e3037)) * _e3051))) + -0.001f);
                                let _e3064 = storage_0_20_[(_e1258 | 3u)];
                                let _e3065 = bitcast<f32>(_e3064);
                                if (_e3065 > 0f) {
                                    let _e3068 = abs(_e3029);
                                    let _e3069 = abs(_e3031);
                                    let _e3070 = abs(_e3033);
                                    let _e3072 = select(_e3069, _e3070, (_e3070 > _e3069));
                                    let _e3074 = select(_e3068, _e3072, (_e3072 > _e3068));
                                    let _e3075 = -(_e3033);
                                    let _e3076 = -(_e3031);
                                    if ((_e3068 >= _e3069) & (_e3068 >= _e3070)) {
                                        if (_e3029 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3076;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3033;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3076;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3075;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e3069 >= _e3070)) {
                                            if (_e3033 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3076;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e3029);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3076;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3029;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e3031 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3075;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3029;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3033;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3029;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e3114 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3116 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3118 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3123 = (((_e3116 / _e3074) * 0.5f) + 0.5f);
                                    let _e3128 = (((_e3114 / _e3074) * 0.5f) + 0.5f);
                                    let _e3133 = storage_0_20_[(_e1258 | 1u)];
                                    let _e3139 = storage_0_20_[(_e1258 | 2u)];
                                    let _e3143 = storage_0_20_[_e2005];
                                    let _e3144 = bitcast<f32>(_e3143);
                                    let _e3148 = (((_e3144 - _e3065) * 0.25f) / _e3065);
                                    let _e3150 = (1f - _e3148);
                                    let _e3152 = select(_e3123, _e3148, (_e3123 < _e3148));
                                    let _e3156 = select(_e3128, _e3148, (_e3128 < _e3148));
                                    let _e3169 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3118 * _e3144) + bitcast<f32>(_e3133)) + (select(_e3152, _e3150, (_e3152 > _e3150)) * _e3065)), ((select(_e3156, _e3150, (_e3156 > _e3150)) * _e3065) + bitcast<f32>(_e3139))), 0u, _e3059);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3169;
                                } else {
                                    let _e3173 = storage_0_20_[_e2005];
                                    let _e3179 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e3029, _e3031, _e3033), u32(bitcast<f32>(_e3173)), _e3059);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3179;
                                }
                            } else {
                                let _e3185 = storage_0_20_[(_e1258 + 20u)];
                                let _e3191 = storage_0_20_[(_e1258 + 24u)];
                                let _e3197 = storage_0_20_[(_e1258 + 28u)];
                                let _e3203 = storage_0_20_[(_e1258 + 32u)];
                                let _e3215 = storage_0_20_[(_e1258 + 21u)];
                                let _e3221 = storage_0_20_[(_e1258 + 25u)];
                                let _e3227 = storage_0_20_[(_e1258 + 29u)];
                                let _e3233 = storage_0_20_[(_e1258 + 33u)];
                                let _e3245 = storage_0_20_[(_e1258 + 22u)];
                                let _e3251 = storage_0_20_[(_e1258 + 26u)];
                                let _e3257 = storage_0_20_[(_e1258 + 30u)];
                                let _e3263 = storage_0_20_[(_e1258 + 34u)];
                                let _e3275 = storage_0_20_[(_e1258 + 23u)];
                                let _e3281 = storage_0_20_[(_e1258 + 27u)];
                                let _e3287 = storage_0_20_[(_e1258 + 31u)];
                                let _e3293 = storage_0_20_[(_e1258 + 35u)];
                                let _e3300 = ((((_e374 * bitcast<f32>(_e3275)) + (_e375 * bitcast<f32>(_e3281))) + (_e376 * bitcast<f32>(_e3287))) + bitcast<f32>(_e3293));
                                let _e3305 = (((((((_e374 * bitcast<f32>(_e3185)) + (_e375 * bitcast<f32>(_e3191))) + (_e376 * bitcast<f32>(_e3197))) + bitcast<f32>(_e3203)) / _e3300) * 0.5f) + 0.5f);
                                let _e3310 = (0.5f - ((((((_e374 * bitcast<f32>(_e3215)) + (_e375 * bitcast<f32>(_e3221))) + (_e376 * bitcast<f32>(_e3227))) + bitcast<f32>(_e3233)) / _e3300) * 0.5f));
                                let _e3315 = storage_0_20_[(_e1258 | 3u)];
                                let _e3316 = bitcast<f32>(_e3315);
                                let _e3319 = storage_0_20_[_e2005];
                                if (_e3316 > 0f) {
                                    let _e3328 = storage_0_20_[(_e1258 | 1u)];
                                    let _e3334 = storage_0_20_[(_e1258 | 2u)];
                                    let _e3338 = storage_0_20_[_e2005];
                                    let _e3343 = (((bitcast<f32>(_e3338) - _e3316) * 0.25f) / _e3316);
                                    let _e3345 = (1f - _e3343);
                                    let _e3347 = select(_e3305, _e3343, (_e3305 < _e3343));
                                    let _e3351 = select(_e3310, _e3343, (_e3310 < _e3343));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3351, _e3345, (_e3351 > _e3345)) * _e3316) + bitcast<f32>(_e3334));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3347, _e3345, (_e3347 > _e3345)) * _e3316) + bitcast<f32>(_e3328));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3319));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3310;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3305;
                                }
                                let _e3366 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3368 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3370 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3377 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3370, _e3368), _e3366, ((((((_e374 * bitcast<f32>(_e3245)) + (_e375 * bitcast<f32>(_e3251))) + (_e376 * bitcast<f32>(_e3257))) + bitcast<f32>(_e3263)) / _e3300) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3377;
                            }
                        }
                    }
                    let _e3380 = _0_u002e_sroa_u002e_0_u002e_0_5;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3380, _e1227, (_e1227 < _e3380));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1227;
                }
                let _e3386 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3386;
                let _e3390 = storage_0_20_[_e1258];
                let _e3391 = bitcast<f32>(_e3390);
                let _e3394 = storage_0_20_[_e1258];
                let _e3395 = bitcast<f32>(_e3394);
                let _e3398 = storage_0_20_[_e1268];
                let _e3401 = storage_0_20_[_e1273];
                let _e3404 = storage_0_20_[_e1278];
                if (_e3395 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3398);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3401);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3404);
                } else {
                    let _e3417 = storage_0_20_[(_e1258 | 1u)];
                    let _e3418 = bitcast<f32>(_e3417);
                    let _e3423 = storage_0_20_[(_e1258 | 2u)];
                    let _e3424 = bitcast<f32>(_e3423);
                    let _e3429 = storage_0_20_[(_e1258 | 3u)];
                    let _e3430 = bitcast<f32>(_e3429);
                    if (_e3395 < 4f) {
                        let _e3435 = storage_0_20_[_e1507];
                        let _e3438 = storage_0_20_[_e1512];
                        let _e3441 = storage_0_20_[_e1517];
                        let _e3442 = bitcast<f32>(_e3435);
                        let _e3443 = bitcast<f32>(_e3438);
                        let _e3444 = bitcast<f32>(_e3441);
                        let _e3448 = (1f / length(vec3<f32>(_e3442, _e3443, _e3444)));
                        let _e3449 = (_e3448 * _e3442);
                        let _e3450 = (_e3448 * _e3443);
                        let _e3451 = (_e3448 * _e3444);
                        let _e3454 = storage_0_20_[_e1550];
                        let _e3455 = bitcast<f32>(_e3454);
                        let _e3458 = storage_0_20_[_e1544];
                        let _e3459 = bitcast<f32>(_e3458);
                        let _e3460 = bitcast<f32>(_e3398);
                        let _e3461 = bitcast<f32>(_e3401);
                        let _e3462 = bitcast<f32>(_e3404);
                        let _e3463 = (_e374 - _e3460);
                        let _e3464 = (_e375 - _e3461);
                        let _e3465 = (_e376 - _e3462);
                        let _e3469 = (1f / length(vec3<f32>(_e3418, _e3424, _e3430)));
                        let _e3470 = (_e3469 * _e3418);
                        let _e3471 = (_e3469 * _e3424);
                        let _e3472 = (_e3469 * _e3430);
                        let _e3477 = clamp(dot(vec3<f32>(_e3463, _e3464, _e3465), vec3<f32>(_e3449, _e3450, _e3451)), -(_e3455), _e3455);
                        let _e3482 = clamp(dot(vec3<f32>(_e3463, _e3464, _e3465), vec3<f32>(_e3470, _e3471, _e3472)), -(_e3459), _e3459);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3449 * _e3477) + (_e3470 * _e3482)) + _e3460);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3450 * _e3477) + (_e3471 * _e3482)) + _e3461);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3451 * _e3477) + (_e3472 * _e3482)) + _e3462);
                    } else {
                        let _e3500 = storage_0_20_[_e1550];
                        let _e3504 = (1f / length(vec3<f32>(_e3418, _e3424, _e3430)));
                        let _e3505 = (_e3504 * _e3418);
                        let _e3506 = (_e3504 * _e3424);
                        let _e3507 = (_e3504 * _e3430);
                        let _e3508 = bitcast<f32>(_e3398);
                        let _e3509 = bitcast<f32>(_e3401);
                        let _e3510 = bitcast<f32>(_e3404);
                        let _e3511 = (_e374 - _e3508);
                        let _e3512 = (_e375 - _e3509);
                        let _e3513 = (_e376 - _e3510);
                        let _e3516 = dot(vec3<f32>(_e3511, _e3512, _e3513), vec3<f32>(_e3505, _e3506, _e3507));
                        let _e3520 = (_e3511 - (_e3516 * _e3505));
                        let _e3521 = (_e3512 - (_e3516 * _e3506));
                        let _e3522 = (_e3513 - (_e3516 * _e3507));
                        let _e3524 = length(vec3<f32>(_e3520, _e3521, _e3522));
                        if (_e3524 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3500) / _e3524), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3535 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3520 * _e3535) + _e3508);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3521 * _e3535) + _e3509);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3522 * _e3535) + _e3510);
                    }
                }
                let _e3546 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3548 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3550 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3551 = (_e3546 - _e374);
                let _e3552 = (_e3548 - _e375);
                let _e3553 = (_e3550 - _e376);
                let _e3555 = length(vec3<f32>(_e3551, _e3552, _e3553));
                let _e3561 = (1f / select(_e3555, 0.000001f, (_e3555 < 0.000001f)));
                let _e3569 = select(1f, 0f, (_e3391 < 0.5f));
                let _e3572 = storage_0_20_[_e1507];
                let _e3575 = storage_0_20_[_e1512];
                let _e3578 = storage_0_20_[_e1517];
                let _e3579 = bitcast<f32>(_e3572);
                let _e3580 = bitcast<f32>(_e3575);
                let _e3581 = bitcast<f32>(_e3578);
                let _e3585 = (1f / length(vec3<f32>(_e3579, _e3580, _e3581)));
                let _e3594 = storage_0_20_[_e1258];
                let _e3595 = bitcast<f32>(_e3594);
                if (_e3595 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3604 = storage_0_20_[_e1550];
                    let _e3605 = bitcast<f32>(_e3604);
                    if (_e3595 < 4f) {
                        let _e3608 = storage_0_20_[_e1544];
                        let _e3609 = bitcast<f32>(_e3608);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3605 * _e3605) + (_e3609 * _e3609)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3605;
                    }
                }
                let _e3617 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3620 = (!((_e3391 < 2.5f)) & (_e3617 < 0.000001f));
                let _e3627 = mix(select((_e3585 * _e3579), 0f, _e3620), (_e3551 * _e3561), _e3569);
                let _e3628 = mix(select((_e3585 * _e3580), 0f, _e3620), (_e3552 * _e3561), _e3569);
                let _e3629 = mix(select((_e3585 * _e3581), 1f, _e3620), (_e3553 * _e3561), _e3569);
                let _e3633 = (1f / length(vec3<f32>(_e3627, _e3628, _e3629)));
                let _e3634 = (_e3627 * _e3633);
                let _e3635 = (_e3628 * _e3633);
                let _e3636 = (_e3629 * _e3633);
                let _e3639 = storage_0_20_[_e1258];
                let _e3640 = bitcast<f32>(_e3639);
                if (_e3640 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3649 = storage_0_20_[_e1550];
                    let _e3650 = bitcast<f32>(_e3649);
                    if (_e3640 < 4f) {
                        let _e3653 = storage_0_20_[_e1544];
                        let _e3654 = bitcast<f32>(_e3653);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3650 * _e3650) + (_e3654 * _e3654)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3650;
                    }
                }
                let _e3662 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3662 <= 0f)) {
                    let _e3668 = storage_0_20_[_e1258];
                    let _e3669 = bitcast<f32>(_e3668);
                    let _e3672 = storage_0_20_[_e1268];
                    let _e3675 = storage_0_20_[_e1273];
                    let _e3678 = storage_0_20_[_e1278];
                    if (_e3669 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3672);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3675);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3678);
                    } else {
                        let _e3691 = storage_0_20_[(_e1258 | 1u)];
                        let _e3692 = bitcast<f32>(_e3691);
                        let _e3697 = storage_0_20_[(_e1258 | 2u)];
                        let _e3698 = bitcast<f32>(_e3697);
                        let _e3703 = storage_0_20_[(_e1258 | 3u)];
                        let _e3704 = bitcast<f32>(_e3703);
                        if (_e3669 < 4f) {
                            let _e3709 = storage_0_20_[_e1507];
                            let _e3712 = storage_0_20_[_e1512];
                            let _e3715 = storage_0_20_[_e1517];
                            let _e3716 = bitcast<f32>(_e3709);
                            let _e3717 = bitcast<f32>(_e3712);
                            let _e3718 = bitcast<f32>(_e3715);
                            let _e3722 = (1f / length(vec3<f32>(_e3716, _e3717, _e3718)));
                            let _e3723 = (_e3722 * _e3716);
                            let _e3724 = (_e3722 * _e3717);
                            let _e3725 = (_e3722 * _e3718);
                            let _e3728 = storage_0_20_[_e1550];
                            let _e3729 = bitcast<f32>(_e3728);
                            let _e3732 = storage_0_20_[_e1544];
                            let _e3733 = bitcast<f32>(_e3732);
                            let _e3734 = bitcast<f32>(_e3672);
                            let _e3735 = bitcast<f32>(_e3675);
                            let _e3736 = bitcast<f32>(_e3678);
                            let _e3737 = (_e374 - _e3734);
                            let _e3738 = (_e375 - _e3735);
                            let _e3739 = (_e376 - _e3736);
                            let _e3743 = (1f / length(vec3<f32>(_e3692, _e3698, _e3704)));
                            let _e3744 = (_e3743 * _e3692);
                            let _e3745 = (_e3743 * _e3698);
                            let _e3746 = (_e3743 * _e3704);
                            let _e3751 = clamp(dot(vec3<f32>(_e3737, _e3738, _e3739), vec3<f32>(_e3723, _e3724, _e3725)), -(_e3729), _e3729);
                            let _e3756 = clamp(dot(vec3<f32>(_e3737, _e3738, _e3739), vec3<f32>(_e3744, _e3745, _e3746)), -(_e3733), _e3733);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3723 * _e3751) + (_e3744 * _e3756)) + _e3734);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3724 * _e3751) + (_e3745 * _e3756)) + _e3735);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3725 * _e3751) + (_e3746 * _e3756)) + _e3736);
                        } else {
                            let _e3774 = storage_0_20_[_e1550];
                            let _e3778 = (1f / length(vec3<f32>(_e3692, _e3698, _e3704)));
                            let _e3779 = (_e3778 * _e3692);
                            let _e3780 = (_e3778 * _e3698);
                            let _e3781 = (_e3778 * _e3704);
                            let _e3782 = bitcast<f32>(_e3672);
                            let _e3783 = bitcast<f32>(_e3675);
                            let _e3784 = bitcast<f32>(_e3678);
                            let _e3785 = (_e374 - _e3782);
                            let _e3786 = (_e375 - _e3783);
                            let _e3787 = (_e376 - _e3784);
                            let _e3790 = dot(vec3<f32>(_e3785, _e3786, _e3787), vec3<f32>(_e3779, _e3780, _e3781));
                            let _e3794 = (_e3785 - (_e3790 * _e3779));
                            let _e3795 = (_e3786 - (_e3790 * _e3780));
                            let _e3796 = (_e3787 - (_e3790 * _e3781));
                            let _e3798 = length(vec3<f32>(_e3794, _e3795, _e3796));
                            if (_e3798 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3774) / _e3798), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3809 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3794 * _e3809) + _e3782);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3795 * _e3809) + _e3783);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3796 * _e3809) + _e3784);
                        }
                    }
                    let _e3820 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3822 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3824 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3829 = length(vec3<f32>((_e3820 - _e374), (_e3822 - _e375), (_e3824 - _e376)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3662 / select(_e3829, 0.000001f, (_e3829 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3842 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3847 = ((_e384 + _e3634) + 0f);
                let _e3849 = ((_e385 + _e3635) + 0f);
                let _e3851 = ((_e386 + _e3636) + 0.000001f);
                let _e3855 = (1f / length(vec3<f32>(_e3847, _e3849, _e3851)));
                let _e3856 = (_e3847 * _e3855);
                let _e3857 = (_e3849 * _e3855);
                let _e3858 = (_e3851 * _e3855);
                let _e3861 = dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e3634, _e3635, _e3636));
                let _e3865 = select(_e3861, 0.000001f, (_e3861 < 0.000001f));
                if (_e3865 > 0.000001f) {
                    let _e3868 = (_e472 + _e3842);
                    let _e3872 = select(1f, _e3868, (_e3868 < 1f));
                    let _e3875 = dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e3856, _e3857, _e3858));
                    let _e3879 = select(_e3875, 0.000001f, (_e3875 < 0.000001f));
                    let _e3882 = dot(vec3<f32>(_e384, _e385, _e386), vec3<f32>(_e3856, _e3857, _e3858));
                    let _e3886 = select(_e3882, 0.000001f, (_e3882 < 0.000001f));
                    let _e3887 = mix(_e1099, _e963, _e949);
                    let _e3888 = mix(_e1099, _e964, _e949);
                    let _e3889 = mix(_e1099, _e965, _e949);
                    let _e3893 = pow(abs(0.85714287f), 5f);
                    let _e3897 = select(_e3893, -(_e3893), (0.85714287f < 0f));
                    let _e3899 = (1f - _e3887);
                    let _e3901 = (_e3887 + (_e3899 * _e3897));
                    let _e3903 = (1f - _e3888);
                    let _e3905 = (_e3888 + (_e3903 * _e3897));
                    let _e3907 = (1f - _e3889);
                    let _e3909 = (_e3889 + (_e3907 * _e3897));
                    let _e3914 = (1f - _e3886);
                    let _e3925 = ((_e3886 * pow(abs(_e3914), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3928 = pow(abs(_e3914), 5f);
                    let _e3932 = select(_e3928, -(_e3928), (_e3914 < 0f));
                    let _e3954 = mix(_e1099, _e963, _e949);
                    let _e3955 = mix(_e1099, _e964, _e949);
                    let _e3956 = mix(_e1099, _e965, _e949);
                    let _e3960 = pow(abs(0.85714287f), 5f);
                    let _e3964 = select(_e3960, -(_e3960), (0.85714287f < 0f));
                    let _e3966 = (1f - _e3954);
                    let _e3968 = (_e3954 + (_e3966 * _e3964));
                    let _e3970 = (1f - _e3955);
                    let _e3972 = (_e3955 + (_e3970 * _e3964));
                    let _e3974 = (1f - _e3956);
                    let _e3976 = (_e3956 + (_e3974 * _e3964));
                    let _e3990 = ((_e3886 * pow(abs(_e3914), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3993 = pow(abs(_e3914), 5f);
                    let _e3997 = select(_e3993, -(_e3993), (_e3914 < 0f));
                    let _e4019 = (_e3872 * _e3872);
                    let _e4021 = (_e4019 * sqrt(_e1109));
                    let _e4024 = (_e1104 * (_e4019 * sqrt(_e1109)));
                    let _e4027 = dot(vec3<f32>(_e3856, _e3857, _e3858), vec3<f32>(_e748, _e749, _e750));
                    let _e4030 = dot(vec3<f32>(_e3856, _e3857, _e3858), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                    let _e4032 = (_e4021 * _e4021);
                    let _e4035 = (_e4024 * _e4024);
                    let _e4038 = (_e3879 * _e3879);
                    let _e4039 = (_e4038 + (((_e4027 * _e4027) / _e4032) + ((_e4030 * _e4030) / _e4035)));
                    let _e4046 = (1f / (_e4039 * (((_e4021 * 3.1415927f) * _e4024) * _e4039)));
                    let _e4049 = dot(vec3<f32>(_e384, _e385, _e386), vec3<f32>(_e748, _e749, _e750));
                    let _e4052 = dot(vec3<f32>(_e384, _e385, _e386), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                    let _e4055 = dot(vec3<f32>(_e3634, _e3635, _e3636), vec3<f32>(_e748, _e749, _e750));
                    let _e4058 = dot(vec3<f32>(_e3634, _e3635, _e3636), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                    let _e4064 = (_e3865 * _e3865);
                    let _e4084 = (0.5f / max(((_e393 * sqrt(max((_e4064 + ((_e4032 * (_e4055 * _e4055)) + (_e4035 * (_e4058 * _e4058)))), 0.000001f))) + (_e3865 * sqrt(max((_e879 + ((_e4032 * (_e4049 * _e4049)) + (_e4035 * (_e4052 * _e4052)))), 0.000001f)))), 0.000001f));
                    let _e4101 = select(_e3872, _e1091, (_e3872 < _e1091));
                    let _e4105 = (1f / length(vec3<f32>(_e1113, _e1114, _e1115)));
                    let _e4112 = (_e3634 - (_e235 * _e3865));
                    let _e4113 = (_e3635 - (_e236 * _e3865));
                    let _e4114 = (_e3636 - (_e237 * _e3865));
                    let _e4118 = (1f / length(vec3<f32>(_e4112, _e4113, _e4114)));
                    let _e4124 = dot(vec3<f32>((_e1113 * _e4105), (_e1114 * _e4105), (_e1115 * _e4105)), vec3<f32>((_e4112 * _e4118), (_e4113 * _e4118), (_e4114 * _e4118)));
                    let _e4131 = max((_e4101 * _e4101), 0.000001f);
                    let _e4132 = (_e4131 * _e4131);
                    let _e4145 = acos(max(_e393, 0f));
                    let _e4148 = acos(max(_e3865, 0f));
                    let _e4172 = (max((1f - dot(vec3<f32>((max(((_e3887 + (_e3899 * _e3932)) - ((_e3901 - (_e3901 * _e1100)) * _e3925)), 0f) * _e951), (max(((_e3888 + (_e3903 * _e3932)) - ((_e3905 - (_e3905 * _e1101)) * _e3925)), 0f) * _e951), (max(((_e3889 + (_e3907 * _e3932)) - ((_e3909 - (_e3909 * _e1102)) * _e3925)), 0f) * _e951)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4132 * 0.5f) / (_e4132 + 0.57f))) + (tan(min(_e4145, _e4148)) * ((((_e4132 * 0.45f) / (_e4132 + 0.09f)) * select(0f, _e4124, (_e4124 > 0f))) * sin(max(_e4145, _e4148))))) * 0.31830987f));
                    let _e4185 = (_e1046 * ((_e936 * ((((max(((_e3954 + (_e3966 * _e3997)) - ((_e3968 - (_e3968 * _e1100)) * _e3990)), 0f) * _e951) * _e4046) * _e4084) * _e950)) + (_e936 * (((_e1117 * _e960) * _e4172) * _e950))));
                    let _e4186 = (_e1048 * ((_e941 * ((((max(((_e3955 + (_e3970 * _e3997)) - ((_e3972 - (_e3972 * _e1101)) * _e3990)), 0f) * _e951) * _e4046) * _e4084) * _e950)) + (_e941 * (((_e1117 * _e961) * _e4172) * _e950))));
                    let _e4187 = (_e1050 * ((_e946 * ((((max(((_e3956 + (_e3974 * _e3997)) - ((_e3976 - (_e3976 * _e1102)) * _e3990)), 0f) * _e951) * _e4046) * _e4084) * _e950)) + (_e946 * (((_e1117 * _e962) * _e4172) * _e950))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1241;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1239;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1237;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1235;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1233;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1231;
                    } else {
                        let _e4194 = mix(_e1099, _e963, _e949);
                        let _e4195 = mix(_e1099, _e964, _e949);
                        let _e4196 = mix(_e1099, _e965, _e949);
                        let _e4200 = pow(abs(0.85714287f), 5f);
                        let _e4204 = select(_e4200, -(_e4200), (0.85714287f < 0f));
                        let _e4206 = (1f - _e4194);
                        let _e4208 = (_e4194 + (_e4206 * _e4204));
                        let _e4210 = (1f - _e4195);
                        let _e4212 = (_e4195 + (_e4210 * _e4204));
                        let _e4214 = (1f - _e4196);
                        let _e4216 = (_e4196 + (_e4214 * _e4204));
                        let _e4230 = ((_e3886 * pow(abs(_e3914), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4233 = pow(abs(_e3914), 5f);
                        let _e4237 = select(_e4233, -(_e4233), (_e3914 < 0f));
                        let _e4260 = (_e4019 * sqrt(_e1109));
                        let _e4263 = (_e1104 * (_e4019 * sqrt(_e1109)));
                        let _e4266 = dot(vec3<f32>(_e3856, _e3857, _e3858), vec3<f32>(_e748, _e749, _e750));
                        let _e4269 = dot(vec3<f32>(_e3856, _e3857, _e3858), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                        let _e4271 = (_e4260 * _e4260);
                        let _e4274 = (_e4263 * _e4263);
                        let _e4277 = (_e4038 + (((_e4266 * _e4266) / _e4271) + ((_e4269 * _e4269) / _e4274)));
                        let _e4284 = (1f / (_e4277 * (((_e4260 * 3.1415927f) * _e4263) * _e4277)));
                        let _e4287 = dot(vec3<f32>(_e384, _e385, _e386), vec3<f32>(_e748, _e749, _e750));
                        let _e4290 = dot(vec3<f32>(_e384, _e385, _e386), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                        let _e4293 = dot(vec3<f32>(_e3634, _e3635, _e3636), vec3<f32>(_e748, _e749, _e750));
                        let _e4296 = dot(vec3<f32>(_e3634, _e3635, _e3636), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                        let _e4321 = (0.5f / max(((_e393 * sqrt(max((_e4064 + ((_e4271 * (_e4293 * _e4293)) + (_e4274 * (_e4296 * _e4296)))), 0.000001f))) + (_e3865 * sqrt(max((_e879 + ((_e4271 * (_e4287 * _e4287)) + (_e4274 * (_e4290 * _e4290)))), 0.000001f)))), 0.000001f));
                        let _e4337 = (_e1046 * (_e936 * ((((max(((_e4194 + (_e4206 * _e4237)) - ((_e4208 - (_e4208 * _e1100)) * _e4230)), 0f) * _e951) * _e4284) * _e4321) * _e950)));
                        let _e4338 = (_e1048 * (_e941 * ((((max(((_e4195 + (_e4210 * _e4237)) - ((_e4212 - (_e4212 * _e1101)) * _e4230)), 0f) * _e951) * _e4284) * _e4321) * _e950)));
                        let _e4339 = (_e1050 * (_e946 * ((((max(((_e4196 + (_e4214 * _e4237)) - ((_e4216 - (_e4216 * _e1102)) * _e4230)), 0f) * _e951) * _e4284) * _e4321) * _e950)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1241 + (_e2587 * (_e3865 * _e4337)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1239 + (_e2588 * (_e3865 * _e4338)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1237 + (_e2589 * (_e3865 * _e4339)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1235 + (_e2587 * (_e3865 * (_e4185 - _e4337))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1233 + (_e2588 * (_e3865 * (_e4186 - _e4338))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1231 + (_e2589 * (_e3865 * (_e4187 - _e4339))));
                    }
                    let _e4368 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4370 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4372 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4374 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4376 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4378 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e971 {
                        let _e4381 = pow(abs(_e3914), 5f);
                        let _e4389 = (_e1128 * sqrt(_e1135));
                        let _e4392 = (_e1130 * (_e1128 * sqrt(_e1135)));
                        let _e4395 = dot(vec3<f32>(_e3856, _e3857, _e3858), vec3<f32>(_e748, _e749, _e750));
                        let _e4398 = dot(vec3<f32>(_e3856, _e3857, _e3858), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                        let _e4400 = (_e4389 * _e4389);
                        let _e4403 = (_e4392 * _e4392);
                        let _e4406 = (_e4038 + (((_e4395 * _e4395) / _e4400) + ((_e4398 * _e4398) / _e4403)));
                        let _e4416 = dot(vec3<f32>(_e384, _e385, _e386), vec3<f32>(_e748, _e749, _e750));
                        let _e4419 = dot(vec3<f32>(_e384, _e385, _e386), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                        let _e4422 = dot(vec3<f32>(_e3634, _e3635, _e3636), vec3<f32>(_e748, _e749, _e750));
                        let _e4425 = dot(vec3<f32>(_e3634, _e3635, _e3636), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e748, _e749, _e750)).z));
                        let _e4452 = ((_e1125 + ((1f - _e1125) * select(_e4381, -(_e4381), (_e3914 < 0f)))) * ((1f / (_e4406 * (((_e4389 * 3.1415927f) * _e4392) * _e4406))) * (0.5f / max(((_e393 * sqrt(max((_e4064 + ((_e4400 * (_e4422 * _e4422)) + (_e4403 * (_e4425 * _e4425)))), 0.000001f))) + (_e3865 * sqrt(max((_e879 + ((_e4400 * (_e4416 * _e4416)) + (_e4403 * (_e4419 * _e4419)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4452 * bitcast<f32>(_e650)) * _e947);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4452 * bitcast<f32>(_e655)) * _e947);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4452 * bitcast<f32>(_e660)) * _e947);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4469 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4471 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4473 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1139 <= 0f)) {
                        let _e4476 = (((_e1144 + -1f) * _e4038) + 1f);
                        let _e4497 = ((_e3886 * ((1f / ((_e1144 * (((1f / _e393) + (1f / _e3865)) + -2f)) + 1f)) * (_e1144 / ((_e4476 * _e4476) * 3.1415927f)))) / max(((_e393 * 4f) * _e3865), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4497 * bitcast<f32>(_e615)) * _e1139);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4497 * bitcast<f32>(_e620)) * _e1139);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4497 * bitcast<f32>(_e625)) * _e1139);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4514 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4516 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4518 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1154 <= 0f)) {
                        let _e4520 = ((_e472 * _e472) * sqrt(_e1109));
                        if !((_e1155 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e525), 0.000001f))) / _e1155);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e530), 0.000001f))) / _e1155);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e535), 0.000001f))) / _e1155);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4540 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4542 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4544 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4547 = pow(abs(_e1177), 5f);
                        let _e4556 = (_e4520 * _e4520);
                        let _e4561 = ((_e4038 * (_e4556 + -1f)) + 1f);
                        let _e4567 = (1f - _e4556);
                        let _e4586 = ((1f - (_e1099 + ((1f - _e1099) * select(_e4547, -(_e4547), (_e1177 < 0f))))) * ((_e4556 / (_e4561 * (_e4561 * 3.1415927f))) * (0.5f / max(((_e393 * sqrt(max((_e4556 + (_e4064 * _e4567)), 0.000001f))) + (_e3865 * sqrt(max((_e4556 + (_e879 * _e4567)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1155 * -(_e4540))) * _e4586) * bitcast<f32>(_e525)) * _e1154);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1155 * -(_e4542))) * _e4586) * bitcast<f32>(_e530)) * _e1154);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1155 * -(_e4544))) * _e4586) * bitcast<f32>(_e535)) * _e1154);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4615 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4617 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4619 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e952 <= 0f)) {
                        let _e4624 = length(vec3<f32>((_e1113 - _e4112), (_e1114 - _e4113), (_e1115 - _e4114)));
                        let _e4626 = sqrt(3f);
                        let _e4649 = -(_e4624);
                        let _e4657 = (max(((clamp(((_e393 * _e3865) + (((_e883 + max((1f - _e4064), 0f)) - (_e4624 * _e4624)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e575)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1188 * bitcast<f32>(_e570)), 0.000001f)) * _e4626) * _e4649)) * _e4657) * _e966) * _e952);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1188 * bitcast<f32>(_e595)), 0.000001f)) * _e4626) * _e4649)) * _e4657) * _e967) * _e952);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1188 * bitcast<f32>(_e600)), 0.000001f)) * _e4626) * _e4649)) * _e4657) * _e968) * _e952);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4677 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4679 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4681 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1247 + (_e2587 * (_e3865 * (((_e4185 + _e4469) + (_e4514 + _e4615)) + _e4677))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1245 + (_e2588 * (_e3865 * (((_e4186 + _e4471) + (_e4516 + _e4617)) + _e4679))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1243 + (_e2589 * (_e3865 * (((_e4187 + _e4473) + (_e4518 + _e4619)) + _e4681))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4368;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4370;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4372;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4374;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4376;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4378;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1247;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1245;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1243;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1241;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1239;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1237;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1235;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1233;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1231;
                }
                let _e4722 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4722;
                let _e4725 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4725;
                let _e4728 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4728;
                let _e4731 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4731;
                let _e4734 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4734;
                let _e4737 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4737;
                let _e4740 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4740;
                let _e4743 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4743;
                let _e4746 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4746;
                let _e4749 = (_e1229 + 1u);
                if (_e4749 == _e1060) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4722;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4725;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4728;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4731;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4734;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4737;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4740;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4743;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4746;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3386;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3386;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4749;
                    diff_acc_u002e_sroa_u002e_9_ = _e4746;
                    diff_acc_u002e_sroa_u002e_6_ = _e4743;
                    diff_acc_u002e_sroa_u002e_0_ = _e4740;
                    spec_acc_u002e_sroa_u002e_9_ = _e4737;
                    spec_acc_u002e_sroa_u002e_6_ = _e4734;
                    spec_acc_u002e_sroa_u002e_0_ = _e4731;
                    lo_u002e_sroa_u002e_9_ = _e4728;
                    lo_u002e_sroa_u002e_6_ = _e4725;
                    lo_u002e_sroa_u002e_0_ = _e4722;
                    continue;
                }
            }
        }
        let _e4811 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4813 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4815 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4817 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4819 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4821 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4823 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4825 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4827 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4829 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4839 = uniform_struct_0_1_.f0_.x;
        let _e4843 = uniform_struct_0_1_.f0_.y;
        let _e4847 = uniform_struct_0_1_.f0_.z;
        let _e4851 = (_e24.x * (mix(_e960, (_e960 * _e951), _e949) * _e4839));
        let _e4852 = (_e24.x * (mix(_e961, (_e961 * _e951), _e949) * _e4843));
        let _e4853 = (_e24.x * (mix(_e962, (_e962 * _e951), _e949) * _e4847));
        let _e4854 = bitcast<f32>(_e685);
        if !((_e4854 <= 0f)) {
            let _e4861 = (_e4854 * bitcast<f32>(_e690));
            let _e4862 = (_e4854 * bitcast<f32>(_e695));
            let _e4863 = (_e4854 * bitcast<f32>(_e700));
            let _e4865 = (1f - _e393);
            let _e4868 = pow(abs(_e4865), 5f);
            let _e4878 = ((1f - _e947) + ((1f - select(_e4868, -(_e4868), (_e4865 < 0f))) * _e947));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4861 + ((((_e4861 * bitcast<f32>(_e650)) * _e4878) - _e4861) * _e947));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4862 + ((((_e4862 * bitcast<f32>(_e655)) * _e4878) - _e4862) * _e947));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4863 + ((((_e4863 * bitcast<f32>(_e660)) * _e4878) - _e4863) * _e947));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4907 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4909 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4911 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4912 = bitcast<f32>(_e480);
        let _e4917 = ((_e4912 + -1f) / (_e4912 + 1f));
        let _e4918 = (_e4917 * _e4917);
        let _e4926 = (dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e384, _e385, _e386)) * 2f);
        let _e4935 = uniform_struct_0_1_.f4_;
        let _e4940 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e235 * _e4926) - _e384), ((_e236 * _e4926) - _e385), ((_e237 * _e4926) - _e386)), (_e472 * _e4935));
        let _e4946 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e235, _e236, _e237));
        let _e4952 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e393, _e472));
        let _e4957 = uniform_struct_0_1_.f3_;
        let _e4959 = (1f - _e949);
        let _e4969 = (_e4940.x * ((mix(_e4918, _e963, _e949) * _e4952.x) + _e4952.y));
        let _e4970 = (_e4940.y * ((mix(_e4918, _e964, _e949) * _e4952.x) + _e4952.y));
        let _e4971 = (_e4940.z * ((mix(_e4918, _e965, _e949) * _e4952.x) + _e4952.y));
        let _e4975 = max((1f - _e4952.y), 0f);
        let _e4988 = (_e24.x * (_e4957 * (_e4969 + (((_e4959 * _e960) * _e4946.x) * _e4975))));
        let _e4989 = (_e24.x * (_e4957 * (_e4970 + (((_e4959 * _e961) * _e4946.y) * _e4975))));
        let _e4990 = (_e24.x * (_e4957 * (_e4971 + (((_e4959 * _e962) * _e4946.z) * _e4975))));
        let _e4991 = (_e4957 * _e4969);
        let _e4992 = (_e4957 * _e4970);
        let _e4993 = (_e4957 * _e4971);
        let _e5006 = !((bitcast<f32>(_e715) >= 0.5f));
        let _e5007 = select(_e4907, (((_e4811 + _e4851) + _e4907) + _e4988), _e5006);
        let _e5008 = select(_e4909, (((_e4813 + _e4852) + _e4909) + _e4989), _e5006);
        let _e5009 = select(_e4911, (((_e4815 + _e4853) + _e4911) + _e4990), _e5006);
        let _e5013 = ((_e5007 <= _e5007) && (0f <= 0f));
        if _e5013 {
            if (abs(_e5007) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e5007;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5023 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e5027 = ((_e5008 <= _e5008) && (0f <= 0f));
        if _e5027 {
            if (abs(_e5008) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e5008;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5037 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e5041 = ((_e5009 <= _e5009) && (0f <= 0f));
        if _e5041 {
            if (abs(_e5009) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e5009;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5051 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e5013 {
            if !((abs(_e5007) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5072 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5027 {
            if !((abs(_e5008) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5084 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5041 {
            if !((abs(_e5009) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5096 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5098 = select(_e5096, _e5084, (_e5084 > _e5096));
        let _e5100 = select(_e5098, _e5072, (_e5072 > _e5098));
        let _e5111 = select(0f, 1f, (dot(vec3<f32>(_e5023, _e5037, _e5051), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5145 = (select(0f, 1f, (_e51 == 4u)) * _e472);
        let _e5149 = (select(0f, 1f, (_e51 == 5u)) * _e949);
        let _e5153 = (select(0f, 1f, (_e51 == 6u)) * _e4829);
        let _e5165 = (f32(_e1059) * 0.125f);
        let _e5171 = (select(1f, _e5165, (_e5165 < 1f)) * 3f);
        let _e5175 = select(1f, _e5171, (_e5171 < 1f));
        let _e5177 = (_e5171 + -1f);
        let _e5181 = select(0f, _e5177, (_e5177 > 0f));
        let _e5185 = select(1f, _e5181, (_e5181 < 1f));
        let _e5187 = (_e5171 + -2f);
        let _e5191 = select(0f, _e5187, (_e5187 > 0f));
        let _e5195 = select(1f, _e5191, (_e5191 < 1f));
        let _e5220 = (((_e5153 + (_e5149 + (_e5145 + ((_e88 * ((_e4823 + _e4851) + (_e4988 - _e4991))) + ((_e83 * _e4991) + ((_e78 * _e4817) + (_e73 * _e5023))))))) + (_e108 * mix(mix(_e5023, 1f, _e5111), 1f, _e5100))) + (_e113 * mix(mix(mix(0f, 0f, _e5175), 1f, _e5185), 1f, _e5195)));
        let _e5221 = (((_e5153 + (_e5149 + (_e5145 + ((_e88 * ((_e4825 + _e4852) + (_e4989 - _e4992))) + ((_e83 * _e4992) + ((_e78 * _e4819) + (_e73 * _e5037))))))) + (_e108 * mix(mix(_e5037, 0f, _e5111), 0f, _e5100))) + (_e113 * mix(mix(mix(0f, 1f, _e5175), 1f, _e5185), 0f, _e5195)));
        let _e5222 = (((_e5153 + (_e5149 + (_e5145 + ((_e88 * ((_e4827 + _e4853) + (_e4990 - _e4993))) + ((_e83 * _e4993) + ((_e78 * _e4821) + (_e73 * _e5051))))))) + (_e108 * mix(mix(_e5051, 0f, _e5111), 1f, _e5100))) + (_e113 * mix(mix(mix(1f, 0f, _e5175), 0f, _e5185), 0f, _e5195)));
        let _e5230 = (((_e5220 * 0.2126f) + (_e5221 * 0.7152f)) + (_e5222 * 0.0722f));
        let _e5237 = (_e242 / (select(_e5230, 0f, (_e5230 < 0f)) + 1f));
        let _e5241 = (_e169 + (_e5220 * _e5237));
        out_u002e_3_ = _e5241;
        let _e5243 = (_e171 + (_e5221 * _e5237));
        out_u002e_6_ = _e5243;
        let _e5245 = (_e173 + (_e5222 * _e5237));
        out_u002e_9_ = _e5245;
        let _e5248 = (_e151 + (_e242 * _e716));
        out_u002e_241_ = _e5248;
        let _e5250 = (_e153 + _e5237);
        out_u002e_242_ = _e5250;
        let _e5256 = select(0f, 1f, (_e167 == 0u));
        let _e5257 = mix(_e175, _e5220, _e5256);
        out_u002e_0_ = _e5257;
        let _e5259 = mix(_e177, _e5221, _e5256);
        out_u002e_0_1 = _e5259;
        let _e5261 = mix(_e179, _e5222, _e5256);
        out_u002e_0_2 = _e5261;
        let _e5265 = (_e155 + (_e5256 * (_e716 - _e155)));
        out_u002e_0_3 = _e5265;
        let _e5268 = (_e167 + 1u);
        if (_e5268 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5248;
            weight_u002e_sroa_u002e_0_ = _e5250;
            single_alpha_u002e_sroa_u002e_0_ = _e5265;
            covered_count_u002e_sroa_u002e_0_ = _e284;
            have_ref_u002e_sroa_u002e_0_ = select(_e159, _e242, (_e242 > _e159));
            disagree_acc_u002e_sroa_u002e_0_ = _e274;
            ref_depth_u002e_sroa_u002e_0_ = (_e163 + (_e249 * _e248));
            ref_id_u002e_sroa_u002e_0_ = select(_e165, _e198, _e245);
            s_u002e_sroa_u002e_0_ = _e5268;
            acc_u002e_sroa_u002e_0_ = _e5241;
            acc_u002e_sroa_u002e_4_ = _e5243;
            acc_u002e_sroa_u002e_7_ = _e5245;
            single_u002e_sroa_u002e_0_ = _e5257;
            single_u002e_sroa_u002e_4_ = _e5259;
            single_u002e_sroa_u002e_7_ = _e5261;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e181, _e235, _e248);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e183, _e236, _e248);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e185, _e237, _e248);
            continue;
        }
    }
    let _e5290 = out_u002e_17_;
    let _e5292 = out_u002e_16_;
    let _e5294 = out_u002e_242_;
    let _e5296 = out_u002e_3_;
    let _e5298 = out_u002e_6_;
    let _e5300 = out_u002e_9_;
    let _e5302 = out_u002e_0_;
    let _e5304 = out_u002e_0_1;
    let _e5306 = out_u002e_0_2;
    let _e5308 = out_u002e_241_;
    let _e5310 = out_u002e_0_3;
    let _e5315 = select(0f, 1f, (_e5290 == 0f));
    let _e5328 = select(0f, 1f, select(false, (select(1f, _e5292, (_e5292 < 1f)) == 0f), (_e5290 == 4f)));
    let _e5332 = (1f - select(_e5315, _e5328, (_e5328 > _e5315)));
    let _e5336 = select(_e5294, 0.000001f, (_e5294 < 0.000001f));
    let _e5338 = (1f / _e5336);
    fragment_out = vec4<f32>(mix(_e5302, (_e5296 * _e5338), _e5332), mix(_e5304, (_e5298 * _e5338), _e5332), mix(_e5306, (_e5300 * _e5338), _e5332), (_e5310 + (((_e5308 / _e5336) - _e5310) * _e5332)));
    let _e5352 = fragment_out;
    return _e5352;
}
