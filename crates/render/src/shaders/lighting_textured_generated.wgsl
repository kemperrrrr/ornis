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
var tex_0_8_: texture_depth_2d;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(9)
var sampler_0_9_: sampler;
@group(0) @binding(7)
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(23)
var tex_0_23_: texture_2d<f32>;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;
@group(0) @binding(5)
var tex_0_5_: texture_2d<u32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(19)
var<uniform> uniform_struct_0_19_: UniformStruct5_;
@group(0) @binding(17)
var tex_0_17_: texture_2d<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_2d<f32>;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct4_;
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
fn fs_main_lighting_textured(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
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
    var coat_bsdf_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_bsdf_u002e_sroa_u002e_8_u002e_0_: f32;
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
    var sc_u002e_sroa_u002e_0_u002e_0_: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_1: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var shadow_vis_u002e_sroa_u002e_0_u002e_1_: f32;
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
    var x_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var y_bad_u002e_sroa_u002e_0_u002e_0_: f32;
    var z_bad_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e5 = textureDimensions(tex_0_8_);
    let _e11 = u32((uv.x * f32(bitcast<i32>(_e5.x))));
    let _e15 = u32((uv.y * f32(bitcast<i32>(_e5.y))));
    let _e20 = textureLoad(tex_0_8_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), 0i);
    let _e24 = uniform_struct_0_0_.f8_.w;
    let _e31 = select(_e20, 0.0001f, ((_e20 <= 0f) & (_e24 < 0.5f)));
    let _e32 = vec2<f32>(uv.x, uv.y);
    let _e36 = textureSampleLevel(tex_0_3_, sampler_0_9_, _e32, 0f);
    let _e46 = textureSampleLevel(tex_0_7_, sampler_0_9_, _e32, 0f);
    let _e52 = textureSampleLevel(tex_0_23_, sampler_0_9_, _e32, 0f);
    let _e60 = textureSampleLevel(tex_0_4_, sampler_0_9_, _e32, 0f);
    let _e67 = ((uv.x * 2f) + -1f);
    let _e71 = (1f - (uv.y * 2f));
    let _e75 = uniform_struct_0_0_.f4_.w;
    let _e79 = uniform_struct_0_0_.f5_.w;
    let _e83 = uniform_struct_0_0_.f6_.w;
    let _e87 = uniform_struct_0_0_.f7_.w;
    let _e93 = (_e87 + (((_e67 * _e75) + (_e71 * _e79)) + (_e31 * _e83)));
    let _e97 = uniform_struct_0_0_.f4_.x;
    let _e101 = uniform_struct_0_0_.f5_.x;
    let _e105 = uniform_struct_0_0_.f6_.x;
    let _e109 = uniform_struct_0_0_.f7_.x;
    let _e119 = uniform_struct_0_0_.f4_.y;
    let _e123 = uniform_struct_0_0_.f5_.y;
    let _e127 = uniform_struct_0_0_.f6_.y;
    let _e131 = uniform_struct_0_0_.f7_.y;
    let _e141 = uniform_struct_0_0_.f4_.z;
    let _e145 = uniform_struct_0_0_.f5_.z;
    let _e149 = uniform_struct_0_0_.f6_.z;
    let _e153 = uniform_struct_0_0_.f7_.z;
    let _e160 = ((_e109 + (((_e67 * _e97) + (_e71 * _e101)) + (_e31 * _e105))) / _e93);
    let _e161 = ((_e131 + (((_e67 * _e119) + (_e71 * _e123)) + (_e31 * _e127))) / _e93);
    let _e162 = ((_e153 + (((_e67 * _e141) + (_e71 * _e145)) + (_e31 * _e149))) / _e93);
    let _e168 = textureLoad(tex_0_5_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e15)), 0i);
    let _e176 = ((1f - abs(_e60.x)) - abs(_e60.y));
    let _e181 = select(0f, -(_e176), (_e176 < 0f));
    let _e185 = -(_e181);
    let _e191 = (_e60.x + select(_e185, _e181, !((_e60.x >= 0f))));
    let _e192 = (_e60.y + select(_e185, _e181, !((_e60.y >= 0f))));
    let _e196 = (1f / length(vec3<f32>(_e191, _e192, _e176)));
    let _e197 = (_e196 * _e191);
    let _e198 = (_e196 * _e192);
    let _e199 = (_e176 * _e196);
    let _e203 = uniform_struct_0_0_.f8_.x;
    let _e207 = uniform_struct_0_0_.f8_.y;
    let _e211 = uniform_struct_0_0_.f8_.z;
    let _e212 = (_e203 - _e160);
    let _e213 = (_e207 - _e161);
    let _e214 = (_e211 - _e162);
    let _e218 = (1f / length(vec3<f32>(_e212, _e213, _e214)));
    let _e219 = (_e212 * _e218);
    let _e220 = (_e213 * _e218);
    let _e221 = (_e214 * _e218);
    let _e224 = dot(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e219, _e220, _e221));
    let _e226 = (_e224 > 0.000001f);
    let _e228 = select(0.000001f, _e224, _e226);
    let _e230 = ((_e168.x & 4095u) * 80u);
    let _e233 = storage_0_2_[_e230];
    let _e238 = storage_0_2_[(_e230 | 1u)];
    let _e263 = storage_0_2_[(_e230 | 8u)];
    let _e265 = (_e230 | 9u);
    let _e268 = storage_0_2_[_e265];
    let _e269 = bitcast<f32>(_e268);
    let _e270 = dpdx(_e197);
    let _e271 = dpdx(_e198);
    let _e272 = dpdx(_e199);
    let _e273 = dpdy(_e197);
    let _e274 = dpdy(_e198);
    let _e275 = dpdy(_e199);
    let _e286 = (((dot(vec3<f32>(_e270, _e271, _e272), vec3<f32>(_e270, _e271, _e272)) + dot(vec3<f32>(_e273, _e274, _e275), vec3<f32>(_e273, _e274, _e275))) * 0.15f) * 2f);
    let _e291 = (_e269 * _e269);
    let _e293 = ((_e291 * _e291) + select(0.2f, _e286, (_e286 < 0.2f)));
    let _e297 = select(_e293, 0f, (_e293 < 0f));
    let _e301 = select(_e297, 1f, (_e297 > 1f));
    let _e315 = storage_0_2_[(_e230 | 10u)];
    let _e320 = storage_0_2_[(_e230 | 11u)];
    let _e325 = storage_0_2_[(_e230 | 12u)];
    let _e330 = storage_0_2_[(_e230 | 13u)];
    let _e335 = storage_0_2_[(_e230 | 14u)];
    let _e340 = storage_0_2_[(_e230 + 16u)];
    let _e345 = storage_0_2_[(_e230 + 17u)];
    let _e360 = storage_0_2_[(_e230 + 20u)];
    let _e365 = storage_0_2_[(_e230 + 21u)];
    let _e370 = storage_0_2_[(_e230 + 22u)];
    let _e395 = storage_0_2_[(_e230 + 28u)];
    let _e400 = storage_0_2_[(_e230 + 29u)];
    let _e405 = storage_0_2_[(_e230 + 30u)];
    let _e410 = storage_0_2_[(_e230 + 31u)];
    let _e415 = storage_0_2_[(_e230 + 32u)];
    let _e420 = storage_0_2_[(_e230 + 33u)];
    let _e425 = storage_0_2_[(_e230 + 34u)];
    let _e430 = storage_0_2_[(_e230 + 36u)];
    let _e435 = storage_0_2_[(_e230 + 37u)];
    let _e440 = storage_0_2_[(_e230 + 40u)];
    let _e445 = storage_0_2_[(_e230 + 41u)];
    let _e450 = storage_0_2_[(_e230 + 44u)];
    let _e455 = storage_0_2_[(_e230 + 45u)];
    let _e460 = storage_0_2_[(_e230 + 46u)];
    let _e465 = storage_0_2_[(_e230 + 48u)];
    let _e470 = storage_0_2_[(_e230 + 49u)];
    let _e475 = storage_0_2_[(_e230 + 50u)];
    let _e480 = storage_0_2_[(_e230 + 51u)];
    let _e485 = storage_0_2_[(_e230 + 52u)];
    let _e490 = storage_0_2_[(_e230 + 53u)];
    let _e495 = storage_0_2_[(_e230 + 54u)];
    let _e500 = storage_0_2_[(_e230 + 56u)];
    let _e505 = storage_0_2_[(_e230 + 60u)];
    let _e510 = storage_0_2_[(_e230 + 61u)];
    let _e515 = storage_0_2_[(_e230 + 62u)];
    let _e520 = storage_0_2_[(_e230 + 64u)];
    let _e525 = storage_0_2_[(_e230 + 68u)];
    let _e530 = storage_0_2_[(_e230 + 69u)];
    let _e535 = storage_0_2_[(_e230 + 70u)];
    let _e540 = storage_0_2_[(_e230 + 72u)];
    let _e550 = storage_0_2_[(_e230 + 74u)];
    let _e557 = dpdx(_e197);
    let _e558 = dpdx(_e198);
    let _e559 = dpdx(_e199);
    let _e560 = dpdy(_e197);
    let _e561 = dpdy(_e198);
    let _e562 = dpdy(_e199);
    let _e573 = (((dot(vec3<f32>(_e557, _e558, _e559), vec3<f32>(_e557, _e558, _e559)) + dot(vec3<f32>(_e560, _e561, _e562), vec3<f32>(_e560, _e561, _e562))) * 0.15f) * 2f);
    let _e578 = (_e46.x * _e46.x);
    let _e580 = ((_e578 * _e578) + select(0.2f, _e573, (_e573 < 0.2f)));
    let _e584 = select(_e580, 0f, (_e580 < 0f));
    let _e588 = select(_e584, 1f, (_e584 > 1f));
    let _e594 = sqrt(sqrt(select(0f, _e588, (_e588 > 0f))));
    let _e617 = (cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(0f, 1f, 0f)).x + 0f);
    let _e619 = (cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(0f, 1f, 0f)).y + 0f);
    let _e621 = (cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
    let _e625 = (1f / length(vec3<f32>(_e617, _e619, _e621)));
    let _e626 = (_e617 * _e625);
    let _e627 = (_e619 * _e625);
    let _e628 = (_e621 * _e625);
    let _e644 = uniform_struct_0_0_.f0_.x;
    let _e648 = uniform_struct_0_0_.f1_.x;
    let _e652 = uniform_struct_0_0_.f2_.x;
    let _e656 = uniform_struct_0_0_.f3_.x;
    let _e666 = uniform_struct_0_0_.f0_.y;
    let _e670 = uniform_struct_0_0_.f1_.y;
    let _e674 = uniform_struct_0_0_.f2_.y;
    let _e678 = uniform_struct_0_0_.f3_.y;
    let _e688 = uniform_struct_0_0_.f0_.w;
    let _e692 = uniform_struct_0_0_.f1_.w;
    let _e696 = uniform_struct_0_0_.f2_.w;
    let _e700 = uniform_struct_0_0_.f3_.w;
    let _e706 = (_e700 + (((_e160 * _e688) + (_e161 * _e692)) + (_e162 * _e696)));
    let _e710 = select(0.5f, _e706, (_e706 > 0.5f));
    let _e751 = ((((min(u32(floor((((((_e678 + (((_e160 * _e666) + (_e161 * _e670)) + (_e162 * _e674))) / _e710) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e656 + (((_e160 * _e644) + (_e161 * _e648)) + (_e162 * _e652))) / _e710) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e710 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e754 = uniform_struct_0_19_.f2_;
    let _e757 = textureSampleLevel(tex_0_17_, sampler_0_9_, _e32, 0f);
    let _e761 = textureSampleLevel(tex_0_6_, sampler_0_9_, _e32, 0f);
    let _e763 = (_e757.x * _e761.x);
    let _e765 = bitcast<f32>(_e515);
    let _e769 = (_e228 * _e228);
    let _e773 = max((1f - _e769), 0f);
    let _e775 = (sqrt(_e773) / _e765);
    let _e786 = ((_e765 + -1f) / (_e765 + 1f));
    let _e788 = (_e786 * _e786);
    let _e792 = (((bitcast<f32>(_e510) * 1000f) * (_e765 * 12.566371f)) * sqrt(max((1f - (_e775 * _e775)), 0f)));
    let _e803 = (_e788 * 2f);
    let _e809 = (1f - (_e788 * _e788));
    let _e821 = clamp(bitcast<f32>(_e505), 0f, 1f);
    let _e826 = ((_e821 * ((((_e803 * cos((_e792 / 650f))) / _e809) + 1f) + -1f)) + 1f);
    let _e831 = ((_e821 * ((((_e803 * cos((_e792 / 550f))) / _e809) + 1f) + -1f)) + 1f);
    let _e836 = ((_e821 * ((((_e803 * cos((_e792 / 450f))) / _e809) + 1f) + -1f)) + 1f);
    let _e837 = bitcast<f32>(_e465);
    let _e838 = bitcast<f32>(_e500);
    let _e839 = bitcast<f32>(_e233);
    let _e840 = bitcast<f32>(_e263);
    let _e841 = bitcast<f32>(_e395);
    let _e846 = ((_e838 + -1f) / (_e838 + 1f));
    let _e849 = (_e36.x * _e839);
    let _e850 = (_e36.y * _e839);
    let _e851 = (_e36.z * _e839);
    let _e852 = bitcast<f32>(_e415);
    let _e853 = bitcast<f32>(_e420);
    let _e854 = bitcast<f32>(_e425);
    let _e857 = !((_e837 <= 0f));
    if _e857 {
        let _e863 = (1f - ((1f - (_e846 * _e846)) / (_e838 * _e838)));
        let _e865 = (1f - _e863);
        let _e866 = (_e851 * _e840);
        let _e879 = (_e850 * _e840);
        let _e892 = (_e849 * _e840);
        let _e906 = (_e837 * bitcast<f32>(_e480));
        _15_u002e_sroa_u002e_0_u002e_0_ = ((_e906 * ((_e865 / max((1f - ((_e892 + (_e46.y * ((((_e36.x - _e852) * _e841) + _e852) - _e892))) * _e863)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_5_u002e_0_ = ((_e906 * ((_e865 / max((1f - ((_e879 + (_e46.y * ((((_e36.y - _e853) * _e841) + _e853) - _e879))) * _e863)), 0.000001f)) + -1f)) + 1f);
        _15_u002e_sroa_u002e_8_u002e_0_ = ((_e906 * ((_e865 / max((1f - ((_e866 + (_e46.y * ((((_e36.z - _e854) * _e841) + _e854) - _e866))) * _e863)), 0.000001f)) + -1f)) + 1f);
    } else {
        _15_u002e_sroa_u002e_0_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_5_u002e_0_ = 1f;
        _15_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e932 = _15_u002e_sroa_u002e_0_u002e_0_;
    let _e934 = _15_u002e_sroa_u002e_5_u002e_0_;
    let _e936 = _15_u002e_sroa_u002e_8_u002e_0_;
    let _e939 = uniform_struct_0_1_.f5_;
    let _e942 = uniform_struct_0_1_.f2_;
    let _e945 = storage_0_22_[_e751];
    let _e951 = storage_0_22_[(_e751 | 1u)];
    let _e952 = (_e951 * _e754);
    if (_e36.w < 0.001f) {
        discard;
    }
    let _e955 = (_e952 + _e942);
    if (_e955 == 0u) {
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
        let _e987 = bitcast<f32>(_e238);
        let _e988 = bitcast<f32>(_e315);
        let _e994 = ((_e988 + -1f) / (_e988 + 1f));
        let _e995 = (_e994 * _e994);
        let _e996 = bitcast<f32>(_e325);
        let _e997 = bitcast<f32>(_e330);
        let _e998 = bitcast<f32>(_e335);
        let _e1000 = (1f - bitcast<f32>(_e320));
        let _e1005 = (2f / ((_e1000 * _e1000) + 1f));
        let _e1009 = (_e219 - (_e197 * _e228));
        let _e1010 = (_e220 - (_e198 * _e228));
        let _e1011 = (_e221 - (_e199 * _e228));
        let _e1013 = (1f - _e46.y);
        let _e1022 = bitcast<f32>(_e470);
        let _e1023 = (_e846 * _e846);
        let _e1026 = (_e1022 * _e1022);
        let _e1028 = (1f - bitcast<f32>(_e475));
        let _e1033 = (2f / ((_e1028 * _e1028) + 1f));
        let _e1037 = bitcast<f32>(_e440);
        let _e1041 = bitcast<f32>(_e445);
        let _e1042 = (_e1041 * _e1041);
        let _e1052 = bitcast<f32>(_e340);
        let _e1053 = bitcast<f32>(_e345);
        let _e1075 = select(0.999999f, (1f - _e224), _e226);
        let _e1086 = bitcast<f32>(_e400);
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
            let _e1125 = shadow_vis_u002e_sroa_u002e_0_u002e_0_;
            let _e1127 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1129 = diff_acc_u002e_sroa_u002e_9_;
            let _e1131 = diff_acc_u002e_sroa_u002e_6_;
            let _e1133 = diff_acc_u002e_sroa_u002e_0_;
            let _e1135 = spec_acc_u002e_sroa_u002e_9_;
            let _e1137 = spec_acc_u002e_sroa_u002e_6_;
            let _e1139 = spec_acc_u002e_sroa_u002e_0_;
            let _e1141 = lo_u002e_sroa_u002e_9_;
            let _e1143 = lo_u002e_sroa_u002e_6_;
            let _e1145 = lo_u002e_sroa_u002e_0_;
            if (_e1127 < _e942) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1127;
            } else {
                let _e1151 = storage_0_21_[(((_e945 * _e754) - _e942) + _e1127)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1151;
            }
            let _e1154 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1156 = (_e1154 * 36u);
            let _e1159 = storage_0_20_[_e1156];
            let _e1160 = bitcast<f32>(_e1159);
            let _e1163 = storage_0_20_[_e1156];
            let _e1164 = bitcast<f32>(_e1163);
            let _e1166 = (_e1156 + 8u);
            let _e1169 = storage_0_20_[_e1166];
            let _e1171 = (_e1156 + 9u);
            let _e1174 = storage_0_20_[_e1171];
            let _e1176 = (_e1156 + 10u);
            let _e1179 = storage_0_20_[_e1176];
            if (_e1164 < 2.5f) {
                surface_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1169);
                surface_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e1174);
                surface_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1179);
            } else {
                let _e1192 = storage_0_20_[(_e1156 | 1u)];
                let _e1193 = bitcast<f32>(_e1192);
                let _e1198 = storage_0_20_[(_e1156 | 2u)];
                let _e1199 = bitcast<f32>(_e1198);
                let _e1204 = storage_0_20_[(_e1156 | 3u)];
                let _e1205 = bitcast<f32>(_e1204);
                if (_e1164 < 4f) {
                    let _e1212 = storage_0_20_[(_e1156 + 4u)];
                    let _e1217 = storage_0_20_[(_e1156 + 5u)];
                    let _e1222 = storage_0_20_[(_e1156 + 6u)];
                    let _e1223 = bitcast<f32>(_e1212);
                    let _e1224 = bitcast<f32>(_e1217);
                    let _e1225 = bitcast<f32>(_e1222);
                    let _e1229 = (1f / length(vec3<f32>(_e1223, _e1224, _e1225)));
                    let _e1230 = (_e1229 * _e1223);
                    let _e1231 = (_e1229 * _e1224);
                    let _e1232 = (_e1229 * _e1225);
                    let _e1237 = storage_0_20_[(_e1156 + 17u)];
                    let _e1238 = bitcast<f32>(_e1237);
                    let _e1243 = storage_0_20_[(_e1156 + 18u)];
                    let _e1244 = bitcast<f32>(_e1243);
                    let _e1245 = bitcast<f32>(_e1169);
                    let _e1246 = bitcast<f32>(_e1174);
                    let _e1247 = bitcast<f32>(_e1179);
                    let _e1248 = (_e160 - _e1245);
                    let _e1249 = (_e161 - _e1246);
                    let _e1250 = (_e162 - _e1247);
                    let _e1254 = (1f / length(vec3<f32>(_e1193, _e1199, _e1205)));
                    let _e1255 = (_e1254 * _e1193);
                    let _e1256 = (_e1254 * _e1199);
                    let _e1257 = (_e1254 * _e1205);
                    let _e1262 = clamp(dot(vec3<f32>(_e1248, _e1249, _e1250), vec3<f32>(_e1230, _e1231, _e1232)), -(_e1238), _e1238);
                    let _e1267 = clamp(dot(vec3<f32>(_e1248, _e1249, _e1250), vec3<f32>(_e1255, _e1256, _e1257)), -(_e1244), _e1244);
                    surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1230 * _e1262) + (_e1255 * _e1267)) + _e1245);
                    surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1231 * _e1262) + (_e1256 * _e1267)) + _e1246);
                    surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1232 * _e1262) + (_e1257 * _e1267)) + _e1247);
                } else {
                    let _e1287 = storage_0_20_[(_e1156 + 17u)];
                    let _e1291 = (1f / length(vec3<f32>(_e1193, _e1199, _e1205)));
                    let _e1292 = (_e1291 * _e1193);
                    let _e1293 = (_e1291 * _e1199);
                    let _e1294 = (_e1291 * _e1205);
                    let _e1295 = bitcast<f32>(_e1169);
                    let _e1296 = bitcast<f32>(_e1174);
                    let _e1297 = bitcast<f32>(_e1179);
                    let _e1298 = (_e160 - _e1295);
                    let _e1299 = (_e161 - _e1296);
                    let _e1300 = (_e162 - _e1297);
                    let _e1303 = dot(vec3<f32>(_e1298, _e1299, _e1300), vec3<f32>(_e1292, _e1293, _e1294));
                    let _e1307 = (_e1298 - (_e1303 * _e1292));
                    let _e1308 = (_e1299 - (_e1303 * _e1293));
                    let _e1309 = (_e1300 - (_e1303 * _e1294));
                    let _e1311 = length(vec3<f32>(_e1307, _e1308, _e1309));
                    if (_e1311 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1287) / _e1311), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    }
                    let _e1322 = pull_u002e_sroa_u002e_0_u002e_0_2;
                    surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1307 * _e1322) + _e1295);
                    surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1308 * _e1322) + _e1296);
                    surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1309 * _e1322) + _e1297);
                }
            }
            let _e1333 = surface_u002e_sroa_u002e_0_u002e_0_;
            let _e1335 = surface_u002e_sroa_u002e_6_u002e_0_;
            let _e1337 = surface_u002e_sroa_u002e_9_u002e_0_;
            let _e1342 = length(vec3<f32>((_e1333 - _e160), (_e1335 - _e161), (_e1337 - _e162)));
            let _e1344 = (_e1160 < 0.5f);
            let _e1347 = select(1f, 0f, _e1344);
            let _e1349 = (_e1156 + 16u);
            let _e1352 = storage_0_20_[_e1349];
            let _e1353 = bitcast<f32>(_e1352);
            let _e1365 = storage_0_20_[(_e1156 + 12u)];
            let _e1370 = storage_0_20_[(_e1156 + 13u)];
            let _e1375 = storage_0_20_[(_e1156 + 14u)];
            let _e1380 = storage_0_20_[(_e1156 + 15u)];
            let _e1381 = bitcast<f32>(_e1380);
            let _e1384 = storage_0_20_[_e1166];
            let _e1387 = storage_0_20_[_e1171];
            let _e1390 = storage_0_20_[_e1176];
            let _e1392 = (_e160 - bitcast<f32>(_e1384));
            let _e1394 = (_e161 - bitcast<f32>(_e1387));
            let _e1396 = (_e162 - bitcast<f32>(_e1390));
            let _e1400 = (1f / length(vec3<f32>(_e1392, _e1394, _e1396)));
            let _e1405 = (_e1156 + 4u);
            let _e1408 = storage_0_20_[_e1405];
            let _e1410 = (_e1156 + 5u);
            let _e1413 = storage_0_20_[_e1410];
            let _e1415 = (_e1156 + 6u);
            let _e1418 = storage_0_20_[_e1415];
            let _e1419 = bitcast<f32>(_e1408);
            let _e1420 = bitcast<f32>(_e1413);
            let _e1421 = bitcast<f32>(_e1418);
            let _e1425 = (1f / length(vec3<f32>(_e1419, _e1420, _e1421)));
            let _e1436 = select(1f, 0f, (_e1160 < 1.5f));
            let _e1442 = (_e1156 + 18u);
            let _e1445 = storage_0_20_[_e1442];
            let _e1448 = (_e1156 + 17u);
            let _e1451 = storage_0_20_[_e1448];
            let _e1455 = mix(1f, smoothstep(bitcast<f32>(_e1445), bitcast<f32>(_e1451), dot(vec3<f32>((_e1425 * _e1419), (_e1425 * _e1420), (_e1425 * _e1421)), vec3<f32>((_e1392 * _e1400), (_e1394 * _e1400), (_e1396 * _e1400)))), select(0f, _e1436, (_e1160 < 2.5f)));
            let _e1456 = (_e1342 * _e1342);
            let _e1471 = (mix(1f, (1f - smoothstep((_e1353 * 0.99f), _e1353, _e1342)), _e1347) * mix(1f, (1f / select(_e1456, 0.000001f, (_e1456 < 0.000001f))), _e1347));
            let _e1475 = (_e1455 * ((bitcast<f32>(_e1365) * _e1381) * _e1471));
            let _e1476 = (_e1455 * ((bitcast<f32>(_e1370) * _e1381) * _e1471));
            let _e1477 = (_e1455 * ((bitcast<f32>(_e1375) * _e1381) * _e1471));
            let _e1481 = select((1f - _e1436), 0f, _e1344);
            if (((1f - _e1347) * select(1f, 0f, (_e1353 < 0.5f))) > 0.5f) {
                let _e1496 = uniform_struct_0_1_.f6_.f1_.x;
                let _e1501 = uniform_struct_0_1_.f6_.f1_.y;
                let _e1506 = uniform_struct_0_1_.f6_.f1_.z;
                let _e1509 = dot(vec3<f32>((_e160 - _e203), (_e161 - _e207), (_e162 - _e211)), vec3<f32>(_e1496, _e1501, _e1506));
                let _e1514 = uniform_struct_0_1_.f6_.f2_.x;
                let _e1519 = uniform_struct_0_1_.f6_.f2_.y;
                let _e1524 = uniform_struct_0_1_.f6_.f2_.z;
                let _e1529 = uniform_struct_0_1_.f6_.f2_.w;
                let _e1533 = uniform_struct_0_1_.f6_.f3_;
                let _e1537 = select(1f, 0f, (_e1509 < _e1519));
                let _e1541 = select(1f, 0f, (_e1509 < _e1524));
                let _e1545 = select(1f, 0f, (_e1509 < _e1529));
                let _e1548 = u32(((_e1537 + _e1541) + _e1545));
                let _e1551 = mix(mix(mix(_e1519, _e1524, _e1537), _e1529, _e1541), _e1533, _e1545);
                let _e1561 = uniform_struct_0_1_.f6_.f0_[_e1548].f0_.x;
                let _e1568 = uniform_struct_0_1_.f6_.f0_[_e1548].f1_.x;
                let _e1575 = uniform_struct_0_1_.f6_.f0_[_e1548].f2_.x;
                let _e1582 = uniform_struct_0_1_.f6_.f0_[_e1548].f3_.x;
                let _e1595 = uniform_struct_0_1_.f6_.f0_[_e1548].f0_.y;
                let _e1602 = uniform_struct_0_1_.f6_.f0_[_e1548].f1_.y;
                let _e1609 = uniform_struct_0_1_.f6_.f0_[_e1548].f2_.y;
                let _e1616 = uniform_struct_0_1_.f6_.f0_[_e1548].f3_.y;
                let _e1629 = uniform_struct_0_1_.f6_.f0_[_e1548].f0_.z;
                let _e1636 = uniform_struct_0_1_.f6_.f0_[_e1548].f1_.z;
                let _e1643 = uniform_struct_0_1_.f6_.f0_[_e1548].f2_.z;
                let _e1650 = uniform_struct_0_1_.f6_.f0_[_e1548].f3_.z;
                let _e1663 = uniform_struct_0_1_.f6_.f0_[_e1548].f0_.w;
                let _e1670 = uniform_struct_0_1_.f6_.f0_[_e1548].f1_.w;
                let _e1677 = uniform_struct_0_1_.f6_.f0_[_e1548].f2_.w;
                let _e1684 = uniform_struct_0_1_.f6_.f0_[_e1548].f3_.w;
                let _e1690 = (_e1684 + (((_e160 * _e1663) + (_e161 * _e1670)) + (_e162 * _e1677)));
                let _e1707 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1582 + (((_e160 * _e1561) + (_e161 * _e1568)) + (_e162 * _e1575))) / _e1690) * 0.5f) + 0.5f), (0.5f - (((_e1616 + (((_e160 * _e1595) + (_e161 * _e1602)) + (_e162 * _e1609))) / _e1690) * 0.5f))), _e1548, (((_e1650 + (((_e160 * _e1629) + (_e161 * _e1636)) + (_e162 * _e1643))) / _e1690) + -0.001f));
                if (_e1548 < 3u) {
                    let _e1712 = ((_e1551 - mix(mix(mix(_e1514, _e1519, _e1537), _e1524, _e1541), _e1529, _e1545)) * 0.08f);
                    let _e1718 = ((_e1551 - _e1509) / select(_e1712, 0.000001f, (_e1712 < 0.000001f)));
                    let _e1722 = select(_e1718, 0f, (_e1718 < 0f));
                    let _e1728 = (_e1548 + 1u);
                    let _e1735 = uniform_struct_0_1_.f6_.f0_[_e1728].f0_.x;
                    let _e1742 = uniform_struct_0_1_.f6_.f0_[_e1728].f1_.x;
                    let _e1749 = uniform_struct_0_1_.f6_.f0_[_e1728].f2_.x;
                    let _e1756 = uniform_struct_0_1_.f6_.f0_[_e1728].f3_.x;
                    let _e1769 = uniform_struct_0_1_.f6_.f0_[_e1728].f0_.y;
                    let _e1776 = uniform_struct_0_1_.f6_.f0_[_e1728].f1_.y;
                    let _e1783 = uniform_struct_0_1_.f6_.f0_[_e1728].f2_.y;
                    let _e1790 = uniform_struct_0_1_.f6_.f0_[_e1728].f3_.y;
                    let _e1803 = uniform_struct_0_1_.f6_.f0_[_e1728].f0_.z;
                    let _e1810 = uniform_struct_0_1_.f6_.f0_[_e1728].f1_.z;
                    let _e1817 = uniform_struct_0_1_.f6_.f0_[_e1728].f2_.z;
                    let _e1824 = uniform_struct_0_1_.f6_.f0_[_e1728].f3_.z;
                    let _e1837 = uniform_struct_0_1_.f6_.f0_[_e1728].f0_.w;
                    let _e1844 = uniform_struct_0_1_.f6_.f0_[_e1728].f1_.w;
                    let _e1851 = uniform_struct_0_1_.f6_.f0_[_e1728].f2_.w;
                    let _e1858 = uniform_struct_0_1_.f6_.f0_[_e1728].f3_.w;
                    let _e1864 = (_e1858 + (((_e160 * _e1837) + (_e161 * _e1844)) + (_e162 * _e1851)));
                    let _e1881 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e1756 + (((_e160 * _e1735) + (_e161 * _e1742)) + (_e162 * _e1749))) / _e1864) * 0.5f) + 0.5f), (0.5f - (((_e1790 + (((_e160 * _e1769) + (_e161 * _e1776)) + (_e162 * _e1783))) / _e1864) * 0.5f))), _e1728, (((_e1824 + (((_e160 * _e1803) + (_e161 * _e1810)) + (_e162 * _e1817))) / _e1864) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1881, _e1707, select(_e1722, 1f, (_e1722 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1707;
                }
                let _e1886 = vis_u002e_sroa_u002e_0_u002e_0_;
                _33_u002e_sroa_u002e_0_u002e_0_ = (_e1475 * _e1886);
                _33_u002e_sroa_u002e_10_u002e_0_ = (_e1476 * _e1886);
                _33_u002e_sroa_u002e_18_u002e_0_ = (_e1477 * _e1886);
            } else {
                _33_u002e_sroa_u002e_0_u002e_0_ = _e1475;
                _33_u002e_sroa_u002e_10_u002e_0_ = _e1476;
                _33_u002e_sroa_u002e_18_u002e_0_ = _e1477;
            }
            let _e1897 = _33_u002e_sroa_u002e_0_u002e_0_;
            let _e1899 = _33_u002e_sroa_u002e_10_u002e_0_;
            let _e1901 = _33_u002e_sroa_u002e_18_u002e_0_;
            let _e1903 = (_e1156 + 19u);
            let _e1906 = storage_0_20_[_e1903];
            if !((bitcast<f32>(_e1906) >= 0f)) {
                _33_u002e_sroa_u002e_0_u002e_2_ = _e1897;
                _33_u002e_sroa_u002e_10_u002e_2_ = _e1899;
                _33_u002e_sroa_u002e_18_u002e_2_ = _e1901;
            } else {
                if !((_e1481 <= 0.5f)) {
                    _33_u002e_sroa_u002e_0_u002e_1_ = _e1897;
                    _33_u002e_sroa_u002e_10_u002e_1_ = _e1899;
                    _33_u002e_sroa_u002e_18_u002e_1_ = _e1901;
                } else {
                    let _e1924 = storage_0_20_[(_e1156 + 20u)];
                    let _e1930 = storage_0_20_[(_e1156 + 24u)];
                    let _e1936 = storage_0_20_[(_e1156 + 28u)];
                    let _e1942 = storage_0_20_[(_e1156 + 32u)];
                    let _e1954 = storage_0_20_[(_e1156 + 21u)];
                    let _e1960 = storage_0_20_[(_e1156 + 25u)];
                    let _e1966 = storage_0_20_[(_e1156 + 29u)];
                    let _e1972 = storage_0_20_[(_e1156 + 33u)];
                    let _e1984 = storage_0_20_[(_e1156 + 22u)];
                    let _e1990 = storage_0_20_[(_e1156 + 26u)];
                    let _e1996 = storage_0_20_[(_e1156 + 30u)];
                    let _e2002 = storage_0_20_[(_e1156 + 34u)];
                    let _e2014 = storage_0_20_[(_e1156 + 23u)];
                    let _e2020 = storage_0_20_[(_e1156 + 27u)];
                    let _e2026 = storage_0_20_[(_e1156 + 31u)];
                    let _e2032 = storage_0_20_[(_e1156 + 35u)];
                    let _e2039 = ((((_e160 * bitcast<f32>(_e2014)) + (_e161 * bitcast<f32>(_e2020))) + (_e162 * bitcast<f32>(_e2026))) + bitcast<f32>(_e2032));
                    let _e2044 = (((((((_e160 * bitcast<f32>(_e1924)) + (_e161 * bitcast<f32>(_e1930))) + (_e162 * bitcast<f32>(_e1936))) + bitcast<f32>(_e1942)) / _e2039) * 0.5f) + 0.5f);
                    let _e2049 = (0.5f - ((((((_e160 * bitcast<f32>(_e1954)) + (_e161 * bitcast<f32>(_e1960))) + (_e162 * bitcast<f32>(_e1966))) + bitcast<f32>(_e1972)) / _e2039) * 0.5f));
                    let _e2054 = storage_0_20_[(_e1156 | 3u)];
                    let _e2055 = bitcast<f32>(_e2054);
                    let _e2058 = storage_0_20_[_e1903];
                    if (_e2055 > 0f) {
                        let _e2067 = storage_0_20_[(_e1156 | 1u)];
                        let _e2073 = storage_0_20_[(_e1156 | 2u)];
                        let _e2077 = storage_0_20_[_e1903];
                        let _e2082 = (((bitcast<f32>(_e2077) - _e2055) * 0.25f) / _e2055);
                        let _e2084 = (1f - _e2082);
                        let _e2086 = select(_e2044, _e2082, (_e2044 < _e2082));
                        let _e2090 = select(_e2049, _e2082, (_e2049 < _e2082));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2090, _e2084, (_e2090 > _e2084)) * _e2055) + bitcast<f32>(_e2073));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e2086, _e2084, (_e2086 > _e2084)) * _e2055) + bitcast<f32>(_e2067));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e2058));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e2049;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e2044;
                    }
                    let _e2105 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e2107 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e2109 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e2116 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e2109, _e2107), _e2105, ((((((_e160 * bitcast<f32>(_e1984)) + (_e161 * bitcast<f32>(_e1990))) + (_e162 * bitcast<f32>(_e1996))) + bitcast<f32>(_e2002)) / _e2039) + -0.001f));
                    _33_u002e_sroa_u002e_0_u002e_1_ = (_e1897 * _e2116);
                    _33_u002e_sroa_u002e_10_u002e_1_ = (_e1899 * _e2116);
                    _33_u002e_sroa_u002e_18_u002e_1_ = (_e1901 * _e2116);
                }
                let _e2124 = _33_u002e_sroa_u002e_0_u002e_1_;
                let _e2126 = _33_u002e_sroa_u002e_10_u002e_1_;
                let _e2128 = _33_u002e_sroa_u002e_18_u002e_1_;
                if (_e1481 > 0.5f) {
                    let _e2133 = storage_0_20_[_e1166];
                    let _e2136 = storage_0_20_[_e1171];
                    let _e2139 = storage_0_20_[_e1176];
                    let _e2141 = (_e160 - bitcast<f32>(_e2133));
                    let _e2143 = (_e161 - bitcast<f32>(_e2136));
                    let _e2145 = (_e162 - bitcast<f32>(_e2139));
                    let _e2146 = abs(_e2141);
                    let _e2147 = abs(_e2143);
                    let _e2149 = select(_e2146, _e2147, (_e2147 > _e2146));
                    let _e2150 = abs(_e2145);
                    let _e2155 = storage_0_20_[_e1349];
                    let _e2161 = select(bitcast<f32>(_e2155), 1f, (bitcast<f32>(_e2155) < 1f));
                    let _e2163 = (_e2161 + -0.1f);
                    let _e2171 = (((_e2161 / _e2163) - ((_e2161 * 0.1f) / (select(_e2149, _e2150, (_e2150 > _e2149)) * _e2163))) + -0.001f);
                    let _e2176 = storage_0_20_[(_e1156 | 3u)];
                    let _e2177 = bitcast<f32>(_e2176);
                    if (_e2177 > 0f) {
                        let _e2180 = abs(_e2141);
                        let _e2181 = abs(_e2143);
                        let _e2182 = abs(_e2145);
                        let _e2184 = select(_e2181, _e2182, (_e2182 > _e2181));
                        let _e2186 = select(_e2180, _e2184, (_e2184 > _e2180));
                        let _e2187 = -(_e2145);
                        let _e2188 = -(_e2143);
                        if ((_e2180 >= _e2181) & (_e2180 >= _e2182)) {
                            if (_e2141 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2188;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2145;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2188;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2187;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e2181 >= _e2182)) {
                                if (_e2145 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2188;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e2141);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2188;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2141;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e2143 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2187;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2141;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2145;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e2141;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2226 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2228 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2230 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2235 = (((_e2228 / _e2186) * 0.5f) + 0.5f);
                        let _e2240 = (((_e2226 / _e2186) * 0.5f) + 0.5f);
                        let _e2245 = storage_0_20_[(_e1156 | 1u)];
                        let _e2251 = storage_0_20_[(_e1156 | 2u)];
                        let _e2255 = storage_0_20_[_e1903];
                        let _e2256 = bitcast<f32>(_e2255);
                        let _e2260 = (((_e2256 - _e2177) * 0.25f) / _e2177);
                        let _e2262 = (1f - _e2260);
                        let _e2264 = select(_e2235, _e2260, (_e2235 < _e2260));
                        let _e2268 = select(_e2240, _e2260, (_e2240 < _e2260));
                        let _e2281 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e2230 * _e2256) + bitcast<f32>(_e2245)) + (select(_e2264, _e2262, (_e2264 > _e2262)) * _e2177)), ((select(_e2268, _e2262, (_e2268 > _e2262)) * _e2177) + bitcast<f32>(_e2251))), 0u, _e2171);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2281;
                    } else {
                        let _e2285 = storage_0_20_[_e1903];
                        let _e2291 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2141, _e2143, _e2145), u32(bitcast<f32>(_e2285)), _e2171);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2291;
                    }
                    let _e2294 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    _33_u002e_sroa_u002e_0_u002e_2_ = (_e2124 * _e2294);
                    _33_u002e_sroa_u002e_10_u002e_2_ = (_e2126 * _e2294);
                    _33_u002e_sroa_u002e_18_u002e_2_ = (_e2128 * _e2294);
                } else {
                    _33_u002e_sroa_u002e_0_u002e_2_ = _e2124;
                    _33_u002e_sroa_u002e_10_u002e_2_ = _e2126;
                    _33_u002e_sroa_u002e_18_u002e_2_ = _e2128;
                }
            }
            let _e2305 = _33_u002e_sroa_u002e_0_u002e_2_;
            let _e2307 = _33_u002e_sroa_u002e_10_u002e_2_;
            let _e2309 = _33_u002e_sroa_u002e_18_u002e_2_;
            let _e2314 = storage_0_20_[(_e1156 + 7u)];
            let _e2315 = bitcast<f32>(_e2314);
            if (_e2315 < 0.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
            } else {
                let _e2322 = storage_0_20_[_e1156];
                let _e2323 = bitcast<f32>(_e2322);
                if ((_e2323 < 0.5f) | !((_e2323 < 2.5f))) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = 1f;
                } else {
                    let _e2334 = storage_0_20_[_e1405];
                    let _e2337 = storage_0_20_[_e1410];
                    let _e2340 = storage_0_20_[_e1415];
                    let _e2341 = bitcast<f32>(_e2334);
                    let _e2342 = bitcast<f32>(_e2337);
                    let _e2343 = bitcast<f32>(_e2340);
                    let _e2347 = (1f / length(vec3<f32>(_e2341, _e2342, _e2343)));
                    let _e2348 = (_e2347 * _e2341);
                    let _e2349 = (_e2347 * _e2342);
                    let _e2350 = (_e2347 * _e2343);
                    let _e2353 = storage_0_20_[_e1166];
                    let _e2356 = storage_0_20_[_e1171];
                    let _e2359 = storage_0_20_[_e1176];
                    let _e2361 = (_e160 - bitcast<f32>(_e2353));
                    let _e2363 = (_e161 - bitcast<f32>(_e2356));
                    let _e2365 = (_e162 - bitcast<f32>(_e2359));
                    let _e2367 = length(vec3<f32>(_e2361, _e2363, _e2365));
                    let _e2373 = (1f / select(_e2367, 0.000001f, (_e2367 < 0.000001f)));
                    let _e2374 = (_e2361 * _e2373);
                    let _e2375 = (_e2363 * _e2373);
                    let _e2376 = (_e2365 * _e2373);
                    let _e2382 = select(1f, 0f, (abs(_e2349) < 0.99f));
                    let _e2385 = mix(0f, 1f, _e2382);
                    let _e2388 = mix(1f, 0f, _e2382);
                    let _e2391 = mix(0f, 0f, _e2382);
                    let _e2407 = (1f / length(vec3<f32>(cross(vec3<f32>(_e2385, _e2388, _e2391), vec3<f32>(_e2348, _e2349, _e2350)).x, cross(vec3<f32>(_e2385, _e2388, _e2391), vec3<f32>(_e2348, _e2349, _e2350)).y, cross(vec3<f32>(_e2385, _e2388, _e2391), vec3<f32>(_e2348, _e2349, _e2350)).z)));
                    let _e2408 = (cross(vec3<f32>(_e2385, _e2388, _e2391), vec3<f32>(_e2348, _e2349, _e2350)).x * _e2407);
                    let _e2409 = (cross(vec3<f32>(_e2385, _e2388, _e2391), vec3<f32>(_e2348, _e2349, _e2350)).y * _e2407);
                    let _e2410 = (cross(vec3<f32>(_e2385, _e2388, _e2391), vec3<f32>(_e2348, _e2349, _e2350)).z * _e2407);
                    let _e2440 = (atan2(dot(vec3<f32>(_e2374, _e2375, _e2376), vec3<f32>(cross(vec3<f32>(_e2348, _e2349, _e2350), vec3<f32>(_e2408, _e2409, _e2410)).x, cross(vec3<f32>(_e2348, _e2349, _e2350), vec3<f32>(_e2408, _e2409, _e2410)).y, cross(vec3<f32>(_e2348, _e2349, _e2350), vec3<f32>(_e2408, _e2409, _e2410)).z)), dot(vec3<f32>(_e2374, _e2375, _e2376), vec3<f32>(_e2408, _e2409, _e2410))) * 57.295776f);
                    let _e2446 = u32(_e2315);
                    let _e2480 = textureLoad(tex_0_24_, vec2<i32>(bitcast<i32>((u32(clamp(floor(((select(_e2440, (_e2440 + 360f), (_e2440 < 0f)) / 360f) * 128f)), 0f, 127f)) + ((_e2446 << 7u) & 896u))), bitcast<i32>((u32(clamp(floor((((acos(clamp(dot(vec3<f32>(_e2348, _e2349, _e2350), vec3<f32>(_e2374, _e2375, _e2376)), -1f, 1f)) * 57.295776f) / 180f) * 128f)), 0f, 127f)) + ((_e2446 << 4u) & 4294967168u)))), 0i);
                    _0_u002e_sroa_u002e_0_u002e_0_4 = _e2480.x;
                }
            }
            let _e2484 = _0_u002e_sroa_u002e_0_u002e_0_4;
            let _e2485 = (_e2305 * _e2484);
            let _e2486 = (_e2307 * _e2484);
            let _e2487 = (_e2309 * _e2484);
            if (_e939 == 6u) {
                let _e2490 = storage_0_20_[_e1156];
                let _e2491 = bitcast<f32>(_e2490);
                let _e2494 = storage_0_20_[_e1349];
                let _e2498 = storage_0_20_[_e1903];
                let _e2503 = select(1f, 0f, (_e2491 < 0.5f));
                if (((1f - _e2503) * select(1f, 0f, (bitcast<f32>(_e2494) < 0.5f))) > 0.5f) {
                    let _e2520 = uniform_struct_0_1_.f6_.f1_.x;
                    let _e2525 = uniform_struct_0_1_.f6_.f1_.y;
                    let _e2530 = uniform_struct_0_1_.f6_.f1_.z;
                    let _e2533 = dot(vec3<f32>((_e160 - _e203), (_e161 - _e207), (_e162 - _e211)), vec3<f32>(_e2520, _e2525, _e2530));
                    let _e2538 = uniform_struct_0_1_.f6_.f2_.x;
                    let _e2543 = uniform_struct_0_1_.f6_.f2_.y;
                    let _e2548 = uniform_struct_0_1_.f6_.f2_.z;
                    let _e2553 = uniform_struct_0_1_.f6_.f2_.w;
                    let _e2557 = uniform_struct_0_1_.f6_.f3_;
                    let _e2561 = select(1f, 0f, (_e2533 < _e2543));
                    let _e2565 = select(1f, 0f, (_e2533 < _e2548));
                    let _e2569 = select(1f, 0f, (_e2533 < _e2553));
                    let _e2572 = u32(((_e2561 + _e2565) + _e2569));
                    let _e2575 = mix(mix(mix(_e2543, _e2548, _e2561), _e2553, _e2565), _e2557, _e2569);
                    let _e2585 = uniform_struct_0_1_.f6_.f0_[_e2572].f0_.x;
                    let _e2592 = uniform_struct_0_1_.f6_.f0_[_e2572].f1_.x;
                    let _e2599 = uniform_struct_0_1_.f6_.f0_[_e2572].f2_.x;
                    let _e2606 = uniform_struct_0_1_.f6_.f0_[_e2572].f3_.x;
                    let _e2619 = uniform_struct_0_1_.f6_.f0_[_e2572].f0_.y;
                    let _e2626 = uniform_struct_0_1_.f6_.f0_[_e2572].f1_.y;
                    let _e2633 = uniform_struct_0_1_.f6_.f0_[_e2572].f2_.y;
                    let _e2640 = uniform_struct_0_1_.f6_.f0_[_e2572].f3_.y;
                    let _e2653 = uniform_struct_0_1_.f6_.f0_[_e2572].f0_.z;
                    let _e2660 = uniform_struct_0_1_.f6_.f0_[_e2572].f1_.z;
                    let _e2667 = uniform_struct_0_1_.f6_.f0_[_e2572].f2_.z;
                    let _e2674 = uniform_struct_0_1_.f6_.f0_[_e2572].f3_.z;
                    let _e2687 = uniform_struct_0_1_.f6_.f0_[_e2572].f0_.w;
                    let _e2694 = uniform_struct_0_1_.f6_.f0_[_e2572].f1_.w;
                    let _e2701 = uniform_struct_0_1_.f6_.f0_[_e2572].f2_.w;
                    let _e2708 = uniform_struct_0_1_.f6_.f0_[_e2572].f3_.w;
                    let _e2714 = (_e2708 + (((_e160 * _e2687) + (_e161 * _e2694)) + (_e162 * _e2701)));
                    let _e2731 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2606 + (((_e160 * _e2585) + (_e161 * _e2592)) + (_e162 * _e2599))) / _e2714) * 0.5f) + 0.5f), (0.5f - (((_e2640 + (((_e160 * _e2619) + (_e161 * _e2626)) + (_e162 * _e2633))) / _e2714) * 0.5f))), _e2572, (((_e2674 + (((_e160 * _e2653) + (_e161 * _e2660)) + (_e162 * _e2667))) / _e2714) + -0.001f));
                    if (_e2572 < 3u) {
                        let _e2736 = ((_e2575 - mix(mix(mix(_e2538, _e2543, _e2561), _e2548, _e2565), _e2553, _e2569)) * 0.08f);
                        let _e2742 = ((_e2575 - _e2533) / select(_e2736, 0.000001f, (_e2736 < 0.000001f)));
                        let _e2746 = select(_e2742, 0f, (_e2742 < 0f));
                        let _e2752 = (_e2572 + 1u);
                        let _e2759 = uniform_struct_0_1_.f6_.f0_[_e2752].f0_.x;
                        let _e2766 = uniform_struct_0_1_.f6_.f0_[_e2752].f1_.x;
                        let _e2773 = uniform_struct_0_1_.f6_.f0_[_e2752].f2_.x;
                        let _e2780 = uniform_struct_0_1_.f6_.f0_[_e2752].f3_.x;
                        let _e2793 = uniform_struct_0_1_.f6_.f0_[_e2752].f0_.y;
                        let _e2800 = uniform_struct_0_1_.f6_.f0_[_e2752].f1_.y;
                        let _e2807 = uniform_struct_0_1_.f6_.f0_[_e2752].f2_.y;
                        let _e2814 = uniform_struct_0_1_.f6_.f0_[_e2752].f3_.y;
                        let _e2827 = uniform_struct_0_1_.f6_.f0_[_e2752].f0_.z;
                        let _e2834 = uniform_struct_0_1_.f6_.f0_[_e2752].f1_.z;
                        let _e2841 = uniform_struct_0_1_.f6_.f0_[_e2752].f2_.z;
                        let _e2848 = uniform_struct_0_1_.f6_.f0_[_e2752].f3_.z;
                        let _e2861 = uniform_struct_0_1_.f6_.f0_[_e2752].f0_.w;
                        let _e2868 = uniform_struct_0_1_.f6_.f0_[_e2752].f1_.w;
                        let _e2875 = uniform_struct_0_1_.f6_.f0_[_e2752].f2_.w;
                        let _e2882 = uniform_struct_0_1_.f6_.f0_[_e2752].f3_.w;
                        let _e2888 = (_e2882 + (((_e160 * _e2861) + (_e161 * _e2868)) + (_e162 * _e2875)));
                        let _e2905 = textureSampleCompareLevel(tex_0_18_, sampler_0_11_, vec2<f32>(((((_e2780 + (((_e160 * _e2759) + (_e161 * _e2766)) + (_e162 * _e2773))) / _e2888) * 0.5f) + 0.5f), (0.5f - (((_e2814 + (((_e160 * _e2793) + (_e161 * _e2800)) + (_e162 * _e2807))) / _e2888) * 0.5f))), _e2752, (((_e2848 + (((_e160 * _e2827) + (_e161 * _e2834)) + (_e162 * _e2841))) / _e2888) + -0.001f));
                        _0_u002e_sroa_u002e_0_u002e_0_5 = mix(_e2905, _e2731, select(_e2746, 1f, (_e2746 > 1f)));
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = _e2731;
                    }
                } else {
                    if (bitcast<f32>(_e2498) < 0f) {
                        _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
                    } else {
                        if ((_e2491 < 1.5f) & (_e2503 > 0.5f)) {
                            let _e2919 = storage_0_20_[_e1166];
                            let _e2922 = storage_0_20_[_e1171];
                            let _e2925 = storage_0_20_[_e1176];
                            let _e2927 = (_e160 - bitcast<f32>(_e2919));
                            let _e2929 = (_e161 - bitcast<f32>(_e2922));
                            let _e2931 = (_e162 - bitcast<f32>(_e2925));
                            let _e2932 = abs(_e2927);
                            let _e2933 = abs(_e2929);
                            let _e2935 = select(_e2932, _e2933, (_e2933 > _e2932));
                            let _e2936 = abs(_e2931);
                            let _e2941 = storage_0_20_[_e1349];
                            let _e2947 = select(bitcast<f32>(_e2941), 1f, (bitcast<f32>(_e2941) < 1f));
                            let _e2949 = (_e2947 + -0.1f);
                            let _e2957 = (((_e2947 / _e2949) - ((_e2947 * 0.1f) / (select(_e2935, _e2936, (_e2936 > _e2935)) * _e2949))) + -0.001f);
                            let _e2962 = storage_0_20_[(_e1156 | 3u)];
                            let _e2963 = bitcast<f32>(_e2962);
                            if (_e2963 > 0f) {
                                let _e2966 = abs(_e2927);
                                let _e2967 = abs(_e2929);
                                let _e2968 = abs(_e2931);
                                let _e2970 = select(_e2967, _e2968, (_e2968 > _e2967));
                                let _e2972 = select(_e2966, _e2970, (_e2970 > _e2966));
                                let _e2973 = -(_e2931);
                                let _e2974 = -(_e2929);
                                if ((_e2966 >= _e2967) & (_e2966 >= _e2968)) {
                                    if (_e2927 < 0f) {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2974;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2931;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                    } else {
                                        tc_u002e_sroa_u002e_0_u002e_0_1 = _e2974;
                                        sc_u002e_sroa_u002e_0_u002e_0_1 = _e2973;
                                        face_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                } else {
                                    if !((_e2967 >= _e2968)) {
                                        if (_e2931 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2974;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = -(_e2927);
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 5f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2974;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2927;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 4f;
                                        }
                                    } else {
                                        if (_e2929 < 0f) {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2973;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2927;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 3f;
                                        } else {
                                            tc_u002e_sroa_u002e_0_u002e_0_1 = _e2931;
                                            sc_u002e_sroa_u002e_0_u002e_0_1 = _e2927;
                                            face_u002e_sroa_u002e_0_u002e_0_1 = 2f;
                                        }
                                    }
                                }
                                let _e3012 = tc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3014 = sc_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3016 = face_u002e_sroa_u002e_0_u002e_0_1;
                                let _e3021 = (((_e3014 / _e2972) * 0.5f) + 0.5f);
                                let _e3026 = (((_e3012 / _e2972) * 0.5f) + 0.5f);
                                let _e3031 = storage_0_20_[(_e1156 | 1u)];
                                let _e3037 = storage_0_20_[(_e1156 | 2u)];
                                let _e3041 = storage_0_20_[_e1903];
                                let _e3042 = bitcast<f32>(_e3041);
                                let _e3046 = (((_e3042 - _e2963) * 0.25f) / _e2963);
                                let _e3048 = (1f - _e3046);
                                let _e3050 = select(_e3021, _e3046, (_e3021 < _e3046));
                                let _e3054 = select(_e3026, _e3046, (_e3026 < _e3046));
                                let _e3067 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>((((_e3016 * _e3042) + bitcast<f32>(_e3031)) + (select(_e3050, _e3048, (_e3050 > _e3048)) * _e2963)), ((select(_e3054, _e3048, (_e3054 > _e3048)) * _e2963) + bitcast<f32>(_e3037))), 0u, _e2957);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3067;
                            } else {
                                let _e3071 = storage_0_20_[_e1903];
                                let _e3077 = textureSampleCompareLevel(tex_0_12_, sampler_0_11_, vec3<f32>(_e2927, _e2929, _e2931), u32(bitcast<f32>(_e3071)), _e2957);
                                _0_u002e_sroa_u002e_0_u002e_0_5 = _e3077;
                            }
                        } else {
                            let _e3083 = storage_0_20_[(_e1156 + 20u)];
                            let _e3089 = storage_0_20_[(_e1156 + 24u)];
                            let _e3095 = storage_0_20_[(_e1156 + 28u)];
                            let _e3101 = storage_0_20_[(_e1156 + 32u)];
                            let _e3113 = storage_0_20_[(_e1156 + 21u)];
                            let _e3119 = storage_0_20_[(_e1156 + 25u)];
                            let _e3125 = storage_0_20_[(_e1156 + 29u)];
                            let _e3131 = storage_0_20_[(_e1156 + 33u)];
                            let _e3143 = storage_0_20_[(_e1156 + 22u)];
                            let _e3149 = storage_0_20_[(_e1156 + 26u)];
                            let _e3155 = storage_0_20_[(_e1156 + 30u)];
                            let _e3161 = storage_0_20_[(_e1156 + 34u)];
                            let _e3173 = storage_0_20_[(_e1156 + 23u)];
                            let _e3179 = storage_0_20_[(_e1156 + 27u)];
                            let _e3185 = storage_0_20_[(_e1156 + 31u)];
                            let _e3191 = storage_0_20_[(_e1156 + 35u)];
                            let _e3198 = ((((_e160 * bitcast<f32>(_e3173)) + (_e161 * bitcast<f32>(_e3179))) + (_e162 * bitcast<f32>(_e3185))) + bitcast<f32>(_e3191));
                            let _e3203 = (((((((_e160 * bitcast<f32>(_e3083)) + (_e161 * bitcast<f32>(_e3089))) + (_e162 * bitcast<f32>(_e3095))) + bitcast<f32>(_e3101)) / _e3198) * 0.5f) + 0.5f);
                            let _e3208 = (0.5f - ((((((_e160 * bitcast<f32>(_e3113)) + (_e161 * bitcast<f32>(_e3119))) + (_e162 * bitcast<f32>(_e3125))) + bitcast<f32>(_e3131)) / _e3198) * 0.5f));
                            let _e3213 = storage_0_20_[(_e1156 | 3u)];
                            let _e3214 = bitcast<f32>(_e3213);
                            let _e3217 = storage_0_20_[_e1903];
                            if (_e3214 > 0f) {
                                let _e3226 = storage_0_20_[(_e1156 | 1u)];
                                let _e3232 = storage_0_20_[(_e1156 | 2u)];
                                let _e3236 = storage_0_20_[_e1903];
                                let _e3241 = (((bitcast<f32>(_e3236) - _e3214) * 0.25f) / _e3214);
                                let _e3243 = (1f - _e3241);
                                let _e3245 = select(_e3203, _e3241, (_e3203 < _e3241));
                                let _e3249 = select(_e3208, _e3241, (_e3208 < _e3241));
                                layer_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                v_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3249, _e3243, (_e3249 > _e3243)) * _e3214) + bitcast<f32>(_e3232));
                                u_u002e_sroa_u002e_0_u002e_0_1 = ((select(_e3245, _e3243, (_e3245 > _e3243)) * _e3214) + bitcast<f32>(_e3226));
                            } else {
                                layer_u002e_sroa_u002e_0_u002e_0_1 = u32(bitcast<f32>(_e3217));
                                v_u002e_sroa_u002e_0_u002e_0_1 = _e3208;
                                u_u002e_sroa_u002e_0_u002e_0_1 = _e3203;
                            }
                            let _e3264 = layer_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3266 = v_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3268 = u_u002e_sroa_u002e_0_u002e_0_1;
                            let _e3275 = textureSampleCompareLevel(tex_0_10_, sampler_0_11_, vec2<f32>(_e3268, _e3266), _e3264, ((((((_e160 * bitcast<f32>(_e3143)) + (_e161 * bitcast<f32>(_e3149))) + (_e162 * bitcast<f32>(_e3155))) + bitcast<f32>(_e3161)) / _e3198) + -0.001f));
                            _0_u002e_sroa_u002e_0_u002e_0_5 = _e3275;
                        }
                    }
                }
                let _e3278 = _0_u002e_sroa_u002e_0_u002e_0_5;
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = select(_e3278, _e1125, (_e1125 < _e3278));
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e1125;
            }
            let _e3284 = shadow_vis_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_shadow_vis_u002e_sroa_u002e_0_u002e_1_ = _e3284;
            let _e3288 = storage_0_20_[_e1156];
            let _e3289 = bitcast<f32>(_e3288);
            let _e3292 = storage_0_20_[_e1156];
            let _e3293 = bitcast<f32>(_e3292);
            let _e3296 = storage_0_20_[_e1166];
            let _e3299 = storage_0_20_[_e1171];
            let _e3302 = storage_0_20_[_e1176];
            if (_e3293 < 2.5f) {
                _5_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3296);
                _5_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3299);
                _5_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3302);
            } else {
                let _e3315 = storage_0_20_[(_e1156 | 1u)];
                let _e3316 = bitcast<f32>(_e3315);
                let _e3321 = storage_0_20_[(_e1156 | 2u)];
                let _e3322 = bitcast<f32>(_e3321);
                let _e3327 = storage_0_20_[(_e1156 | 3u)];
                let _e3328 = bitcast<f32>(_e3327);
                if (_e3293 < 4f) {
                    let _e3333 = storage_0_20_[_e1405];
                    let _e3336 = storage_0_20_[_e1410];
                    let _e3339 = storage_0_20_[_e1415];
                    let _e3340 = bitcast<f32>(_e3333);
                    let _e3341 = bitcast<f32>(_e3336);
                    let _e3342 = bitcast<f32>(_e3339);
                    let _e3346 = (1f / length(vec3<f32>(_e3340, _e3341, _e3342)));
                    let _e3347 = (_e3346 * _e3340);
                    let _e3348 = (_e3346 * _e3341);
                    let _e3349 = (_e3346 * _e3342);
                    let _e3352 = storage_0_20_[_e1448];
                    let _e3353 = bitcast<f32>(_e3352);
                    let _e3356 = storage_0_20_[_e1442];
                    let _e3357 = bitcast<f32>(_e3356);
                    let _e3358 = bitcast<f32>(_e3296);
                    let _e3359 = bitcast<f32>(_e3299);
                    let _e3360 = bitcast<f32>(_e3302);
                    let _e3361 = (_e160 - _e3358);
                    let _e3362 = (_e161 - _e3359);
                    let _e3363 = (_e162 - _e3360);
                    let _e3367 = (1f / length(vec3<f32>(_e3316, _e3322, _e3328)));
                    let _e3368 = (_e3367 * _e3316);
                    let _e3369 = (_e3367 * _e3322);
                    let _e3370 = (_e3367 * _e3328);
                    let _e3375 = clamp(dot(vec3<f32>(_e3361, _e3362, _e3363), vec3<f32>(_e3347, _e3348, _e3349)), -(_e3353), _e3353);
                    let _e3380 = clamp(dot(vec3<f32>(_e3361, _e3362, _e3363), vec3<f32>(_e3368, _e3369, _e3370)), -(_e3357), _e3357);
                    _5_u002e_sroa_u002e_0_u002e_0_ = (((_e3347 * _e3375) + (_e3368 * _e3380)) + _e3358);
                    _5_u002e_sroa_u002e_6_u002e_0_ = (((_e3348 * _e3375) + (_e3369 * _e3380)) + _e3359);
                    _5_u002e_sroa_u002e_9_u002e_0_ = (((_e3349 * _e3375) + (_e3370 * _e3380)) + _e3360);
                } else {
                    let _e3398 = storage_0_20_[_e1448];
                    let _e3402 = (1f / length(vec3<f32>(_e3316, _e3322, _e3328)));
                    let _e3403 = (_e3402 * _e3316);
                    let _e3404 = (_e3402 * _e3322);
                    let _e3405 = (_e3402 * _e3328);
                    let _e3406 = bitcast<f32>(_e3296);
                    let _e3407 = bitcast<f32>(_e3299);
                    let _e3408 = bitcast<f32>(_e3302);
                    let _e3409 = (_e160 - _e3406);
                    let _e3410 = (_e161 - _e3407);
                    let _e3411 = (_e162 - _e3408);
                    let _e3414 = dot(vec3<f32>(_e3409, _e3410, _e3411), vec3<f32>(_e3403, _e3404, _e3405));
                    let _e3418 = (_e3409 - (_e3414 * _e3403));
                    let _e3419 = (_e3410 - (_e3414 * _e3404));
                    let _e3420 = (_e3411 - (_e3414 * _e3405));
                    let _e3422 = length(vec3<f32>(_e3418, _e3419, _e3420));
                    if (_e3422 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e3398) / _e3422), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e3433 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _5_u002e_sroa_u002e_0_u002e_0_ = ((_e3418 * _e3433) + _e3406);
                    _5_u002e_sroa_u002e_6_u002e_0_ = ((_e3419 * _e3433) + _e3407);
                    _5_u002e_sroa_u002e_9_u002e_0_ = ((_e3420 * _e3433) + _e3408);
                }
            }
            let _e3444 = _5_u002e_sroa_u002e_0_u002e_0_;
            let _e3446 = _5_u002e_sroa_u002e_6_u002e_0_;
            let _e3448 = _5_u002e_sroa_u002e_9_u002e_0_;
            let _e3449 = (_e3444 - _e160);
            let _e3450 = (_e3446 - _e161);
            let _e3451 = (_e3448 - _e162);
            let _e3453 = length(vec3<f32>(_e3449, _e3450, _e3451));
            let _e3459 = (1f / select(_e3453, 0.000001f, (_e3453 < 0.000001f)));
            let _e3467 = select(1f, 0f, (_e3289 < 0.5f));
            let _e3470 = storage_0_20_[_e1405];
            let _e3473 = storage_0_20_[_e1410];
            let _e3476 = storage_0_20_[_e1415];
            let _e3477 = bitcast<f32>(_e3470);
            let _e3478 = bitcast<f32>(_e3473);
            let _e3479 = bitcast<f32>(_e3476);
            let _e3483 = (1f / length(vec3<f32>(_e3477, _e3478, _e3479)));
            let _e3492 = storage_0_20_[_e1156];
            let _e3493 = bitcast<f32>(_e3492);
            if (_e3493 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e3502 = storage_0_20_[_e1448];
                let _e3503 = bitcast<f32>(_e3502);
                if (_e3493 < 4f) {
                    let _e3506 = storage_0_20_[_e1442];
                    let _e3507 = bitcast<f32>(_e3506);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e3503 * _e3503) + (_e3507 * _e3507)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e3503;
                }
            }
            let _e3515 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e3518 = (!((_e3289 < 2.5f)) & (_e3515 < 0.000001f));
            let _e3525 = mix(select((_e3483 * _e3477), 0f, _e3518), (_e3449 * _e3459), _e3467);
            let _e3526 = mix(select((_e3483 * _e3478), 0f, _e3518), (_e3450 * _e3459), _e3467);
            let _e3527 = mix(select((_e3483 * _e3479), 1f, _e3518), (_e3451 * _e3459), _e3467);
            let _e3531 = (1f / length(vec3<f32>(_e3525, _e3526, _e3527)));
            let _e3532 = (_e3525 * _e3531);
            let _e3533 = (_e3526 * _e3531);
            let _e3534 = (_e3527 * _e3531);
            let _e3537 = storage_0_20_[_e1156];
            let _e3538 = bitcast<f32>(_e3537);
            if (_e3538 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e3547 = storage_0_20_[_e1448];
                let _e3548 = bitcast<f32>(_e3547);
                if (_e3538 < 4f) {
                    let _e3551 = storage_0_20_[_e1442];
                    let _e3552 = bitcast<f32>(_e3551);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e3548 * _e3548) + (_e3552 * _e3552)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e3548;
                }
            }
            let _e3560 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e3560 <= 0f)) {
                let _e3566 = storage_0_20_[_e1156];
                let _e3567 = bitcast<f32>(_e3566);
                let _e3570 = storage_0_20_[_e1166];
                let _e3573 = storage_0_20_[_e1171];
                let _e3576 = storage_0_20_[_e1176];
                if (_e3567 < 2.5f) {
                    _6_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3570);
                    _6_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3573);
                    _6_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e3576);
                } else {
                    let _e3589 = storage_0_20_[(_e1156 | 1u)];
                    let _e3590 = bitcast<f32>(_e3589);
                    let _e3595 = storage_0_20_[(_e1156 | 2u)];
                    let _e3596 = bitcast<f32>(_e3595);
                    let _e3601 = storage_0_20_[(_e1156 | 3u)];
                    let _e3602 = bitcast<f32>(_e3601);
                    if (_e3567 < 4f) {
                        let _e3607 = storage_0_20_[_e1405];
                        let _e3610 = storage_0_20_[_e1410];
                        let _e3613 = storage_0_20_[_e1415];
                        let _e3614 = bitcast<f32>(_e3607);
                        let _e3615 = bitcast<f32>(_e3610);
                        let _e3616 = bitcast<f32>(_e3613);
                        let _e3620 = (1f / length(vec3<f32>(_e3614, _e3615, _e3616)));
                        let _e3621 = (_e3620 * _e3614);
                        let _e3622 = (_e3620 * _e3615);
                        let _e3623 = (_e3620 * _e3616);
                        let _e3626 = storage_0_20_[_e1448];
                        let _e3627 = bitcast<f32>(_e3626);
                        let _e3630 = storage_0_20_[_e1442];
                        let _e3631 = bitcast<f32>(_e3630);
                        let _e3632 = bitcast<f32>(_e3570);
                        let _e3633 = bitcast<f32>(_e3573);
                        let _e3634 = bitcast<f32>(_e3576);
                        let _e3635 = (_e160 - _e3632);
                        let _e3636 = (_e161 - _e3633);
                        let _e3637 = (_e162 - _e3634);
                        let _e3641 = (1f / length(vec3<f32>(_e3590, _e3596, _e3602)));
                        let _e3642 = (_e3641 * _e3590);
                        let _e3643 = (_e3641 * _e3596);
                        let _e3644 = (_e3641 * _e3602);
                        let _e3649 = clamp(dot(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3621, _e3622, _e3623)), -(_e3627), _e3627);
                        let _e3654 = clamp(dot(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3642, _e3643, _e3644)), -(_e3631), _e3631);
                        _6_u002e_sroa_u002e_0_u002e_0_ = (((_e3621 * _e3649) + (_e3642 * _e3654)) + _e3632);
                        _6_u002e_sroa_u002e_6_u002e_0_ = (((_e3622 * _e3649) + (_e3643 * _e3654)) + _e3633);
                        _6_u002e_sroa_u002e_9_u002e_0_ = (((_e3623 * _e3649) + (_e3644 * _e3654)) + _e3634);
                    } else {
                        let _e3672 = storage_0_20_[_e1448];
                        let _e3676 = (1f / length(vec3<f32>(_e3590, _e3596, _e3602)));
                        let _e3677 = (_e3676 * _e3590);
                        let _e3678 = (_e3676 * _e3596);
                        let _e3679 = (_e3676 * _e3602);
                        let _e3680 = bitcast<f32>(_e3570);
                        let _e3681 = bitcast<f32>(_e3573);
                        let _e3682 = bitcast<f32>(_e3576);
                        let _e3683 = (_e160 - _e3680);
                        let _e3684 = (_e161 - _e3681);
                        let _e3685 = (_e162 - _e3682);
                        let _e3688 = dot(vec3<f32>(_e3683, _e3684, _e3685), vec3<f32>(_e3677, _e3678, _e3679));
                        let _e3692 = (_e3683 - (_e3688 * _e3677));
                        let _e3693 = (_e3684 - (_e3688 * _e3678));
                        let _e3694 = (_e3685 - (_e3688 * _e3679));
                        let _e3696 = length(vec3<f32>(_e3692, _e3693, _e3694));
                        if (_e3696 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e3672) / _e3696), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e3707 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _6_u002e_sroa_u002e_0_u002e_0_ = ((_e3692 * _e3707) + _e3680);
                        _6_u002e_sroa_u002e_6_u002e_0_ = ((_e3693 * _e3707) + _e3681);
                        _6_u002e_sroa_u002e_9_u002e_0_ = ((_e3694 * _e3707) + _e3682);
                    }
                }
                let _e3718 = _6_u002e_sroa_u002e_0_u002e_0_;
                let _e3720 = _6_u002e_sroa_u002e_6_u002e_0_;
                let _e3722 = _6_u002e_sroa_u002e_9_u002e_0_;
                let _e3727 = length(vec3<f32>((_e3718 - _e160), (_e3720 - _e161), (_e3722 - _e162)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3560 / select(_e3727, 0.000001f, (_e3727 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e3740 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e3745 = ((_e219 + _e3532) + 0f);
            let _e3747 = ((_e220 + _e3533) + 0f);
            let _e3749 = ((_e221 + _e3534) + 0.000001f);
            let _e3753 = (1f / length(vec3<f32>(_e3745, _e3747, _e3749)));
            let _e3754 = (_e3745 * _e3753);
            let _e3755 = (_e3747 * _e3753);
            let _e3756 = (_e3749 * _e3753);
            let _e3759 = dot(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e3532, _e3533, _e3534));
            let _e3763 = select(_e3759, 0.000001f, (_e3759 < 0.000001f));
            if (_e3763 > 0.000001f) {
                let _e3766 = (_e594 + _e3740);
                let _e3770 = select(1f, _e3766, (_e3766 < 1f));
                let _e3773 = dot(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e3754, _e3755, _e3756));
                let _e3777 = select(_e3773, 0.000001f, (_e3773 < 0.000001f));
                let _e3780 = dot(vec3<f32>(_e219, _e220, _e221), vec3<f32>(_e3754, _e3755, _e3756));
                let _e3784 = select(_e3780, 0.000001f, (_e3780 < 0.000001f));
                let _e3785 = mix(_e995, _e849, _e46.y);
                let _e3786 = mix(_e995, _e850, _e46.y);
                let _e3787 = mix(_e995, _e851, _e46.y);
                let _e3791 = pow(abs(0.85714287f), 5f);
                let _e3795 = select(_e3791, -(_e3791), (0.85714287f < 0f));
                let _e3797 = (1f - _e3785);
                let _e3799 = (_e3785 + (_e3797 * _e3795));
                let _e3801 = (1f - _e3786);
                let _e3803 = (_e3786 + (_e3801 * _e3795));
                let _e3805 = (1f - _e3787);
                let _e3807 = (_e3787 + (_e3805 * _e3795));
                let _e3812 = (1f - _e3784);
                let _e3823 = ((_e3784 * pow(abs(_e3812), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3826 = pow(abs(_e3812), 5f);
                let _e3830 = select(_e3826, -(_e3826), (_e3812 < 0f));
                let _e3852 = mix(_e995, _e849, _e46.y);
                let _e3853 = mix(_e995, _e850, _e46.y);
                let _e3854 = mix(_e995, _e851, _e46.y);
                let _e3858 = pow(abs(0.85714287f), 5f);
                let _e3862 = select(_e3858, -(_e3858), (0.85714287f < 0f));
                let _e3864 = (1f - _e3852);
                let _e3866 = (_e3852 + (_e3864 * _e3862));
                let _e3868 = (1f - _e3853);
                let _e3870 = (_e3853 + (_e3868 * _e3862));
                let _e3872 = (1f - _e3854);
                let _e3874 = (_e3854 + (_e3872 * _e3862));
                let _e3888 = ((_e3784 * pow(abs(_e3812), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e3891 = pow(abs(_e3812), 5f);
                let _e3895 = select(_e3891, -(_e3891), (_e3812 < 0f));
                let _e3917 = (_e3770 * _e3770);
                let _e3919 = (_e3917 * sqrt(_e1005));
                let _e3922 = (_e1000 * (_e3917 * sqrt(_e1005)));
                let _e3925 = dot(vec3<f32>(_e3754, _e3755, _e3756), vec3<f32>(_e626, _e627, _e628));
                let _e3928 = dot(vec3<f32>(_e3754, _e3755, _e3756), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                let _e3930 = (_e3919 * _e3919);
                let _e3933 = (_e3922 * _e3922);
                let _e3936 = (_e3777 * _e3777);
                let _e3937 = (_e3936 + (((_e3925 * _e3925) / _e3930) + ((_e3928 * _e3928) / _e3933)));
                let _e3944 = (1f / (_e3937 * (((_e3919 * 3.1415927f) * _e3922) * _e3937)));
                let _e3947 = dot(vec3<f32>(_e219, _e220, _e221), vec3<f32>(_e626, _e627, _e628));
                let _e3950 = dot(vec3<f32>(_e219, _e220, _e221), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                let _e3953 = dot(vec3<f32>(_e3532, _e3533, _e3534), vec3<f32>(_e626, _e627, _e628));
                let _e3956 = dot(vec3<f32>(_e3532, _e3533, _e3534), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                let _e3962 = (_e3763 * _e3763);
                let _e3982 = (0.5f / max(((_e228 * sqrt(max((_e3962 + ((_e3930 * (_e3953 * _e3953)) + (_e3933 * (_e3956 * _e3956)))), 0.000001f))) + (_e3763 * sqrt(max((_e769 + ((_e3930 * (_e3947 * _e3947)) + (_e3933 * (_e3950 * _e3950)))), 0.000001f)))), 0.000001f));
                let _e3999 = select(_e3770, _e987, (_e3770 < _e987));
                let _e4003 = (1f / length(vec3<f32>(_e1009, _e1010, _e1011)));
                let _e4010 = (_e3532 - (_e197 * _e3763));
                let _e4011 = (_e3533 - (_e198 * _e3763));
                let _e4012 = (_e3534 - (_e199 * _e3763));
                let _e4016 = (1f / length(vec3<f32>(_e4010, _e4011, _e4012)));
                let _e4022 = dot(vec3<f32>((_e1009 * _e4003), (_e1010 * _e4003), (_e1011 * _e4003)), vec3<f32>((_e4010 * _e4016), (_e4011 * _e4016), (_e4012 * _e4016)));
                let _e4029 = max((_e3999 * _e3999), 0.000001f);
                let _e4030 = (_e4029 * _e4029);
                let _e4043 = acos(max(_e228, 0f));
                let _e4046 = acos(max(_e3763, 0f));
                let _e4070 = (max((1f - dot(vec3<f32>((max(((_e3785 + (_e3797 * _e3830)) - ((_e3799 - (_e3799 * _e996)) * _e3823)), 0f) * _e840), (max(((_e3786 + (_e3801 * _e3830)) - ((_e3803 - (_e3803 * _e997)) * _e3823)), 0f) * _e840), (max(((_e3787 + (_e3805 * _e3830)) - ((_e3807 - (_e3807 * _e998)) * _e3823)), 0f) * _e840)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e4030 * 0.5f) / (_e4030 + 0.57f))) + (tan(min(_e4043, _e4046)) * ((((_e4030 * 0.45f) / (_e4030 + 0.09f)) * select(0f, _e4022, (_e4022 > 0f))) * sin(max(_e4043, _e4046))))) * 0.31830987f));
                let _e4083 = (_e932 * ((_e826 * ((((max(((_e3852 + (_e3864 * _e3895)) - ((_e3866 - (_e3866 * _e996)) * _e3888)), 0f) * _e840) * _e3944) * _e3982) * _e839)) + (_e826 * (((_e36.x * _e1013) * _e4070) * _e839))));
                let _e4084 = (_e934 * ((_e831 * ((((max(((_e3853 + (_e3868 * _e3895)) - ((_e3870 - (_e3870 * _e997)) * _e3888)), 0f) * _e840) * _e3944) * _e3982) * _e839)) + (_e831 * (((_e36.y * _e1013) * _e4070) * _e839))));
                let _e4085 = (_e936 * ((_e836 * ((((max(((_e3854 + (_e3872 * _e3895)) - ((_e3874 - (_e3874 * _e998)) * _e3888)), 0f) * _e840) * _e3944) * _e3982) * _e839)) + (_e836 * (((_e36.z * _e1013) * _e4070) * _e839))));
                if (_e939 == 0u) {
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = _e1139;
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = _e1137;
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = _e1135;
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = _e1133;
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = _e1131;
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = _e1129;
                } else {
                    let _e4092 = mix(_e995, _e849, _e46.y);
                    let _e4093 = mix(_e995, _e850, _e46.y);
                    let _e4094 = mix(_e995, _e851, _e46.y);
                    let _e4098 = pow(abs(0.85714287f), 5f);
                    let _e4102 = select(_e4098, -(_e4098), (0.85714287f < 0f));
                    let _e4104 = (1f - _e4092);
                    let _e4106 = (_e4092 + (_e4104 * _e4102));
                    let _e4108 = (1f - _e4093);
                    let _e4110 = (_e4093 + (_e4108 * _e4102));
                    let _e4112 = (1f - _e4094);
                    let _e4114 = (_e4094 + (_e4112 * _e4102));
                    let _e4128 = ((_e3784 * pow(abs(_e3812), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                    let _e4131 = pow(abs(_e3812), 5f);
                    let _e4135 = select(_e4131, -(_e4131), (_e3812 < 0f));
                    let _e4158 = (_e3917 * sqrt(_e1005));
                    let _e4161 = (_e1000 * (_e3917 * sqrt(_e1005)));
                    let _e4164 = dot(vec3<f32>(_e3754, _e3755, _e3756), vec3<f32>(_e626, _e627, _e628));
                    let _e4167 = dot(vec3<f32>(_e3754, _e3755, _e3756), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                    let _e4169 = (_e4158 * _e4158);
                    let _e4172 = (_e4161 * _e4161);
                    let _e4175 = (_e3936 + (((_e4164 * _e4164) / _e4169) + ((_e4167 * _e4167) / _e4172)));
                    let _e4182 = (1f / (_e4175 * (((_e4158 * 3.1415927f) * _e4161) * _e4175)));
                    let _e4185 = dot(vec3<f32>(_e219, _e220, _e221), vec3<f32>(_e626, _e627, _e628));
                    let _e4188 = dot(vec3<f32>(_e219, _e220, _e221), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                    let _e4191 = dot(vec3<f32>(_e3532, _e3533, _e3534), vec3<f32>(_e626, _e627, _e628));
                    let _e4194 = dot(vec3<f32>(_e3532, _e3533, _e3534), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                    let _e4219 = (0.5f / max(((_e228 * sqrt(max((_e3962 + ((_e4169 * (_e4191 * _e4191)) + (_e4172 * (_e4194 * _e4194)))), 0.000001f))) + (_e3763 * sqrt(max((_e769 + ((_e4169 * (_e4185 * _e4185)) + (_e4172 * (_e4188 * _e4188)))), 0.000001f)))), 0.000001f));
                    let _e4235 = (_e932 * (_e826 * ((((max(((_e4092 + (_e4104 * _e4135)) - ((_e4106 - (_e4106 * _e996)) * _e4128)), 0f) * _e840) * _e4182) * _e4219) * _e839)));
                    let _e4236 = (_e934 * (_e831 * ((((max(((_e4093 + (_e4108 * _e4135)) - ((_e4110 - (_e4110 * _e997)) * _e4128)), 0f) * _e840) * _e4182) * _e4219) * _e839)));
                    let _e4237 = (_e936 * (_e836 * ((((max(((_e4094 + (_e4112 * _e4135)) - ((_e4114 - (_e4114 * _e998)) * _e4128)), 0f) * _e840) * _e4182) * _e4219) * _e839)));
                    spec_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1139 + (_e2485 * (_e3763 * _e4235)));
                    spec_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1137 + (_e2486 * (_e3763 * _e4236)));
                    spec_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1135 + (_e2487 * (_e3763 * _e4237)));
                    diff_acc_u002e_sroa_u002e_0_u002e_2_ = (_e1133 + (_e2485 * (_e3763 * (_e4083 - _e4235))));
                    diff_acc_u002e_sroa_u002e_6_u002e_2_ = (_e1131 + (_e2486 * (_e3763 * (_e4084 - _e4236))));
                    diff_acc_u002e_sroa_u002e_9_u002e_2_ = (_e1129 + (_e2487 * (_e3763 * (_e4085 - _e4237))));
                }
                let _e4266 = spec_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4268 = spec_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4270 = spec_acc_u002e_sroa_u002e_9_u002e_2_;
                let _e4272 = diff_acc_u002e_sroa_u002e_0_u002e_2_;
                let _e4274 = diff_acc_u002e_sroa_u002e_6_u002e_2_;
                let _e4276 = diff_acc_u002e_sroa_u002e_9_u002e_2_;
                if _e857 {
                    let _e4279 = pow(abs(_e3812), 5f);
                    let _e4287 = (_e1026 * sqrt(_e1033));
                    let _e4290 = (_e1028 * (_e1026 * sqrt(_e1033)));
                    let _e4293 = dot(vec3<f32>(_e3754, _e3755, _e3756), vec3<f32>(_e626, _e627, _e628));
                    let _e4296 = dot(vec3<f32>(_e3754, _e3755, _e3756), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                    let _e4298 = (_e4287 * _e4287);
                    let _e4301 = (_e4290 * _e4290);
                    let _e4304 = (_e3936 + (((_e4293 * _e4293) / _e4298) + ((_e4296 * _e4296) / _e4301)));
                    let _e4314 = dot(vec3<f32>(_e219, _e220, _e221), vec3<f32>(_e626, _e627, _e628));
                    let _e4317 = dot(vec3<f32>(_e219, _e220, _e221), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                    let _e4320 = dot(vec3<f32>(_e3532, _e3533, _e3534), vec3<f32>(_e626, _e627, _e628));
                    let _e4323 = dot(vec3<f32>(_e3532, _e3533, _e3534), vec3<f32>(cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).x, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).y, cross(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e626, _e627, _e628)).z));
                    let _e4350 = ((_e1023 + ((1f - _e1023) * select(_e4279, -(_e4279), (_e3812 < 0f)))) * ((1f / (_e4304 * (((_e4287 * 3.1415927f) * _e4290) * _e4304))) * (0.5f / max(((_e228 * sqrt(max((_e3962 + ((_e4298 * (_e4320 * _e4320)) + (_e4301 * (_e4323 * _e4323)))), 0.000001f))) + (_e3763 * sqrt(max((_e769 + ((_e4298 * (_e4314 * _e4314)) + (_e4301 * (_e4317 * _e4317)))), 0.000001f)))), 0.000001f))));
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4350 * bitcast<f32>(_e485)) * _e837);
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4350 * bitcast<f32>(_e490)) * _e837);
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4350 * bitcast<f32>(_e495)) * _e837);
                } else {
                    coat_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4367 = coat_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4369 = coat_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4371 = coat_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1037 <= 0f)) {
                    let _e4374 = (((_e1042 + -1f) * _e3936) + 1f);
                    let _e4395 = ((_e3784 * ((1f / ((_e1042 * (((1f / _e228) + (1f / _e3763)) + -2f)) + 1f)) * (_e1042 / ((_e4374 * _e4374) * 3.1415927f)))) / max(((_e228 * 4f) * _e3763), 0.000001f));
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = ((_e4395 * bitcast<f32>(_e450)) * _e1037);
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = ((_e4395 * bitcast<f32>(_e455)) * _e1037);
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = ((_e4395 * bitcast<f32>(_e460)) * _e1037);
                } else {
                    fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4412 = fuzz_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4414 = fuzz_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4416 = fuzz_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e1052 <= 0f)) {
                    let _e4418 = ((_e594 * _e594) * sqrt(_e1005));
                    if !((_e1053 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(bitcast<f32>(_e360), 0.000001f))) / _e1053);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(bitcast<f32>(_e365), 0.000001f))) / _e1053);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(bitcast<f32>(_e370), 0.000001f))) / _e1053);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e4438 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e4440 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e4442 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e4445 = pow(abs(_e1075), 5f);
                    let _e4454 = (_e4418 * _e4418);
                    let _e4459 = ((_e3936 * (_e4454 + -1f)) + 1f);
                    let _e4465 = (1f - _e4454);
                    let _e4484 = ((1f - (_e995 + ((1f - _e995) * select(_e4445, -(_e4445), (_e1075 < 0f))))) * ((_e4454 / (_e4459 * (_e4459 * 3.1415927f))) * (0.5f / max(((_e228 * sqrt(max((_e4454 + (_e3962 * _e4465)), 0.000001f))) + (_e3763 * sqrt(max((_e4454 + (_e769 * _e4465)), 0.000001f)))), 0.000001f))));
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e1053 * -(_e4438))) * _e4484) * bitcast<f32>(_e360)) * _e1052);
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e1053 * -(_e4440))) * _e4484) * bitcast<f32>(_e365)) * _e1052);
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e1053 * -(_e4442))) * _e4484) * bitcast<f32>(_e370)) * _e1052);
                } else {
                    trans_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    trans_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4513 = trans_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4515 = trans_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4517 = trans_bsdf_u002e_sroa_u002e_8_u002e_0_;
                if !((_e841 <= 0f)) {
                    let _e4522 = length(vec3<f32>((_e1009 - _e4010), (_e1010 - _e4011), (_e1011 - _e4012)));
                    let _e4524 = sqrt(3f);
                    let _e4547 = -(_e4522);
                    let _e4555 = (max(((clamp(((_e228 * _e3763) + (((_e773 + max((1f - _e3962), 0f)) - (_e4522 * _e4522)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e410)) + 1f), 0f) * 0.31830987f);
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e1086 * bitcast<f32>(_e405)), 0.000001f)) * _e4524) * _e4547)) * _e4555) * _e852) * _e841);
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e1086 * bitcast<f32>(_e430)), 0.000001f)) * _e4524) * _e4547)) * _e4555) * _e853) * _e841);
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e1086 * bitcast<f32>(_e435)), 0.000001f)) * _e4524) * _e4547)) * _e4555) * _e854) * _e841);
                } else {
                    ss_bsdf_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    ss_bsdf_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e4575 = ss_bsdf_u002e_sroa_u002e_0_u002e_0_;
                let _e4577 = ss_bsdf_u002e_sroa_u002e_5_u002e_0_;
                let _e4579 = ss_bsdf_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1145 + (_e2485 * (_e3763 * (((_e4083 + _e4367) + (_e4412 + _e4513)) + _e4575))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1143 + (_e2486 * (_e3763 * (((_e4084 + _e4369) + (_e4414 + _e4515)) + _e4577))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1141 + (_e2487 * (_e3763 * (((_e4085 + _e4371) + (_e4416 + _e4517)) + _e4579))));
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4266;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4268;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4270;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4272;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4274;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4276;
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1145;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1143;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1141;
                spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e1139;
                spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e1137;
                spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e1135;
                diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e1133;
                diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e1131;
                diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e1129;
            }
            let _e4620 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e4620;
            let _e4623 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e4623;
            let _e4626 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e4626;
            let _e4629 = spec_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_0_u002e_1_ = _e4629;
            let _e4632 = spec_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_6_u002e_1_ = _e4632;
            let _e4635 = spec_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_spec_acc_u002e_sroa_u002e_9_u002e_1_ = _e4635;
            let _e4638 = diff_acc_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_0_u002e_1_ = _e4638;
            let _e4641 = diff_acc_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_6_u002e_1_ = _e4641;
            let _e4644 = diff_acc_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_diff_acc_u002e_sroa_u002e_9_u002e_1_ = _e4644;
            let _e4647 = (_e1127 + 1u);
            if (_e4647 == _e955) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4620;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4623;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4626;
                spec_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4629;
                spec_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4632;
                spec_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4635;
                diff_acc_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4638;
                diff_acc_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e4641;
                diff_acc_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e4644;
                shadow_vis_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3284;
                break;
            } else {
                shadow_vis_u002e_sroa_u002e_0_u002e_0_ = _e3284;
                k_u002e_sroa_u002e_0_u002e_0_ = _e4647;
                diff_acc_u002e_sroa_u002e_9_ = _e4644;
                diff_acc_u002e_sroa_u002e_6_ = _e4641;
                diff_acc_u002e_sroa_u002e_0_ = _e4638;
                spec_acc_u002e_sroa_u002e_9_ = _e4635;
                spec_acc_u002e_sroa_u002e_6_ = _e4632;
                spec_acc_u002e_sroa_u002e_0_ = _e4629;
                lo_u002e_sroa_u002e_9_ = _e4626;
                lo_u002e_sroa_u002e_6_ = _e4623;
                lo_u002e_sroa_u002e_0_ = _e4620;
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
    let _e4731 = (_e763 * (mix(_e36.x, (_e36.x * _e840), _e46.y) * _e4719));
    let _e4732 = (_e763 * (mix(_e36.y, (_e36.y * _e840), _e46.y) * _e4723));
    let _e4733 = (_e763 * (mix(_e36.z, (_e36.z * _e840), _e46.y) * _e4727));
    let _e4734 = bitcast<f32>(_e520);
    if !((_e4734 <= 0f)) {
        let _e4738 = ((_e52.x * bitcast<f32>(_e525)) * _e4734);
        let _e4739 = ((_e52.y * bitcast<f32>(_e530)) * _e4734);
        let _e4740 = ((_e46.z * bitcast<f32>(_e535)) * _e4734);
        let _e4742 = (1f - _e228);
        let _e4745 = pow(abs(_e4742), 5f);
        let _e4755 = ((1f - _e837) + ((1f - select(_e4745, -(_e4745), (_e4742 < 0f))) * _e837));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e4738 + ((((_e4738 * bitcast<f32>(_e485)) * _e4755) - _e4738) * _e837));
        emission_u002e_sroa_u002e_8_u002e_1_ = (_e4739 + ((((_e4739 * bitcast<f32>(_e490)) * _e4755) - _e4739) * _e837));
        emission_u002e_sroa_u002e_11_u002e_1_ = (_e4740 + ((((_e4740 * bitcast<f32>(_e495)) * _e4755) - _e4740) * _e837));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_8_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_11_u002e_1_ = 0f;
    }
    let _e4784 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e4786 = emission_u002e_sroa_u002e_8_u002e_1_;
    let _e4788 = emission_u002e_sroa_u002e_11_u002e_1_;
    let _e4789 = bitcast<f32>(_e315);
    let _e4794 = ((_e4789 + -1f) / (_e4789 + 1f));
    let _e4795 = (_e4794 * _e4794);
    let _e4803 = (dot(vec3<f32>(_e197, _e198, _e199), vec3<f32>(_e219, _e220, _e221)) * 2f);
    let _e4812 = uniform_struct_0_1_.f4_;
    let _e4817 = textureSampleLevel(tex_0_13_, sampler_0_16_, vec3<f32>(((_e197 * _e4803) - _e219), ((_e198 * _e4803) - _e220), ((_e199 * _e4803) - _e221)), (_e594 * _e4812));
    let _e4823 = textureSample(tex_0_14_, sampler_0_16_, vec3<f32>(_e197, _e198, _e199));
    let _e4829 = textureSample(tex_0_15_, sampler_0_16_, vec2<f32>(_e228, _e594));
    let _e4834 = uniform_struct_0_1_.f3_;
    let _e4836 = (1f - _e46.y);
    let _e4846 = (_e4817.x * ((mix(_e4795, _e849, _e46.y) * _e4829.x) + _e4829.y));
    let _e4847 = (_e4817.y * ((mix(_e4795, _e850, _e46.y) * _e4829.x) + _e4829.y));
    let _e4848 = (_e4817.z * ((mix(_e4795, _e851, _e46.y) * _e4829.x) + _e4829.y));
    let _e4852 = max((1f - _e4829.y), 0f);
    let _e4865 = (_e763 * (_e4834 * (_e4846 + (((_e36.x * _e4836) * _e4823.x) * _e4852))));
    let _e4866 = (_e763 * (_e4834 * (_e4847 + (((_e36.y * _e4836) * _e4823.y) * _e4852))));
    let _e4867 = (_e763 * (_e4834 * (_e4848 + (((_e36.z * _e4836) * _e4823.z) * _e4852))));
    let _e4880 = !((bitcast<f32>(_e550) >= 0.5f));
    let _e4881 = select(_e4784, (((_e4691 + _e4731) + _e4784) + _e4865), _e4880);
    let _e4882 = select(_e4786, (((_e4693 + _e4732) + _e4786) + _e4866), _e4880);
    let _e4883 = select(_e4788, (((_e4695 + _e4733) + _e4788) + _e4867), _e4880);
    let _e4887 = ((_e4881 <= _e4881) && (0f <= 0f));
    if _e4887 {
        if (abs(_e4881) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e4881;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4897 = _2_u002e_sroa_u002e_0_u002e_0_;
    let _e4901 = ((_e4882 <= _e4882) && (0f <= 0f));
    if _e4901 {
        if (abs(_e4882) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e4882;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4911 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e4915 = ((_e4883 <= _e4883) && (0f <= 0f));
    if _e4915 {
        if (abs(_e4883) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e4883;
        } else {
            _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e4925 = _4_u002e_sroa_u002e_0_u002e_0_;
    if _e4887 {
        if !((abs(_e4881) < 1e20f)) {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            x_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        x_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4937 = x_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4901 {
        if !((abs(_e4882) < 1e20f)) {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        } else {
            y_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        y_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e4949 = y_bad_u002e_sroa_u002e_0_u002e_0_;
    if _e4915 {
    } else {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e4953 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e4958 = select(0f, 1f, (_e939 == 8u));
        let _e4963 = select(0f, 1f, (_e939 == 7u));
        let _e4983 = select(0f, 1f, (_e939 == 3u));
        let _e4988 = select(0f, 1f, (_e939 == 2u));
        let _e4993 = select(0f, 1f, (_e939 == 1u));
        let _e4998 = select(0f, 1f, (_e939 == 0u));
        let _e5000 = (_e4834 * _e4848);
        let _e5004 = (_e4834 * _e4847);
        let _e5008 = (_e4834 * _e4846);
        let _e5013 = select(_e4953, _e4949, (_e4949 > _e4953));
        let _e5015 = select(_e5013, _e4937, (_e4937 > _e5013));
        let _e5026 = select(0f, 1f, (dot(vec3<f32>(_e4897, _e4911, _e4925), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5060 = (_e594 * select(0f, 1f, (_e939 == 4u)));
        let _e5064 = (_e46.y * select(0f, 1f, (_e939 == 5u)));
        let _e5068 = (select(0f, 1f, (_e939 == 6u)) * _e4709);
        let _e5080 = (f32(_e952) * 0.125f);
        let _e5086 = (select(1f, _e5080, (_e5080 < 1f)) * 3f);
        let _e5090 = select(1f, _e5086, (_e5086 < 1f));
        let _e5092 = (_e5086 + -1f);
        let _e5096 = select(0f, _e5092, (_e5092 > 0f));
        let _e5100 = select(1f, _e5096, (_e5096 < 1f));
        let _e5102 = (_e5086 + -2f);
        let _e5106 = select(0f, _e5102, (_e5102 > 0f));
        let _e5110 = select(1f, _e5106, (_e5106 < 1f));
        fragment_out = vec4<f32>((((_e5068 + (_e5064 + (_e5060 + ((_e4983 * ((_e4703 + _e4731) + (_e4865 - _e5008))) + ((_e4988 * _e5008) + ((_e4993 * _e4697) + (_e4998 * _e4897))))))) + (_e4963 * mix(mix(_e4897, 1f, _e5026), 1f, _e5015))) + (_e4958 * mix(mix(mix(0f, 0f, _e5090), 1f, _e5100), 1f, _e5110))), (((_e5068 + (_e5064 + (_e5060 + ((_e4983 * ((_e4705 + _e4732) + (_e4866 - _e5004))) + ((_e4988 * _e5004) + ((_e4993 * _e4699) + (_e4998 * _e4911))))))) + (_e4963 * mix(mix(_e4911, 0f, _e5026), 0f, _e5015))) + (_e4958 * mix(mix(mix(0f, 1f, _e5090), 1f, _e5100), 0f, _e5110))), (((_e5068 + (_e5064 + (_e5060 + ((_e4983 * ((_e4707 + _e4733) + (_e4867 - _e5000))) + ((_e4988 * _e5000) + ((_e4993 * _e4701) + (_e4998 * _e4925))))))) + (_e4963 * mix(mix(_e4925, 0f, _e5026), 1f, _e5015))) + (_e4958 * mix(mix(mix(1f, 0f, _e5090), 0f, _e5100), 0f, _e5110))), bitcast<f32>(_e540));
        let _e5141 = fragment_out;
        return _e5141;
    }
    if !((abs(_e4883) < 1e20f)) {
        z_bad_u002e_sroa_u002e_0_u002e_0_ = 1f;
        let _e5149 = z_bad_u002e_sroa_u002e_0_u002e_0_;
        let _e5154 = select(0f, 1f, (_e939 == 8u));
        let _e5159 = select(0f, 1f, (_e939 == 7u));
        let _e5179 = select(0f, 1f, (_e939 == 3u));
        let _e5184 = select(0f, 1f, (_e939 == 2u));
        let _e5189 = select(0f, 1f, (_e939 == 1u));
        let _e5194 = select(0f, 1f, (_e939 == 0u));
        let _e5196 = (_e4834 * _e4848);
        let _e5200 = (_e4834 * _e4847);
        let _e5204 = (_e4834 * _e4846);
        let _e5209 = select(_e5149, _e4949, (_e4949 > _e5149));
        let _e5211 = select(_e5209, _e4937, (_e4937 > _e5209));
        let _e5222 = select(0f, 1f, (dot(vec3<f32>(_e4897, _e4911, _e4925), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
        let _e5256 = (_e594 * select(0f, 1f, (_e939 == 4u)));
        let _e5260 = (_e46.y * select(0f, 1f, (_e939 == 5u)));
        let _e5264 = (select(0f, 1f, (_e939 == 6u)) * _e4709);
        let _e5276 = (f32(_e952) * 0.125f);
        let _e5282 = (select(1f, _e5276, (_e5276 < 1f)) * 3f);
        let _e5286 = select(1f, _e5282, (_e5282 < 1f));
        let _e5288 = (_e5282 + -1f);
        let _e5292 = select(0f, _e5288, (_e5288 > 0f));
        let _e5296 = select(1f, _e5292, (_e5292 < 1f));
        let _e5298 = (_e5282 + -2f);
        let _e5302 = select(0f, _e5298, (_e5298 > 0f));
        let _e5306 = select(1f, _e5302, (_e5302 < 1f));
        fragment_out = vec4<f32>((((_e5264 + (_e5260 + (_e5256 + ((_e5179 * ((_e4703 + _e4731) + (_e4865 - _e5204))) + ((_e5184 * _e5204) + ((_e5189 * _e4697) + (_e5194 * _e4897))))))) + (_e5159 * mix(mix(_e4897, 1f, _e5222), 1f, _e5211))) + (_e5154 * mix(mix(mix(0f, 0f, _e5286), 1f, _e5296), 1f, _e5306))), (((_e5264 + (_e5260 + (_e5256 + ((_e5179 * ((_e4705 + _e4732) + (_e4866 - _e5200))) + ((_e5184 * _e5200) + ((_e5189 * _e4699) + (_e5194 * _e4911))))))) + (_e5159 * mix(mix(_e4911, 0f, _e5222), 0f, _e5211))) + (_e5154 * mix(mix(mix(0f, 1f, _e5286), 1f, _e5296), 0f, _e5306))), (((_e5264 + (_e5260 + (_e5256 + ((_e5179 * ((_e4707 + _e4733) + (_e4867 - _e5196))) + ((_e5184 * _e5196) + ((_e5189 * _e4701) + (_e5194 * _e4925))))))) + (_e5159 * mix(mix(_e4925, 0f, _e5222), 1f, _e5211))) + (_e5154 * mix(mix(mix(1f, 0f, _e5286), 0f, _e5296), 0f, _e5306))), bitcast<f32>(_e540));
        let _e5337 = fragment_out;
        return _e5337;
    }
    z_bad_u002e_sroa_u002e_0_u002e_0_ = 0f;
    let _e5341 = z_bad_u002e_sroa_u002e_0_u002e_0_;
    let _e5346 = select(0f, 1f, (_e939 == 8u));
    let _e5351 = select(0f, 1f, (_e939 == 7u));
    let _e5371 = select(0f, 1f, (_e939 == 3u));
    let _e5376 = select(0f, 1f, (_e939 == 2u));
    let _e5381 = select(0f, 1f, (_e939 == 1u));
    let _e5386 = select(0f, 1f, (_e939 == 0u));
    let _e5388 = (_e4834 * _e4848);
    let _e5392 = (_e4834 * _e4847);
    let _e5396 = (_e4834 * _e4846);
    let _e5401 = select(_e5341, _e4949, (_e4949 > _e5341));
    let _e5403 = select(_e5401, _e4937, (_e4937 > _e5401));
    let _e5414 = select(0f, 1f, (dot(vec3<f32>(_e4897, _e4911, _e4925), vec3<f32>(0.2126f, 0.7152f, 0.0722f)) > 1f));
    let _e5448 = (_e594 * select(0f, 1f, (_e939 == 4u)));
    let _e5452 = (_e46.y * select(0f, 1f, (_e939 == 5u)));
    let _e5456 = (select(0f, 1f, (_e939 == 6u)) * _e4709);
    let _e5468 = (f32(_e952) * 0.125f);
    let _e5474 = (select(1f, _e5468, (_e5468 < 1f)) * 3f);
    let _e5478 = select(1f, _e5474, (_e5474 < 1f));
    let _e5480 = (_e5474 + -1f);
    let _e5484 = select(0f, _e5480, (_e5480 > 0f));
    let _e5488 = select(1f, _e5484, (_e5484 < 1f));
    let _e5490 = (_e5474 + -2f);
    let _e5494 = select(0f, _e5490, (_e5490 > 0f));
    let _e5498 = select(1f, _e5494, (_e5494 < 1f));
    fragment_out = vec4<f32>((((_e5456 + (_e5452 + (_e5448 + ((_e5371 * ((_e4703 + _e4731) + (_e4865 - _e5396))) + ((_e5376 * _e5396) + ((_e5381 * _e4697) + (_e5386 * _e4897))))))) + (_e5351 * mix(mix(_e4897, 1f, _e5414), 1f, _e5403))) + (_e5346 * mix(mix(mix(0f, 0f, _e5478), 1f, _e5488), 1f, _e5498))), (((_e5456 + (_e5452 + (_e5448 + ((_e5371 * ((_e4705 + _e4732) + (_e4866 - _e5392))) + ((_e5376 * _e5392) + ((_e5381 * _e4699) + (_e5386 * _e4911))))))) + (_e5351 * mix(mix(_e4911, 0f, _e5414), 0f, _e5403))) + (_e5346 * mix(mix(mix(0f, 1f, _e5478), 1f, _e5488), 0f, _e5498))), (((_e5456 + (_e5452 + (_e5448 + ((_e5371 * ((_e4707 + _e4733) + (_e4867 - _e5388))) + ((_e5376 * _e5388) + ((_e5381 * _e4701) + (_e5386 * _e4925))))))) + (_e5351 * mix(mix(_e4925, 0f, _e5414), 1f, _e5403))) + (_e5346 * mix(mix(mix(1f, 0f, _e5478), 0f, _e5488), 0f, _e5498))), bitcast<f32>(_e540));
    let _e5529 = fragment_out;
    return _e5529;
}
