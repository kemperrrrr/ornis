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

struct UniformStruct6_ {
    f0_: vec4<f32>,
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

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(16)
var tex_0_16_: texture_2d<f32>;
@group(0) @binding(19)
var sampler_0_19_: sampler;
@group(0) @binding(17)
var tex_0_17_: texture_2d<f32>;
@group(0) @binding(18)
var tex_0_18_: texture_2d<f32>;
@group(0) @binding(22)
var<uniform> uniform_struct_0_22_: UniformStruct6_;
@group(0) @binding(20)
var tex_0_20_: texture_2d<f32>;
@group(0) @binding(21)
var tex_0_21_: texture_2d<f32>;
@group(0) @binding(12)
var<uniform> uniform_struct_0_12_: UniformStruct5_;
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct4_;
@group(0) @binding(15)
var<storage> storage_0_15_: array<u32>;
@group(0) @binding(14)
var<storage> storage_0_14_: array<u32>;
@group(0) @binding(13)
var<storage> storage_0_13_: array<u32>;
@group(0) @binding(11)
var tex_0_11_: texture_depth_2d_array;
@group(0) @binding(5)
var sampler_0_5_: sampler_comparison;
@group(0) @binding(4)
var tex_0_4_: texture_depth_2d_array;
@group(0) @binding(6)
var tex_0_6_: texture_depth_cube_array;
@group(0) @binding(7)
var tex_0_7_: texture_cube<f32>;
@group(0) @binding(10)
var sampler_0_10_: sampler;
@group(0) @binding(8)
var tex_0_8_: texture_cube<f32>;
@group(0) @binding(9)
var tex_0_9_: texture_2d<f32>;

@fragment
fn fs_main_textured(@builtin(position) position: vec4<f32>, @location(0) in0_: vec3<f32>, @location(1) in1_: vec3<f32>, @location(2) in2_: vec2<f32>, @location(3) in3_: vec3<f32>, @location(4) @interpolate(flat) in4_: u32, @location(6) in6_: vec2<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var _4_u002e_sroa_u002e_0_u002e_0_: f32;
    var _6_u002e_sroa_u002e_0_u002e_0_: f32;
    var _6_u002e_sroa_u002e_6_u002e_0_: f32;
    var _6_u002e_sroa_u002e_9_u002e_0_: f32;
    var _7_u002e_sroa_u002e_0_u002e_0_: f32;
    var _7_u002e_sroa_u002e_6_u002e_0_: f32;
    var _7_u002e_sroa_u002e_9_u002e_0_: f32;
    var coat_darken_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_darken_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_darken_u002e_sroa_u002e_7_u002e_0_: f32;
    var coat_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_u002e_sroa_u002e_8_u002e_0_: f32;
    var emission_u002e_sroa_u002e_0_u002e_1_: f32;
    var emission_u002e_sroa_u002e_10_u002e_1_: f32;
    var emission_u002e_sroa_u002e_7_u002e_1_: f32;
    var extinction_u002e_sroa_u002e_0_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_5_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_8_u002e_0_: f32;
    var face_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: vec4<f32>;
    var fuzz_u002e_sroa_u002e_0_u002e_0_: f32;
    var fuzz_u002e_sroa_u002e_5_u002e_0_: f32;
    var fuzz_u002e_sroa_u002e_8_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: u32;
    var layer_u002e_sroa_u002e_0_u002e_0_: u32;
    var lo_u002e_sroa_u002e_0_: f32;
    var lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var lo_u002e_sroa_u002e_6_: f32;
    var lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var lo_u002e_sroa_u002e_9_: f32;
    var lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_9_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_9_u002e_1_: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pull_u002e_sroa_u002e_0_u002e_0_2: f32;
    var radiance_u002e_sroa_u002e_0_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_10_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_10_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_10_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_15_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_15_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_15_u002e_2_: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_: f32;
    var subsurface_u002e_sroa_u002e_0_u002e_0_: f32;
    var subsurface_u002e_sroa_u002e_5_u002e_0_: f32;
    var subsurface_u002e_sroa_u002e_8_u002e_0_: f32;
    var surface_u002e_sroa_u002e_0_u002e_0_: f32;
    var surface_u002e_sroa_u002e_6_u002e_0_: f32;
    var surface_u002e_sroa_u002e_9_u002e_0_: f32;
    var sz_u002e_sroa_u002e_0_u002e_0_: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_0_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_5_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_8_u002e_0_: f32;
    var u_u002e_sroa_u002e_0_u002e_0_: f32;
    var v_u002e_sroa_u002e_0_u002e_0_: f32;
    var vis_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e16 = (1f / length(vec3<f32>(in1_.x, in1_.y, in1_.z)));
    let _e17 = (in1_.x * _e16);
    let _e18 = (in1_.y * _e16);
    let _e19 = (in1_.z * _e16);
    let _e23 = uniform_struct_0_0_.f8_.x;
    let _e27 = uniform_struct_0_0_.f8_.y;
    let _e31 = uniform_struct_0_0_.f8_.z;
    let _e32 = (_e23 - in0_.x);
    let _e33 = (_e27 - in0_.y);
    let _e34 = (_e31 - in0_.z);
    let _e38 = (1f / length(vec3<f32>(_e32, _e33, _e34)));
    let _e39 = (_e32 * _e38);
    let _e40 = (_e33 * _e38);
    let _e41 = (_e34 * _e38);
    let _e48 = (1f / length(vec3<f32>(in3_.x, in3_.y, in3_.z)));
    let _e49 = (in3_.x * _e48);
    let _e50 = (in3_.y * _e48);
    let _e51 = (in3_.z * _e48);
    let _e65 = (in6_.x * cross(vec3<f32>(_e17, _e18, _e19), vec3<f32>(_e49, _e50, _e51)).x);
    let _e66 = (in6_.x * cross(vec3<f32>(_e17, _e18, _e19), vec3<f32>(_e49, _e50, _e51)).y);
    let _e67 = (in6_.x * cross(vec3<f32>(_e17, _e18, _e19), vec3<f32>(_e49, _e50, _e51)).z);
    let _e69 = (in4_ * 80u);
    let _e72 = storage_0_2_[_e69];
    let _e73 = bitcast<f32>(_e72);
    let _e78 = storage_0_2_[(_e69 | 1u)];
    let _e79 = bitcast<f32>(_e78);
    let _e84 = storage_0_2_[(_e69 | 2u)];
    let _e90 = storage_0_2_[(_e69 | 4u)];
    let _e96 = storage_0_2_[(_e69 | 5u)];
    let _e102 = storage_0_2_[(_e69 | 6u)];
    let _e108 = storage_0_2_[(_e69 | 8u)];
    let _e109 = bitcast<f32>(_e108);
    let _e111 = (_e69 | 9u);
    let _e114 = storage_0_2_[_e111];
    let _e115 = bitcast<f32>(_e114);
    let _e116 = dpdx(_e17);
    let _e117 = dpdx(_e18);
    let _e118 = dpdx(_e19);
    let _e119 = dpdy(_e17);
    let _e120 = dpdy(_e18);
    let _e121 = dpdy(_e19);
    let _e132 = (((dot(vec3<f32>(_e116, _e117, _e118), vec3<f32>(_e116, _e117, _e118)) + dot(vec3<f32>(_e119, _e120, _e121), vec3<f32>(_e119, _e120, _e121))) * 0.15f) * 2f);
    let _e137 = (_e115 * _e115);
    let _e139 = ((_e137 * _e137) + select(0.2f, _e132, (_e132 < 0.2f)));
    let _e143 = select(_e139, 0f, (_e139 < 0f));
    let _e147 = select(_e143, 1f, (_e143 > 1f));
    let _e156 = storage_0_2_[_e111];
    let _e162 = storage_0_2_[(_e69 | 10u)];
    let _e163 = bitcast<f32>(_e162);
    let _e168 = storage_0_2_[(_e69 | 11u)];
    let _e174 = storage_0_2_[(_e69 | 12u)];
    let _e175 = bitcast<f32>(_e174);
    let _e180 = storage_0_2_[(_e69 | 13u)];
    let _e181 = bitcast<f32>(_e180);
    let _e186 = storage_0_2_[(_e69 | 14u)];
    let _e187 = bitcast<f32>(_e186);
    let _e192 = storage_0_2_[(_e69 + 16u)];
    let _e193 = bitcast<f32>(_e192);
    let _e198 = storage_0_2_[(_e69 + 17u)];
    let _e199 = bitcast<f32>(_e198);
    let _e214 = storage_0_2_[(_e69 + 20u)];
    let _e215 = bitcast<f32>(_e214);
    let _e220 = storage_0_2_[(_e69 + 21u)];
    let _e221 = bitcast<f32>(_e220);
    let _e226 = storage_0_2_[(_e69 + 22u)];
    let _e227 = bitcast<f32>(_e226);
    let _e252 = storage_0_2_[(_e69 + 28u)];
    let _e253 = bitcast<f32>(_e252);
    let _e258 = storage_0_2_[(_e69 + 29u)];
    let _e259 = bitcast<f32>(_e258);
    let _e264 = storage_0_2_[(_e69 + 30u)];
    let _e270 = storage_0_2_[(_e69 + 31u)];
    let _e276 = storage_0_2_[(_e69 + 32u)];
    let _e277 = bitcast<f32>(_e276);
    let _e282 = storage_0_2_[(_e69 + 33u)];
    let _e283 = bitcast<f32>(_e282);
    let _e288 = storage_0_2_[(_e69 + 34u)];
    let _e289 = bitcast<f32>(_e288);
    let _e294 = storage_0_2_[(_e69 + 36u)];
    let _e300 = storage_0_2_[(_e69 + 37u)];
    let _e306 = storage_0_2_[(_e69 + 40u)];
    let _e307 = bitcast<f32>(_e306);
    let _e312 = storage_0_2_[(_e69 + 41u)];
    let _e313 = bitcast<f32>(_e312);
    let _e318 = storage_0_2_[(_e69 + 44u)];
    let _e324 = storage_0_2_[(_e69 + 45u)];
    let _e330 = storage_0_2_[(_e69 + 46u)];
    let _e336 = storage_0_2_[(_e69 + 48u)];
    let _e337 = bitcast<f32>(_e336);
    let _e342 = storage_0_2_[(_e69 + 49u)];
    let _e343 = bitcast<f32>(_e342);
    let _e348 = storage_0_2_[(_e69 + 50u)];
    let _e354 = storage_0_2_[(_e69 + 51u)];
    let _e360 = storage_0_2_[(_e69 + 52u)];
    let _e361 = bitcast<f32>(_e360);
    let _e366 = storage_0_2_[(_e69 + 53u)];
    let _e367 = bitcast<f32>(_e366);
    let _e372 = storage_0_2_[(_e69 + 54u)];
    let _e373 = bitcast<f32>(_e372);
    let _e378 = storage_0_2_[(_e69 + 56u)];
    let _e379 = bitcast<f32>(_e378);
    let _e384 = storage_0_2_[(_e69 + 60u)];
    let _e390 = storage_0_2_[(_e69 + 61u)];
    let _e396 = storage_0_2_[(_e69 + 62u)];
    let _e397 = bitcast<f32>(_e396);
    let _e402 = storage_0_2_[(_e69 + 64u)];
    let _e403 = bitcast<f32>(_e402);
    let _e408 = storage_0_2_[(_e69 + 68u)];
    let _e414 = storage_0_2_[(_e69 + 69u)];
    let _e420 = storage_0_2_[(_e69 + 70u)];
    let _e426 = storage_0_2_[(_e69 + 72u)];
    let _e436 = storage_0_2_[(_e69 + 74u)];
    let _e440 = vec2<f32>(in2_.x, in2_.y);
    let _e443 = textureSample(tex_0_16_, sampler_0_19_, _e440);
    let _e448 = textureSample(tex_0_17_, sampler_0_19_, _e440);
    let _e452 = textureSample(tex_0_18_, sampler_0_19_, _e440);
    let _e456 = (_e443.x * bitcast<f32>(_e90));
    let _e457 = (_e443.y * bitcast<f32>(_e96));
    let _e458 = (_e443.z * bitcast<f32>(_e102));
    let _e459 = (_e448.z * bitcast<f32>(_e84));
    let _e466 = uniform_struct_0_22_.f0_.x;
    let _e468 = textureSample(tex_0_20_, sampler_0_19_, _e440);
    let _e475 = uniform_struct_0_22_.f0_.z;
    let _e479 = ((_e468.x * 2f) + -1f);
    let _e483 = ((_e468.y * 2f) + -1f);
    if (_e475 > 0.5f) {
        let _e490 = ((1f - (_e479 * _e479)) - (_e483 * _e483));
        sz_u002e_sroa_u002e_0_u002e_0_ = sqrt(select(0f, _e490, (_e490 > 0f)));
    } else {
        sz_u002e_sroa_u002e_0_u002e_0_ = ((_e468.z * 2f) + -1f);
    }
    let _e503 = sz_u002e_sroa_u002e_0_u002e_0_;
    let _e504 = (_e466 * _e479);
    let _e505 = (_e466 * _e483);
    let _e509 = (1f / length(vec3<f32>(_e504, _e505, _e503)));
    let _e510 = (_e504 * _e509);
    let _e511 = (_e505 * _e509);
    let _e512 = (_e503 * _e509);
    let _e525 = ((_e17 * _e512) + ((_e49 * _e510) + (_e65 * _e511)));
    let _e526 = ((_e18 * _e512) + ((_e50 * _e510) + (_e66 * _e511)));
    let _e527 = ((_e19 * _e512) + ((_e51 * _e510) + (_e67 * _e511)));
    let _e531 = (1f / length(vec3<f32>(_e525, _e526, _e527)));
    let _e532 = (_e531 * _e525);
    let _e533 = (_e531 * _e526);
    let _e534 = (_e531 * _e527);
    let _e537 = dot(vec3<f32>(_e532, _e533, _e534), vec3<f32>(_e39, _e40, _e41));
    let _e541 = select(_e537, 0.000001f, (_e537 < 0.000001f));
    let _e542 = (_e448.y * bitcast<f32>(_e156));
    let _e543 = dpdx(_e532);
    let _e544 = dpdx(_e533);
    let _e545 = dpdx(_e534);
    let _e546 = dpdy(_e532);
    let _e547 = dpdy(_e533);
    let _e548 = dpdy(_e534);
    let _e559 = (((dot(vec3<f32>(_e543, _e544, _e545), vec3<f32>(_e543, _e544, _e545)) + dot(vec3<f32>(_e546, _e547, _e548), vec3<f32>(_e546, _e547, _e548))) * 0.15f) * 2f);
    let _e564 = (_e542 * _e542);
    let _e566 = ((_e564 * _e564) + select(0.2f, _e559, (_e559 < 0.2f)));
    let _e570 = select(_e566, 0f, (_e566 < 0f));
    let _e574 = select(_e570, 1f, (_e570 > 1f));
    let _e580 = sqrt(sqrt(select(0f, _e574, (_e574 > 0f))));
    let _e584 = textureSample(tex_0_21_, sampler_0_19_, vec2<f32>(in2_.x, in2_.y));
    let _e589 = uniform_struct_0_22_.f0_.y;
    let _e594 = ((_e589 * (_e584.x + -1f)) + 1f);
    let _e598 = uniform_struct_0_0_.f0_.x;
    let _e602 = uniform_struct_0_0_.f1_.x;
    let _e606 = uniform_struct_0_0_.f2_.x;
    let _e610 = uniform_struct_0_0_.f3_.x;
    let _e620 = uniform_struct_0_0_.f0_.y;
    let _e624 = uniform_struct_0_0_.f1_.y;
    let _e628 = uniform_struct_0_0_.f2_.y;
    let _e632 = uniform_struct_0_0_.f3_.y;
    let _e642 = uniform_struct_0_0_.f0_.w;
    let _e646 = uniform_struct_0_0_.f1_.w;
    let _e650 = uniform_struct_0_0_.f2_.w;
    let _e654 = uniform_struct_0_0_.f3_.w;
    let _e660 = (_e654 + (((in0_.x * _e642) + (in0_.y * _e646)) + (in0_.z * _e650)));
    let _e664 = select(0.5f, _e660, (_e660 > 0.5f));
    let _e705 = ((((min(u32(floor((((((_e632 + (((in0_.x * _e620) + (in0_.y * _e624)) + (in0_.z * _e628))) / _e664) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e610 + (((in0_.x * _e598) + (in0_.y * _e602)) + (in0_.z * _e606))) / _e664) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e664 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e708 = uniform_struct_0_12_.f2_;
    let _e711 = uniform_struct_0_3_.f2_;
    let _e714 = storage_0_15_[_e705];
    let _e720 = storage_0_15_[(_e705 | 1u)];
    let _e724 = (_e541 * _e541);
    let _e728 = max((1f - _e724), 0f);
    let _e730 = (sqrt(_e728) / _e397);
    let _e741 = ((_e397 + -1f) / (_e397 + 1f));
    let _e743 = (_e741 * _e741);
    let _e747 = (((bitcast<f32>(_e390) * 1000f) * (_e397 * 12.566371f)) * sqrt(max((1f - (_e730 * _e730)), 0f)));
    let _e758 = (_e743 * 2f);
    let _e764 = (1f - (_e743 * _e743));
    let _e776 = clamp(bitcast<f32>(_e384), 0f, 1f);
    let _e781 = ((_e776 * ((((_e758 * cos((_e747 / 650f))) / _e764) + 1f) + -1f)) + 1f);
    let _e786 = ((_e776 * ((((_e758 * cos((_e747 / 550f))) / _e764) + 1f) + -1f)) + 1f);
    let _e791 = ((_e776 * ((((_e758 * cos((_e747 / 450f))) / _e764) + 1f) + -1f)) + 1f);
    let _e796 = ((_e379 + -1f) / (_e379 + 1f));
    let _e799 = (_e456 * _e73);
    let _e800 = (_e457 * _e73);
    let _e801 = (_e458 * _e73);
    let _e804 = !((_e337 <= 0f));
    if _e804 {
        let _e810 = (1f - ((1f - (_e796 * _e796)) / (_e379 * _e379)));
        let _e812 = (1f - _e810);
        let _e813 = (_e801 * _e109);
        let _e826 = (_e800 * _e109);
        let _e839 = (_e799 * _e109);
        let _e852 = (_e337 * bitcast<f32>(_e354));
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = ((_e852 * ((_e812 / max((1f - ((_e839 + (((((_e456 - _e277) * _e253) + _e277) - _e839) * _e459)) * _e810)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = ((_e852 * ((_e812 / max((1f - ((_e826 + (_e459 * ((((_e457 - _e283) * _e253) + _e283) - _e826))) * _e810)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = ((_e852 * ((_e812 / max((1f - ((_e813 + (_e459 * ((((_e458 - _e289) * _e253) + _e289) - _e813))) * _e810)), 0.000001f)) + -1f)) + 1f);
    } else {
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = 1f;
    }
    let _e878 = coat_darken_u002e_sroa_u002e_0_u002e_0_;
    let _e880 = coat_darken_u002e_sroa_u002e_5_u002e_0_;
    let _e882 = coat_darken_u002e_sroa_u002e_7_u002e_0_;
    let _e883 = ((_e720 * _e708) + _e711);
    if (_e883 == 0u) {
        lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = 0f;
    } else {
        let _e900 = ((_e163 + -1f) / (_e163 + 1f));
        let _e901 = (_e900 * _e900);
        let _e903 = (1f - bitcast<f32>(_e168));
        let _e908 = (2f / ((_e903 * _e903) + 1f));
        let _e912 = (_e39 - (_e541 * _e532));
        let _e913 = (_e40 - (_e541 * _e533));
        let _e914 = (_e41 - (_e541 * _e534));
        let _e916 = (1f - _e459);
        let _e922 = (_e796 * _e796);
        let _e925 = (_e343 * _e343);
        let _e927 = (1f - bitcast<f32>(_e348));
        let _e932 = (2f / ((_e927 * _e927) + 1f));
        let _e936 = (_e313 * _e313);
        let _e959 = (1f - _e541);
        k_u002e_sroa_u002e_0_u002e_0_ = 0u;
        lo_u002e_sroa_u002e_9_ = 0f;
        lo_u002e_sroa_u002e_6_ = 0f;
        lo_u002e_sroa_u002e_0_ = 0f;
        loop {
            let _e987 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e989 = lo_u002e_sroa_u002e_9_;
            let _e991 = lo_u002e_sroa_u002e_6_;
            let _e993 = lo_u002e_sroa_u002e_0_;
            if (_e987 < _e711) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e987;
            } else {
                let _e999 = storage_0_14_[(((_e714 * _e708) - _e711) + _e987)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e999;
            }
            let _e1002 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1004 = (_e1002 * 36u);
            let _e1007 = storage_0_13_[_e1004];
            let _e1008 = bitcast<f32>(_e1007);
            let _e1011 = storage_0_13_[_e1004];
            let _e1012 = bitcast<f32>(_e1011);
            let _e1014 = (_e1004 + 8u);
            let _e1017 = storage_0_13_[_e1014];
            let _e1018 = bitcast<f32>(_e1017);
            let _e1020 = (_e1004 + 9u);
            let _e1023 = storage_0_13_[_e1020];
            let _e1024 = bitcast<f32>(_e1023);
            let _e1026 = (_e1004 + 10u);
            let _e1029 = storage_0_13_[_e1026];
            let _e1030 = bitcast<f32>(_e1029);
            if (_e1012 < 2.5f) {
                surface_u002e_sroa_u002e_0_u002e_0_ = _e1018;
                surface_u002e_sroa_u002e_6_u002e_0_ = _e1024;
                surface_u002e_sroa_u002e_9_u002e_0_ = _e1030;
            } else {
                let _e1040 = storage_0_13_[(_e1004 | 1u)];
                let _e1041 = bitcast<f32>(_e1040);
                let _e1046 = storage_0_13_[(_e1004 | 2u)];
                let _e1047 = bitcast<f32>(_e1046);
                let _e1052 = storage_0_13_[(_e1004 | 3u)];
                let _e1053 = bitcast<f32>(_e1052);
                if (_e1012 < 4f) {
                    let _e1060 = storage_0_13_[(_e1004 + 4u)];
                    let _e1061 = bitcast<f32>(_e1060);
                    let _e1066 = storage_0_13_[(_e1004 + 5u)];
                    let _e1067 = bitcast<f32>(_e1066);
                    let _e1072 = storage_0_13_[(_e1004 + 6u)];
                    let _e1073 = bitcast<f32>(_e1072);
                    let _e1077 = (1f / length(vec3<f32>(_e1061, _e1067, _e1073)));
                    let _e1078 = (_e1077 * _e1061);
                    let _e1079 = (_e1077 * _e1067);
                    let _e1080 = (_e1077 * _e1073);
                    let _e1085 = storage_0_13_[(_e1004 + 17u)];
                    let _e1086 = bitcast<f32>(_e1085);
                    let _e1091 = storage_0_13_[(_e1004 + 18u)];
                    let _e1092 = bitcast<f32>(_e1091);
                    let _e1093 = (in0_.x - _e1018);
                    let _e1094 = (in0_.y - _e1024);
                    let _e1095 = (in0_.z - _e1030);
                    let _e1099 = (1f / length(vec3<f32>(_e1041, _e1047, _e1053)));
                    let _e1100 = (_e1099 * _e1041);
                    let _e1101 = (_e1099 * _e1047);
                    let _e1102 = (_e1099 * _e1053);
                    let _e1107 = clamp(dot(vec3<f32>(_e1093, _e1094, _e1095), vec3<f32>(_e1078, _e1079, _e1080)), -(_e1086), _e1086);
                    let _e1112 = clamp(dot(vec3<f32>(_e1093, _e1094, _e1095), vec3<f32>(_e1100, _e1101, _e1102)), -(_e1092), _e1092);
                    surface_u002e_sroa_u002e_0_u002e_0_ = (((_e1078 * _e1107) + (_e1100 * _e1112)) + _e1018);
                    surface_u002e_sroa_u002e_6_u002e_0_ = (((_e1079 * _e1107) + (_e1101 * _e1112)) + _e1024);
                    surface_u002e_sroa_u002e_9_u002e_0_ = (((_e1080 * _e1107) + (_e1102 * _e1112)) + _e1030);
                } else {
                    let _e1132 = storage_0_13_[(_e1004 + 17u)];
                    let _e1136 = (1f / length(vec3<f32>(_e1041, _e1047, _e1053)));
                    let _e1137 = (_e1136 * _e1041);
                    let _e1138 = (_e1136 * _e1047);
                    let _e1139 = (_e1136 * _e1053);
                    let _e1140 = (in0_.x - _e1018);
                    let _e1141 = (in0_.y - _e1024);
                    let _e1142 = (in0_.z - _e1030);
                    let _e1145 = dot(vec3<f32>(_e1140, _e1141, _e1142), vec3<f32>(_e1137, _e1138, _e1139));
                    let _e1149 = (_e1140 - (_e1145 * _e1137));
                    let _e1150 = (_e1141 - (_e1145 * _e1138));
                    let _e1151 = (_e1142 - (_e1145 * _e1139));
                    let _e1153 = length(vec3<f32>(_e1149, _e1150, _e1151));
                    if (_e1153 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e1132) / _e1153), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    }
                    let _e1164 = pull_u002e_sroa_u002e_0_u002e_0_2;
                    surface_u002e_sroa_u002e_0_u002e_0_ = ((_e1149 * _e1164) + _e1018);
                    surface_u002e_sroa_u002e_6_u002e_0_ = ((_e1150 * _e1164) + _e1024);
                    surface_u002e_sroa_u002e_9_u002e_0_ = ((_e1151 * _e1164) + _e1030);
                }
            }
            let _e1175 = surface_u002e_sroa_u002e_0_u002e_0_;
            let _e1177 = surface_u002e_sroa_u002e_6_u002e_0_;
            let _e1179 = surface_u002e_sroa_u002e_9_u002e_0_;
            let _e1184 = length(vec3<f32>((_e1175 - in0_.x), (_e1177 - in0_.y), (_e1179 - in0_.z)));
            let _e1189 = select(1f, 0f, (_e1008 < 0.5f));
            let _e1191 = (_e1004 + 16u);
            let _e1194 = storage_0_13_[_e1191];
            let _e1195 = bitcast<f32>(_e1194);
            let _e1207 = storage_0_13_[(_e1004 + 12u)];
            let _e1213 = storage_0_13_[(_e1004 + 13u)];
            let _e1219 = storage_0_13_[(_e1004 + 14u)];
            let _e1225 = storage_0_13_[(_e1004 + 15u)];
            let _e1226 = bitcast<f32>(_e1225);
            let _e1229 = storage_0_13_[_e1014];
            let _e1233 = storage_0_13_[_e1020];
            let _e1237 = storage_0_13_[_e1026];
            let _e1239 = (in0_.x - bitcast<f32>(_e1229));
            let _e1240 = (in0_.y - bitcast<f32>(_e1233));
            let _e1241 = (in0_.z - bitcast<f32>(_e1237));
            let _e1245 = (1f / length(vec3<f32>(_e1239, _e1240, _e1241)));
            let _e1250 = (_e1004 + 4u);
            let _e1253 = storage_0_13_[_e1250];
            let _e1254 = bitcast<f32>(_e1253);
            let _e1256 = (_e1004 + 5u);
            let _e1259 = storage_0_13_[_e1256];
            let _e1260 = bitcast<f32>(_e1259);
            let _e1262 = (_e1004 + 6u);
            let _e1265 = storage_0_13_[_e1262];
            let _e1266 = bitcast<f32>(_e1265);
            let _e1270 = (1f / length(vec3<f32>(_e1254, _e1260, _e1266)));
            let _e1281 = select(1f, 0f, (_e1008 < 1.5f));
            let _e1287 = (_e1004 + 18u);
            let _e1290 = storage_0_13_[_e1287];
            let _e1293 = (_e1004 + 17u);
            let _e1296 = storage_0_13_[_e1293];
            let _e1300 = mix(1f, smoothstep(bitcast<f32>(_e1290), bitcast<f32>(_e1296), dot(vec3<f32>((_e1270 * _e1254), (_e1270 * _e1260), (_e1270 * _e1266)), vec3<f32>((_e1239 * _e1245), (_e1240 * _e1245), (_e1241 * _e1245)))), select(0f, _e1281, (_e1008 < 2.5f)));
            let _e1301 = (_e1184 * _e1184);
            let _e1313 = (mix(1f, (1f - smoothstep((_e1195 * 0.99f), _e1195, _e1184)), _e1189) * mix(1f, (1f / select(_e1301, 0.000001f, (_e1301 < 0.000001f))), _e1189));
            let _e1317 = (_e1300 * ((bitcast<f32>(_e1207) * _e1226) * _e1313));
            let _e1318 = (_e1300 * ((bitcast<f32>(_e1213) * _e1226) * _e1313));
            let _e1319 = (_e1300 * ((bitcast<f32>(_e1219) * _e1226) * _e1313));
            let _e1322 = (_e1189 * (1f - _e1281));
            if (((1f - _e1189) * select(1f, 0f, (_e1195 < 0.5f))) > 0.5f) {
                let _e1337 = uniform_struct_0_3_.f6_.f1_.x;
                let _e1342 = uniform_struct_0_3_.f6_.f1_.y;
                let _e1347 = uniform_struct_0_3_.f6_.f1_.z;
                let _e1350 = dot(vec3<f32>((in0_.x - _e23), (in0_.y - _e27), (in0_.z - _e31)), vec3<f32>(_e1337, _e1342, _e1347));
                let _e1355 = uniform_struct_0_3_.f6_.f2_.x;
                let _e1360 = uniform_struct_0_3_.f6_.f2_.y;
                let _e1365 = uniform_struct_0_3_.f6_.f2_.z;
                let _e1370 = uniform_struct_0_3_.f6_.f2_.w;
                let _e1374 = uniform_struct_0_3_.f6_.f3_;
                let _e1378 = select(1f, 0f, (_e1350 < _e1360));
                let _e1382 = select(1f, 0f, (_e1350 < _e1365));
                let _e1386 = select(1f, 0f, (_e1350 < _e1370));
                let _e1389 = u32(((_e1378 + _e1382) + _e1386));
                let _e1392 = mix(mix(mix(_e1360, _e1365, _e1378), _e1370, _e1382), _e1374, _e1386);
                let _e1402 = uniform_struct_0_3_.f6_.f0_[_e1389].f0_.x;
                let _e1409 = uniform_struct_0_3_.f6_.f0_[_e1389].f1_.x;
                let _e1416 = uniform_struct_0_3_.f6_.f0_[_e1389].f2_.x;
                let _e1423 = uniform_struct_0_3_.f6_.f0_[_e1389].f3_.x;
                let _e1436 = uniform_struct_0_3_.f6_.f0_[_e1389].f0_.y;
                let _e1443 = uniform_struct_0_3_.f6_.f0_[_e1389].f1_.y;
                let _e1450 = uniform_struct_0_3_.f6_.f0_[_e1389].f2_.y;
                let _e1457 = uniform_struct_0_3_.f6_.f0_[_e1389].f3_.y;
                let _e1470 = uniform_struct_0_3_.f6_.f0_[_e1389].f0_.z;
                let _e1477 = uniform_struct_0_3_.f6_.f0_[_e1389].f1_.z;
                let _e1484 = uniform_struct_0_3_.f6_.f0_[_e1389].f2_.z;
                let _e1491 = uniform_struct_0_3_.f6_.f0_[_e1389].f3_.z;
                let _e1504 = uniform_struct_0_3_.f6_.f0_[_e1389].f0_.w;
                let _e1511 = uniform_struct_0_3_.f6_.f0_[_e1389].f1_.w;
                let _e1518 = uniform_struct_0_3_.f6_.f0_[_e1389].f2_.w;
                let _e1525 = uniform_struct_0_3_.f6_.f0_[_e1389].f3_.w;
                let _e1531 = (_e1525 + (((in0_.x * _e1504) + (in0_.y * _e1511)) + (in0_.z * _e1518)));
                let _e1548 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1423 + (((in0_.x * _e1402) + (in0_.y * _e1409)) + (in0_.z * _e1416))) / _e1531) * 0.5f) + 0.5f), (0.5f - (((_e1457 + (((in0_.x * _e1436) + (in0_.y * _e1443)) + (in0_.z * _e1450))) / _e1531) * 0.5f))), _e1389, (((_e1491 + (((in0_.x * _e1470) + (in0_.y * _e1477)) + (in0_.z * _e1484))) / _e1531) + -0.001f));
                if (_e1389 < 3u) {
                    let _e1553 = ((_e1392 - mix(mix(mix(_e1355, _e1360, _e1378), _e1365, _e1382), _e1370, _e1386)) * 0.08f);
                    let _e1559 = ((_e1392 - _e1350) / select(_e1553, 0.000001f, (_e1553 < 0.000001f)));
                    let _e1563 = select(_e1559, 0f, (_e1559 < 0f));
                    let _e1569 = (_e1389 + 1u);
                    let _e1576 = uniform_struct_0_3_.f6_.f0_[_e1569].f0_.x;
                    let _e1583 = uniform_struct_0_3_.f6_.f0_[_e1569].f1_.x;
                    let _e1590 = uniform_struct_0_3_.f6_.f0_[_e1569].f2_.x;
                    let _e1597 = uniform_struct_0_3_.f6_.f0_[_e1569].f3_.x;
                    let _e1610 = uniform_struct_0_3_.f6_.f0_[_e1569].f0_.y;
                    let _e1617 = uniform_struct_0_3_.f6_.f0_[_e1569].f1_.y;
                    let _e1624 = uniform_struct_0_3_.f6_.f0_[_e1569].f2_.y;
                    let _e1631 = uniform_struct_0_3_.f6_.f0_[_e1569].f3_.y;
                    let _e1644 = uniform_struct_0_3_.f6_.f0_[_e1569].f0_.z;
                    let _e1651 = uniform_struct_0_3_.f6_.f0_[_e1569].f1_.z;
                    let _e1658 = uniform_struct_0_3_.f6_.f0_[_e1569].f2_.z;
                    let _e1665 = uniform_struct_0_3_.f6_.f0_[_e1569].f3_.z;
                    let _e1678 = uniform_struct_0_3_.f6_.f0_[_e1569].f0_.w;
                    let _e1685 = uniform_struct_0_3_.f6_.f0_[_e1569].f1_.w;
                    let _e1692 = uniform_struct_0_3_.f6_.f0_[_e1569].f2_.w;
                    let _e1699 = uniform_struct_0_3_.f6_.f0_[_e1569].f3_.w;
                    let _e1705 = (_e1699 + (((in0_.x * _e1678) + (in0_.y * _e1685)) + (in0_.z * _e1692)));
                    let _e1722 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1597 + (((in0_.x * _e1576) + (in0_.y * _e1583)) + (in0_.z * _e1590))) / _e1705) * 0.5f) + 0.5f), (0.5f - (((_e1631 + (((in0_.x * _e1610) + (in0_.y * _e1617)) + (in0_.z * _e1624))) / _e1705) * 0.5f))), _e1569, (((_e1665 + (((in0_.x * _e1644) + (in0_.y * _e1651)) + (in0_.z * _e1658))) / _e1705) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1722, _e1548, select(_e1563, 1f, (_e1563 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1548;
                }
                let _e1727 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1317 * _e1727);
                radiance_u002e_sroa_u002e_10_u002e_0_ = (_e1318 * _e1727);
                radiance_u002e_sroa_u002e_15_u002e_0_ = (_e1319 * _e1727);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1317;
                radiance_u002e_sroa_u002e_10_u002e_0_ = _e1318;
                radiance_u002e_sroa_u002e_15_u002e_0_ = _e1319;
            }
            let _e1738 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1740 = radiance_u002e_sroa_u002e_10_u002e_0_;
            let _e1742 = radiance_u002e_sroa_u002e_15_u002e_0_;
            let _e1744 = (_e1004 + 19u);
            let _e1747 = storage_0_13_[_e1744];
            if !((bitcast<f32>(_e1747) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1738;
                radiance_u002e_sroa_u002e_10_u002e_2_ = _e1740;
                radiance_u002e_sroa_u002e_15_u002e_2_ = _e1742;
            } else {
                if !((_e1322 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1738;
                    radiance_u002e_sroa_u002e_10_u002e_1_ = _e1740;
                    radiance_u002e_sroa_u002e_15_u002e_1_ = _e1742;
                } else {
                    let _e1765 = storage_0_13_[(_e1004 + 20u)];
                    let _e1771 = storage_0_13_[(_e1004 + 24u)];
                    let _e1777 = storage_0_13_[(_e1004 + 28u)];
                    let _e1783 = storage_0_13_[(_e1004 + 32u)];
                    let _e1795 = storage_0_13_[(_e1004 + 21u)];
                    let _e1801 = storage_0_13_[(_e1004 + 25u)];
                    let _e1807 = storage_0_13_[(_e1004 + 29u)];
                    let _e1813 = storage_0_13_[(_e1004 + 33u)];
                    let _e1825 = storage_0_13_[(_e1004 + 22u)];
                    let _e1831 = storage_0_13_[(_e1004 + 26u)];
                    let _e1837 = storage_0_13_[(_e1004 + 30u)];
                    let _e1843 = storage_0_13_[(_e1004 + 34u)];
                    let _e1855 = storage_0_13_[(_e1004 + 23u)];
                    let _e1861 = storage_0_13_[(_e1004 + 27u)];
                    let _e1867 = storage_0_13_[(_e1004 + 31u)];
                    let _e1873 = storage_0_13_[(_e1004 + 35u)];
                    let _e1880 = ((((in0_.x * bitcast<f32>(_e1855)) + (in0_.y * bitcast<f32>(_e1861))) + (in0_.z * bitcast<f32>(_e1867))) + bitcast<f32>(_e1873));
                    let _e1885 = (((((((in0_.x * bitcast<f32>(_e1765)) + (in0_.y * bitcast<f32>(_e1771))) + (in0_.z * bitcast<f32>(_e1777))) + bitcast<f32>(_e1783)) / _e1880) * 0.5f) + 0.5f);
                    let _e1890 = (0.5f - ((((((in0_.x * bitcast<f32>(_e1795)) + (in0_.y * bitcast<f32>(_e1801))) + (in0_.z * bitcast<f32>(_e1807))) + bitcast<f32>(_e1813)) / _e1880) * 0.5f));
                    let _e1895 = storage_0_13_[(_e1004 | 3u)];
                    let _e1896 = bitcast<f32>(_e1895);
                    let _e1899 = storage_0_13_[_e1744];
                    if (_e1896 > 0f) {
                        let _e1908 = storage_0_13_[(_e1004 | 1u)];
                        let _e1914 = storage_0_13_[(_e1004 | 2u)];
                        let _e1918 = storage_0_13_[_e1744];
                        let _e1923 = (((bitcast<f32>(_e1918) - _e1896) * 0.25f) / _e1896);
                        let _e1925 = (1f - _e1923);
                        let _e1927 = select(_e1885, _e1923, (_e1885 < _e1923));
                        let _e1931 = select(_e1890, _e1923, (_e1890 < _e1923));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1931, _e1925, (_e1931 > _e1925)) * _e1896) + bitcast<f32>(_e1914));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1927, _e1925, (_e1927 > _e1925)) * _e1896) + bitcast<f32>(_e1908));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1899));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1890;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1885;
                    }
                    let _e1946 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1948 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1950 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1957 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>(_e1950, _e1948), _e1946, ((((((in0_.x * bitcast<f32>(_e1825)) + (in0_.y * bitcast<f32>(_e1831))) + (in0_.z * bitcast<f32>(_e1837))) + bitcast<f32>(_e1843)) / _e1880) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1738 * _e1957);
                    radiance_u002e_sroa_u002e_10_u002e_1_ = (_e1740 * _e1957);
                    radiance_u002e_sroa_u002e_15_u002e_1_ = (_e1742 * _e1957);
                }
                let _e1965 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1967 = radiance_u002e_sroa_u002e_10_u002e_1_;
                let _e1969 = radiance_u002e_sroa_u002e_15_u002e_1_;
                if (_e1322 > 0.5f) {
                    let _e1974 = storage_0_13_[_e1014];
                    let _e1978 = storage_0_13_[_e1020];
                    let _e1982 = storage_0_13_[_e1026];
                    let _e1984 = (in0_.x - bitcast<f32>(_e1974));
                    let _e1985 = (in0_.y - bitcast<f32>(_e1978));
                    let _e1986 = (in0_.z - bitcast<f32>(_e1982));
                    let _e1987 = abs(_e1984);
                    let _e1988 = abs(_e1985);
                    let _e1990 = select(_e1987, _e1988, (_e1988 > _e1987));
                    let _e1991 = abs(_e1986);
                    let _e1996 = storage_0_13_[_e1191];
                    let _e1997 = bitcast<f32>(_e1996);
                    let _e2001 = select(_e1997, 1f, (_e1997 < 1f));
                    let _e2003 = (_e2001 + -0.1f);
                    let _e2011 = (((_e2001 / _e2003) - ((_e2001 * 0.1f) / (select(_e1990, _e1991, (_e1991 > _e1990)) * _e2003))) + -0.001f);
                    let _e2016 = storage_0_13_[(_e1004 | 3u)];
                    let _e2017 = bitcast<f32>(_e2016);
                    if (_e2017 > 0f) {
                        let _e2020 = abs(_e1984);
                        let _e2021 = abs(_e1985);
                        let _e2022 = abs(_e1986);
                        let _e2024 = select(_e2021, _e2022, (_e2022 > _e2021));
                        let _e2026 = select(_e2020, _e2024, (_e2024 > _e2020));
                        let _e2027 = -(_e1986);
                        let _e2028 = -(_e1985);
                        if ((_e2020 >= _e2021) & (_e2020 >= _e2022)) {
                            if (_e1984 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2028;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1986;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e2028;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e2027;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e2021 >= _e2022)) {
                                if (_e1986 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2028;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1984);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2028;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1984;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1985 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e2027;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1984;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1986;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1984;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e2066 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2068 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e2070 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e2075 = (((_e2068 / _e2026) * 0.5f) + 0.5f);
                        let _e2080 = (((_e2066 / _e2026) * 0.5f) + 0.5f);
                        let _e2085 = storage_0_13_[(_e1004 | 1u)];
                        let _e2091 = storage_0_13_[(_e1004 | 2u)];
                        let _e2095 = storage_0_13_[_e1744];
                        let _e2096 = bitcast<f32>(_e2095);
                        let _e2100 = (((_e2096 - _e2017) * 0.25f) / _e2017);
                        let _e2102 = (1f - _e2100);
                        let _e2104 = select(_e2075, _e2100, (_e2075 < _e2100));
                        let _e2108 = select(_e2080, _e2100, (_e2080 < _e2100));
                        let _e2121 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>((((_e2070 * _e2096) + bitcast<f32>(_e2085)) + (select(_e2104, _e2102, (_e2104 > _e2102)) * _e2017)), ((select(_e2108, _e2102, (_e2108 > _e2102)) * _e2017) + bitcast<f32>(_e2091))), 0u, _e2011);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2121;
                    } else {
                        let _e2125 = storage_0_13_[_e1744];
                        let _e2131 = textureSampleCompareLevel(tex_0_6_, sampler_0_5_, vec3<f32>(_e1984, _e1985, _e1986), u32(bitcast<f32>(_e2125)), _e2011);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e2131;
                    }
                    let _e2134 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1965 * _e2134);
                    radiance_u002e_sroa_u002e_10_u002e_2_ = (_e1967 * _e2134);
                    radiance_u002e_sroa_u002e_15_u002e_2_ = (_e1969 * _e2134);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1965;
                    radiance_u002e_sroa_u002e_10_u002e_2_ = _e1967;
                    radiance_u002e_sroa_u002e_15_u002e_2_ = _e1969;
                }
            }
            let _e2145 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2147 = radiance_u002e_sroa_u002e_10_u002e_2_;
            let _e2149 = radiance_u002e_sroa_u002e_15_u002e_2_;
            let _e2152 = storage_0_13_[_e1004];
            let _e2153 = bitcast<f32>(_e2152);
            let _e2156 = storage_0_13_[_e1004];
            let _e2157 = bitcast<f32>(_e2156);
            let _e2160 = storage_0_13_[_e1014];
            let _e2161 = bitcast<f32>(_e2160);
            let _e2164 = storage_0_13_[_e1020];
            let _e2165 = bitcast<f32>(_e2164);
            let _e2168 = storage_0_13_[_e1026];
            let _e2169 = bitcast<f32>(_e2168);
            if (_e2157 < 2.5f) {
                _6_u002e_sroa_u002e_0_u002e_0_ = _e2161;
                _6_u002e_sroa_u002e_6_u002e_0_ = _e2165;
                _6_u002e_sroa_u002e_9_u002e_0_ = _e2169;
            } else {
                let _e2179 = storage_0_13_[(_e1004 | 1u)];
                let _e2180 = bitcast<f32>(_e2179);
                let _e2185 = storage_0_13_[(_e1004 | 2u)];
                let _e2186 = bitcast<f32>(_e2185);
                let _e2191 = storage_0_13_[(_e1004 | 3u)];
                let _e2192 = bitcast<f32>(_e2191);
                if (_e2157 < 4f) {
                    let _e2197 = storage_0_13_[_e1250];
                    let _e2198 = bitcast<f32>(_e2197);
                    let _e2201 = storage_0_13_[_e1256];
                    let _e2202 = bitcast<f32>(_e2201);
                    let _e2205 = storage_0_13_[_e1262];
                    let _e2206 = bitcast<f32>(_e2205);
                    let _e2210 = (1f / length(vec3<f32>(_e2198, _e2202, _e2206)));
                    let _e2211 = (_e2210 * _e2198);
                    let _e2212 = (_e2210 * _e2202);
                    let _e2213 = (_e2210 * _e2206);
                    let _e2216 = storage_0_13_[_e1293];
                    let _e2217 = bitcast<f32>(_e2216);
                    let _e2220 = storage_0_13_[_e1287];
                    let _e2221 = bitcast<f32>(_e2220);
                    let _e2222 = (in0_.x - _e2161);
                    let _e2223 = (in0_.y - _e2165);
                    let _e2224 = (in0_.z - _e2169);
                    let _e2228 = (1f / length(vec3<f32>(_e2180, _e2186, _e2192)));
                    let _e2229 = (_e2228 * _e2180);
                    let _e2230 = (_e2228 * _e2186);
                    let _e2231 = (_e2228 * _e2192);
                    let _e2236 = clamp(dot(vec3<f32>(_e2222, _e2223, _e2224), vec3<f32>(_e2211, _e2212, _e2213)), -(_e2217), _e2217);
                    let _e2241 = clamp(dot(vec3<f32>(_e2222, _e2223, _e2224), vec3<f32>(_e2229, _e2230, _e2231)), -(_e2221), _e2221);
                    _6_u002e_sroa_u002e_0_u002e_0_ = (((_e2211 * _e2236) + (_e2229 * _e2241)) + _e2161);
                    _6_u002e_sroa_u002e_6_u002e_0_ = (((_e2212 * _e2236) + (_e2230 * _e2241)) + _e2165);
                    _6_u002e_sroa_u002e_9_u002e_0_ = (((_e2213 * _e2236) + (_e2231 * _e2241)) + _e2169);
                } else {
                    let _e2259 = storage_0_13_[_e1293];
                    let _e2263 = (1f / length(vec3<f32>(_e2180, _e2186, _e2192)));
                    let _e2264 = (_e2263 * _e2180);
                    let _e2265 = (_e2263 * _e2186);
                    let _e2266 = (_e2263 * _e2192);
                    let _e2267 = (in0_.x - _e2161);
                    let _e2268 = (in0_.y - _e2165);
                    let _e2269 = (in0_.z - _e2169);
                    let _e2272 = dot(vec3<f32>(_e2267, _e2268, _e2269), vec3<f32>(_e2264, _e2265, _e2266));
                    let _e2276 = (_e2267 - (_e2272 * _e2264));
                    let _e2277 = (_e2268 - (_e2272 * _e2265));
                    let _e2278 = (_e2269 - (_e2272 * _e2266));
                    let _e2280 = length(vec3<f32>(_e2276, _e2277, _e2278));
                    if (_e2280 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e2259) / _e2280), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e2291 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _6_u002e_sroa_u002e_0_u002e_0_ = ((_e2276 * _e2291) + _e2161);
                    _6_u002e_sroa_u002e_6_u002e_0_ = ((_e2277 * _e2291) + _e2165);
                    _6_u002e_sroa_u002e_9_u002e_0_ = ((_e2278 * _e2291) + _e2169);
                }
            }
            let _e2302 = _6_u002e_sroa_u002e_0_u002e_0_;
            let _e2304 = _6_u002e_sroa_u002e_6_u002e_0_;
            let _e2306 = _6_u002e_sroa_u002e_9_u002e_0_;
            let _e2307 = (_e2302 - in0_.x);
            let _e2308 = (_e2304 - in0_.y);
            let _e2309 = (_e2306 - in0_.z);
            let _e2311 = length(vec3<f32>(_e2307, _e2308, _e2309));
            let _e2317 = (1f / select(_e2311, 0.000001f, (_e2311 < 0.000001f)));
            let _e2325 = select(1f, 0f, (_e2153 < 0.5f));
            let _e2328 = storage_0_13_[_e1250];
            let _e2329 = bitcast<f32>(_e2328);
            let _e2332 = storage_0_13_[_e1256];
            let _e2333 = bitcast<f32>(_e2332);
            let _e2336 = storage_0_13_[_e1262];
            let _e2337 = bitcast<f32>(_e2336);
            let _e2341 = (1f / length(vec3<f32>(_e2329, _e2333, _e2337)));
            let _e2350 = storage_0_13_[_e1004];
            let _e2351 = bitcast<f32>(_e2350);
            if (_e2351 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e2360 = storage_0_13_[_e1293];
                let _e2361 = bitcast<f32>(_e2360);
                if (_e2351 < 4f) {
                    let _e2364 = storage_0_13_[_e1287];
                    let _e2365 = bitcast<f32>(_e2364);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e2361 * _e2361) + (_e2365 * _e2365)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e2361;
                }
            }
            let _e2373 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e2376 = (!((_e2153 < 2.5f)) & (_e2373 < 0.000001f));
            let _e2383 = mix(select((_e2341 * _e2329), 0f, _e2376), (_e2307 * _e2317), _e2325);
            let _e2384 = mix(select((_e2341 * _e2333), 0f, _e2376), (_e2308 * _e2317), _e2325);
            let _e2385 = mix(select((_e2341 * _e2337), 1f, _e2376), (_e2309 * _e2317), _e2325);
            let _e2389 = (1f / length(vec3<f32>(_e2383, _e2384, _e2385)));
            let _e2390 = (_e2383 * _e2389);
            let _e2391 = (_e2384 * _e2389);
            let _e2392 = (_e2385 * _e2389);
            let _e2395 = storage_0_13_[_e1004];
            let _e2396 = bitcast<f32>(_e2395);
            if (_e2396 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e2405 = storage_0_13_[_e1293];
                let _e2406 = bitcast<f32>(_e2405);
                if (_e2396 < 4f) {
                    let _e2409 = storage_0_13_[_e1287];
                    let _e2410 = bitcast<f32>(_e2409);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e2406 * _e2406) + (_e2410 * _e2410)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2406;
                }
            }
            let _e2418 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e2418 <= 0f)) {
                let _e2424 = storage_0_13_[_e1004];
                let _e2425 = bitcast<f32>(_e2424);
                let _e2428 = storage_0_13_[_e1014];
                let _e2429 = bitcast<f32>(_e2428);
                let _e2432 = storage_0_13_[_e1020];
                let _e2433 = bitcast<f32>(_e2432);
                let _e2436 = storage_0_13_[_e1026];
                let _e2437 = bitcast<f32>(_e2436);
                if (_e2425 < 2.5f) {
                    _7_u002e_sroa_u002e_0_u002e_0_ = _e2429;
                    _7_u002e_sroa_u002e_6_u002e_0_ = _e2433;
                    _7_u002e_sroa_u002e_9_u002e_0_ = _e2437;
                } else {
                    let _e2447 = storage_0_13_[(_e1004 | 1u)];
                    let _e2448 = bitcast<f32>(_e2447);
                    let _e2453 = storage_0_13_[(_e1004 | 2u)];
                    let _e2454 = bitcast<f32>(_e2453);
                    let _e2459 = storage_0_13_[(_e1004 | 3u)];
                    let _e2460 = bitcast<f32>(_e2459);
                    if (_e2425 < 4f) {
                        let _e2465 = storage_0_13_[_e1250];
                        let _e2466 = bitcast<f32>(_e2465);
                        let _e2469 = storage_0_13_[_e1256];
                        let _e2470 = bitcast<f32>(_e2469);
                        let _e2473 = storage_0_13_[_e1262];
                        let _e2474 = bitcast<f32>(_e2473);
                        let _e2478 = (1f / length(vec3<f32>(_e2466, _e2470, _e2474)));
                        let _e2479 = (_e2478 * _e2466);
                        let _e2480 = (_e2478 * _e2470);
                        let _e2481 = (_e2478 * _e2474);
                        let _e2484 = storage_0_13_[_e1293];
                        let _e2485 = bitcast<f32>(_e2484);
                        let _e2488 = storage_0_13_[_e1287];
                        let _e2489 = bitcast<f32>(_e2488);
                        let _e2490 = (in0_.x - _e2429);
                        let _e2491 = (in0_.y - _e2433);
                        let _e2492 = (in0_.z - _e2437);
                        let _e2496 = (1f / length(vec3<f32>(_e2448, _e2454, _e2460)));
                        let _e2497 = (_e2496 * _e2448);
                        let _e2498 = (_e2496 * _e2454);
                        let _e2499 = (_e2496 * _e2460);
                        let _e2504 = clamp(dot(vec3<f32>(_e2490, _e2491, _e2492), vec3<f32>(_e2479, _e2480, _e2481)), -(_e2485), _e2485);
                        let _e2509 = clamp(dot(vec3<f32>(_e2490, _e2491, _e2492), vec3<f32>(_e2497, _e2498, _e2499)), -(_e2489), _e2489);
                        _7_u002e_sroa_u002e_0_u002e_0_ = (((_e2479 * _e2504) + (_e2497 * _e2509)) + _e2429);
                        _7_u002e_sroa_u002e_6_u002e_0_ = (((_e2480 * _e2504) + (_e2498 * _e2509)) + _e2433);
                        _7_u002e_sroa_u002e_9_u002e_0_ = (((_e2481 * _e2504) + (_e2499 * _e2509)) + _e2437);
                    } else {
                        let _e2527 = storage_0_13_[_e1293];
                        let _e2531 = (1f / length(vec3<f32>(_e2448, _e2454, _e2460)));
                        let _e2532 = (_e2531 * _e2448);
                        let _e2533 = (_e2531 * _e2454);
                        let _e2534 = (_e2531 * _e2460);
                        let _e2535 = (in0_.x - _e2429);
                        let _e2536 = (in0_.y - _e2433);
                        let _e2537 = (in0_.z - _e2437);
                        let _e2540 = dot(vec3<f32>(_e2535, _e2536, _e2537), vec3<f32>(_e2532, _e2533, _e2534));
                        let _e2544 = (_e2535 - (_e2540 * _e2532));
                        let _e2545 = (_e2536 - (_e2540 * _e2533));
                        let _e2546 = (_e2537 - (_e2540 * _e2534));
                        let _e2548 = length(vec3<f32>(_e2544, _e2545, _e2546));
                        if (_e2548 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e2527) / _e2548), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e2559 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _7_u002e_sroa_u002e_0_u002e_0_ = ((_e2544 * _e2559) + _e2429);
                        _7_u002e_sroa_u002e_6_u002e_0_ = ((_e2545 * _e2559) + _e2433);
                        _7_u002e_sroa_u002e_9_u002e_0_ = ((_e2546 * _e2559) + _e2437);
                    }
                }
                let _e2570 = _7_u002e_sroa_u002e_0_u002e_0_;
                let _e2572 = _7_u002e_sroa_u002e_6_u002e_0_;
                let _e2574 = _7_u002e_sroa_u002e_9_u002e_0_;
                let _e2579 = length(vec3<f32>((_e2570 - in0_.x), (_e2572 - in0_.y), (_e2574 - in0_.z)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e2418 / select(_e2579, 0.000001f, (_e2579 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e2592 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e2597 = ((_e39 + _e2390) + 0f);
            let _e2599 = ((_e40 + _e2391) + 0f);
            let _e2601 = ((_e41 + _e2392) + 0.000001f);
            let _e2605 = (1f / length(vec3<f32>(_e2597, _e2599, _e2601)));
            let _e2606 = (_e2597 * _e2605);
            let _e2607 = (_e2599 * _e2605);
            let _e2608 = (_e2601 * _e2605);
            let _e2611 = dot(vec3<f32>(_e532, _e533, _e534), vec3<f32>(_e2390, _e2391, _e2392));
            let _e2615 = select(_e2611, 0.000001f, (_e2611 < 0.000001f));
            let _e2618 = dot(vec3<f32>(_e532, _e533, _e534), vec3<f32>(_e2606, _e2607, _e2608));
            let _e2621 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e2606, _e2607, _e2608));
            let _e2625 = select(_e2621, 0.000001f, (_e2621 < 0.000001f));
            if (_e2615 > 0.000001f) {
                let _e2631 = select(_e2618, 0.000001f, (_e2618 < 0.000001f));
                let _e2634 = min((_e580 + _e2592), 1f);
                let _e2635 = mix(_e901, _e799, _e459);
                let _e2636 = mix(_e901, _e800, _e459);
                let _e2637 = mix(_e901, _e801, _e459);
                let _e2641 = pow(abs(0.85714287f), 5f);
                let _e2645 = select(_e2641, -(_e2641), (0.85714287f < 0f));
                let _e2647 = (1f - _e2635);
                let _e2649 = (_e2635 + (_e2647 * _e2645));
                let _e2651 = (1f - _e2636);
                let _e2653 = (_e2636 + (_e2651 * _e2645));
                let _e2655 = (1f - _e2637);
                let _e2657 = (_e2637 + (_e2655 * _e2645));
                let _e2662 = (1f - _e2625);
                let _e2673 = ((_e2625 * pow(abs(_e2662), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2676 = pow(abs(_e2662), 5f);
                let _e2680 = select(_e2676, -(_e2676), (_e2662 < 0f));
                let _e2702 = mix(_e901, _e799, _e459);
                let _e2703 = mix(_e901, _e800, _e459);
                let _e2704 = mix(_e901, _e801, _e459);
                let _e2708 = pow(abs(0.85714287f), 5f);
                let _e2712 = select(_e2708, -(_e2708), (0.85714287f < 0f));
                let _e2714 = (1f - _e2702);
                let _e2716 = (_e2702 + (_e2714 * _e2712));
                let _e2718 = (1f - _e2703);
                let _e2720 = (_e2703 + (_e2718 * _e2712));
                let _e2722 = (1f - _e2704);
                let _e2724 = (_e2704 + (_e2722 * _e2712));
                let _e2738 = ((_e2625 * pow(abs(_e2662), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2741 = pow(abs(_e2662), 5f);
                let _e2745 = select(_e2741, -(_e2741), (_e2662 < 0f));
                let _e2767 = (_e2634 * _e2634);
                let _e2769 = (_e2767 * sqrt(_e908));
                let _e2772 = (_e903 * (_e2767 * sqrt(_e908)));
                let _e2775 = dot(vec3<f32>(_e2606, _e2607, _e2608), vec3<f32>(_e49, _e50, _e51));
                let _e2778 = dot(vec3<f32>(_e2606, _e2607, _e2608), vec3<f32>(_e65, _e66, _e67));
                let _e2780 = (_e2769 * _e2769);
                let _e2783 = (_e2772 * _e2772);
                let _e2786 = (_e2631 * _e2631);
                let _e2787 = (_e2786 + (((_e2775 * _e2775) / _e2780) + ((_e2778 * _e2778) / _e2783)));
                let _e2794 = (1f / (_e2787 * (((_e2769 * 3.1415927f) * _e2772) * _e2787)));
                let _e2797 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e49, _e50, _e51));
                let _e2800 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e65, _e66, _e67));
                let _e2803 = dot(vec3<f32>(_e2390, _e2391, _e2392), vec3<f32>(_e49, _e50, _e51));
                let _e2806 = dot(vec3<f32>(_e2390, _e2391, _e2392), vec3<f32>(_e65, _e66, _e67));
                let _e2812 = (_e2615 * _e2615);
                let _e2832 = (0.5f / max(((_e541 * sqrt(max((_e2812 + ((_e2780 * (_e2803 * _e2803)) + (_e2783 * (_e2806 * _e2806)))), 0.000001f))) + (_e2615 * sqrt(max((_e724 + ((_e2780 * (_e2797 * _e2797)) + (_e2783 * (_e2800 * _e2800)))), 0.000001f)))), 0.000001f));
                let _e2849 = select(_e2634, _e79, (_e2634 < _e79));
                let _e2853 = (1f / length(vec3<f32>(_e912, _e913, _e914)));
                let _e2860 = (_e2390 - (_e532 * _e2615));
                let _e2861 = (_e2391 - (_e533 * _e2615));
                let _e2862 = (_e2392 - (_e534 * _e2615));
                let _e2866 = (1f / length(vec3<f32>(_e2860, _e2861, _e2862)));
                let _e2872 = dot(vec3<f32>((_e912 * _e2853), (_e913 * _e2853), (_e914 * _e2853)), vec3<f32>((_e2860 * _e2866), (_e2861 * _e2866), (_e2862 * _e2866)));
                let _e2879 = max((_e2849 * _e2849), 0.000001f);
                let _e2880 = (_e2879 * _e2879);
                let _e2893 = acos(max(_e541, 0f));
                let _e2896 = acos(max(_e2615, 0f));
                let _e2920 = (max((1f - dot(vec3<f32>((max(((_e2635 + (_e2647 * _e2680)) - ((_e2649 - (_e2649 * _e175)) * _e2673)), 0f) * _e109), (max(((_e2636 + (_e2651 * _e2680)) - ((_e2653 - (_e2653 * _e181)) * _e2673)), 0f) * _e109), (max(((_e2637 + (_e2655 * _e2680)) - ((_e2657 - (_e2657 * _e187)) * _e2673)), 0f) * _e109)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e2880 * 0.5f) / (_e2880 + 0.57f))) + (tan(min(_e2893, _e2896)) * ((((_e2880 * 0.45f) / (_e2880 + 0.09f)) * select(0f, _e2872, (_e2872 > 0f))) * sin(max(_e2893, _e2896))))) * 0.31830987f));
                if _e804 {
                    let _e2938 = pow(abs(_e2662), 5f);
                    let _e2946 = (_e925 * sqrt(_e932));
                    let _e2949 = (_e927 * (_e925 * sqrt(_e932)));
                    let _e2952 = dot(vec3<f32>(_e2606, _e2607, _e2608), vec3<f32>(_e49, _e50, _e51));
                    let _e2955 = dot(vec3<f32>(_e2606, _e2607, _e2608), vec3<f32>(_e65, _e66, _e67));
                    let _e2957 = (_e2946 * _e2946);
                    let _e2960 = (_e2949 * _e2949);
                    let _e2963 = (_e2786 + (((_e2952 * _e2952) / _e2957) + ((_e2955 * _e2955) / _e2960)));
                    let _e2973 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e49, _e50, _e51));
                    let _e2976 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e65, _e66, _e67));
                    let _e2979 = dot(vec3<f32>(_e2390, _e2391, _e2392), vec3<f32>(_e49, _e50, _e51));
                    let _e2982 = dot(vec3<f32>(_e2390, _e2391, _e2392), vec3<f32>(_e65, _e66, _e67));
                    let _e3009 = ((_e922 + ((1f - _e922) * select(_e2938, -(_e2938), (_e2662 < 0f)))) * ((1f / (_e2963 * (((_e2946 * 3.1415927f) * _e2949) * _e2963))) * (0.5f / max(((_e541 * sqrt(max((_e2812 + ((_e2957 * (_e2979 * _e2979)) + (_e2960 * (_e2982 * _e2982)))), 0.000001f))) + (_e2615 * sqrt(max((_e724 + ((_e2957 * (_e2973 * _e2973)) + (_e2960 * (_e2976 * _e2976)))), 0.000001f)))), 0.000001f))));
                    coat_u002e_sroa_u002e_0_u002e_0_ = ((_e3009 * _e361) * _e337);
                    coat_u002e_sroa_u002e_5_u002e_0_ = ((_e3009 * _e367) * _e337);
                    coat_u002e_sroa_u002e_8_u002e_0_ = ((_e3009 * _e373) * _e337);
                } else {
                    coat_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3026 = coat_u002e_sroa_u002e_0_u002e_0_;
                let _e3028 = coat_u002e_sroa_u002e_5_u002e_0_;
                let _e3030 = coat_u002e_sroa_u002e_8_u002e_0_;
                if !((_e307 <= 0f)) {
                    let _e3033 = (((_e936 + -1f) * _e2786) + 1f);
                    let _e3054 = ((_e2625 * ((1f / ((_e936 * (((1f / _e541) + (1f / _e2615)) + -2f)) + 1f)) * (_e936 / ((_e3033 * _e3033) * 3.1415927f)))) / max(((_e541 * 4f) * _e2615), 0.000001f));
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = ((_e3054 * bitcast<f32>(_e318)) * _e307);
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = ((_e3054 * bitcast<f32>(_e324)) * _e307);
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = ((_e3054 * bitcast<f32>(_e330)) * _e307);
                } else {
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3071 = fuzz_u002e_sroa_u002e_0_u002e_0_;
                let _e3073 = fuzz_u002e_sroa_u002e_5_u002e_0_;
                let _e3075 = fuzz_u002e_sroa_u002e_8_u002e_0_;
                if !((_e193 <= 0f)) {
                    let _e3077 = ((_e580 * _e580) * sqrt(_e908));
                    if !((_e199 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(_e215, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(_e221, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(_e227, 0.000001f))) / _e199);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e3097 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e3099 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e3101 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e3104 = pow(abs(_e959), 5f);
                    let _e3113 = (_e3077 * _e3077);
                    let _e3118 = ((_e2786 * (_e3113 + -1f)) + 1f);
                    let _e3124 = (1f - _e3113);
                    let _e3143 = ((1f - (_e901 + ((1f - _e901) * select(_e3104, -(_e3104), (_e959 < 0f))))) * ((_e3113 / (_e3118 * (_e3118 * 3.1415927f))) * (0.5f / max(((_e541 * sqrt(max((_e3113 + (_e2812 * _e3124)), 0.000001f))) + (_e2615 * sqrt(max((_e3113 + (_e724 * _e3124)), 0.000001f)))), 0.000001f))));
                    transmission_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e199 * -(_e3097))) * _e3143) * _e215) * _e193);
                    transmission_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e199 * -(_e3099))) * _e3143) * _e221) * _e193);
                    transmission_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e199 * -(_e3101))) * _e3143) * _e227) * _e193);
                } else {
                    transmission_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3172 = transmission_u002e_sroa_u002e_0_u002e_0_;
                let _e3174 = transmission_u002e_sroa_u002e_5_u002e_0_;
                let _e3176 = transmission_u002e_sroa_u002e_8_u002e_0_;
                if !((_e253 <= 0f)) {
                    let _e3181 = length(vec3<f32>((_e912 - _e2860), (_e913 - _e2861), (_e914 - _e2862)));
                    let _e3183 = sqrt(3f);
                    let _e3206 = -(_e3181);
                    let _e3214 = (max(((clamp(((_e541 * _e2615) + (((_e728 + max((1f - _e2812), 0f)) - (_e3181 * _e3181)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e270)) + 1f), 0f) * 0.31830987f);
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e264)), 0.000001f)) * _e3183) * _e3206)) * _e3214) * _e277) * _e253);
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e294)), 0.000001f)) * _e3183) * _e3206)) * _e3214) * _e283) * _e253);
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e300)), 0.000001f)) * _e3183) * _e3206)) * _e3214) * _e289) * _e253);
                } else {
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3234 = subsurface_u002e_sroa_u002e_0_u002e_0_;
                let _e3236 = subsurface_u002e_sroa_u002e_5_u002e_0_;
                let _e3238 = subsurface_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e993 + (_e2145 * (_e2615 * ((((_e878 * ((_e781 * ((((max(((_e2702 + (_e2714 * _e2745)) - ((_e2716 - (_e2716 * _e175)) * _e2738)), 0f) * _e109) * _e2794) * _e2832) * _e73)) + (_e781 * (((_e456 * _e916) * _e2920) * _e73)))) + _e3026) + (_e3071 + _e3172)) + _e3234))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e991 + (_e2147 * (_e2615 * ((((_e880 * ((_e786 * ((((max(((_e2703 + (_e2718 * _e2745)) - ((_e2720 - (_e2720 * _e181)) * _e2738)), 0f) * _e109) * _e2794) * _e2832) * _e73)) + (_e786 * (((_e457 * _e916) * _e2920) * _e73)))) + _e3028) + (_e3073 + _e3174)) + _e3236))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e989 + (_e2149 * (_e2615 * ((((_e882 * ((_e791 * ((((max(((_e2704 + (_e2722 * _e2745)) - ((_e2724 - (_e2724 * _e187)) * _e2738)), 0f) * _e109) * _e2794) * _e2832) * _e73)) + (_e791 * (((_e458 * _e916) * _e2920) * _e73)))) + _e3030) + (_e3075 + _e3176)) + _e3238))));
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e993;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e991;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e989;
            }
            let _e3267 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3267;
            let _e3270 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3270;
            let _e3273 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3273;
            let _e3276 = (_e987 + 1u);
            if (_e3276 == _e883) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3267;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3270;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3273;
                break;
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = _e3276;
                lo_u002e_sroa_u002e_9_ = _e3273;
                lo_u002e_sroa_u002e_6_ = _e3270;
                lo_u002e_sroa_u002e_0_ = _e3267;
                continue;
            }
        }
    }
    let _e3292 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3294 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3296 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3306 = uniform_struct_0_3_.f0_.x;
    let _e3310 = uniform_struct_0_3_.f0_.y;
    let _e3314 = uniform_struct_0_3_.f0_.z;
    if !((_e403 <= 0f)) {
        let _e3324 = ((_e452.x * bitcast<f32>(_e408)) * _e403);
        let _e3325 = ((_e452.y * bitcast<f32>(_e414)) * _e403);
        let _e3326 = ((_e452.z * bitcast<f32>(_e420)) * _e403);
        let _e3328 = (1f - _e541);
        let _e3331 = pow(abs(_e3328), 5f);
        let _e3341 = ((1f - _e337) + ((1f - select(_e3331, -(_e3331), (_e3328 < 0f))) * _e337));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3324 + ((((_e3324 * _e361) * _e3341) - _e3324) * _e337));
        emission_u002e_sroa_u002e_7_u002e_1_ = (_e3325 + ((((_e3325 * _e367) * _e3341) - _e3325) * _e337));
        emission_u002e_sroa_u002e_10_u002e_1_ = (_e3326 + ((((_e3326 * _e373) * _e3341) - _e3326) * _e337));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_7_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_10_u002e_1_ = 0f;
    }
    let _e3367 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e3369 = emission_u002e_sroa_u002e_7_u002e_1_;
    let _e3371 = emission_u002e_sroa_u002e_10_u002e_1_;
    let _e3376 = ((_e163 + -1f) / (_e163 + 1f));
    let _e3377 = (_e3376 * _e3376);
    let _e3385 = (dot(vec3<f32>(_e532, _e533, _e534), vec3<f32>(_e39, _e40, _e41)) * 2f);
    let _e3394 = uniform_struct_0_3_.f4_;
    let _e3399 = textureSampleLevel(tex_0_7_, sampler_0_10_, vec3<f32>(((_e532 * _e3385) - _e39), ((_e533 * _e3385) - _e40), ((_e534 * _e3385) - _e41)), (_e580 * _e3394));
    let _e3405 = textureSample(tex_0_8_, sampler_0_10_, vec3<f32>(_e532, _e533, _e534));
    let _e3411 = textureSample(tex_0_9_, sampler_0_10_, vec2<f32>(_e541, _e580));
    let _e3415 = (1f - _e459);
    let _e3421 = uniform_struct_0_3_.f3_;
    let _e3434 = max((1f - _e3411.y), 0f);
    let _e3461 = !((bitcast<f32>(_e436) >= 0.5f));
    let _e3462 = select(_e3367, (((_e3292 + (_e594 * (mix(_e456, (_e456 * _e109), _e459) * _e3306))) + _e3367) + (_e594 * (_e3421 * ((_e3399.x * ((mix(_e3377, _e799, _e459) * _e3411.x) + _e3411.y)) + (((_e456 * _e3415) * _e3405.x) * _e3434))))), _e3461);
    let _e3463 = select(_e3369, (((_e3294 + (_e594 * (mix(_e457, (_e457 * _e109), _e459) * _e3310))) + _e3369) + (_e594 * (_e3421 * ((_e3399.y * ((mix(_e3377, _e800, _e459) * _e3411.x) + _e3411.y)) + (((_e457 * _e3415) * _e3405.y) * _e3434))))), _e3461);
    let _e3464 = select(_e3371, (((_e3296 + (_e594 * (mix(_e458, (_e458 * _e109), _e459) * _e3314))) + _e3371) + (_e594 * (_e3421 * ((_e3399.z * ((mix(_e3377, _e801, _e459) * _e3411.x) + _e3411.y)) + (((_e458 * _e3415) * _e3405.z) * _e3434))))), _e3461);
    if ((_e3462 <= _e3462) && (0f <= 0f)) {
        if (abs(_e3462) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e3462;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3478 = _2_u002e_sroa_u002e_0_u002e_0_;
    if ((_e3463 <= _e3463) && (0f <= 0f)) {
        if (abs(_e3463) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e3463;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3492 = _3_u002e_sroa_u002e_0_u002e_0_;
    if ((_e3464 <= _e3464) && (0f <= 0f)) {
        if (abs(_e3464) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e3464;
            let _e3502 = _4_u002e_sroa_u002e_0_u002e_0_;
            fragment_out = vec4<f32>(_e3478, _e3492, _e3502, bitcast<f32>(_e426));
            let _e3507 = fragment_out;
            return _e3507;
        }
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3513 = _4_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e3478, _e3492, _e3513, bitcast<f32>(_e426));
    let _e3518 = fragment_out;
    return _e3518;
}
