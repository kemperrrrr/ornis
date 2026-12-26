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
    var out_u002e_18_: f32;
    var out_u002e_19_: f32;
    var out_u002e_243_: f32;
    var out_u002e_244_: f32;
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
        let _e241 = uniform_struct_0_0_.f8_.w;
        let _e248 = select((_e190 < 1f), (_e190 > 0f), (_e241 < 0.5f));
        let _e251 = select(0f, 1f, _e248);
        let _e254 = ((_e159 == 0f) & _e248);
        let _e257 = select(0f, 1f, _e254);
        let _e258 = (_e190 - _e163);
        let _e264 = select(0f, 1f, (abs(_e258) > 0.002f));
        let _e272 = select(0f, 1f, (dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e181, _e183, _e185)) < 0.999f));
        let _e276 = select(1f, 0f, (_e198 == _e165));
        let _e278 = select(_e272, _e276, (_e276 > _e272));
        let _e283 = (_e161 + (_e159 * (_e251 * select(_e264, _e278, (_e278 > _e264)))));
        out_u002e_18_ = _e283;
        let _e293 = (_e157 + _e251);
        out_u002e_19_ = _e293;
        let _e298 = uniform_struct_0_0_.f8_.w;
        let _e305 = select(_e190, 0.0001f, ((_e190 <= 0f) & (_e298 < 0.5f)));
        let _e309 = uniform_struct_0_0_.f4_.w;
        let _e313 = uniform_struct_0_0_.f5_.w;
        let _e317 = uniform_struct_0_0_.f6_.w;
        let _e321 = uniform_struct_0_0_.f7_.w;
        let _e327 = (_e321 + (((_e60 * _e309) + (_e64 * _e313)) + (_e317 * _e305)));
        let _e331 = uniform_struct_0_0_.f4_.x;
        let _e335 = uniform_struct_0_0_.f5_.x;
        let _e339 = uniform_struct_0_0_.f6_.x;
        let _e343 = uniform_struct_0_0_.f7_.x;
        let _e353 = uniform_struct_0_0_.f4_.y;
        let _e357 = uniform_struct_0_0_.f5_.y;
        let _e361 = uniform_struct_0_0_.f6_.y;
        let _e365 = uniform_struct_0_0_.f7_.y;
        let _e375 = uniform_struct_0_0_.f4_.z;
        let _e379 = uniform_struct_0_0_.f5_.z;
        let _e383 = uniform_struct_0_0_.f6_.z;
        let _e387 = uniform_struct_0_0_.f7_.z;
        let _e394 = ((_e343 + (((_e60 * _e331) + (_e64 * _e335)) + (_e305 * _e339))) / _e327);
        let _e395 = ((_e365 + (((_e60 * _e353) + (_e64 * _e357)) + (_e305 * _e361))) / _e327);
        let _e396 = ((_e387 + (((_e60 * _e375) + (_e64 * _e379)) + (_e305 * _e383))) / _e327);
        let _e397 = (_e37 - _e394);
        let _e398 = (_e41 - _e395);
        let _e399 = (_e45 - _e396);
        let _e403 = (1f / length(vec3<f32>(_e397, _e398, _e399)));
        let _e404 = (_e397 * _e403);
        let _e405 = (_e398 * _e403);
        let _e406 = (_e403 * _e399);
        let _e409 = dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e404, _e405, _e406));
        let _e411 = (_e409 > 0.000001f);
        let _e413 = select(0.000001f, _e409, _e411);
        let _e415 = (_e198 * 80u);
        let _e418 = storage_0_2_[_e415];
        let _e423 = storage_0_2_[(_e415 | 1u)];
        let _e428 = storage_0_2_[(_e415 | 2u)];
        let _e433 = storage_0_2_[(_e415 | 4u)];
        let _e438 = storage_0_2_[(_e415 | 5u)];
        let _e443 = storage_0_2_[(_e415 | 6u)];
        let _e448 = storage_0_2_[(_e415 | 8u)];
        let _e450 = (_e415 | 9u);
        let _e453 = storage_0_2_[_e450];
        let _e454 = bitcast<f32>(_e453);
        let _e455 = dpdx(_e235);
        let _e456 = dpdx(_e236);
        let _e457 = dpdx(_e237);
        let _e458 = dpdy(_e235);
        let _e459 = dpdy(_e236);
        let _e460 = dpdy(_e237);
        let _e471 = (((dot(vec3<f32>(_e455, _e456, _e457), vec3<f32>(_e455, _e456, _e457)) + dot(vec3<f32>(_e458, _e459, _e460), vec3<f32>(_e458, _e459, _e460))) * 0.15f) * 2f);
        let _e476 = (_e454 * _e454);
        let _e478 = ((_e476 * _e476) + select(0.2f, _e471, (_e471 < 0.2f)));
        let _e482 = select(_e478, 0f, (_e478 < 0f));
        let _e486 = select(_e482, 1f, (_e482 > 1f));
        let _e492 = sqrt(sqrt(select(0f, _e486, (_e486 > 0f))));
        let _e500 = storage_0_2_[(_e415 | 10u)];
        let _e505 = storage_0_2_[(_e415 | 11u)];
        let _e510 = storage_0_2_[(_e415 | 12u)];
        let _e515 = storage_0_2_[(_e415 | 13u)];
        let _e520 = storage_0_2_[(_e415 | 14u)];
        let _e525 = storage_0_2_[(_e415 + 16u)];
        let _e530 = storage_0_2_[(_e415 + 17u)];
        let _e545 = storage_0_2_[(_e415 + 20u)];
        let _e550 = storage_0_2_[(_e415 + 21u)];
        let _e555 = storage_0_2_[(_e415 + 22u)];
        let _e580 = storage_0_2_[(_e415 + 28u)];
        let _e585 = storage_0_2_[(_e415 + 29u)];
        let _e590 = storage_0_2_[(_e415 + 30u)];
        let _e595 = storage_0_2_[(_e415 + 31u)];
        let _e600 = storage_0_2_[(_e415 + 32u)];
        let _e605 = storage_0_2_[(_e415 + 33u)];
        let _e610 = storage_0_2_[(_e415 + 34u)];
        let _e615 = storage_0_2_[(_e415 + 36u)];
        let _e620 = storage_0_2_[(_e415 + 37u)];
        let _e625 = storage_0_2_[(_e415 + 40u)];
        let _e630 = storage_0_2_[(_e415 + 41u)];
        let _e635 = storage_0_2_[(_e415 + 44u)];
        let _e640 = storage_0_2_[(_e415 + 45u)];
        let _e645 = storage_0_2_[(_e415 + 46u)];
        let _e650 = storage_0_2_[(_e415 + 48u)];
        let _e655 = storage_0_2_[(_e415 + 49u)];
        let _e660 = storage_0_2_[(_e415 + 50u)];
        let _e665 = storage_0_2_[(_e415 + 51u)];
        let _e670 = storage_0_2_[(_e415 + 52u)];
        let _e675 = storage_0_2_[(_e415 + 53u)];
        let _e680 = storage_0_2_[(_e415 + 54u)];
        let _e685 = storage_0_2_[(_e415 + 56u)];
        let _e690 = storage_0_2_[(_e415 + 60u)];
        let _e695 = storage_0_2_[(_e415 + 61u)];
        let _e700 = storage_0_2_[(_e415 + 62u)];
        let _e705 = storage_0_2_[(_e415 + 64u)];
        let _e710 = storage_0_2_[(_e415 + 68u)];
        let _e715 = storage_0_2_[(_e415 + 69u)];
        let _e720 = storage_0_2_[(_e415 + 70u)];
        let _e725 = storage_0_2_[(_e415 + 72u)];
        let _e735 = storage_0_2_[(_e415 + 74u)];
        let _e736 = bitcast<f32>(_e725);
        let _e759 = (cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(0f, 1f, 0f)).x + 0f);
        let _e761 = (cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(0f, 1f, 0f)).y + 0f);
        let _e763 = (cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e767 = (1f / length(vec3<f32>(_e759, _e761, _e763)));
        let _e768 = (_e759 * _e767);
        let _e769 = (_e761 * _e767);
        let _e770 = (_e763 * _e767);
        let _e786 = uniform_struct_0_0_.f0_.x;
        let _e790 = uniform_struct_0_0_.f1_.x;
        let _e794 = uniform_struct_0_0_.f2_.x;
        let _e798 = uniform_struct_0_0_.f3_.x;
        let _e808 = uniform_struct_0_0_.f0_.y;
        let _e812 = uniform_struct_0_0_.f1_.y;
        let _e816 = uniform_struct_0_0_.f2_.y;
        let _e820 = uniform_struct_0_0_.f3_.y;
        let _e830 = uniform_struct_0_0_.f0_.w;
        let _e834 = uniform_struct_0_0_.f1_.w;
        let _e838 = uniform_struct_0_0_.f2_.w;
        let _e842 = uniform_struct_0_0_.f3_.w;
        let _e848 = (_e842 + (((_e394 * _e830) + (_e395 * _e834)) + (_e396 * _e838)));
        let _e852 = select(0.5f, _e848, (_e848 > 0.5f));
        let _e893 = ((((min(u32(floor((((((_e820 + (((_e394 * _e808) + (_e395 * _e812)) + (_e396 * _e816))) / _e852) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e798 + (((_e394 * _e786) + (_e395 * _e790)) + (_e396 * _e794))) / _e852) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e852 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
        let _e895 = bitcast<f32>(_e700);
        let _e899 = (_e413 * _e413);
        let _e903 = max((1f - _e899), 0f);
        let _e905 = (sqrt(_e903) / _e895);
        let _e916 = ((_e895 + -1f) / (_e895 + 1f));
        let _e918 = (_e916 * _e916);
        let _e922 = (((bitcast<f32>(_e695) * 1000f) * (_e895 * 12.566371f)) * sqrt(max((1f - (_e905 * _e905)), 0f)));
        let _e933 = (_e918 * 2f);
        let _e939 = (1f - (_e918 * _e918));
        let _e951 = clamp(bitcast<f32>(_e690), 0f, 1f);
        let _e956 = ((_e951 * ((((_e933 * cos((_e922 / 650f))) / _e939) + 1f) + -1f)) + 1f);
        let _e961 = ((_e951 * ((((_e933 * cos((_e922 / 550f))) / _e939) + 1f) + -1f)) + 1f);
        let _e966 = ((_e951 * ((((_e933 * cos((_e922 / 450f))) / _e939) + 1f) + -1f)) + 1f);
        let _e967 = bitcast<f32>(_e650);
        let _e968 = bitcast<f32>(_e685);
        let _e969 = bitcast<f32>(_e428);
        let _e970 = bitcast<f32>(_e418);
        let _e971 = bitcast<f32>(_e448);
        let _e972 = bitcast<f32>(_e580);
        let _e977 = ((_e968 + -1f) / (_e968 + 1f));
        let _e980 = bitcast<f32>(_e433);
        let _e981 = bitcast<f32>(_e438);
        let _e982 = bitcast<f32>(_e443);
        let _e983 = (_e970 * _e980);
        let _e984 = (_e970 * _e981);
        let _e985 = (_e970 * _e982);
        let _e986 = bitcast<f32>(_e600);
        let _e987 = bitcast<f32>(_e605);
        let _e988 = bitcast<f32>(_e610);
        let _e991 = !((_e967 <= 0f));
        if _e991 {
            let _e997 = (1f - ((1f - (_e977 * _e977)) / (_e968 * _e968)));
            let _e999 = (1f - _e997);
            let _e1000 = (_e985 * _e971);
            let _e1013 = (_e984 * _e971);
            let _e1026 = (_e983 * _e971);
            let _e1040 = (_e967 * bitcast<f32>(_e665));
            _15_u002e_sroa_u002e_0_u002e_0_ = ((_e1040 * ((_e999 / max((1f - ((_e1026 + (((((_e980 - _e986) * _e972) + _e986) - _e1026) * _e969)) * _e997)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_5_u002e_0_ = ((_e1040 * ((_e999 / max((1f - ((_e1013 + (((((_e981 - _e987) * _e972) + _e987) - _e1013) * _e969)) * _e997)), 0.000001f)) + -1f)) + 1f);
            _15_u002e_sroa_u002e_8_u002e_0_ = ((_e1040 * ((_e999 / max((1f - ((_e1000 + (((((_e982 - _e988) * _e972) + _e988) - _e1000) * _e969)) * _e997)), 0.000001f)) + -1f)) + 1f);
        } else {
            _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
            _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
        }
        let _e1066 = _15_u002e_sroa_u002e_0_u002e_0_;
        let _e1068 = _15_u002e_sroa_u002e_5_u002e_0_;
        let _e1070 = _15_u002e_sroa_u002e_8_u002e_0_;
        let _e1073 = storage_0_22_[_e893];
        let _e1078 = storage_0_22_[(_e893 | 1u)];
        let _e1079 = (_e1078 * _e48);
        let _e1080 = (_e1079 + _e54);
        if (_e1080 == 0u) {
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
            let _e1111 = bitcast<f32>(_e423);
            let _e1112 = bitcast<f32>(_e500);
            let _e1118 = ((_e1112 + -1f) / (_e1112 + 1f));
            let _e1119 = (_e1118 * _e1118);
            let _e1120 = bitcast<f32>(_e510);
            let _e1121 = bitcast<f32>(_e515);
            let _e1122 = bitcast<f32>(_e520);
            let _e1124 = (1f - bitcast<f32>(_e505));
            let _e1129 = (2f / ((_e1124 * _e1124) + 1f));
            let _e1133 = (_e404 - (_e235 * _e413));
            let _e1134 = (_e405 - (_e236 * _e413));
            let _e1135 = (_e406 - (_e237 * _e413));
            let _e1137 = (1f - _e969);
            let _e1144 = bitcast<f32>(_e655);
            let _e1145 = (_e977 * _e977);
            let _e1148 = (_e1144 * _e1144);
            let _e1150 = (1f - bitcast<f32>(_e660));
            let _e1155 = (2f / ((_e1150 * _e1150) + 1f));
            let _e1159 = bitcast<f32>(_e625);
            let _e1163 = bitcast<f32>(_e630);
            let _e1164 = (_e1163 * _e1163);
            let _e1174 = bitcast<f32>(_e525);
            let _e1175 = bitcast<f32>(_e530);
            let _e1197 = select(0.999999f, (1f - _e409), _e411);
            let _e1208 = bitcast<f32>(_e585);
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
                let _e1247 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
                let _e1249 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e1251 = diff_acc_u002e_sroa_u002e_9_;
                let _e1253 = diff_acc_u002e_sroa_u002e_6_;
                let _e1255 = diff_acc_u002e_sroa_u002e_0_;
                let _e1257 = spec_acc_u002e_sroa_u002e_9_;
                let _e1259 = spec_acc_u002e_sroa_u002e_6_;
                let _e1261 = spec_acc_u002e_sroa_u002e_0_;
                let _e1263 = lo_u002e_sroa_u002e_9_;
                let _e1265 = lo_u002e_sroa_u002e_6_;
                let _e1267 = lo_u002e_sroa_u002e_0_;
                if (_e1249 < _e54) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1249;
                } else {
                    let _e1273 = storage_0_21_[(((_e1073 * _e48) - _e54) + _e1249)];
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1273;
                }
                let _e1276 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1278 = (_e1276 * 36u);
                let _e1281 = storage_0_20_[_e1278];
                let _e1282 = bitcast<f32>(_e1281);
                let _e1285 = storage_0_20_[_e1278];
                let _e1286 = bitcast<f32>(_e1285);
                let _e1288 = (_e1278 + 8u);
                let _e1291 = storage_0_20_[_e1288];
                let _e1293 = (_e1278 + 9u);
                let _e1296 = storage_0_20_[_e1293];
                let _e1298 = (_e1278 + 10u);
                let _e1301 = storage_0_20_[_e1298];
                if (_e1286 < 2.5f) {
                    surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1291);
                    surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1296);
                    surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1301);
                } else {
                    let _e1314 = storage_0_20_[(_e1278 | 1u)];
                    let _e1315 = bitcast<f32>(_e1314);
                    let _e1320 = storage_0_20_[(_e1278 | 2u)];
                    let _e1321 = bitcast<f32>(_e1320);
                    let _e1326 = storage_0_20_[(_e1278 | 3u)];
                    let _e1327 = bitcast<f32>(_e1326);
                    if (_e1286 < 4f) {
                        let _e1334 = storage_0_20_[(_e1278 + 4u)];
                        let _e1339 = storage_0_20_[(_e1278 + 5u)];
                        let _e1344 = storage_0_20_[(_e1278 + 6u)];
                        let _e1345 = bitcast<f32>(_e1334);
                        let _e1346 = bitcast<f32>(_e1339);
                        let _e1347 = bitcast<f32>(_e1344);
                        let _e1351 = (1f / length(vec3<f32>(_e1345, _e1346, _e1347)));
                        let _e1352 = (_e1351 * _e1345);
                        let _e1353 = (_e1351 * _e1346);
                        let _e1354 = (_e1351 * _e1347);
                        let _e1359 = storage_0_20_[(_e1278 + 17u)];
                        let _e1360 = bitcast<f32>(_e1359);
                        let _e1365 = storage_0_20_[(_e1278 + 18u)];
                        let _e1366 = bitcast<f32>(_e1365);
                        let _e1367 = bitcast<f32>(_e1291);
                        let _e1368 = bitcast<f32>(_e1296);
                        let _e1369 = bitcast<f32>(_e1301);
                        let _e1370 = (_e394 - _e1367);
                        let _e1371 = (_e395 - _e1368);
                        let _e1372 = (_e396 - _e1369);
                        let _e1376 = (1f / length(vec3<f32>(_e1315, _e1321, _e1327)));
                        let _e1377 = (_e1376 * _e1315);
                        let _e1378 = (_e1376 * _e1321);
                        let _e1379 = (_e1376 * _e1327);
                        let _e1384 = clamp(dot(vec3<f32>(_e1370, _e1371, _e1372), vec3<f32>(_e1352, _e1353, _e1354)), -(_e1360), _e1360);
                        let _e1389 = clamp(dot(vec3<f32>(_e1370, _e1371, _e1372), vec3<f32>(_e1377, _e1378, _e1379)), -(_e1366), _e1366);
                        surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1352 * _e1384) + (_e1377 * _e1389)) + _e1367);
                        surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1353 * _e1384) + (_e1378 * _e1389)) + _e1368);
                        surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1354 * _e1384) + (_e1379 * _e1389)) + _e1369);
                    } else {
                        let _e1409 = storage_0_20_[(_e1278 + 17u)];
                        let _e1413 = (1f / length(vec3<f32>(_e1315, _e1321, _e1327)));
                        let _e1414 = (_e1413 * _e1315);
                        let _e1415 = (_e1413 * _e1321);
                        let _e1416 = (_e1413 * _e1327);
                        let _e1417 = bitcast<f32>(_e1291);
                        let _e1418 = bitcast<f32>(_e1296);
                        let _e1419 = bitcast<f32>(_e1301);
                        let _e1420 = (_e394 - _e1417);
                        let _e1421 = (_e395 - _e1418);
                        let _e1422 = (_e396 - _e1419);
                        let _e1425 = dot(vec3<f32>(_e1420, _e1421, _e1422), vec3<f32>(_e1414, _e1415, _e1416));
                        let _e1429 = (_e1420 - (_e1425 * _e1414));
                        let _e1430 = (_e1421 - (_e1425 * _e1415));
                        let _e1431 = (_e1422 - (_e1425 * _e1416));
                        let _e1433 = length(vec3<f32>(_e1429, _e1430, _e1431));
                        if (_e1433 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1409) / _e1433), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e1444 = pull_u002e_sroa_u002e_0_u002e_0_2;
                        surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1429 * _e1444) + _e1417);
                        surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1430 * _e1444) + _e1418);
                        surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1431 * _e1444) + _e1419);
                    }
                }
                let _e1455 = surface_u002e_sroa_u002e_0_u002e_0_;
                let _e1457 = surface_u002e_sroa_u002e_6_u002e_0_;
                let _e1459 = surface_u002e_sroa_u002e_9_u002e_0_;
                let _e1464 = length(vec3<f32>((_e1455 - _e394), (_e1457 - _e395), (_e1459 - _e396)));
                let _e1466 = (_e1282 < 0.5f);
                let _e1469 = select(1f, 0f, _e1466);
                let _e1471 = (_e1278 + 16u);
                let _e1474 = storage_0_20_[_e1471];
                let _e1475 = bitcast<f32>(_e1474);
                let _e1487 = storage_0_20_[(_e1278 + 12u)];
                let _e1492 = storage_0_20_[(_e1278 + 13u)];
                let _e1497 = storage_0_20_[(_e1278 + 14u)];
                let _e1502 = storage_0_20_[(_e1278 + 15u)];
                let _e1503 = bitcast<f32>(_e1502);
                let _e1506 = storage_0_20_[_e1288];
                let _e1509 = storage_0_20_[_e1293];
                let _e1512 = storage_0_20_[_e1298];
                let _e1514 = (_e394 - bitcast<f32>(_e1506));
                let _e1516 = (_e395 - bitcast<f32>(_e1509));
                let _e1518 = (_e396 - bitcast<f32>(_e1512));
                let _e1522 = (1f / length(vec3<f32>(_e1514, _e1516, _e1518)));
                let _e1527 = (_e1278 + 4u);
                let _e1530 = storage_0_20_[_e1527];
                let _e1532 = (_e1278 + 5u);
                let _e1535 = storage_0_20_[_e1532];
                let _e1537 = (_e1278 + 6u);
                let _e1540 = storage_0_20_[_e1537];
                let _e1541 = bitcast<f32>(_e1530);
                let _e1542 = bitcast<f32>(_e1535);
                let _e1543 = bitcast<f32>(_e1540);
                let _e1547 = (1f / length(vec3<f32>(_e1541, _e1542, _e1543)));
                let _e1558 = select(1f, 0f, (_e1282 < 1.5f));
                let _e1564 = (_e1278 + 18u);
                let _e1567 = storage_0_20_[_e1564];
                let _e1570 = (_e1278 + 17u);
                let _e1573 = storage_0_20_[_e1570];
                let _e1577 = mix(1f, smoothstep(bitcast<f32>(_e1567), bitcast<f32>(_e1573), dot(vec3<f32>((_e1547 * _e1541), (_e1547 * _e1542), (_e1547 * _e1543)), vec3<f32>((_e1514 * _e1522), (_e1516 * _e1522), (_e1518 * _e1522)))), select(0f, _e1558, (_e1282 < 2.5f)));
                let _e1578 = (_e1464 * _e1464);
                let _e1593 = (mix(1f, (1f - smoothstep((_e1475 * 0.99f), _e1475, _e1464)), _e1469) * mix(1f, (1f / select(_e1578, 0.000001f, (_e1578 < 0.000001f))), _e1469));
                let _e1597 = (_e1577 * ((bitcast<f32>(_e1487) * _e1503) * _e1593));
                let _e1598 = (_e1577 * ((bitcast<f32>(_e1492) * _e1503) * _e1593));
                let _e1599 = (_e1577 * ((bitcast<f32>(_e1497) * _e1503) * _e1593));
                let _e1603 = select((1f - _e1558), 0f, _e1466);
                if (((1f - _e1469) * select(1f, 0f, (_e1475 < 0.5f))) > 0.5f) {
                    let _e1618 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e1623 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e1628 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e1631 = dot(vec3<f32>((_e394 - _e37), (_e395 - _e41), (_e396 - _e45)), vec3<f32>(_e1618, _e1623, _e1628));
                    let _e1636 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e1641 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e1646 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e1651 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e1655 = uniform_struct_0_1_.f6_.f3_;
                    let _e1659 = select(1f, 0f, (_e1631 < _e1641));
                    let _e1663 = select(1f, 0f, (_e1631 < _e1646));
                    let _e1667 = select(1f, 0f, (_e1631 < _e1651));
                    let _e1670 = u32(((_e1659 + _e1663) + _e1667));
                    let _e1673 = mix(mix(mix(_e1641, _e1646, _e1659), _e1651, _e1663), _e1655, _e1667);
                    let _e1683 = uniform_struct_0_1_.f6_.f0_[_e1670].f0_.x;
                    let _e1690 = uniform_struct_0_1_.f6_.f0_[_e1670].f1_.x;
                    let _e1697 = uniform_struct_0_1_.f6_.f0_[_e1670].f2_.x;
                    let _e1704 = uniform_struct_0_1_.f6_.f0_[_e1670].f3_.x;
                    let _e1717 = uniform_struct_0_1_.f6_.f0_[_e1670].f0_.y;
                    let _e1724 = uniform_struct_0_1_.f6_.f0_[_e1670].f1_.y;
                    let _e1731 = uniform_struct_0_1_.f6_.f0_[_e1670].f2_.y;
                    let _e1738 = uniform_struct_0_1_.f6_.f0_[_e1670].f3_.y;
                    let _e1751 = uniform_struct_0_1_.f6_.f0_[_e1670].f0_.z;
                    let _e1758 = uniform_struct_0_1_.f6_.f0_[_e1670].f1_.z;
                    let _e1765 = uniform_struct_0_1_.f6_.f0_[_e1670].f2_.z;
                    let _e1772 = uniform_struct_0_1_.f6_.f0_[_e1670].f3_.z;
                    let _e1785 = uniform_struct_0_1_.f6_.f0_[_e1670].f0_.w;
                    let _e1792 = uniform_struct_0_1_.f6_.f0_[_e1670].f1_.w;
                    let _e1799 = uniform_struct_0_1_.f6_.f0_[_e1670].f2_.w;
                    let _e1806 = uniform_struct_0_1_.f6_.f0_[_e1670].f3_.w;
                    let _e1812 = (_e1806 + (((_e394 * _e1785) + (_e395 * _e1792)) + (_e396 * _e1799)));
                    let _e1829 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1704 + (((_e394 * _e1683) + (_e395 * _e1690)) + (_e396 * _e1697))) / _e1812) * 0.5f) + 0.5f), (0.5f - (((_e1738 + (((_e394 * _e1717) + (_e395 * _e1724)) + (_e396 * _e1731))) / _e1812) * 0.5f))), _e1670, (((_e1772 + (((_e394 * _e1751) + (_e395 * _e1758)) + (_e396 * _e1765))) / _e1812) + -0.001f));
                    if (_e1670 < 3u) {
                        let _e1834 = ((_e1673 - mix(mix(mix(_e1636, _e1641, _e1659), _e1646, _e1663), _e1651, _e1667)) * 0.08f);
                        let _e1840 = ((_e1673 - _e1631) / select(_e1834, 0.000001f, (_e1834 < 0.000001f)));
                        let _e1844 = select(_e1840, 0f, (_e1840 < 0f));
                        let _e1850 = (_e1670 + 1u);
                        let _e1857 = uniform_struct_0_1_.f6_.f0_[_e1850].f0_.x;
                        let _e1864 = uniform_struct_0_1_.f6_.f0_[_e1850].f1_.x;
                        let _e1871 = uniform_struct_0_1_.f6_.f0_[_e1850].f2_.x;
                        let _e1878 = uniform_struct_0_1_.f6_.f0_[_e1850].f3_.x;
                        let _e1891 = uniform_struct_0_1_.f6_.f0_[_e1850].f0_.y;
                        let _e1898 = uniform_struct_0_1_.f6_.f0_[_e1850].f1_.y;
                        let _e1905 = uniform_struct_0_1_.f6_.f0_[_e1850].f2_.y;
                        let _e1912 = uniform_struct_0_1_.f6_.f0_[_e1850].f3_.y;
                        let _e1925 = uniform_struct_0_1_.f6_.f0_[_e1850].f0_.z;
                        let _e1932 = uniform_struct_0_1_.f6_.f0_[_e1850].f1_.z;
                        let _e1939 = uniform_struct_0_1_.f6_.f0_[_e1850].f2_.z;
                        let _e1946 = uniform_struct_0_1_.f6_.f0_[_e1850].f3_.z;
                        let _e1959 = uniform_struct_0_1_.f6_.f0_[_e1850].f0_.w;
                        let _e1966 = uniform_struct_0_1_.f6_.f0_[_e1850].f1_.w;
                        let _e1973 = uniform_struct_0_1_.f6_.f0_[_e1850].f2_.w;
                        let _e1980 = uniform_struct_0_1_.f6_.f0_[_e1850].f3_.w;
                        let _e1986 = (_e1980 + (((_e394 * _e1959) + (_e395 * _e1966)) + (_e396 * _e1973)));
                        let _e2003 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1878 + (((_e394 * _e1857) + (_e395 * _e1864)) + (_e396 * _e1871))) / _e1986) * 0.5f) + 0.5f), (0.5f - (((_e1912 + (((_e394 * _e1891) + (_e395 * _e1898)) + (_e396 * _e1905))) / _e1986) * 0.5f))), _e1850, (((_e1946 + (((_e394 * _e1925) + (_e395 * _e1932)) + (_e396 * _e1939))) / _e1986) + -0.001f));
                        vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e2003, _e1829, select(_e1844, 1f, (_e1844 > 1f)));
                    } else {
                        vis_u002e_sroa_u002e_0_u002e_0_ = _e1829;
                    }
                    let _e2008 = vis_u002e_sroa_u002e_0_u002e_0_;
                    _33_u002e_sroa_u002e_0_u002e_0_ = (_e1597 * _e2008);
                    _33_u002e_sroa_u002e_10_u002e_0_ = (_e1598 * _e2008);
                    _33_u002e_sroa_u002e_18_u002e_0_ = (_e1599 * _e2008);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_0_ = _e1597;
                    _33_u002e_sroa_u002e_10_u002e_0_ = _e1598;
                    _33_u002e_sroa_u002e_18_u002e_0_ = _e1599;
                }
                let _e2019 = _33_u002e_sroa_u002e_0_u002e_0_;
                let _e2021 = _33_u002e_sroa_u002e_10_u002e_0_;
                let _e2023 = _33_u002e_sroa_u002e_18_u002e_0_;
                let _e2025 = (_e1278 + 19u);
                let _e2028 = storage_0_20_[_e2025];
                if !((bitcast<f32>(_e2028) >= 0f)) {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2019;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2021;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2023;
                } else {
                    if !((_e1603 <= 0.5f)) {
                        _33_u002e_sroa_u002e_0_u002e_1_ = _e2019;
                        _33_u002e_sroa_u002e_10_u002e_1_ = _e2021;
                        _33_u002e_sroa_u002e_18_u002e_1_ = _e2023;
                    } else {
                        let _e2046 = storage_0_20_[(_e1278 + 20u)];
                        let _e2052 = storage_0_20_[(_e1278 + 24u)];
                        let _e2058 = storage_0_20_[(_e1278 + 28u)];
                        let _e2064 = storage_0_20_[(_e1278 + 32u)];
                        let _e2076 = storage_0_20_[(_e1278 + 21u)];
                        let _e2082 = storage_0_20_[(_e1278 + 25u)];
                        let _e2088 = storage_0_20_[(_e1278 + 29u)];
                        let _e2094 = storage_0_20_[(_e1278 + 33u)];
                        let _e2106 = storage_0_20_[(_e1278 + 22u)];
                        let _e2112 = storage_0_20_[(_e1278 + 26u)];
                        let _e2118 = storage_0_20_[(_e1278 + 30u)];
                        let _e2124 = storage_0_20_[(_e1278 + 34u)];
                        let _e2136 = storage_0_20_[(_e1278 + 23u)];
                        let _e2142 = storage_0_20_[(_e1278 + 27u)];
                        let _e2148 = storage_0_20_[(_e1278 + 31u)];
                        let _e2154 = storage_0_20_[(_e1278 + 35u)];
                        let _e2161 = ((((_e394 * bitcast<f32>(_e2136)) + (_e395 * bitcast<f32>(_e2142))) + (_e396 * bitcast<f32>(_e2148))) + bitcast<f32>(_e2154));
                        let _e2166 = (((((((_e394 * bitcast<f32>(_e2046)) + (_e395 * bitcast<f32>(_e2052))) + (_e396 * bitcast<f32>(_e2058))) + bitcast<f32>(_e2064)) / _e2161) * 0.5f) + 0.5f);
                        let _e2171 = (0.5f - ((((((_e394 * bitcast<f32>(_e2076)) + (_e395 * bitcast<f32>(_e2082))) + (_e396 * bitcast<f32>(_e2088))) + bitcast<f32>(_e2094)) / _e2161) * 0.5f));
                        let _e2176 = storage_0_20_[(_e1278 | 3u)];
                        let _e2177 = bitcast<f32>(_e2176);
                        let _e2180 = storage_0_20_[_e2025];
                        if (_e2177 > 0f) {
                            let _e2189 = storage_0_20_[(_e1278 | 1u)];
                            let _e2195 = storage_0_20_[(_e1278 | 2u)];
                            let _e2199 = storage_0_20_[_e2025];
                            let _e2204 = (((bitcast<f32>(_e2199) - _e2177) * 0.25f) / _e2177);
                            let _e2206 = (1f - _e2204);
                            let _e2208 = select(_e2166, _e2204, (_e2166 < _e2204));
                            let _e2212 = select(_e2171, _e2204, (_e2171 < _e2204));
                            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2212, _e2206, (_e2212 > _e2206)) * _e2177) + bitcast<f32>(_e2195));
                            u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2208, _e2206, (_e2208 > _e2206)) * _e2177) + bitcast<f32>(_e2189));
                        } else {
                            layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2180));
                            v_u002e_sroa_u002e_0_u002e_0_ = _e2171;
                            u_u002e_sroa_u002e_0_u002e_0_ = _e2166;
                        }
                        let _e2227 = layer_u002e_sroa_u002e_0_u002e_0_;
                        let _e2229 = v_u002e_sroa_u002e_0_u002e_0_;
                        let _e2231 = u_u002e_sroa_u002e_0_u002e_0_;
                        let _e2238 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2231, _e2229), _e2227, ((((((_e394 * bitcast<f32>(_e2106)) + (_e395 * bitcast<f32>(_e2112))) + (_e396 * bitcast<f32>(_e2118))) + bitcast<f32>(_e2124)) / _e2161) + -0.001f));
                        _33_u002e_sroa_u002e_0_u002e_1_ = (_e2019 * _e2238);
                        _33_u002e_sroa_u002e_10_u002e_1_ = (_e2021 * _e2238);
                        _33_u002e_sroa_u002e_18_u002e_1_ = (_e2023 * _e2238);
                    }
                    let _e2246 = _33_u002e_sroa_u002e_0_u002e_1_;
                    let _e2248 = _33_u002e_sroa_u002e_10_u002e_1_;
                    let _e2250 = _33_u002e_sroa_u002e_18_u002e_1_;
                    if (_e1603 > 0.5f) {
                        let _e2255 = storage_0_20_[_e1288];
                        let _e2258 = storage_0_20_[_e1293];
                        let _e2261 = storage_0_20_[_e1298];
                        let _e2263 = (_e394 - bitcast<f32>(_e2255));
                        let _e2265 = (_e395 - bitcast<f32>(_e2258));
                        let _e2267 = (_e396 - bitcast<f32>(_e2261));
                        let _e2268 = abs(_e2263);
                        let _e2269 = abs(_e2265);
                        let _e2271 = select(_e2268, _e2269, (_e2269 > _e2268));
                        let _e2272 = abs(_e2267);
                        let _e2277 = storage_0_20_[_e1471];
                        let _e2283 = select(bitcast<f32>(_e2277), 1f, (bitcast<f32>(_e2277) < 1f));
                        let _e2285 = (_e2283 + -0.1f);
                        let _e2293 = (((_e2283 / _e2285) - ((_e2283 * 0.1f) / (select(_e2271, _e2272, (_e2272 > _e2271)) * _e2285))) + -0.001f);
                        let _e2298 = storage_0_20_[(_e1278 | 3u)];
                        let _e2299 = bitcast<f32>(_e2298);
                        if (_e2299 > 0f) {
                            let _e2302 = abs(_e2263);
                            let _e2303 = abs(_e2265);
                            let _e2304 = abs(_e2267);
                            let _e2306 = select(_e2303, _e2304, (_e2304 > _e2303));
                            let _e2308 = select(_e2302, _e2306, (_e2306 > _e2302));
                            let _e2309 = -(_e2267);
                            let _e2310 = -(_e2265);
                            if ((_e2302 >= _e2303) & (_e2302 >= _e2304)) {
                                if (_e2263 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2310;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2267;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2310;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2309;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                }
                            } else {
                                if !((_e2303 >= _e2304)) {
                                    if (_e2267 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2310;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2263);
                                        face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2310;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2263;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                    }
                                } else {
                                    if (_e2265 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2309;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2263;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_ = _e2267;
                                        sc_u002e_sroa_u002e_0_u002e_0_ = _e2263;
                                        face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                    }
                                }
                            }
                            let _e2348 = tc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2350 = sc_u002e_sroa_u002e_0_u002e_0_;
                            let _e2352 = face_u002e_sroa_u002e_0_u002e_0_;
                            let _e2357 = (((_e2350 / _e2308) * 0.5f) + 0.5f);
                            let _e2362 = (((_e2348 / _e2308) * 0.5f) + 0.5f);
                            let _e2367 = storage_0_20_[(_e1278 | 1u)];
                            let _e2373 = storage_0_20_[(_e1278 | 2u)];
                            let _e2377 = storage_0_20_[_e2025];
                            let _e2378 = bitcast<f32>(_e2377);
                            let _e2382 = (((_e2378 - _e2299) * 0.25f) / _e2299);
                            let _e2384 = (1f - _e2382);
                            let _e2386 = select(_e2357, _e2382, (_e2357 < _e2382));
                            let _e2390 = select(_e2362, _e2382, (_e2362 < _e2382));
                            let _e2403 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2352 * _e2378) + bitcast<f32>(_e2367)) + (select(_e2386, _e2384, (_e2386 > _e2384)) * _e2299)), ((select(_e2390, _e2384, (_e2390 > _e2384)) * _e2299) + bitcast<f32>(_e2373))), 0u, _e2293);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2403;
                        } else {
                            let _e2407 = storage_0_20_[_e2025];
                            let _e2413 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2263, _e2265, _e2267), u32(bitcast<f32>(_e2407)), _e2293);
                            _0_u002e_sroa_u002e_0_u002e_0_3 = _e2413;
                        }
                        let _e2416 = _0_u002e_sroa_u002e_0_u002e_0_3;
                        _33_u002e_sroa_u002e_0_u002e_2_ = (_e2246 * _e2416);
                        _33_u002e_sroa_u002e_10_u002e_2_ = (_e2248 * _e2416);
                        _33_u002e_sroa_u002e_18_u002e_2_ = (_e2250 * _e2416);
                    } else {
                        _33_u002e_sroa_u002e_0_u002e_2_ = _e2246;
                        _33_u002e_sroa_u002e_10_u002e_2_ = _e2248;
                        _33_u002e_sroa_u002e_18_u002e_2_ = _e2250;
                    }
                }
                let _e2427 = _33_u002e_sroa_u002e_0_u002e_2_;
                let _e2429 = _33_u002e_sroa_u002e_10_u002e_2_;
                let _e2431 = _33_u002e_sroa_u002e_18_u002e_2_;
                let _e2436 = storage_0_20_[(_e1278 + 7u)];
                let _e2437 = bitcast<f32>(_e2436);
                if (_e2437 < 0.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2444 = storage_0_20_[_e1278];
                    let _e2445 = bitcast<f32>(_e2444);
                    if ((_e2445 < 0.5f) | !((_e2445 < 2.5f))) {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                    } else {
                        let _e2456 = storage_0_20_[_e1527];
                        let _e2459 = storage_0_20_[_e1532];
                        let _e2462 = storage_0_20_[_e1537];
                        let _e2463 = bitcast<f32>(_e2456);
                        let _e2464 = bitcast<f32>(_e2459);
                        let _e2465 = bitcast<f32>(_e2462);
                        let _e2469 = (1f / length(vec3<f32>(_e2463, _e2464, _e2465)));
                        let _e2470 = (_e2469 * _e2463);
                        let _e2471 = (_e2469 * _e2464);
                        let _e2472 = (_e2469 * _e2465);
                        let _e2475 = storage_0_20_[_e1288];
                        let _e2478 = storage_0_20_[_e1293];
                        let _e2481 = storage_0_20_[_e1298];
                        let _e2483 = (_e394 - bitcast<f32>(_e2475));
                        let _e2485 = (_e395 - bitcast<f32>(_e2478));
                        let _e2487 = (_e396 - bitcast<f32>(_e2481));
                        let _e2489 = length(vec3<f32>(_e2483, _e2485, _e2487));
                        let _e2495 = (1f / select(_e2489, 0.000001f, (_e2489 < 0.000001f)));
                        let _e2496 = (_e2483 * _e2495);
                        let _e2497 = (_e2485 * _e2495);
                        let _e2498 = (_e2487 * _e2495);
                        let _e2504 = select(1f, 0f, (abs(_e2471) < 0.99f));
                        let _e2507 = mix(0f, 1f, _e2504);
                        let _e2510 = mix(1f, 0f, _e2504);
                        let _e2513 = mix(0f, 0f, _e2504);
                        let _e2529 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2507, _e2510, _e2513), vec3<f32>(_e2470, _e2471, _e2472)).x, cross(vec3<f32>(_e2507, _e2510, _e2513), vec3<f32>(_e2470, _e2471, _e2472)).y, cross(vec3<f32>(_e2507, _e2510, _e2513), vec3<f32>(_e2470, _e2471, _e2472)).z)));
                        let _e2530 = (cross(vec3<f32>(_e2507, _e2510, _e2513), vec3<f32>(_e2470, _e2471, _e2472)).x * _e2529);
                        let _e2531 = (cross(vec3<f32>(_e2507, _e2510, _e2513), vec3<f32>(_e2470, _e2471, _e2472)).y * _e2529);
                        let _e2532 = (cross(vec3<f32>(_e2507, _e2510, _e2513), vec3<f32>(_e2470, _e2471, _e2472)).z * _e2529);
                        let _e2562 = (atan2(dot(vec3<f32>(_e2496, _e2497, _e2498), vec3<f32>(cross(vec3<f32>(_e2470, _e2471, _e2472), vec3<f32>(_e2530, _e2531, _e2532)).x, cross(vec3<f32>(_e2470, _e2471, _e2472), vec3<f32>(_e2530, _e2531, _e2532)).y, cross(vec3<f32>(_e2470, _e2471, _e2472), vec3<f32>(_e2530, _e2531, _e2532)).z)), dot(vec3<f32>(_e2496, _e2497, _e2498), vec3<f32>(_e2530, _e2531, _e2532))) * 57.295776f);
                        let _e2568 = u32(_e2437);
                        let _e2602 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2562, (_e2562 + 360f), (_e2562 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2568 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2470, _e2471, _e2472), vec3<f32>(_e2496, _e2497, _e2498)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2568 << 4u) & 4294967168u)))), 0i);
                        _0_u002e_sroa_u002e_0_u002e_0_4 = _e2602.x;
                    }
                }
                let _e2606 = _0_u002e_sroa_u002e_0_u002e_0_4;
                let _e2607 = (_e2427 * _e2606);
                let _e2608 = (_e2429 * _e2606);
                let _e2609 = (_e2431 * _e2606);
                if (_e51 == 6u) {
                    let _e2612 = storage_0_20_[_e1278];
                    let _e2613 = bitcast<f32>(_e2612);
                    let _e2616 = storage_0_20_[_e1471];
                    let _e2620 = storage_0_20_[_e2025];
                    let _e2625 = select(1f, 0f, (_e2613 < 0.5f));
                    if (((1f - _e2625) * select(1f, 0f, (bitcast<f32>(_e2616) < 0.5f))) > 0.5f) {
                        let _e2642 = uniform_struct_0_1_.f6_.f1_.x;
                        let _e2647 = uniform_struct_0_1_.f6_.f1_.y;
                        let _e2652 = uniform_struct_0_1_.f6_.f1_.z;
                        let _e2655 = dot(vec3<f32>((_e394 - _e37), (_e395 - _e41), (_e396 - _e45)), vec3<f32>(_e2642, _e2647, _e2652));
                        let _e2660 = uniform_struct_0_1_.f6_.f2_.x;
                        let _e2665 = uniform_struct_0_1_.f6_.f2_.y;
                        let _e2670 = uniform_struct_0_1_.f6_.f2_.z;
                        let _e2675 = uniform_struct_0_1_.f6_.f2_.w;
                        let _e2679 = uniform_struct_0_1_.f6_.f3_;
                        let _e2683 = select(1f, 0f, (_e2655 < _e2665));
                        let _e2687 = select(1f, 0f, (_e2655 < _e2670));
                        let _e2691 = select(1f, 0f, (_e2655 < _e2675));
                        let _e2694 = u32(((_e2683 + _e2687) + _e2691));
                        let _e2697 = mix(mix(mix(_e2665, _e2670, _e2683), _e2675, _e2687), _e2679, _e2691);
                        let _e2707 = uniform_struct_0_1_.f6_.f0_[_e2694].f0_.x;
                        let _e2714 = uniform_struct_0_1_.f6_.f0_[_e2694].f1_.x;
                        let _e2721 = uniform_struct_0_1_.f6_.f0_[_e2694].f2_.x;
                        let _e2728 = uniform_struct_0_1_.f6_.f0_[_e2694].f3_.x;
                        let _e2741 = uniform_struct_0_1_.f6_.f0_[_e2694].f0_.y;
                        let _e2748 = uniform_struct_0_1_.f6_.f0_[_e2694].f1_.y;
                        let _e2755 = uniform_struct_0_1_.f6_.f0_[_e2694].f2_.y;
                        let _e2762 = uniform_struct_0_1_.f6_.f0_[_e2694].f3_.y;
                        let _e2775 = uniform_struct_0_1_.f6_.f0_[_e2694].f0_.z;
                        let _e2782 = uniform_struct_0_1_.f6_.f0_[_e2694].f1_.z;
                        let _e2789 = uniform_struct_0_1_.f6_.f0_[_e2694].f2_.z;
                        let _e2796 = uniform_struct_0_1_.f6_.f0_[_e2694].f3_.z;
                        let _e2809 = uniform_struct_0_1_.f6_.f0_[_e2694].f0_.w;
                        let _e2816 = uniform_struct_0_1_.f6_.f0_[_e2694].f1_.w;
                        let _e2823 = uniform_struct_0_1_.f6_.f0_[_e2694].f2_.w;
                        let _e2830 = uniform_struct_0_1_.f6_.f0_[_e2694].f3_.w;
                        let _e2836 = (_e2830 + (((_e394 * _e2809) + (_e395 * _e2816)) + (_e396 * _e2823)));
                        let _e2853 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2728 + (((_e394 * _e2707) + (_e395 * _e2714)) + (_e396 * _e2721))) / _e2836) * 0.5f) + 0.5f), (0.5f - (((_e2762 + (((_e394 * _e2741) + (_e395 * _e2748)) + (_e396 * _e2755))) / _e2836) * 0.5f))), _e2694, (((_e2796 + (((_e394 * _e2775) + (_e395 * _e2782)) + (_e396 * _e2789))) / _e2836) + -0.001f));
                        if (_e2694 < 3u) {
                            let _e2858 = ((_e2697 - mix(mix(mix(_e2660, _e2665, _e2683), _e2670, _e2687), _e2675, _e2691)) * 0.08f);
                            let _e2864 = ((_e2697 - _e2655) / select(_e2858, 0.000001f, (_e2858 < 0.000001f)));
                            let _e2868 = select(_e2864, 0f, (_e2864 < 0f));
                            let _e2874 = (_e2694 + 1u);
                            let _e2881 = uniform_struct_0_1_.f6_.f0_[_e2874].f0_.x;
                            let _e2888 = uniform_struct_0_1_.f6_.f0_[_e2874].f1_.x;
                            let _e2895 = uniform_struct_0_1_.f6_.f0_[_e2874].f2_.x;
                            let _e2902 = uniform_struct_0_1_.f6_.f0_[_e2874].f3_.x;
                            let _e2915 = uniform_struct_0_1_.f6_.f0_[_e2874].f0_.y;
                            let _e2922 = uniform_struct_0_1_.f6_.f0_[_e2874].f1_.y;
                            let _e2929 = uniform_struct_0_1_.f6_.f0_[_e2874].f2_.y;
                            let _e2936 = uniform_struct_0_1_.f6_.f0_[_e2874].f3_.y;
                            let _e2949 = uniform_struct_0_1_.f6_.f0_[_e2874].f0_.z;
                            let _e2956 = uniform_struct_0_1_.f6_.f0_[_e2874].f1_.z;
                            let _e2963 = uniform_struct_0_1_.f6_.f0_[_e2874].f2_.z;
                            let _e2970 = uniform_struct_0_1_.f6_.f0_[_e2874].f3_.z;
                            let _e2983 = uniform_struct_0_1_.f6_.f0_[_e2874].f0_.w;
                            let _e2990 = uniform_struct_0_1_.f6_.f0_[_e2874].f1_.w;
                            let _e2997 = uniform_struct_0_1_.f6_.f0_[_e2874].f2_.w;
                            let _e3004 = uniform_struct_0_1_.f6_.f0_[_e2874].f3_.w;
                            let _e3010 = (_e3004 + (((_e394 * _e2983) + (_e395 * _e2990)) + (_e396 * _e2997)));
                            let _e3027 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2902 + (((_e394 * _e2881) + (_e395 * _e2888)) + (_e396 * _e2895))) / _e3010) * 0.5f) + 0.5f), (0.5f - (((_e2936 + (((_e394 * _e2915) + (_e395 * _e2922)) + (_e396 * _e2929))) / _e3010) * 0.5f))), _e2874, (((_e2970 + (((_e394 * _e2949) + (_e395 * _e2956)) + (_e396 * _e2963))) / _e3010) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e3027, _e2853, select(_e2868, 1f, (_e2868 > 1f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e2853;
                        }
                    } else {
                        if (bitcast<f32>(_e2620) < 0f) {
                            _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                        } else {
                            if ((_e2613 < 1.5f) & (_e2625 > 0.5f)) {
                                let _e3041 = storage_0_20_[_e1288];
                                let _e3044 = storage_0_20_[_e1293];
                                let _e3047 = storage_0_20_[_e1298];
                                let _e3049 = (_e394 - bitcast<f32>(_e3041));
                                let _e3051 = (_e395 - bitcast<f32>(_e3044));
                                let _e3053 = (_e396 - bitcast<f32>(_e3047));
                                let _e3054 = abs(_e3049);
                                let _e3055 = abs(_e3051);
                                let _e3057 = select(_e3054, _e3055, (_e3055 > _e3054));
                                let _e3058 = abs(_e3053);
                                let _e3063 = storage_0_20_[_e1471];
                                let _e3069 = select(bitcast<f32>(_e3063), 1f, (bitcast<f32>(_e3063) < 1f));
                                let _e3071 = (_e3069 + -0.1f);
                                let _e3079 = (((_e3069 / _e3071) - ((_e3069 * 0.1f) / (select(_e3057, _e3058, (_e3058 > _e3057)) * _e3071))) + -0.001f);
                                let _e3084 = storage_0_20_[(_e1278 | 3u)];
                                let _e3085 = bitcast<f32>(_e3084);
                                if (_e3085 > 0f) {
                                    let _e3088 = abs(_e3049);
                                    let _e3089 = abs(_e3051);
                                    let _e3090 = abs(_e3053);
                                    let _e3092 = select(_e3089, _e3090, (_e3090 > _e3089));
                                    let _e3094 = select(_e3088, _e3092, (_e3092 > _e3088));
                                    let _e3095 = -(_e3053);
                                    let _e3096 = -(_e3051);
                                    if ((_e3088 >= _e3089) & (_e3088 >= _e3090)) {
                                        if (_e3049 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3096;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3053;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e3096;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e3095;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                    } else {
                                        if !((_e3089 >= _e3090)) {
                                            if (_e3053 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3096;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e3049);
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3096;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3049;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                            }
                                        } else {
                                            if (_e3051 < 0f) {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3095;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3049;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                            } else {
                                                tc_u002e_sroa_u002e_0_u002e_0_1 = _e3053;
                                                sc_u002e_sroa_u002e_0_u002e_0_1 = _e3049;
                                                face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                            }
                                        }
                                    }
                                    let _e3134 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3136 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3138 = face_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e3143 = (((_e3136 / _e3094) * 0.5f) + 0.5f);
                                    let _e3148 = (((_e3134 / _e3094) * 0.5f) + 0.5f);
                                    let _e3153 = storage_0_20_[(_e1278 | 1u)];
                                    let _e3159 = storage_0_20_[(_e1278 | 2u)];
                                    let _e3163 = storage_0_20_[_e2025];
                                    let _e3164 = bitcast<f32>(_e3163);
                                    let _e3168 = (((_e3164 - _e3085) * 0.25f) / _e3085);
                                    let _e3170 = (1f - _e3168);
                                    let _e3172 = select(_e3143, _e3168, (_e3143 < _e3168));
                                    let _e3176 = select(_e3148, _e3168, (_e3148 < _e3168));
                                    let _e3189 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3138 * _e3164) + bitcast<f32>(_e3153)) + (select(_e3172, _e3170, (_e3172 > _e3170)) * _e3085)), ((select(_e3176, _e3170, (_e3176 > _e3170)) * _e3085) + bitcast<f32>(_e3159))), 0u, _e3079);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3189;
                                } else {
                                    let _e3193 = storage_0_20_[_e2025];
                                    let _e3199 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e3049, _e3051, _e3053), u32(bitcast<f32>(_e3193)), _e3079);
                                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e3199;
                                }
                            } else {
                                let _e3205 = storage_0_20_[(_e1278 + 20u)];
                                let _e3211 = storage_0_20_[(_e1278 + 24u)];
                                let _e3217 = storage_0_20_[(_e1278 + 28u)];
                                let _e3223 = storage_0_20_[(_e1278 + 32u)];
                                let _e3235 = storage_0_20_[(_e1278 + 21u)];
                                let _e3241 = storage_0_20_[(_e1278 + 25u)];
                                let _e3247 = storage_0_20_[(_e1278 + 29u)];
                                let _e3253 = storage_0_20_[(_e1278 + 33u)];
                                let _e3265 = storage_0_20_[(_e1278 + 22u)];
                                let _e3271 = storage_0_20_[(_e1278 + 26u)];
                                let _e3277 = storage_0_20_[(_e1278 + 30u)];
                                let _e3283 = storage_0_20_[(_e1278 + 34u)];
                                let _e3295 = storage_0_20_[(_e1278 + 23u)];
                                let _e3301 = storage_0_20_[(_e1278 + 27u)];
                                let _e3307 = storage_0_20_[(_e1278 + 31u)];
                                let _e3313 = storage_0_20_[(_e1278 + 35u)];
                                let _e3320 = ((((_e394 * bitcast<f32>(_e3295)) + (_e395 * bitcast<f32>(_e3301))) + (_e396 * bitcast<f32>(_e3307))) + bitcast<f32>(_e3313));
                                let _e3325 = (((((((_e394 * bitcast<f32>(_e3205)) + (_e395 * bitcast<f32>(_e3211))) + (_e396 * bitcast<f32>(_e3217))) + bitcast<f32>(_e3223)) / _e3320) * 0.5f) + 0.5f);
                                let _e3330 = (0.5f - ((((((_e394 * bitcast<f32>(_e3235)) + (_e395 * bitcast<f32>(_e3241))) + (_e396 * bitcast<f32>(_e3247))) + bitcast<f32>(_e3253)) / _e3320) * 0.5f));
                                let _e3335 = storage_0_20_[(_e1278 | 3u)];
                                let _e3336 = bitcast<f32>(_e3335);
                                let _e3339 = storage_0_20_[_e2025];
                                if (_e3336 > 0f) {
                                    let _e3348 = storage_0_20_[(_e1278 | 1u)];
                                    let _e3354 = storage_0_20_[(_e1278 | 2u)];
                                    let _e3358 = storage_0_20_[_e2025];
                                    let _e3363 = (((bitcast<f32>(_e3358) - _e3336) * 0.25f) / _e3336);
                                    let _e3365 = (1f - _e3363);
                                    let _e3367 = select(_e3325, _e3363, (_e3325 < _e3363));
                                    let _e3371 = select(_e3330, _e3363, (_e3330 < _e3363));
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3371, _e3365, (_e3371 > _e3365)) * _e3336) + bitcast<f32>(_e3354));
                                    u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3367, _e3365, (_e3367 > _e3365)) * _e3336) + bitcast<f32>(_e3348));
                                } else {
                                    layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3339));
                                    v_u002e_sroa_u002e_0_u002e_0_1 = _e3330;
                                    u_u002e_sroa_u002e_0_u002e_0_1 = _e3325;
                                }
                                let _e3386 = layer_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3388 = v_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3390 = u_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3397 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3390, _e3388), _e3386, ((((((_e394 * bitcast<f32>(_e3265)) + (_e395 * bitcast<f32>(_e3271))) + (_e396 * bitcast<f32>(_e3277))) + bitcast<f32>(_e3283)) / _e3320) + -0.001f));
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3397;
                            }
                        }
                    }
                    let _e3400 = _0_u002e_sroa_u002e_0_u002e_0_5;
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3400, _e1247, (_e1247 < _e3400));
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1247;
                }
                let _e3406 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3406;
                let _e3410 = storage_0_20_[_e1278];
                let _e3411 = bitcast<f32>(_e3410);
                let _e3414 = storage_0_20_[_e1278];
                let _e3415 = bitcast<f32>(_e3414);
                let _e3418 = storage_0_20_[_e1288];
                let _e3421 = storage_0_20_[_e1293];
                let _e3424 = storage_0_20_[_e1298];
                if (_e3415 < 2.5f) {
                    _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3418);
                    _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3421);
                    _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3424);
                } else {
                    let _e3437 = storage_0_20_[(_e1278 | 1u)];
                    let _e3438 = bitcast<f32>(_e3437);
                    let _e3443 = storage_0_20_[(_e1278 | 2u)];
                    let _e3444 = bitcast<f32>(_e3443);
                    let _e3449 = storage_0_20_[(_e1278 | 3u)];
                    let _e3450 = bitcast<f32>(_e3449);
                    if (_e3415 < 4f) {
                        let _e3455 = storage_0_20_[_e1527];
                        let _e3458 = storage_0_20_[_e1532];
                        let _e3461 = storage_0_20_[_e1537];
                        let _e3462 = bitcast<f32>(_e3455);
                        let _e3463 = bitcast<f32>(_e3458);
                        let _e3464 = bitcast<f32>(_e3461);
                        let _e3468 = (1f / length(vec3<f32>(_e3462, _e3463, _e3464)));
                        let _e3469 = (_e3468 * _e3462);
                        let _e3470 = (_e3468 * _e3463);
                        let _e3471 = (_e3468 * _e3464);
                        let _e3474 = storage_0_20_[_e1570];
                        let _e3475 = bitcast<f32>(_e3474);
                        let _e3478 = storage_0_20_[_e1564];
                        let _e3479 = bitcast<f32>(_e3478);
                        let _e3480 = bitcast<f32>(_e3418);
                        let _e3481 = bitcast<f32>(_e3421);
                        let _e3482 = bitcast<f32>(_e3424);
                        let _e3483 = (_e394 - _e3480);
                        let _e3484 = (_e395 - _e3481);
                        let _e3485 = (_e396 - _e3482);
                        let _e3489 = (1f / length(vec3<f32>(_e3438, _e3444, _e3450)));
                        let _e3490 = (_e3489 * _e3438);
                        let _e3491 = (_e3489 * _e3444);
                        let _e3492 = (_e3489 * _e3450);
                        let _e3497 = clamp(dot(vec3<f32>(_e3483, _e3484, _e3485), vec3<f32>(_e3469, _e3470, _e3471)), -(_e3475), _e3475);
                        let _e3502 = clamp(dot(vec3<f32>(_e3483, _e3484, _e3485), vec3<f32>(_e3490, _e3491, _e3492)), -(_e3479), _e3479);
                        _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3469 * _e3497) + (_e3490 * _e3502)) + _e3480);
                        _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3470 * _e3497) + (_e3491 * _e3502)) + _e3481);
                        _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3471 * _e3497) + (_e3492 * _e3502)) + _e3482);
                    } else {
                        let _e3520 = storage_0_20_[_e1570];
                        let _e3524 = (1f / length(vec3<f32>(_e3438, _e3444, _e3450)));
                        let _e3525 = (_e3524 * _e3438);
                        let _e3526 = (_e3524 * _e3444);
                        let _e3527 = (_e3524 * _e3450);
                        let _e3528 = bitcast<f32>(_e3418);
                        let _e3529 = bitcast<f32>(_e3421);
                        let _e3530 = bitcast<f32>(_e3424);
                        let _e3531 = (_e394 - _e3528);
                        let _e3532 = (_e395 - _e3529);
                        let _e3533 = (_e396 - _e3530);
                        let _e3536 = dot(vec3<f32>(_e3531, _e3532, _e3533), vec3<f32>(_e3525, _e3526, _e3527));
                        let _e3540 = (_e3531 - (_e3536 * _e3525));
                        let _e3541 = (_e3532 - (_e3536 * _e3526));
                        let _e3542 = (_e3533 - (_e3536 * _e3527));
                        let _e3544 = length(vec3<f32>(_e3540, _e3541, _e3542));
                        if (_e3544 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3520) / _e3544), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e3555 = pull_u002e_sroa_u002e_0_u002e_0_1;
                        _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3540 * _e3555) + _e3528);
                        _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3541 * _e3555) + _e3529);
                        _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3542 * _e3555) + _e3530);
                    }
                }
                let _e3566 = _5_u002e_sroa_u002e_0_u002e_0_;
                let _e3568 = _5_u002e_sroa_u002e_6_u002e_0_;
                let _e3570 = _5_u002e_sroa_u002e_9_u002e_0_;
                let _e3571 = (_e3566 - _e394);
                let _e3572 = (_e3568 - _e395);
                let _e3573 = (_e3570 - _e396);
                let _e3575 = length(vec3<f32>(_e3571, _e3572, _e3573));
                let _e3581 = (1f / select(_e3575, 0.000001f, (_e3575 < 0.000001f)));
                let _e3589 = select(1f, 0f, (_e3411 < 0.5f));
                let _e3592 = storage_0_20_[_e1527];
                let _e3595 = storage_0_20_[_e1532];
                let _e3598 = storage_0_20_[_e1537];
                let _e3599 = bitcast<f32>(_e3592);
                let _e3600 = bitcast<f32>(_e3595);
                let _e3601 = bitcast<f32>(_e3598);
                let _e3605 = (1f / length(vec3<f32>(_e3599, _e3600, _e3601)));
                let _e3614 = storage_0_20_[_e1278];
                let _e3615 = bitcast<f32>(_e3614);
                if (_e3615 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    let _e3624 = storage_0_20_[_e1570];
                    let _e3625 = bitcast<f32>(_e3624);
                    if (_e3615 < 4f) {
                        let _e3628 = storage_0_20_[_e1564];
                        let _e3629 = bitcast<f32>(_e3628);
                        _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3625 * _e3625) + (_e3629 * _e3629)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e3625;
                    }
                }
                let _e3637 = _0_u002e_sroa_u002e_0_u002e_0_2;
                let _e3640 = (!((_e3411 < 2.5f)) & (_e3637 < 0.000001f));
                let _e3647 = mix(select((_e3605 * _e3599), 0f, _e3640), (_e3571 * _e3581), _e3589);
                let _e3648 = mix(select((_e3605 * _e3600), 0f, _e3640), (_e3572 * _e3581), _e3589);
                let _e3649 = mix(select((_e3605 * _e3601), 1f, _e3640), (_e3573 * _e3581), _e3589);
                let _e3653 = (1f / length(vec3<f32>(_e3647, _e3648, _e3649)));
                let _e3654 = (_e3647 * _e3653);
                let _e3655 = (_e3648 * _e3653);
                let _e3656 = (_e3649 * _e3653);
                let _e3659 = storage_0_20_[_e1278];
                let _e3660 = bitcast<f32>(_e3659);
                if (_e3660 < 2.5f) {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                } else {
                    let _e3669 = storage_0_20_[_e1570];
                    let _e3670 = bitcast<f32>(_e3669);
                    if (_e3660 < 4f) {
                        let _e3673 = storage_0_20_[_e1564];
                        let _e3674 = bitcast<f32>(_e3673);
                        _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3670 * _e3670) + (_e3674 * _e3674)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e3670;
                    }
                }
                let _e3682 = _0_u002e_sroa_u002e_0_u002e_0_1;
                if !((_e3682 <= 0f)) {
                    let _e3688 = storage_0_20_[_e1278];
                    let _e3689 = bitcast<f32>(_e3688);
                    let _e3692 = storage_0_20_[_e1288];
                    let _e3695 = storage_0_20_[_e1293];
                    let _e3698 = storage_0_20_[_e1298];
                    if (_e3689 < 2.5f) {
                        _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3692);
                        _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3695);
                        _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3698);
                    } else {
                        let _e3711 = storage_0_20_[(_e1278 | 1u)];
                        let _e3712 = bitcast<f32>(_e3711);
                        let _e3717 = storage_0_20_[(_e1278 | 2u)];
                        let _e3718 = bitcast<f32>(_e3717);
                        let _e3723 = storage_0_20_[(_e1278 | 3u)];
                        let _e3724 = bitcast<f32>(_e3723);
                        if (_e3689 < 4f) {
                            let _e3729 = storage_0_20_[_e1527];
                            let _e3732 = storage_0_20_[_e1532];
                            let _e3735 = storage_0_20_[_e1537];
                            let _e3736 = bitcast<f32>(_e3729);
                            let _e3737 = bitcast<f32>(_e3732);
                            let _e3738 = bitcast<f32>(_e3735);
                            let _e3742 = (1f / length(vec3<f32>(_e3736, _e3737, _e3738)));
                            let _e3743 = (_e3742 * _e3736);
                            let _e3744 = (_e3742 * _e3737);
                            let _e3745 = (_e3742 * _e3738);
                            let _e3748 = storage_0_20_[_e1570];
                            let _e3749 = bitcast<f32>(_e3748);
                            let _e3752 = storage_0_20_[_e1564];
                            let _e3753 = bitcast<f32>(_e3752);
                            let _e3754 = bitcast<f32>(_e3692);
                            let _e3755 = bitcast<f32>(_e3695);
                            let _e3756 = bitcast<f32>(_e3698);
                            let _e3757 = (_e394 - _e3754);
                            let _e3758 = (_e395 - _e3755);
                            let _e3759 = (_e396 - _e3756);
                            let _e3763 = (1f / length(vec3<f32>(_e3712, _e3718, _e3724)));
                            let _e3764 = (_e3763 * _e3712);
                            let _e3765 = (_e3763 * _e3718);
                            let _e3766 = (_e3763 * _e3724);
                            let _e3771 = clamp(dot(vec3<f32>(_e3757, _e3758, _e3759), vec3<f32>(_e3743, _e3744, _e3745)), -(_e3749), _e3749);
                            let _e3776 = clamp(dot(vec3<f32>(_e3757, _e3758, _e3759), vec3<f32>(_e3764, _e3765, _e3766)), -(_e3753), _e3753);
                            _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3743 * _e3771) + (_e3764 * _e3776)) + _e3754);
                            _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3744 * _e3771) + (_e3765 * _e3776)) + _e3755);
                            _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3745 * _e3771) + (_e3766 * _e3776)) + _e3756);
                        } else {
                            let _e3794 = storage_0_20_[_e1570];
                            let _e3798 = (1f / length(vec3<f32>(_e3712, _e3718, _e3724)));
                            let _e3799 = (_e3798 * _e3712);
                            let _e3800 = (_e3798 * _e3718);
                            let _e3801 = (_e3798 * _e3724);
                            let _e3802 = bitcast<f32>(_e3692);
                            let _e3803 = bitcast<f32>(_e3695);
                            let _e3804 = bitcast<f32>(_e3698);
                            let _e3805 = (_e394 - _e3802);
                            let _e3806 = (_e395 - _e3803);
                            let _e3807 = (_e396 - _e3804);
                            let _e3810 = dot(vec3<f32>(_e3805, _e3806, _e3807), vec3<f32>(_e3799, _e3800, _e3801));
                            let _e3814 = (_e3805 - (_e3810 * _e3799));
                            let _e3815 = (_e3806 - (_e3810 * _e3800));
                            let _e3816 = (_e3807 - (_e3810 * _e3801));
                            let _e3818 = length(vec3<f32>(_e3814, _e3815, _e3816));
                            if (_e3818 > 0.000001f) {
                                pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3794) / _e3818), 1f);
                            } else {
                                pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e3829 = pull_u002e_sroa_u002e_0_u002e_0_;
                            _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3814 * _e3829) + _e3802);
                            _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3815 * _e3829) + _e3803);
                            _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3816 * _e3829) + _e3804);
                        }
                    }
                    let _e3840 = _6_u002e_sroa_u002e_0_u002e_0_;
                    let _e3842 = _6_u002e_sroa_u002e_6_u002e_0_;
                    let _e3844 = _6_u002e_sroa_u002e_9_u002e_0_;
                    let _e3849 = length(vec3<f32>((_e3840 - _e394), (_e3842 - _e395), (_e3844 - _e396)));
                    _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3682 / select(_e3849, 0.000001f, (_e3849 < 0.000001f))), 0f, 1f);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e3862 = _0_u002e_sroa_u002e_0_u002e_0_;
                let _e3867 = ((_e404 + _e3654) + 0f);
                let _e3869 = ((_e405 + _e3655) + 0f);
                let _e3871 = ((_e406 + _e3656) + 0.000001f);
                let _e3875 = (1f / length(vec3<f32>(_e3867, _e3869, _e3871)));
                let _e3876 = (_e3867 * _e3875);
                let _e3877 = (_e3869 * _e3875);
                let _e3878 = (_e3871 * _e3875);
                let _e3881 = dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e3654, _e3655, _e3656));
                let _e3885 = select(_e3881, 0.000001f, (_e3881 < 0.000001f));
                if (_e3885 > 0.000001f) {
                    let _e3888 = (_e492 + _e3862);
                    let _e3892 = select(1f, _e3888, (_e3888 < 1f));
                    let _e3895 = dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e3876, _e3877, _e3878));
                    let _e3899 = select(_e3895, 0.000001f, (_e3895 < 0.000001f));
                    let _e3902 = dot(vec3<f32>(_e404, _e405, _e406), vec3<f32>(_e3876, _e3877, _e3878));
                    let _e3906 = select(_e3902, 0.000001f, (_e3902 < 0.000001f));
                    let _e3907 = mix(_e1119, _e983, _e969);
                    let _e3908 = mix(_e1119, _e984, _e969);
                    let _e3909 = mix(_e1119, _e985, _e969);
                    let _e3913 = pow(abs(0.85714287f), 5f);
                    let _e3917 = select(_e3913, -(_e3913), (0.85714287f < 0f));
                    let _e3919 = (1f - _e3907);
                    let _e3921 = (_e3907 + (_e3919 * _e3917));
                    let _e3923 = (1f - _e3908);
                    let _e3925 = (_e3908 + (_e3923 * _e3917));
                    let _e3927 = (1f - _e3909);
                    let _e3929 = (_e3909 + (_e3927 * _e3917));
                    let _e3934 = (1f - _e3906);
                    let _e3945 = ((_e3906 * pow(abs(_e3934), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e3948 = pow(abs(_e3934), 5f);
                    let _e3952 = select(_e3948, -(_e3948), (_e3934 < 0f));
                    let _e3974 = mix(_e1119, _e983, _e969);
                    let _e3975 = mix(_e1119, _e984, _e969);
                    let _e3976 = mix(_e1119, _e985, _e969);
                    let _e3980 = pow(abs(0.85714287f), 5f);
                    let _e3984 = select(_e3980, -(_e3980), (0.85714287f < 0f));
                    let _e3986 = (1f - _e3974);
                    let _e3988 = (_e3974 + (_e3986 * _e3984));
                    let _e3990 = (1f - _e3975);
                    let _e3992 = (_e3975 + (_e3990 * _e3984));
                    let _e3994 = (1f - _e3976);
                    let _e3996 = (_e3976 + (_e3994 * _e3984));
                    let _e4010 = ((_e3906 * pow(abs(_e3934), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4013 = pow(abs(_e3934), 5f);
                    let _e4017 = select(_e4013, -(_e4013), (_e3934 < 0f));
                    let _e4039 = (_e3892 * _e3892);
                    let _e4041 = (_e4039 * sqrt(_e1129));
                    let _e4044 = (_e1124 * (_e4039 * sqrt(_e1129)));
                    let _e4047 = dot(vec3<f32>(_e3876, _e3877, _e3878), vec3<f32>(_e768, _e769, _e770));
                    let _e4050 = dot(vec3<f32>(_e3876, _e3877, _e3878), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                    let _e4052 = (_e4041 * _e4041);
                    let _e4055 = (_e4044 * _e4044);
                    let _e4058 = (_e3899 * _e3899);
                    let _e4059 = (_e4058 + (((_e4047 * _e4047) / _e4052) + ((_e4050 * _e4050) / _e4055)));
                    let _e4066 = (1f / (_e4059 * (((_e4041 * 3.1415927f) * _e4044) * _e4059)));
                    let _e4069 = dot(vec3<f32>(_e404, _e405, _e406), vec3<f32>(_e768, _e769, _e770));
                    let _e4072 = dot(vec3<f32>(_e404, _e405, _e406), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                    let _e4075 = dot(vec3<f32>(_e3654, _e3655, _e3656), vec3<f32>(_e768, _e769, _e770));
                    let _e4078 = dot(vec3<f32>(_e3654, _e3655, _e3656), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                    let _e4084 = (_e3885 * _e3885);
                    let _e4104 = (0.5f / max(((_e413 * sqrt(max((_e4084 + ((_e4052 * (_e4075 * _e4075)) + (_e4055 * (_e4078 * _e4078)))), 0.000001f))) + (_e3885 * sqrt(max((_e899 + ((_e4052 * (_e4069 * _e4069)) + (_e4055 * (_e4072 * _e4072)))), 0.000001f)))), 0.000001f));
                    let _e4121 = select(_e3892, _e1111, (_e3892 < _e1111));
                    let _e4125 = (1f / length(vec3<f32>(_e1133, _e1134, _e1135)));
                    let _e4132 = (_e3654 - (_e235 * _e3885));
                    let _e4133 = (_e3655 - (_e236 * _e3885));
                    let _e4134 = (_e3656 - (_e237 * _e3885));
                    let _e4138 = (1f / length(vec3<f32>(_e4132, _e4133, _e4134)));
                    let _e4144 = dot(vec3<f32>((_e1133 * _e4125), (_e1134 * _e4125), (_e1135 * _e4125)), vec3<f32>((_e4132 * _e4138), (_e4133 * _e4138), (_e4134 * _e4138)));
                    let _e4151 = max((_e4121 * _e4121), 0.000001f);
                    let _e4152 = (_e4151 * _e4151);
                    let _e4165 = acos(max(_e413, 0f));
                    let _e4168 = acos(max(_e3885, 0f));
                    let _e4192 = (max((1f - dot(vec3<f32>((max(((_e3907 + (_e3919 * _e3952)) - ((_e3921 - (_e3921 * _e1120)) * _e3945)), 0f) * _e971), (max(((_e3908 + (_e3923 * _e3952)) - ((_e3925 - (_e3925 * _e1121)) * _e3945)), 0f) * _e971), (max(((_e3909 + (_e3927 * _e3952)) - ((_e3929 - (_e3929 * _e1122)) * _e3945)), 0f) * _e971)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4152 * 0.5f) / (_e4152 + 0.57f))) + (tan(min(_e4165, _e4168)) * ((((_e4152 * 0.45f) / (_e4152 + 0.09f)) * select(0f, _e4144, (_e4144 > 0f))) * sin(max(_e4165, _e4168))))) * 0.31830987f));
                    let _e4205 = (_e1066 * ((_e956 * ((((max(((_e3974 + (_e3986 * _e4017)) - ((_e3988 - (_e3988 * _e1120)) * _e4010)), 0f) * _e971) * _e4066) * _e4104) * _e970)) + (_e956 * (((_e1137 * _e980) * _e4192) * _e970))));
                    let _e4206 = (_e1068 * ((_e961 * ((((max(((_e3975 + (_e3990 * _e4017)) - ((_e3992 - (_e3992 * _e1121)) * _e4010)), 0f) * _e971) * _e4066) * _e4104) * _e970)) + (_e961 * (((_e1137 * _e981) * _e4192) * _e970))));
                    let _e4207 = (_e1070 * ((_e966 * ((((max(((_e3976 + (_e3994 * _e4017)) - ((_e3996 - (_e3996 * _e1122)) * _e4010)), 0f) * _e971) * _e4066) * _e4104) * _e970)) + (_e966 * (((_e1137 * _e982) * _e4192) * _e970))));
                    if (_e51 == 0u) {
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1261;
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1259;
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1257;
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1255;
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1253;
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1251;
                    } else {
                        let _e4214 = mix(_e1119, _e983, _e969);
                        let _e4215 = mix(_e1119, _e984, _e969);
                        let _e4216 = mix(_e1119, _e985, _e969);
                        let _e4220 = pow(abs(0.85714287f), 5f);
                        let _e4224 = select(_e4220, -(_e4220), (0.85714287f < 0f));
                        let _e4226 = (1f - _e4214);
                        let _e4228 = (_e4214 + (_e4226 * _e4224));
                        let _e4230 = (1f - _e4215);
                        let _e4232 = (_e4215 + (_e4230 * _e4224));
                        let _e4234 = (1f - _e4216);
                        let _e4236 = (_e4216 + (_e4234 * _e4224));
                        let _e4250 = ((_e3906 * pow(abs(_e3934), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                        let _e4253 = pow(abs(_e3934), 5f);
                        let _e4257 = select(_e4253, -(_e4253), (_e3934 < 0f));
                        let _e4280 = (_e4039 * sqrt(_e1129));
                        let _e4283 = (_e1124 * (_e4039 * sqrt(_e1129)));
                        let _e4286 = dot(vec3<f32>(_e3876, _e3877, _e3878), vec3<f32>(_e768, _e769, _e770));
                        let _e4289 = dot(vec3<f32>(_e3876, _e3877, _e3878), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                        let _e4291 = (_e4280 * _e4280);
                        let _e4294 = (_e4283 * _e4283);
                        let _e4297 = (_e4058 + (((_e4286 * _e4286) / _e4291) + ((_e4289 * _e4289) / _e4294)));
                        let _e4304 = (1f / (_e4297 * (((_e4280 * 3.1415927f) * _e4283) * _e4297)));
                        let _e4307 = dot(vec3<f32>(_e404, _e405, _e406), vec3<f32>(_e768, _e769, _e770));
                        let _e4310 = dot(vec3<f32>(_e404, _e405, _e406), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                        let _e4313 = dot(vec3<f32>(_e3654, _e3655, _e3656), vec3<f32>(_e768, _e769, _e770));
                        let _e4316 = dot(vec3<f32>(_e3654, _e3655, _e3656), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                        let _e4341 = (0.5f / max(((_e413 * sqrt(max((_e4084 + ((_e4291 * (_e4313 * _e4313)) + (_e4294 * (_e4316 * _e4316)))), 0.000001f))) + (_e3885 * sqrt(max((_e899 + ((_e4291 * (_e4307 * _e4307)) + (_e4294 * (_e4310 * _e4310)))), 0.000001f)))), 0.000001f));
                        let _e4357 = (_e1066 * (_e956 * ((((max(((_e4214 + (_e4226 * _e4257)) - ((_e4228 - (_e4228 * _e1120)) * _e4250)), 0f) * _e971) * _e4304) * _e4341) * _e970)));
                        let _e4358 = (_e1068 * (_e961 * ((((max(((_e4215 + (_e4230 * _e4257)) - ((_e4232 - (_e4232 * _e1121)) * _e4250)), 0f) * _e971) * _e4304) * _e4341) * _e970)));
                        let _e4359 = (_e1070 * (_e966 * ((((max(((_e4216 + (_e4234 * _e4257)) - ((_e4236 - (_e4236 * _e1122)) * _e4250)), 0f) * _e971) * _e4304) * _e4341) * _e970)));
                        spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1261 + (_e2607 * (_e3885 * _e4357)));
                        spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1259 + (_e2608 * (_e3885 * _e4358)));
                        spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1257 + (_e2609 * (_e3885 * _e4359)));
                        diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1255 + (_e2607 * (_e3885 * (_e4205 - _e4357))));
                        diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1253 + (_e2608 * (_e3885 * (_e4206 - _e4358))));
                        diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1251 + (_e2609 * (_e3885 * (_e4207 - _e4359))));
                    }
                    let _e4388 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4390 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4392 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                    let _e4394 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                    let _e4396 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                    let _e4398 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                    if _e991 {
                        let _e4401 = pow(abs(_e3934), 5f);
                        let _e4409 = (_e1148 * sqrt(_e1155));
                        let _e4412 = (_e1150 * (_e1148 * sqrt(_e1155)));
                        let _e4415 = dot(vec3<f32>(_e3876, _e3877, _e3878), vec3<f32>(_e768, _e769, _e770));
                        let _e4418 = dot(vec3<f32>(_e3876, _e3877, _e3878), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                        let _e4420 = (_e4409 * _e4409);
                        let _e4423 = (_e4412 * _e4412);
                        let _e4426 = (_e4058 + (((_e4415 * _e4415) / _e4420) + ((_e4418 * _e4418) / _e4423)));
                        let _e4436 = dot(vec3<f32>(_e404, _e405, _e406), vec3<f32>(_e768, _e769, _e770));
                        let _e4439 = dot(vec3<f32>(_e404, _e405, _e406), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                        let _e4442 = dot(vec3<f32>(_e3654, _e3655, _e3656), vec3<f32>(_e768, _e769, _e770));
                        let _e4445 = dot(vec3<f32>(_e3654, _e3655, _e3656), vec3<f32>(cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).x, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).y, cross(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e768, _e769, _e770)).z));
                        let _e4472 = ((_e1145 + ((1f - _e1145) * select(_e4401, -(_e4401), (_e3934 < 0f)))) * ((1f / (_e4426 * (((_e4409 * 3.1415927f) * _e4412) * _e4426))) * (0.5f / max(((_e413 * sqrt(max((_e4084 + ((_e4420 * (_e4442 * _e4442)) + (_e4423 * (_e4445 * _e4445)))), 0.000001f))) + (_e3885 * sqrt(max((_e899 + ((_e4420 * (_e4436 * _e4436)) + (_e4423 * (_e4439 * _e4439)))), 0.000001f)))), 0.000001f))));
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4472 * bitcast<f32>(_e670)) * _e967);
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4472 * bitcast<f32>(_e675)) * _e967);
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4472 * bitcast<f32>(_e680)) * _e967);
                    } else {
                        coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4489 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4491 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4493 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1159 <= 0f)) {
                        let _e4496 = (((_e1164 + -1f) * _e4058) + 1f);
                        let _e4517 = ((_e3906 * ((1f / ((_e1164 * (((1f / _e413) + (1f / _e3885)) + -2f)) + 1f)) * (_e1164 / ((_e4496 * _e4496) * 3.1415927f)))) / max(((_e413 * 4f) * _e3885), 0.000001f));
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4517 * bitcast<f32>(_e635)) * _e1159);
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4517 * bitcast<f32>(_e640)) * _e1159);
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4517 * bitcast<f32>(_e645)) * _e1159);
                    } else {
                        fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4534 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4536 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4538 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e1174 <= 0f)) {
                        let _e4540 = ((_e492 * _e492) * sqrt(_e1129));
                        if !((_e1175 <= 0f)) {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e545), 0.000001f))) / _e1175);
                            extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e550), 0.000001f))) / _e1175);
                            extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e555), 0.000001f))) / _e1175);
                        } else {
                            extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                        }
                        let _e4560 = extinction_u002e_sroa_u002e_0_u002e_0_;
                        let _e4562 = extinction_u002e_sroa_u002e_5_u002e_0_;
                        let _e4564 = extinction_u002e_sroa_u002e_8_u002e_0_;
                        let _e4567 = pow(abs(_e1197), 5f);
                        let _e4576 = (_e4540 * _e4540);
                        let _e4581 = ((_e4058 * (_e4576 + -1f)) + 1f);
                        let _e4587 = (1f - _e4576);
                        let _e4606 = ((1f - (_e1119 + ((1f - _e1119) * select(_e4567, -(_e4567), (_e1197 < 0f))))) * ((_e4576 / (_e4581 * (_e4581 * 3.1415927f))) * (0.5f / max(((_e413 * sqrt(max((_e4576 + (_e4084 * _e4587)), 0.000001f))) + (_e3885 * sqrt(max((_e4576 + (_e899 * _e4587)), 0.000001f)))), 0.000001f))));
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1175 * -(_e4560))) * _e4606) * bitcast<f32>(_e545)) * _e1174);
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1175 * -(_e4562))) * _e4606) * bitcast<f32>(_e550)) * _e1174);
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1175 * -(_e4564))) * _e4606) * bitcast<f32>(_e555)) * _e1174);
                    } else {
                        trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4635 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4637 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4639 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    if !((_e972 <= 0f)) {
                        let _e4644 = length(vec3<f32>((_e1133 - _e4132), (_e1134 - _e4133), (_e1135 - _e4134)));
                        let _e4646 = sqrt(3f);
                        let _e4669 = -(_e4644);
                        let _e4677 = (max(((clamp(((_e413 * _e3885) + (((_e903 + max((1f - _e4084), 0f)) - (_e4644 * _e4644)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e595)) + 1f), 0f) * 0.31830987f);
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1208 * bitcast<f32>(_e590)), 0.000001f)) * _e4646) * _e4669)) * _e4677) * _e986) * _e972);
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1208 * bitcast<f32>(_e615)), 0.000001f)) * _e4646) * _e4669)) * _e4677) * _e987) * _e972);
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1208 * bitcast<f32>(_e620)), 0.000001f)) * _e4646) * _e4669)) * _e4677) * _e988) * _e972);
                    } else {
                        ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4697 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                    let _e4699 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                    let _e4701 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                    lo_u002e_sroa_u002e_0_u002e_1_ = (_e1267 + (_e2607 * (_e3885 * (((_e4205 + _e4489) + (_e4534 + _e4635)) + _e4697))));
                    lo_u002e_sroa_u002e_6_u002e_1_ = (_e1265 + (_e2608 * (_e3885 * (((_e4206 + _e4491) + (_e4536 + _e4637)) + _e4699))));
                    lo_u002e_sroa_u002e_9_u002e_1_ = (_e1263 + (_e2609 * (_e3885 * (((_e4207 + _e4493) + (_e4538 + _e4639)) + _e4701))));
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4388;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4390;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4392;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4394;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4396;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4398;
                } else {
                    lo_u002e_sroa_u002e_0_u002e_1_ = _e1267;
                    lo_u002e_sroa_u002e_6_u002e_1_ = _e1265;
                    lo_u002e_sroa_u002e_9_u002e_1_ = _e1263;
                    spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1261;
                    spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1259;
                    spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1257;
                    diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1255;
                    diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1253;
                    diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1251;
                }
                let _e4742 = lo_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4742;
                let _e4745 = lo_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4745;
                let _e4748 = lo_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4748;
                let _e4751 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4751;
                let _e4754 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4754;
                let _e4757 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4757;
                let _e4760 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4760;
                let _e4763 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4763;
                let _e4766 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
                out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4766;
                let _e4769 = (_e1249 + 1u);
                if (_e4769 == _e1080) {
                    lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4742;
                    lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4745;
                    lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4748;
                    spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4751;
                    spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4754;
                    spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4757;
                    diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4760;
                    diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4763;
                    diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4766;
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3406;
                    break;
                } else {
                    shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3406;
                    k_u002e_sroa_u002e_0_u002e_0_ = _e4769;
                    diff_acc_u002e_sroa_u002e_9_ = _e4766;
                    diff_acc_u002e_sroa_u002e_6_ = _e4763;
                    diff_acc_u002e_sroa_u002e_0_ = _e4760;
                    spec_acc_u002e_sroa_u002e_9_ = _e4757;
                    spec_acc_u002e_sroa_u002e_6_ = _e4754;
                    spec_acc_u002e_sroa_u002e_0_ = _e4751;
                    lo_u002e_sroa_u002e_9_ = _e4748;
                    lo_u002e_sroa_u002e_6_ = _e4745;
                    lo_u002e_sroa_u002e_0_ = _e4742;
                    continue;
                }
            }
        }
        let _e4831 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4833 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4835 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4837 = spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4839 = spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4841 = spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4843 = diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4845 = diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
        let _e4847 = diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
        let _e4849 = shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4859 = uniform_struct_0_1_.f0_.x;
        let _e4863 = uniform_struct_0_1_.f0_.y;
        let _e4867 = uniform_struct_0_1_.f0_.z;
        let _e4871 = (_e24.x * (mix(_e980, (_e980 * _e971), _e969) * _e4859));
        let _e4872 = (_e24.x * (mix(_e981, (_e981 * _e971), _e969) * _e4863));
        let _e4873 = (_e24.x * (mix(_e982, (_e982 * _e971), _e969) * _e4867));
        let _e4874 = bitcast<f32>(_e705);
        if !((_e4874 <= 0f)) {
            let _e4881 = (_e4874 * bitcast<f32>(_e710));
            let _e4882 = (_e4874 * bitcast<f32>(_e715));
            let _e4883 = (_e4874 * bitcast<f32>(_e720));
            let _e4885 = (1f - _e413);
            let _e4888 = pow(abs(_e4885), 5f);
            let _e4898 = ((1f - _e967) + ((1f - select(_e4888, -(_e4888), (_e4885 < 0f))) * _e967));
            emission_u002e_sroa_u002e_0_u002e_1_ = (_e4881 + ((((_e4881 * bitcast<f32>(_e670)) * _e4898) - _e4881) * _e967));
            emission_u002e_sroa_u002e_8_u002e_1_ = (_e4882 + ((((_e4882 * bitcast<f32>(_e675)) * _e4898) - _e4882) * _e967));
            emission_u002e_sroa_u002e_11_u002e_1_ = (_e4883 + ((((_e4883 * bitcast<f32>(_e680)) * _e4898) - _e4883) * _e967));
        } else {
            emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
            emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
        }
        let _e4927 = emission_u002e_sroa_u002e_0_u002e_1_;
        let _e4929 = emission_u002e_sroa_u002e_8_u002e_1_;
        let _e4931 = emission_u002e_sroa_u002e_11_u002e_1_;
        let _e4932 = bitcast<f32>(_e500);
        let _e4937 = ((_e4932 + -1f) / (_e4932 + 1f));
        let _e4938 = (_e4937 * _e4937);
        let _e4946 = (dot(vec3<f32>(_e235, _e236, _e237), vec3<f32>(_e404, _e405, _e406)) * 2f);
        let _e4955 = uniform_struct_0_1_.f4_;
        let _e4960 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e235 * _e4946) - _e404), ((_e236 * _e4946) - _e405), ((_e237 * _e4946) - _e406)), (_e492 * _e4955));
        let _e4966 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e235, _e236, _e237));
        let _e4972 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e413, _e492));
        let _e4977 = uniform_struct_0_1_.f3_;
        let _e4979 = (1f - _e969);
        let _e4989 = (_e4960.x * ((mix(_e4938, _e983, _e969) * _e4972.x) + _e4972.y));
        let _e4990 = (_e4960.y * ((mix(_e4938, _e984, _e969) * _e4972.x) + _e4972.y));
        let _e4991 = (_e4960.z * ((mix(_e4938, _e985, _e969) * _e4972.x) + _e4972.y));
        let _e4995 = max((1f - _e4972.y), 0f);
        let _e5008 = (_e24.x * (_e4977 * (_e4989 + (((_e4979 * _e980) * _e4966.x) * _e4995))));
        let _e5009 = (_e24.x * (_e4977 * (_e4990 + (((_e4979 * _e981) * _e4966.y) * _e4995))));
        let _e5010 = (_e24.x * (_e4977 * (_e4991 + (((_e4979 * _e982) * _e4966.z) * _e4995))));
        let _e5011 = (_e4977 * _e4989);
        let _e5012 = (_e4977 * _e4990);
        let _e5013 = (_e4977 * _e4991);
        let _e5026 = !((bitcast<f32>(_e735) >= 0.5f));
        let _e5027 = select(_e4927, (((_e4831 + _e4871) + _e4927) + _e5008), _e5026);
        let _e5028 = select(_e4929, (((_e4833 + _e4872) + _e4929) + _e5009), _e5026);
        let _e5029 = select(_e4931, (((_e4835 + _e4873) + _e4931) + _e5010), _e5026);
        let _e5033 = ((_e5027 <= _e5027) && (0f <= 0f));
        if _e5033 {
            if (abs(_e5027) < 1e20f) {
                _2_u002e_sroa_u002e_0_u002e_0_ = _e5027;
            } else {
                _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5043 = _2_u002e_sroa_u002e_0_u002e_0_;
        let _e5047 = ((_e5028 <= _e5028) && (0f <= 0f));
        if _e5047 {
            if (abs(_e5028) < 1e20f) {
                _3_u002e_sroa_u002e_0_u002e_0_ = _e5028;
            } else {
                _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5057 = _3_u002e_sroa_u002e_0_u002e_0_;
        let _e5061 = ((_e5029 <= _e5029) && (0f <= 0f));
        if _e5061 {
            if (abs(_e5029) < 1e20f) {
                _4_u002e_sroa_u002e_0_u002e_0_ = _e5029;
            } else {
                _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e5071 = _4_u002e_sroa_u002e_0_u002e_0_;
        if _e5033 {
            if !((abs(_e5027) < 1e20f)) {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5092 = x_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5047 {
            if !((abs(_e5028) < 1e20f)) {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5104 = y_bad_u002e_sroa_u002e_0_u002e_0_;
        if _e5061 {
            if !((abs(_e5029) < 1e20f)) {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e5116 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5118 = select(_e5116, _e5104, (_e5104 > _e5116));
        let _e5120 = select(_e5118, _e5092, (_e5092 > _e5118));
        let _e5131 = select(0f, 1f, (dot(vec3<f32>(_e5043, _e5057, _e5071), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5165 = (select(0f, 1f, (_e51 == 4u)) * _e492);
        let _e5169 = (select(0f, 1f, (_e51 == 5u)) * _e969);
        let _e5173 = (select(0f, 1f, (_e51 == 6u)) * _e4849);
        let _e5185 = (f32(_e1079) * 0.125f);
        let _e5191 = (select(1f, _e5185, (_e5185 < 1f)) * 3f);
        let _e5195 = select(1f, _e5191, (_e5191 < 1f));
        let _e5197 = (_e5191 + -1f);
        let _e5201 = select(0f, _e5197, (_e5197 > 0f));
        let _e5205 = select(1f, _e5201, (_e5201 < 1f));
        let _e5207 = (_e5191 + -2f);
        let _e5211 = select(0f, _e5207, (_e5207 > 0f));
        let _e5215 = select(1f, _e5211, (_e5211 < 1f));
        let _e5240 = (((_e5173 + (_e5169 + (_e5165 + ((_e88 * ((_e4843 + _e4871) + (_e5008 - _e5011))) + ((_e83 * _e5011) + ((_e78 * _e4837) + (_e73 * _e5043))))))) + (_e108 * mix(mix(_e5043, 1f, _e5131), 1f, _e5120))) + (_e113 * mix(mix(mix(0f, 0f, _e5195), 1f, _e5205), 1f, _e5215)));
        let _e5241 = (((_e5173 + (_e5169 + (_e5165 + ((_e88 * ((_e4845 + _e4872) + (_e5009 - _e5012))) + ((_e83 * _e5012) + ((_e78 * _e4839) + (_e73 * _e5057))))))) + (_e108 * mix(mix(_e5057, 0f, _e5131), 0f, _e5120))) + (_e113 * mix(mix(mix(0f, 1f, _e5195), 1f, _e5205), 0f, _e5215)));
        let _e5242 = (((_e5173 + (_e5169 + (_e5165 + ((_e88 * ((_e4847 + _e4873) + (_e5010 - _e5013))) + ((_e83 * _e5013) + ((_e78 * _e4841) + (_e73 * _e5071))))))) + (_e108 * mix(mix(_e5071, 0f, _e5131), 1f, _e5120))) + (_e113 * mix(mix(mix(1f, 0f, _e5195), 0f, _e5205), 0f, _e5215)));
        let _e5250 = (((_e5240 * 0.2126f) + (_e5241 * 0.7152f)) + (_e5242 * 0.0722f));
        let _e5257 = (_e251 / (select(_e5250, 0f, (_e5250 < 0f)) + 1f));
        let _e5261 = (_e169 + (_e5240 * _e5257));
        out_u002e_3_ = _e5261;
        let _e5263 = (_e171 + (_e5241 * _e5257));
        out_u002e_6_ = _e5263;
        let _e5265 = (_e173 + (_e5242 * _e5257));
        out_u002e_9_ = _e5265;
        let _e5268 = (_e151 + (_e251 * _e736));
        out_u002e_243_ = _e5268;
        let _e5270 = (_e153 + _e5257);
        out_u002e_244_ = _e5270;
        let _e5276 = select(0f, 1f, (_e167 == 0u));
        let _e5277 = mix(_e175, _e5240, _e5276);
        out_u002e_0_ = _e5277;
        let _e5279 = mix(_e177, _e5241, _e5276);
        out_u002e_0_1 = _e5279;
        let _e5281 = mix(_e179, _e5242, _e5276);
        out_u002e_0_2 = _e5281;
        let _e5285 = (_e155 + (_e5276 * (_e736 - _e155)));
        out_u002e_0_3 = _e5285;
        let _e5288 = (_e167 + 1u);
        if (_e5288 == 4u) {
            break;
        } else {
            alpha_acc_u002e_sroa_u002e_0_ = _e5268;
            weight_u002e_sroa_u002e_0_ = _e5270;
            single_alpha_u002e_sroa_u002e_0_ = _e5285;
            covered_count_u002e_sroa_u002e_0_ = _e293;
            have_ref_u002e_sroa_u002e_0_ = select(_e159, _e251, (_e251 > _e159));
            disagree_acc_u002e_sroa_u002e_0_ = _e283;
            ref_depth_u002e_sroa_u002e_0_ = (_e163 + (_e258 * _e257));
            ref_id_u002e_sroa_u002e_0_ = select(_e165, _e198, _e254);
            s_u002e_sroa_u002e_0_ = _e5288;
            acc_u002e_sroa_u002e_0_ = _e5261;
            acc_u002e_sroa_u002e_4_ = _e5263;
            acc_u002e_sroa_u002e_7_ = _e5265;
            single_u002e_sroa_u002e_0_ = _e5277;
            single_u002e_sroa_u002e_4_ = _e5279;
            single_u002e_sroa_u002e_7_ = _e5281;
            ref_normal_u002e_sroa_u002e_0_ = mix(_e181, _e235, _e257);
            ref_normal_u002e_sroa_u002e_4_ = mix(_e183, _e236, _e257);
            ref_normal_u002e_sroa_u002e_6_ = mix(_e185, _e237, _e257);
            continue;
        }
    }
    let _e5310 = out_u002e_19_;
    let _e5312 = out_u002e_18_;
    let _e5314 = out_u002e_244_;
    let _e5316 = out_u002e_3_;
    let _e5318 = out_u002e_6_;
    let _e5320 = out_u002e_9_;
    let _e5322 = out_u002e_0_;
    let _e5324 = out_u002e_0_1;
    let _e5326 = out_u002e_0_2;
    let _e5328 = out_u002e_243_;
    let _e5330 = out_u002e_0_3;
    let _e5335 = select(0f, 1f, (_e5310 == 0f));
    let _e5348 = select(0f, 1f, select(false, (select(1f, _e5312, (_e5312 < 1f)) == 0f), (_e5310 == 4f)));
    let _e5352 = (1f - select(_e5335, _e5348, (_e5348 > _e5335)));
    let _e5356 = select(_e5314, 0.000001f, (_e5314 < 0.000001f));
    let _e5358 = (1f / _e5356);
    fragment_out = vec4<f32>(mix(_e5322, (_e5316 * _e5358), _e5352), mix(_e5324, (_e5318 * _e5358), _e5352), mix(_e5326, (_e5320 * _e5358), _e5352), (_e5330 + (((_e5328 / _e5356) - _e5330) * _e5352)));
    let _e5372 = fragment_out;
    return _e5372;
}
