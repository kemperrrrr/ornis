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
    var fragment_out: vec4<f32>;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var radiance_u002e_sroa_u002e_0_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_10_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_15_u002e_2_: f32;
    var layer_u002e_sroa_u002e_0_u002e_0_: u32;
    var v_u002e_sroa_u002e_0_u002e_0_: f32;
    var u_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var vis_u002e_sroa_u002e_0_u002e_0_: f32;
    var sz_u002e_sroa_u002e_0_u002e_0_: f32;
    var tc_u002e_sroa_u002e_0_u002e_0_: f32;
    var sc_u002e_sroa_u002e_0_u002e_0_: f32;
    var face_u002e_sroa_u002e_0_u002e_0_: f32;
    var lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa: f32;
    var extinction_u002e_sroa_u002e_0_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_5_u002e_0_: f32;
    var extinction_u002e_sroa_u002e_8_u002e_0_: f32;
    var emission_u002e_sroa_u002e_0_u002e_1_: f32;
    var emission_u002e_sroa_u002e_7_u002e_1_: f32;
    var emission_u002e_sroa_u002e_10_u002e_1_: f32;
    var subsurface_u002e_sroa_u002e_0_u002e_0_: f32;
    var subsurface_u002e_sroa_u002e_5_u002e_0_: f32;
    var subsurface_u002e_sroa_u002e_8_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_0_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_5_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_8_u002e_0_: f32;
    var _4_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_u002e_sroa_u002e_8_u002e_0_: f32;
    var fuzz_u002e_sroa_u002e_0_u002e_0_: f32;
    var fuzz_u002e_sroa_u002e_5_u002e_0_: f32;
    var fuzz_u002e_sroa_u002e_8_u002e_0_: f32;
    var coat_darken_u002e_sroa_u002e_0_u002e_0_: f32;
    var coat_darken_u002e_sroa_u002e_5_u002e_0_: f32;
    var coat_darken_u002e_sroa_u002e_7_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: u32;
    var lo_u002e_sroa_u002e_9_: f32;
    var lo_u002e_sroa_u002e_6_: f32;
    var lo_u002e_sroa_u002e_0_: f32;
    var _2_u002e_sroa_u002e_0_u002e_0_: f32;
    var lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var lo_u002e_sroa_u002e_9_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_10_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_15_u002e_0_: f32;
    var radiance_u002e_sroa_u002e_0_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_10_u002e_1_: f32;
    var radiance_u002e_sroa_u002e_15_u002e_1_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_lo_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_6_u002e_1_: f32;
    var out_u002e_lo_u002e_sroa_u002e_9_u002e_1_: f32;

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
        let _e902 = (_e580 * _e580);
        let _e904 = (1f - bitcast<f32>(_e168));
        let _e909 = (2f / ((_e904 * _e904) + 1f));
        let _e911 = select(_e580, _e79, (_e580 < _e79));
        let _e915 = (_e39 - (_e541 * _e532));
        let _e916 = (_e40 - (_e541 * _e533));
        let _e917 = (_e41 - (_e541 * _e534));
        let _e920 = (1f - _e459);
        let _e925 = max((_e911 * _e911), 0.000001f);
        let _e926 = (_e925 * _e925);
        let _e941 = (_e796 * _e796);
        let _e944 = (_e343 * _e343);
        let _e946 = (1f - bitcast<f32>(_e348));
        let _e951 = (2f / ((_e946 * _e946) + 1f));
        let _e955 = (_e313 * _e313);
        let _e977 = (1f - _e541);
        k_u002e_sroa_u002e_0_u002e_0_ = 0u;
        lo_u002e_sroa_u002e_9_ = 0f;
        lo_u002e_sroa_u002e_6_ = 0f;
        lo_u002e_sroa_u002e_0_ = 0f;
        loop {
            let _e1005 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1007 = lo_u002e_sroa_u002e_9_;
            let _e1009 = lo_u002e_sroa_u002e_6_;
            let _e1011 = lo_u002e_sroa_u002e_0_;
            if (_e1005 < _e711) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1005;
            } else {
                let _e1017 = storage_0_14_[(((_e714 * _e708) - _e711) + _e1005)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1017;
            }
            let _e1020 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1022 = (_e1020 * 36u);
            let _e1025 = storage_0_13_[_e1022];
            let _e1026 = bitcast<f32>(_e1025);
            let _e1028 = (_e1022 + 8u);
            let _e1031 = storage_0_13_[_e1028];
            let _e1034 = (_e1022 + 9u);
            let _e1037 = storage_0_13_[_e1034];
            let _e1040 = (_e1022 + 10u);
            let _e1043 = storage_0_13_[_e1040];
            let _e1049 = length(vec3<f32>((bitcast<f32>(_e1031) - in0_.x), (bitcast<f32>(_e1037) - in0_.y), (bitcast<f32>(_e1043) - in0_.z)));
            let _e1054 = select(1f, 0f, (_e1026 < 0.5f));
            let _e1056 = (_e1022 + 16u);
            let _e1059 = storage_0_13_[_e1056];
            let _e1060 = bitcast<f32>(_e1059);
            let _e1072 = storage_0_13_[(_e1022 + 12u)];
            let _e1078 = storage_0_13_[(_e1022 + 13u)];
            let _e1084 = storage_0_13_[(_e1022 + 14u)];
            let _e1090 = storage_0_13_[(_e1022 + 15u)];
            let _e1091 = bitcast<f32>(_e1090);
            let _e1094 = storage_0_13_[_e1028];
            let _e1098 = storage_0_13_[_e1034];
            let _e1102 = storage_0_13_[_e1040];
            let _e1104 = (in0_.x - bitcast<f32>(_e1094));
            let _e1105 = (in0_.y - bitcast<f32>(_e1098));
            let _e1106 = (in0_.z - bitcast<f32>(_e1102));
            let _e1110 = (1f / length(vec3<f32>(_e1104, _e1105, _e1106)));
            let _e1115 = (_e1022 + 4u);
            let _e1118 = storage_0_13_[_e1115];
            let _e1119 = bitcast<f32>(_e1118);
            let _e1121 = (_e1022 + 5u);
            let _e1124 = storage_0_13_[_e1121];
            let _e1125 = bitcast<f32>(_e1124);
            let _e1127 = (_e1022 + 6u);
            let _e1130 = storage_0_13_[_e1127];
            let _e1131 = bitcast<f32>(_e1130);
            let _e1135 = (1f / length(vec3<f32>(_e1119, _e1125, _e1131)));
            let _e1146 = storage_0_13_[(_e1022 + 18u)];
            let _e1152 = storage_0_13_[(_e1022 + 17u)];
            let _e1159 = select(1f, 0f, (_e1026 < 1.5f));
            let _e1161 = mix(1f, smoothstep(bitcast<f32>(_e1146), bitcast<f32>(_e1152), dot(vec3<f32>((_e1135 * _e1119), (_e1135 * _e1125), (_e1135 * _e1131)), vec3<f32>((_e1104 * _e1110), (_e1105 * _e1110), (_e1106 * _e1110)))), _e1159);
            let _e1162 = (_e1049 * _e1049);
            let _e1174 = (mix(1f, (1f - smoothstep((_e1060 * 0.99f), _e1060, _e1049)), _e1054) * mix(1f, (1f / select(_e1162, 0.000001f, (_e1162 < 0.000001f))), _e1054));
            let _e1178 = (_e1161 * ((bitcast<f32>(_e1072) * _e1091) * _e1174));
            let _e1179 = (_e1161 * ((bitcast<f32>(_e1078) * _e1091) * _e1174));
            let _e1180 = (_e1161 * ((bitcast<f32>(_e1084) * _e1091) * _e1174));
            let _e1183 = (_e1054 * (1f - _e1159));
            if (((1f - _e1054) * select(1f, 0f, (_e1060 < 0.5f))) > 0.5f) {
                let _e1198 = uniform_struct_0_3_.f6_.f1_.x;
                let _e1203 = uniform_struct_0_3_.f6_.f1_.y;
                let _e1208 = uniform_struct_0_3_.f6_.f1_.z;
                let _e1211 = dot(vec3<f32>((in0_.x - _e23), (in0_.y - _e27), (in0_.z - _e31)), vec3<f32>(_e1198, _e1203, _e1208));
                let _e1216 = uniform_struct_0_3_.f6_.f2_.x;
                let _e1221 = uniform_struct_0_3_.f6_.f2_.y;
                let _e1226 = uniform_struct_0_3_.f6_.f2_.z;
                let _e1231 = uniform_struct_0_3_.f6_.f2_.w;
                let _e1235 = uniform_struct_0_3_.f6_.f3_;
                let _e1239 = select(1f, 0f, (_e1211 < _e1221));
                let _e1243 = select(1f, 0f, (_e1211 < _e1226));
                let _e1247 = select(1f, 0f, (_e1211 < _e1231));
                let _e1250 = u32(((_e1239 + _e1243) + _e1247));
                let _e1253 = mix(mix(mix(_e1221, _e1226, _e1239), _e1231, _e1243), _e1235, _e1247);
                let _e1263 = uniform_struct_0_3_.f6_.f0_[_e1250].f0_.x;
                let _e1270 = uniform_struct_0_3_.f6_.f0_[_e1250].f1_.x;
                let _e1277 = uniform_struct_0_3_.f6_.f0_[_e1250].f2_.x;
                let _e1284 = uniform_struct_0_3_.f6_.f0_[_e1250].f3_.x;
                let _e1297 = uniform_struct_0_3_.f6_.f0_[_e1250].f0_.y;
                let _e1304 = uniform_struct_0_3_.f6_.f0_[_e1250].f1_.y;
                let _e1311 = uniform_struct_0_3_.f6_.f0_[_e1250].f2_.y;
                let _e1318 = uniform_struct_0_3_.f6_.f0_[_e1250].f3_.y;
                let _e1331 = uniform_struct_0_3_.f6_.f0_[_e1250].f0_.z;
                let _e1338 = uniform_struct_0_3_.f6_.f0_[_e1250].f1_.z;
                let _e1345 = uniform_struct_0_3_.f6_.f0_[_e1250].f2_.z;
                let _e1352 = uniform_struct_0_3_.f6_.f0_[_e1250].f3_.z;
                let _e1365 = uniform_struct_0_3_.f6_.f0_[_e1250].f0_.w;
                let _e1372 = uniform_struct_0_3_.f6_.f0_[_e1250].f1_.w;
                let _e1379 = uniform_struct_0_3_.f6_.f0_[_e1250].f2_.w;
                let _e1386 = uniform_struct_0_3_.f6_.f0_[_e1250].f3_.w;
                let _e1392 = (_e1386 + (((in0_.x * _e1365) + (in0_.y * _e1372)) + (in0_.z * _e1379)));
                let _e1409 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1284 + (((in0_.x * _e1263) + (in0_.y * _e1270)) + (in0_.z * _e1277))) / _e1392) * 0.5f) + 0.5f), (0.5f - (((_e1318 + (((in0_.x * _e1297) + (in0_.y * _e1304)) + (in0_.z * _e1311))) / _e1392) * 0.5f))), _e1250, (((_e1352 + (((in0_.x * _e1331) + (in0_.y * _e1338)) + (in0_.z * _e1345))) / _e1392) + -0.001f));
                if (_e1250 < 3u) {
                    let _e1414 = ((_e1253 - mix(mix(mix(_e1216, _e1221, _e1239), _e1226, _e1243), _e1231, _e1247)) * 0.08f);
                    let _e1420 = ((_e1253 - _e1211) / select(_e1414, 0.000001f, (_e1414 < 0.000001f)));
                    let _e1424 = select(_e1420, 0f, (_e1420 < 0f));
                    let _e1430 = (_e1250 + 1u);
                    let _e1437 = uniform_struct_0_3_.f6_.f0_[_e1430].f0_.x;
                    let _e1444 = uniform_struct_0_3_.f6_.f0_[_e1430].f1_.x;
                    let _e1451 = uniform_struct_0_3_.f6_.f0_[_e1430].f2_.x;
                    let _e1458 = uniform_struct_0_3_.f6_.f0_[_e1430].f3_.x;
                    let _e1471 = uniform_struct_0_3_.f6_.f0_[_e1430].f0_.y;
                    let _e1478 = uniform_struct_0_3_.f6_.f0_[_e1430].f1_.y;
                    let _e1485 = uniform_struct_0_3_.f6_.f0_[_e1430].f2_.y;
                    let _e1492 = uniform_struct_0_3_.f6_.f0_[_e1430].f3_.y;
                    let _e1505 = uniform_struct_0_3_.f6_.f0_[_e1430].f0_.z;
                    let _e1512 = uniform_struct_0_3_.f6_.f0_[_e1430].f1_.z;
                    let _e1519 = uniform_struct_0_3_.f6_.f0_[_e1430].f2_.z;
                    let _e1526 = uniform_struct_0_3_.f6_.f0_[_e1430].f3_.z;
                    let _e1539 = uniform_struct_0_3_.f6_.f0_[_e1430].f0_.w;
                    let _e1546 = uniform_struct_0_3_.f6_.f0_[_e1430].f1_.w;
                    let _e1553 = uniform_struct_0_3_.f6_.f0_[_e1430].f2_.w;
                    let _e1560 = uniform_struct_0_3_.f6_.f0_[_e1430].f3_.w;
                    let _e1566 = (_e1560 + (((in0_.x * _e1539) + (in0_.y * _e1546)) + (in0_.z * _e1553)));
                    let _e1583 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1458 + (((in0_.x * _e1437) + (in0_.y * _e1444)) + (in0_.z * _e1451))) / _e1566) * 0.5f) + 0.5f), (0.5f - (((_e1492 + (((in0_.x * _e1471) + (in0_.y * _e1478)) + (in0_.z * _e1485))) / _e1566) * 0.5f))), _e1430, (((_e1526 + (((in0_.x * _e1505) + (in0_.y * _e1512)) + (in0_.z * _e1519))) / _e1566) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1583, _e1409, select(_e1424, 1f, (_e1424 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1409;
                }
                let _e1588 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1178 * _e1588);
                radiance_u002e_sroa_u002e_10_u002e_0_ = (_e1179 * _e1588);
                radiance_u002e_sroa_u002e_15_u002e_0_ = (_e1180 * _e1588);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1178;
                radiance_u002e_sroa_u002e_10_u002e_0_ = _e1179;
                radiance_u002e_sroa_u002e_15_u002e_0_ = _e1180;
            }
            let _e1599 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1601 = radiance_u002e_sroa_u002e_10_u002e_0_;
            let _e1603 = radiance_u002e_sroa_u002e_15_u002e_0_;
            let _e1605 = (_e1022 + 19u);
            let _e1608 = storage_0_13_[_e1605];
            if !((bitcast<f32>(_e1608) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1599;
                radiance_u002e_sroa_u002e_10_u002e_2_ = _e1601;
                radiance_u002e_sroa_u002e_15_u002e_2_ = _e1603;
            } else {
                if !((_e1183 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1599;
                    radiance_u002e_sroa_u002e_10_u002e_1_ = _e1601;
                    radiance_u002e_sroa_u002e_15_u002e_1_ = _e1603;
                } else {
                    let _e1626 = storage_0_13_[(_e1022 + 20u)];
                    let _e1632 = storage_0_13_[(_e1022 + 24u)];
                    let _e1638 = storage_0_13_[(_e1022 + 28u)];
                    let _e1644 = storage_0_13_[(_e1022 + 32u)];
                    let _e1656 = storage_0_13_[(_e1022 + 21u)];
                    let _e1662 = storage_0_13_[(_e1022 + 25u)];
                    let _e1668 = storage_0_13_[(_e1022 + 29u)];
                    let _e1674 = storage_0_13_[(_e1022 + 33u)];
                    let _e1686 = storage_0_13_[(_e1022 + 22u)];
                    let _e1692 = storage_0_13_[(_e1022 + 26u)];
                    let _e1698 = storage_0_13_[(_e1022 + 30u)];
                    let _e1704 = storage_0_13_[(_e1022 + 34u)];
                    let _e1716 = storage_0_13_[(_e1022 + 23u)];
                    let _e1722 = storage_0_13_[(_e1022 + 27u)];
                    let _e1728 = storage_0_13_[(_e1022 + 31u)];
                    let _e1734 = storage_0_13_[(_e1022 + 35u)];
                    let _e1741 = ((((in0_.x * bitcast<f32>(_e1716)) + (in0_.y * bitcast<f32>(_e1722))) + (in0_.z * bitcast<f32>(_e1728))) + bitcast<f32>(_e1734));
                    let _e1746 = (((((((in0_.x * bitcast<f32>(_e1626)) + (in0_.y * bitcast<f32>(_e1632))) + (in0_.z * bitcast<f32>(_e1638))) + bitcast<f32>(_e1644)) / _e1741) * 0.5f) + 0.5f);
                    let _e1751 = (0.5f - ((((((in0_.x * bitcast<f32>(_e1656)) + (in0_.y * bitcast<f32>(_e1662))) + (in0_.z * bitcast<f32>(_e1668))) + bitcast<f32>(_e1674)) / _e1741) * 0.5f));
                    let _e1756 = storage_0_13_[(_e1022 | 3u)];
                    let _e1757 = bitcast<f32>(_e1756);
                    let _e1760 = storage_0_13_[_e1605];
                    if (_e1757 > 0f) {
                        let _e1769 = storage_0_13_[(_e1022 | 1u)];
                        let _e1775 = storage_0_13_[(_e1022 | 2u)];
                        let _e1779 = storage_0_13_[_e1605];
                        let _e1784 = (((bitcast<f32>(_e1779) - _e1757) * 0.25f) / _e1757);
                        let _e1786 = (1f - _e1784);
                        let _e1788 = select(_e1746, _e1784, (_e1746 < _e1784));
                        let _e1792 = select(_e1751, _e1784, (_e1751 < _e1784));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1792, _e1786, (_e1792 > _e1786)) * _e1757) + bitcast<f32>(_e1775));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1788, _e1786, (_e1788 > _e1786)) * _e1757) + bitcast<f32>(_e1769));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1760));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1751;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1746;
                    }
                    let _e1807 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1809 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1811 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1818 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>(_e1811, _e1809), _e1807, ((((((in0_.x * bitcast<f32>(_e1686)) + (in0_.y * bitcast<f32>(_e1692))) + (in0_.z * bitcast<f32>(_e1698))) + bitcast<f32>(_e1704)) / _e1741) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1599 * _e1818);
                    radiance_u002e_sroa_u002e_10_u002e_1_ = (_e1601 * _e1818);
                    radiance_u002e_sroa_u002e_15_u002e_1_ = (_e1603 * _e1818);
                }
                let _e1826 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1828 = radiance_u002e_sroa_u002e_10_u002e_1_;
                let _e1830 = radiance_u002e_sroa_u002e_15_u002e_1_;
                if (_e1183 > 0.5f) {
                    let _e1835 = storage_0_13_[_e1028];
                    let _e1839 = storage_0_13_[_e1034];
                    let _e1843 = storage_0_13_[_e1040];
                    let _e1845 = (in0_.x - bitcast<f32>(_e1835));
                    let _e1846 = (in0_.y - bitcast<f32>(_e1839));
                    let _e1847 = (in0_.z - bitcast<f32>(_e1843));
                    let _e1848 = abs(_e1845);
                    let _e1849 = abs(_e1846);
                    let _e1851 = select(_e1848, _e1849, (_e1849 > _e1848));
                    let _e1852 = abs(_e1847);
                    let _e1857 = storage_0_13_[_e1056];
                    let _e1858 = bitcast<f32>(_e1857);
                    let _e1862 = select(_e1858, 1f, (_e1858 < 1f));
                    let _e1864 = (_e1862 + -0.1f);
                    let _e1872 = (((_e1862 / _e1864) - ((_e1862 * 0.1f) / (select(_e1851, _e1852, (_e1852 > _e1851)) * _e1864))) + -0.001f);
                    let _e1877 = storage_0_13_[(_e1022 | 3u)];
                    let _e1878 = bitcast<f32>(_e1877);
                    if (_e1878 > 0f) {
                        let _e1881 = abs(_e1845);
                        let _e1882 = abs(_e1846);
                        let _e1883 = abs(_e1847);
                        let _e1885 = select(_e1882, _e1883, (_e1883 > _e1882));
                        let _e1887 = select(_e1881, _e1885, (_e1885 > _e1881));
                        let _e1888 = -(_e1847);
                        let _e1889 = -(_e1846);
                        if ((_e1881 >= _e1882) & (_e1881 >= _e1883)) {
                            if (_e1845 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1889;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1847;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1889;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1888;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e1882 >= _e1883)) {
                                if (_e1847 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1889;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1845);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1889;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1845;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1846 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1888;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1845;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1847;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1845;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e1927 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1929 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1931 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e1936 = (((_e1929 / _e1887) * 0.5f) + 0.5f);
                        let _e1941 = (((_e1927 / _e1887) * 0.5f) + 0.5f);
                        let _e1946 = storage_0_13_[(_e1022 | 1u)];
                        let _e1952 = storage_0_13_[(_e1022 | 2u)];
                        let _e1956 = storage_0_13_[_e1605];
                        let _e1957 = bitcast<f32>(_e1956);
                        let _e1961 = (((_e1957 - _e1878) * 0.25f) / _e1878);
                        let _e1963 = (1f - _e1961);
                        let _e1965 = select(_e1936, _e1961, (_e1936 < _e1961));
                        let _e1969 = select(_e1941, _e1961, (_e1941 < _e1961));
                        let _e1982 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>((((_e1931 * _e1957) + bitcast<f32>(_e1946)) + (select(_e1965, _e1963, (_e1965 > _e1963)) * _e1878)), ((select(_e1969, _e1963, (_e1969 > _e1963)) * _e1878) + bitcast<f32>(_e1952))), 0u, _e1872);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e1982;
                    } else {
                        let _e1986 = storage_0_13_[_e1605];
                        let _e1992 = textureSampleCompareLevel(tex_0_6_, sampler_0_5_, vec3<f32>(_e1845, _e1846, _e1847), u32(bitcast<f32>(_e1986)), _e1872);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e1992;
                    }
                    let _e1995 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1826 * _e1995);
                    radiance_u002e_sroa_u002e_10_u002e_2_ = (_e1828 * _e1995);
                    radiance_u002e_sroa_u002e_15_u002e_2_ = (_e1830 * _e1995);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1826;
                    radiance_u002e_sroa_u002e_10_u002e_2_ = _e1828;
                    radiance_u002e_sroa_u002e_15_u002e_2_ = _e1830;
                }
            }
            let _e2006 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2008 = radiance_u002e_sroa_u002e_10_u002e_2_;
            let _e2010 = radiance_u002e_sroa_u002e_15_u002e_2_;
            let _e2013 = storage_0_13_[_e1022];
            let _e2017 = storage_0_13_[_e1028];
            let _e2021 = storage_0_13_[_e1034];
            let _e2025 = storage_0_13_[_e1040];
            let _e2027 = (bitcast<f32>(_e2017) - in0_.x);
            let _e2028 = (bitcast<f32>(_e2021) - in0_.y);
            let _e2029 = (bitcast<f32>(_e2025) - in0_.z);
            let _e2031 = length(vec3<f32>(_e2027, _e2028, _e2029));
            let _e2037 = (1f / select(_e2031, 0.000001f, (_e2031 < 0.000001f)));
            let _e2045 = select(1f, 0f, (bitcast<f32>(_e2013) < 0.5f));
            let _e2048 = storage_0_13_[_e1115];
            let _e2049 = bitcast<f32>(_e2048);
            let _e2052 = storage_0_13_[_e1121];
            let _e2053 = bitcast<f32>(_e2052);
            let _e2056 = storage_0_13_[_e1127];
            let _e2057 = bitcast<f32>(_e2056);
            let _e2061 = (1f / length(vec3<f32>(_e2049, _e2053, _e2057)));
            let _e2065 = mix((_e2061 * _e2049), (_e2027 * _e2037), _e2045);
            let _e2066 = mix((_e2061 * _e2053), (_e2028 * _e2037), _e2045);
            let _e2067 = mix((_e2061 * _e2057), (_e2029 * _e2037), _e2045);
            let _e2071 = (1f / length(vec3<f32>(_e2065, _e2066, _e2067)));
            let _e2072 = (_e2065 * _e2071);
            let _e2073 = (_e2066 * _e2071);
            let _e2074 = (_e2067 * _e2071);
            let _e2079 = ((_e39 + _e2072) + 0f);
            let _e2081 = ((_e40 + _e2073) + 0f);
            let _e2083 = ((_e41 + _e2074) + 0.000001f);
            let _e2087 = (1f / length(vec3<f32>(_e2079, _e2081, _e2083)));
            let _e2088 = (_e2087 * _e2079);
            let _e2089 = (_e2087 * _e2081);
            let _e2090 = (_e2087 * _e2083);
            let _e2093 = dot(vec3<f32>(_e532, _e533, _e534), vec3<f32>(_e2072, _e2073, _e2074));
            let _e2097 = select(_e2093, 0.000001f, (_e2093 < 0.000001f));
            let _e2100 = dot(vec3<f32>(_e532, _e533, _e534), vec3<f32>(_e2088, _e2089, _e2090));
            let _e2103 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e2088, _e2089, _e2090));
            let _e2107 = select(_e2103, 0.000001f, (_e2103 < 0.000001f));
            if (_e2097 > 0.000001f) {
                let _e2113 = select(_e2100, 0.000001f, (_e2100 < 0.000001f));
                let _e2114 = mix(_e901, _e799, _e459);
                let _e2115 = mix(_e901, _e800, _e459);
                let _e2116 = mix(_e901, _e801, _e459);
                let _e2120 = pow(abs(0.85714287f), 5f);
                let _e2124 = select(_e2120, -(_e2120), (0.85714287f < 0f));
                let _e2126 = (1f - _e2114);
                let _e2128 = (_e2114 + (_e2126 * _e2124));
                let _e2130 = (1f - _e2115);
                let _e2132 = (_e2115 + (_e2130 * _e2124));
                let _e2134 = (1f - _e2116);
                let _e2136 = (_e2116 + (_e2134 * _e2124));
                let _e2141 = (1f - _e2107);
                let _e2152 = ((_e2107 * pow(abs(_e2141), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2155 = pow(abs(_e2141), 5f);
                let _e2159 = select(_e2155, -(_e2155), (_e2141 < 0f));
                let _e2181 = mix(_e901, _e799, _e459);
                let _e2182 = mix(_e901, _e800, _e459);
                let _e2183 = mix(_e901, _e801, _e459);
                let _e2187 = pow(abs(0.85714287f), 5f);
                let _e2191 = select(_e2187, -(_e2187), (0.85714287f < 0f));
                let _e2193 = (1f - _e2181);
                let _e2195 = (_e2181 + (_e2193 * _e2191));
                let _e2197 = (1f - _e2182);
                let _e2199 = (_e2182 + (_e2197 * _e2191));
                let _e2201 = (1f - _e2183);
                let _e2203 = (_e2183 + (_e2201 * _e2191));
                let _e2217 = ((_e2107 * pow(abs(_e2141), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2220 = pow(abs(_e2141), 5f);
                let _e2224 = select(_e2220, -(_e2220), (_e2141 < 0f));
                let _e2247 = (_e902 * sqrt(_e909));
                let _e2250 = (_e904 * (_e902 * sqrt(_e909)));
                let _e2253 = dot(vec3<f32>(_e2088, _e2089, _e2090), vec3<f32>(_e49, _e50, _e51));
                let _e2256 = dot(vec3<f32>(_e2088, _e2089, _e2090), vec3<f32>(_e65, _e66, _e67));
                let _e2258 = (_e2247 * _e2247);
                let _e2261 = (_e2250 * _e2250);
                let _e2264 = (_e2113 * _e2113);
                let _e2265 = (_e2264 + (((_e2253 * _e2253) / _e2258) + ((_e2256 * _e2256) / _e2261)));
                let _e2272 = (1f / (_e2265 * (((_e2247 * 3.1415927f) * _e2250) * _e2265)));
                let _e2275 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e49, _e50, _e51));
                let _e2278 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e65, _e66, _e67));
                let _e2281 = dot(vec3<f32>(_e2072, _e2073, _e2074), vec3<f32>(_e49, _e50, _e51));
                let _e2284 = dot(vec3<f32>(_e2072, _e2073, _e2074), vec3<f32>(_e65, _e66, _e67));
                let _e2290 = (_e2097 * _e2097);
                let _e2310 = (0.5f / max(((_e541 * sqrt(max((_e2290 + ((_e2258 * (_e2281 * _e2281)) + (_e2261 * (_e2284 * _e2284)))), 0.000001f))) + (_e2097 * sqrt(max((_e724 + ((_e2258 * (_e2275 * _e2275)) + (_e2261 * (_e2278 * _e2278)))), 0.000001f)))), 0.000001f));
                let _e2329 = (1f / length(vec3<f32>(_e915, _e916, _e917)));
                let _e2336 = (_e2072 - (_e532 * _e2097));
                let _e2337 = (_e2073 - (_e533 * _e2097));
                let _e2338 = (_e2074 - (_e534 * _e2097));
                let _e2342 = (1f / length(vec3<f32>(_e2336, _e2337, _e2338)));
                let _e2348 = dot(vec3<f32>((_e915 * _e2329), (_e916 * _e2329), (_e917 * _e2329)), vec3<f32>((_e2336 * _e2342), (_e2337 * _e2342), (_e2338 * _e2342)));
                let _e2353 = acos(max(_e541, 0f));
                let _e2356 = acos(max(_e2097, 0f));
                let _e2380 = (max((1f - dot(vec3<f32>((max(((_e2114 + (_e2126 * _e2159)) - ((_e2128 - (_e2128 * _e175)) * _e2152)), 0f) * _e109), (max(((_e2115 + (_e2130 * _e2159)) - ((_e2132 - (_e2132 * _e181)) * _e2152)), 0f) * _e109), (max(((_e2116 + (_e2134 * _e2159)) - ((_e2136 - (_e2136 * _e187)) * _e2152)), 0f) * _e109)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e926 * 0.5f) / (_e926 + 0.57f))) + (tan(min(_e2353, _e2356)) * ((((_e926 * 0.45f) / (_e926 + 0.09f)) * select(0f, _e2348, (_e2348 > 0f))) * sin(max(_e2353, _e2356))))) * 0.31830987f));
                if _e804 {
                    let _e2398 = pow(abs(_e2141), 5f);
                    let _e2406 = (_e944 * sqrt(_e951));
                    let _e2409 = (_e946 * (_e944 * sqrt(_e951)));
                    let _e2412 = dot(vec3<f32>(_e2088, _e2089, _e2090), vec3<f32>(_e49, _e50, _e51));
                    let _e2415 = dot(vec3<f32>(_e2088, _e2089, _e2090), vec3<f32>(_e65, _e66, _e67));
                    let _e2417 = (_e2406 * _e2406);
                    let _e2420 = (_e2409 * _e2409);
                    let _e2423 = (_e2264 + (((_e2412 * _e2412) / _e2417) + ((_e2415 * _e2415) / _e2420)));
                    let _e2433 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e49, _e50, _e51));
                    let _e2436 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e65, _e66, _e67));
                    let _e2439 = dot(vec3<f32>(_e2072, _e2073, _e2074), vec3<f32>(_e49, _e50, _e51));
                    let _e2442 = dot(vec3<f32>(_e2072, _e2073, _e2074), vec3<f32>(_e65, _e66, _e67));
                    let _e2469 = ((_e941 + ((1f - _e941) * select(_e2398, -(_e2398), (_e2141 < 0f)))) * ((1f / (_e2423 * (((_e2406 * 3.1415927f) * _e2409) * _e2423))) * (0.5f / max(((_e541 * sqrt(max((_e2290 + ((_e2417 * (_e2439 * _e2439)) + (_e2420 * (_e2442 * _e2442)))), 0.000001f))) + (_e2097 * sqrt(max((_e724 + ((_e2417 * (_e2433 * _e2433)) + (_e2420 * (_e2436 * _e2436)))), 0.000001f)))), 0.000001f))));
                    coat_u002e_sroa_u002e_0_u002e_0_ = ((_e2469 * _e361) * _e337);
                    coat_u002e_sroa_u002e_5_u002e_0_ = ((_e2469 * _e367) * _e337);
                    coat_u002e_sroa_u002e_8_u002e_0_ = ((_e2469 * _e373) * _e337);
                } else {
                    coat_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2486 = coat_u002e_sroa_u002e_0_u002e_0_;
                let _e2488 = coat_u002e_sroa_u002e_5_u002e_0_;
                let _e2490 = coat_u002e_sroa_u002e_8_u002e_0_;
                if !((_e307 <= 0f)) {
                    let _e2493 = (((_e955 + -1f) * _e2264) + 1f);
                    let _e2514 = ((_e2107 * ((1f / ((_e955 * (((1f / _e541) + (1f / _e2097)) + -2f)) + 1f)) * (_e955 / ((_e2493 * _e2493) * 3.1415927f)))) / max(((_e541 * 4f) * _e2097), 0.000001f));
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = ((_e2514 * bitcast<f32>(_e318)) * _e307);
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = ((_e2514 * bitcast<f32>(_e324)) * _e307);
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = ((_e2514 * bitcast<f32>(_e330)) * _e307);
                } else {
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2531 = fuzz_u002e_sroa_u002e_0_u002e_0_;
                let _e2533 = fuzz_u002e_sroa_u002e_5_u002e_0_;
                let _e2535 = fuzz_u002e_sroa_u002e_8_u002e_0_;
                if !((_e193 <= 0f)) {
                    let _e2537 = (_e902 * sqrt(_e909));
                    if !((_e199 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(_e215, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(_e221, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(_e227, 0.000001f))) / _e199);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e2557 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e2559 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e2561 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e2564 = pow(abs(_e977), 5f);
                    let _e2573 = (_e2537 * _e2537);
                    let _e2578 = ((_e2264 * (_e2573 + -1f)) + 1f);
                    let _e2584 = (1f - _e2573);
                    let _e2603 = ((1f - (_e901 + ((1f - _e901) * select(_e2564, -(_e2564), (_e977 < 0f))))) * ((_e2573 / (_e2578 * (_e2578 * 3.1415927f))) * (0.5f / max(((_e541 * sqrt(max((_e2573 + (_e2290 * _e2584)), 0.000001f))) + (_e2097 * sqrt(max((_e2573 + (_e724 * _e2584)), 0.000001f)))), 0.000001f))));
                    transmission_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e199 * -(_e2557))) * _e2603) * _e215) * _e193);
                    transmission_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e199 * -(_e2559))) * _e2603) * _e221) * _e193);
                    transmission_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e199 * -(_e2561))) * _e2603) * _e227) * _e193);
                } else {
                    transmission_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2632 = transmission_u002e_sroa_u002e_0_u002e_0_;
                let _e2634 = transmission_u002e_sroa_u002e_5_u002e_0_;
                let _e2636 = transmission_u002e_sroa_u002e_8_u002e_0_;
                if !((_e253 <= 0f)) {
                    let _e2641 = length(vec3<f32>((_e915 - _e2336), (_e916 - _e2337), (_e917 - _e2338)));
                    let _e2643 = sqrt(3f);
                    let _e2666 = -(_e2641);
                    let _e2674 = (max(((clamp(((_e541 * _e2097) + (((_e728 + max((1f - _e2290), 0f)) - (_e2641 * _e2641)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e270)) + 1f), 0f) * 0.31830987f);
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e264)), 0.000001f)) * _e2643) * _e2666)) * _e2674) * _e277) * _e253);
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e294)), 0.000001f)) * _e2643) * _e2666)) * _e2674) * _e283) * _e253);
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e300)), 0.000001f)) * _e2643) * _e2666)) * _e2674) * _e289) * _e253);
                } else {
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2694 = subsurface_u002e_sroa_u002e_0_u002e_0_;
                let _e2696 = subsurface_u002e_sroa_u002e_5_u002e_0_;
                let _e2698 = subsurface_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1011 + (_e2006 * (_e2097 * ((((_e878 * ((_e781 * ((((max(((_e2181 + (_e2193 * _e2224)) - ((_e2195 - (_e2195 * _e175)) * _e2217)), 0f) * _e109) * _e2272) * _e2310) * _e73)) + (_e781 * (((_e456 * _e920) * _e2380) * _e73)))) + _e2486) + (_e2531 + _e2632)) + _e2694))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1009 + (_e2008 * (_e2097 * ((((_e880 * ((_e786 * ((((max(((_e2182 + (_e2197 * _e2224)) - ((_e2199 - (_e2199 * _e181)) * _e2217)), 0f) * _e109) * _e2272) * _e2310) * _e73)) + (_e786 * (((_e457 * _e920) * _e2380) * _e73)))) + _e2488) + (_e2533 + _e2634)) + _e2696))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1007 + (_e2010 * (_e2097 * ((((_e882 * ((_e791 * ((((max(((_e2183 + (_e2201 * _e2224)) - ((_e2203 - (_e2203 * _e187)) * _e2217)), 0f) * _e109) * _e2272) * _e2310) * _e73)) + (_e791 * (((_e458 * _e920) * _e2380) * _e73)))) + _e2490) + (_e2535 + _e2636)) + _e2698))));
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1011;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1009;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1007;
            }
            let _e2727 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e2727;
            let _e2730 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e2730;
            let _e2733 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e2733;
            let _e2736 = (_e1005 + 1u);
            if (_e2736 == _e883) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2727;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e2730;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e2733;
                break;
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = _e2736;
                lo_u002e_sroa_u002e_9_ = _e2733;
                lo_u002e_sroa_u002e_6_ = _e2730;
                lo_u002e_sroa_u002e_0_ = _e2727;
                continue;
            }
        }
    }
    let _e2752 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e2754 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e2756 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e2766 = uniform_struct_0_3_.f0_.x;
    let _e2770 = uniform_struct_0_3_.f0_.y;
    let _e2774 = uniform_struct_0_3_.f0_.z;
    if !((_e403 <= 0f)) {
        let _e2784 = ((_e452.x * bitcast<f32>(_e408)) * _e403);
        let _e2785 = ((_e452.y * bitcast<f32>(_e414)) * _e403);
        let _e2786 = ((_e452.z * bitcast<f32>(_e420)) * _e403);
        let _e2788 = (1f - _e541);
        let _e2791 = pow(abs(_e2788), 5f);
        let _e2801 = ((1f - _e337) + ((1f - select(_e2791, -(_e2791), (_e2788 < 0f))) * _e337));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e2784 + ((((_e2784 * _e361) * _e2801) - _e2784) * _e337));
        emission_u002e_sroa_u002e_7_u002e_1_ = (_e2785 + ((((_e2785 * _e367) * _e2801) - _e2785) * _e337));
        emission_u002e_sroa_u002e_10_u002e_1_ = (_e2786 + ((((_e2786 * _e373) * _e2801) - _e2786) * _e337));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_7_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_10_u002e_1_ = 0f;
    }
    let _e2827 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e2829 = emission_u002e_sroa_u002e_7_u002e_1_;
    let _e2831 = emission_u002e_sroa_u002e_10_u002e_1_;
    let _e2836 = ((_e163 + -1f) / (_e163 + 1f));
    let _e2837 = (_e2836 * _e2836);
    let _e2845 = (dot(vec3<f32>(_e532, _e533, _e534), vec3<f32>(_e39, _e40, _e41)) * 2f);
    let _e2854 = uniform_struct_0_3_.f4_;
    let _e2859 = textureSampleLevel(tex_0_7_, sampler_0_10_, vec3<f32>(((_e532 * _e2845) - _e39), ((_e533 * _e2845) - _e40), ((_e534 * _e2845) - _e41)), (_e580 * _e2854));
    let _e2865 = textureSample(tex_0_8_, sampler_0_10_, vec3<f32>(_e532, _e533, _e534));
    let _e2871 = textureSample(tex_0_9_, sampler_0_10_, vec2<f32>(_e541, _e580));
    let _e2875 = (1f - _e459);
    let _e2881 = uniform_struct_0_3_.f3_;
    let _e2894 = max((1f - _e2871.y), 0f);
    let _e2921 = !((bitcast<f32>(_e436) >= 0.5f));
    let _e2922 = select(_e2827, (((_e2752 + (_e594 * (mix(_e456, (_e456 * _e109), _e459) * _e2766))) + _e2827) + (_e594 * (_e2881 * ((_e2859.x * ((mix(_e2837, _e799, _e459) * _e2871.x) + _e2871.y)) + (((_e456 * _e2875) * _e2865.x) * _e2894))))), _e2921);
    let _e2923 = select(_e2829, (((_e2754 + (_e594 * (mix(_e457, (_e457 * _e109), _e459) * _e2770))) + _e2829) + (_e594 * (_e2881 * ((_e2859.y * ((mix(_e2837, _e800, _e459) * _e2871.x) + _e2871.y)) + (((_e457 * _e2875) * _e2865.y) * _e2894))))), _e2921);
    let _e2924 = select(_e2831, (((_e2756 + (_e594 * (mix(_e458, (_e458 * _e109), _e459) * _e2774))) + _e2831) + (_e594 * (_e2881 * ((_e2859.z * ((mix(_e2837, _e801, _e459) * _e2871.x) + _e2871.y)) + (((_e458 * _e2875) * _e2865.z) * _e2894))))), _e2921);
    if ((_e2922 <= _e2922) && (0f <= 0f)) {
        if (abs(_e2922) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e2922;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2938 = _2_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2923 <= _e2923) && (0f <= 0f)) {
        if (abs(_e2923) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e2923;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2952 = _3_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2924 <= _e2924) && (0f <= 0f)) {
        if (abs(_e2924) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e2924;
            let _e2962 = _4_u002e_sroa_u002e_0_u002e_0_;
            fragment_out = vec4<f32>(_e2938, _e2952, _e2962, bitcast<f32>(_e426));
            let _e2967 = fragment_out;
            return _e2967;
        }
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2973 = _4_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e2938, _e2952, _e2973, bitcast<f32>(_e426));
    let _e2978 = fragment_out;
    return _e2978;
}
